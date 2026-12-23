#!/usr/bin/env python3
"""Compare cppgm with g++ and clang++ on the pinned public benchmarks.

fetch   Clone each source at its pinned commit and apply its patch.
run     Build and run each program with each compiler at each level.
report  Write the summary and compare the counts with the baseline.

See benchmarks/public/README.md.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import math
import os
import platform
from pathlib import Path
import re
import resource
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import zipfile

import benchmark_timing as timing
from benchmark_hosts import source_metadata


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / 'benchmarks/public/manifest.json'
BASELINE = ROOT / 'benchmarks/public/baseline.json'
COMPILE_TIMEOUT = 900
RUN_TIMEOUT = 300
COUNT_TIMEOUT = 3600
TIERS = {'compile', 'run'}
# The tiers each compiler is counted in. A count under cachegrind costs about
# 80 times the run it measures, and g++ and clang++ compiles take most of that.
COUNTED_TIERS = {'cppgm': TIERS, 'gcc': {'run'}, 'clang': set()}
# The largest change that is not reported.
TOLERANCE = {
    'frontend_instructions': 0.005,
    'compile_instructions': 0.005,
    'run_instructions': 0.01,
}
DRIFT = 0.005
# CPU times below this are ignored.
MINIMUM_CPU = 0.01
# Paired blocks for short programs; long programs get one four-run block.
TIMING_ROUNDS = 2
LONG_RUN = 1.0
METRICS = (
    ('frontend_cpu', 'Frontend CPU, `-fsyntax-only`'),
    ('frontend_instructions', 'Frontend instructions'),
    ('compile_cpu_O0', 'Compile CPU, `-O0`'),
    ('compile_cpu_O3', 'Compile CPU, `-O3`'),
    ('compile_instructions', 'Compile instructions, `-O3`'),
    ('compile_rss_O0', 'Compile peak RSS, `-O0`'),
    ('compile_rss_O3', 'Compile peak RSS, `-O3`'),
    ('size_O0', 'Executable size, `-O0`'),
    ('size_O3', 'Executable size, `-O3`'),
    ('run_cpu_O0', 'Run CPU, `-O0`'),
    ('run_cpu_O3', 'Run CPU, `-O3`'),
    ('run_instructions', 'Run instructions, `-O3`'),
)
# The README badges: file name, label, metric and decimal places.
BADGES = (
    ('o0-compile', '-O0 compile speed vs gcc', 'compile_cpu_O0', 1),
    ('o0-generated', '-O0 generated speed vs gcc', 'run_cpu_O0', 2),
    ('o3-compile', '-O3 compile speed vs gcc', 'compile_cpu_O3', 1),
    ('o3-generated', '-O3 generated speed vs gcc', 'run_cpu_O3', 2),
)
# The builds of cppgm: build, reference build, file name, label, decimal
# places and summary title. The second compares the same compile, done by the
# self-built and by the g++-built compiler.
BUILDS = (
    ('self', 'gcc', 'self-compile', 'self compile speed vs gcc', 1, 'Self compile CPU'),
    ('inception', 'self', 'self-built', 'self-built speed vs gcc', 2, 'Self-built compiler CPU'),
    ('self', 'clang', 'self-compile-clang', 'self compile speed vs clang', 1, 'Self compile CPU vs Clang'),
    ('inception', 'clang-built', 'self-built-clang', 'codegen speed vs clang', 2, 'cppgm codegen vs Clang'),
)
REFERENCES = (('gcc', 'g++'), ('clang', 'clang++'))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def load_manifest(path=MANIFEST):
    manifest = json.loads(Path(path).read_text())
    validate(manifest, Path(path).parent)
    return manifest


def validate(manifest, directory):
    for name, source in manifest['sources'].items():
        require(re.fullmatch('[0-9a-f]{40}', source['commit']),
                f'{name}: the commit must be a full hash')
        require(source.get('license'), f'{name}: no license recorded')
        if 'patch' in source:
            require((directory / source['patch']).is_file(),
                    f'{name}: missing {source["patch"]}')
    seen = set()
    for program in manifest['programs']:
        name = program['name']
        require(name not in seen, f'{name}: listed twice')
        seen.add(name)
        require(program['source'] in manifest['sources'],
                f'{name}: unknown source {program["source"]}')
        require(program['srcs'], f'{name}: no sources')
        require(set(program.get('count', [])) <= TIERS,
                f'{name}: unknown count tier')
        for src in program['srcs']:
            if src.startswith('@drivers/'):
                require((directory / src[1:]).is_file(), f'{name}: missing {src}')


def pin_digest(source, directory):
    state = json.dumps(source, sort_keys=True).encode()
    if 'patch' in source:
        state += (directory / source['patch']).read_bytes()
    return hashlib.sha256(state).hexdigest()


def git(target, *arguments):
    subprocess.run(['git', '-C', str(target), *arguments], check=True)


def fetch_source(name, source, directory, cache, retries=3):
    target = cache / name
    marker = cache / f'{name}.pin'
    digest = pin_digest(source, directory)
    if marker.is_file() and marker.read_text() == digest and target.is_dir():
        return False
    marker.unlink(missing_ok=True)
    if target.exists():
        shutil.rmtree(target)
    target.mkdir(parents=True)
    git(target, 'init', '-q')
    git(target, 'remote', 'add', 'origin', source['url'])
    git(target, 'sparse-checkout', 'set', '--no-cone',
        *[f'/{path}' for path in source['paths']])
    for attempt in range(retries):
        try:
            git(target, 'fetch', '-q', '--depth', '1', '--filter=blob:none',
                'origin', source['commit'])
            git(target, 'checkout', '-q', 'FETCH_HEAD')
            break
        except subprocess.CalledProcessError:
            if attempt + 1 == retries:
                raise
    head = subprocess.check_output(['git', '-C', str(target), 'rev-parse', 'HEAD'],
                                   text=True).strip()
    require(head == source['commit'], f'{name}: checked out {head}')
    for path in source.get('strip_cr', []):
        file = target / path
        file.write_bytes(file.read_bytes().replace(b'\r\n', b'\n'))
    if 'unzip' in source:
        with zipfile.ZipFile(target / source['unzip']) as archive:
            archive.extractall(target)
    if 'patch' in source:
        subprocess.run(['patch', '--binary', '-s', '-p1', '-i',
                        str((directory / source['patch']).resolve())],
                       cwd=target, check=True)
    marker.write_text(digest)
    return True


def generate_inputs(manifest, cache, gxx):
    """Generate the input files with programs built by g++."""
    output = cache / 'generated'
    output.mkdir(exist_ok=True)
    for item in manifest.get('generated', []):
        target = output / item['output']
        if target.is_file():
            continue
        cwd = cache / item['source'] / item['dir']
        with tempfile.TemporaryDirectory() as scratch:
            program = Path(scratch) / 'generate'
            subprocess.run([gxx, '-O2', '-w', '-x', 'c++', item['src'],
                            '-o', str(program), '-lm', '-pthread'],
                           cwd=cwd, check=True)
            partial = target.with_suffix('.partial')
            with partial.open('wb') as stream:
                subprocess.run([str(program), *item['args']], cwd=cwd,
                               stdout=stream, check=True)
            partial.rename(target)


def fetch(arguments):
    directory = Path(arguments.manifest).parent
    manifest = load_manifest(arguments.manifest)
    cache = Path(arguments.cache).resolve()
    cache.mkdir(parents=True, exist_ok=True)
    for name, source in manifest['sources'].items():
        fresh = fetch_source(name, source, directory, cache)
        print(f'{name}: {"fetched" if fresh else "cached"} {source["commit"][:12]}',
              flush=True)
    generate_inputs(manifest, cache, arguments.gxx)
    return 0


def measure(command, cwd, timeout, log, stdin=None, stdout=None):
    """Run command. Return its exit code, CPU seconds and peak RSS in KiB."""
    source = open(stdin, 'rb') if stdin else subprocess.DEVNULL
    with open(log, 'wb') as errors:
        process = subprocess.Popen(command, cwd=cwd, stdin=source,
                                   stdout=stdout if stdout else errors,
                                   stderr=errors, start_new_session=True)
    expired = threading.Event()

    def expire():
        expired.set()
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass

    timer = threading.Timer(timeout, expire)
    timer.start()
    try:
        _, status, usage = os.wait4(process.pid, 0)
    finally:
        timer.cancel()
        if stdin:
            source.close()
    process.returncode = os.waitstatus_to_exitcode(status)
    return dict(code=process.returncode, timed_out=expired.is_set(),
                cpu=usage.ru_utime + usage.ru_stime, rss=usage.ru_maxrss)


def instruction_count(log_text):
    """Return the instruction count in a cachegrind log, or None."""
    match = re.search(r'I\s+refs:\s+([\d,]+)', log_text)
    return int(match.group(1).replace(',', '')) if match else None


def counted(command, cwd, work, stdin=None, stdout=None):
    """Run command under cachegrind and add the counts of its processes."""
    logs = Path(work)
    if logs.exists():
        shutil.rmtree(logs)
    logs.mkdir(parents=True)
    wrapped = ['valgrind', '--tool=cachegrind', '--cache-sim=no',
               '--cachegrind-out-file=/dev/null', '--trace-children=yes',
               f'--log-file={logs}/cachegrind.%p', *command]
    result = measure(wrapped, cwd, COUNT_TIMEOUT, logs / 'stderr', stdin, stdout)
    counts = [instruction_count(path.read_text(errors='replace'))
              for path in logs.glob('cachegrind.*')]
    counts = [count for count in counts if count is not None]
    result['instructions'] = sum(counts) if counts else None
    return result


def first_error(path):
    lines = Path(path).read_text(errors='replace').splitlines()
    for line in lines:
        if re.search(r'\b(error|ERROR|fatal|undefined reference|Assertion)\b', line):
            return line[:300]
    return next((line[:300] for line in lines if line.strip()), '')


def count_error(count, directory, phase, expected=0):
    """Keep failed instrumentation separate from an ordinary compiler error."""
    if count['timed_out']:
        reason = 'timed out'
    elif count['code'] != expected:
        reason = f'exit {count["code"]}, expected {expected}'
    elif count['instructions'] is None:
        reason = 'missing instruction count'
    else:
        return None
    detail = first_error(directory / 'stderr')
    return f'cachegrind {phase}: {reason}' + (f': {detail}' if detail else '')


def level_key(metric, level):
    return f'{metric}_{level.lstrip("-")}'


class Side:
    """One program built by one compiler."""

    def __init__(self, context, program, label):
        self.context = context
        self.program = program
        self.label = label
        self.tool = context.tools[label]
        self.work = context.work / re.sub(r'[^A-Za-z0-9_.-]', '_', program['name']) / label
        self.cwd = context.cache / program['source'] / program.get('dir', '')
        self.facts = {}
        self.objects = []

    def flags(self, level):
        manifest = self.context.manifest
        program = self.program
        flags = [program.get('std', manifest['default_std']), level]
        flags += manifest['common_flags'] + program.get('flags', [])
        return flags + manifest['references'].get(self.label, [])

    def source(self, src):
        if src.startswith('@drivers/'):
            return str(self.context.directory / src[1:])
        return src

    def by_gcc(self, src):
        return self.program.get('c_with_gcc') and src.endswith('.c')

    def compile_command(self, src, level, arguments):
        if self.by_gcc(src):
            flags = ['-std=gnu11', level, '-w', '-fpermissive']
            return [self.context.gcc, *flags, *self.program.get('flags', []),
                    *arguments, self.source(src)]
        return [self.tool, *self.flags(level), *arguments, self.source(src)]

    def counted_level(self):
        return self.context.manifest['levels'][-1]

    def counting(self, tier, level):
        return (tier in self.program.get('count', []) and tier in COUNTED_TIERS[self.label]
                and self.context.count and level == self.counted_level())

    def step(self, mode, level):
        """Compile all sources in mode. Do not measure C files that gcc builds."""
        total = 0.0
        rss = 0
        instructions = 0
        counting = self.counting('compile', level)
        work = self.work / level
        self.objects = []
        for index, src in enumerate(self.program['srcs']):
            if mode == 'frontend':
                if self.by_gcc(src):
                    continue
                arguments = ['-fsyntax-only']
            else:
                target = work / f'{index}.o'
                self.objects.append(str(target))
                arguments = ['-c', '-o', str(target)]
            command = self.compile_command(src, level, arguments)
            log = work / f'{mode}{index}.log'
            result = measure(command, self.cwd, COMPILE_TIMEOUT, log)
            if result['code'] or result['timed_out']:
                kind = 'timed out' if result['timed_out'] else f'exit {result["code"]}'
                return f'{mode} {level} {src}: {kind}: {first_error(log)}'
            if self.by_gcc(src):
                continue
            total += result['cpu']
            rss = max(rss, result['rss'])
            if counting:
                directory = work / f'count-{mode}{index}'
                count = counted(command, self.cwd, directory)
                error = count_error(count, directory, f'{mode} {level} {src}')
                if error:
                    return error
                instructions += count['instructions']
        if mode == 'frontend':
            self.facts['frontend_cpu'] = round(total, 3)
        else:
            self.facts[level_key('compile_cpu', level)] = round(total, 3)
            self.facts[level_key('compile_rss', level)] = rss
        if counting:
            self.facts[f'{mode}_instructions'] = instructions
        return None

    def link(self, level):
        manifest = self.context.manifest
        self.exe = self.work / level / 'a.out'
        log = self.work / level / 'link.log'
        command = [self.context.gxx, *self.objects, '-o', str(self.exe),
                   *self.program.get('ldflags', []), *manifest['ldflags']]
        result = measure(command, self.cwd, COMPILE_TIMEOUT, log)
        if result['code'] or result['timed_out']:
            return f'link {level}: {first_error(log)}'
        self.facts[level_key('size', level)] = self.exe.stat().st_size
        return None

    def stdin(self):
        path = self.program.get('stdin')
        if path is None:
            return None
        if path.startswith('@generated/'):
            return self.context.cache / path[1:]
        return self.cwd / path

    def run(self, level):
        command = [str(self.exe), *self.program.get('args', [])]
        work = self.work / level
        output = work / 'stdout'
        with output.open('wb') as stream:
            result = measure(command, self.cwd, RUN_TIMEOUT, work / 'run.log',
                             self.stdin(), stream)
        if result['timed_out']:
            return f'run {level}: timed out'
        self.facts[level_key('run_cpu', level)] = round(result['cpu'], 3)
        self.facts[level_key('exit_code', level)] = result['code']
        self.facts[level_key('output', level)] = hashlib.sha256(output.read_bytes()).hexdigest()
        if self.counting('run', level):
            with open(os.devnull, 'wb') as discard:
                count = counted(command, self.cwd, work / 'count-run', self.stdin(), discard)
            error = count_error(count, work / 'count-run', f'run {level}', result['code'])
            if error:
                return error
            self.facts['run_instructions'] = count['instructions']
        return None

    def build_and_run(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        levels = self.context.manifest['levels']
        for level in levels:
            (self.work / level).mkdir(parents=True)
        error = self.step('frontend', self.counted_level())
        for level in levels:
            error = error or self.step('compile', level) or self.link(level) or self.run(level)
        return error


def disagreement(side, reference):
    """Describe the first level where the binaries differ, or return None."""
    for level in side.context.manifest['levels']:
        keys = level_key('output', level), level_key('exit_code', level)
        if any(side.facts[key] != reference.facts[key] for key in keys):
            return (f'{level} differs from g++, exit {side.facts[keys[1]]} '
                    f'and {reference.facts[keys[1]]}')
    return None


def run_program(context, program):
    gcc = Side(context, program, 'gcc')
    cppgm = Side(context, program, 'cppgm')
    result = dict(name=program['name'], status='ok', gcc=gcc.facts, cppgm=cppgm.facts)
    if 'clang' in context.tools:
        clang = Side(context, program, 'clang')
        result['clang'] = clang.facts
    error = gcc.build_and_run()
    if error:
        result.update(status='gcc-failed', error=error)
        return result
    error = cppgm.build_and_run()
    if error:
        phase = error.partition(' ')[0]
        status = {'link': 'link-failed', 'run': 'run-failed',
                  'cachegrind': 'count-failed'}.get(phase, 'compile-failed')
        result.update(status=status, error=error)
    elif disagreement(cppgm, gcc):
        result.update(status='output-mismatch', error=disagreement(cppgm, gcc))
    if 'clang' in context.tools:
        error = clang.build_and_run()
        error = error or disagreement(clang, gcc)
        if error:
            result['clang_error'] = error
            clang.facts.clear()
    return result


def time_runs(context, program, result, rounds):
    """Reuse fixed executables in ABBA/BAAB blocks, retaining every sample."""
    if result['status'] != 'ok':
        return
    level = context.manifest['levels'][-1]
    cpu, code = level_key('run_cpu', level), level_key('exit_code', level)
    labels = [label for label in context.tools if cpu in result.get(label, {})]
    if result['gcc'][cpu] >= LONG_RUN:
        rounds = 1
    sides = {label: Side(context, program, label) for label in labels}
    executables = {label: side.work / level / 'a.out' for label, side in sides.items()}
    hashes = {label: timing.sha(path) for label, path in executables.items()}
    directory = context.work / 'timing' / re.sub(r'[^A-Za-z0-9_.-]', '_', program['name'])
    directory.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix='paired-', dir=directory))
    samples = []
    active_label = None
    data = result['timing'] = dict(method='ABBA/BAAB', samples=samples, pairs={},
                                  executable_sha256=hashes)

    def run_one(label, phase, block, position):
        nonlocal active_label
        active_label = label
        side = sides[label]
        command = [str(executables[label]), *program.get('args', [])]
        output = directory / f'{len(samples):03}.stdout'
        with output.open('wb') as stream:
            row = measure(command, side.cwd, RUN_TIMEOUT, output.with_suffix('.log'),
                          side.stdin(), stream)
        row.update(label=label, phase=phase, block=block, position=position,
                   command=command, output_sha256=timing.sha(output))
        samples.append(row)
        timing.retain(directory / 'observations.jsonl', row)
        if (row['timed_out'] or row['code'] != result[label][code]
                or row['output_sha256'] != result[label][level_key('output', level)]):
            raise RuntimeError(f'{label}: timed run changed output, exit code or timed out')
        if timing.sha(executables[label]) != hashes[label]:
            raise RuntimeError(f'{label}: executable changed during timing')
        output.unlink()
        return row

    try:
        data['AA'] = timing.summarize(timing.observations(run_one, 'gcc', 'gcc', 1, 'AA'))
        for reference in labels:
            if reference == 'cppgm':
                continue
            rows = timing.observations(run_one, reference, 'cppgm', rounds, reference)
            pair = data['pairs'][reference] = timing.summarize(rows)
            result[reference][cpu] = pair['reference_cpu']
            if reference == 'gcc':
                result['cppgm'][cpu] = pair['candidate_cpu']
    except (RuntimeError, ValueError, OSError) as error:
        if active_label == 'clang':
            result['clang_error'] = str(error)
            result['clang'].clear()
        else:
            result.update(status='timing-failed', error=str(error))


def tool_version(command):
    try:
        output = subprocess.run(command, capture_output=True, text=True).stdout
    except OSError:
        return None
    return output.splitlines()[0] if output else None


# AArch64 /proc/cpuinfo has no model name, only the MIDR fields. The names
# follow arch/arm64/include/asm/cputype.h of the Linux kernel.
ARM_IMPLEMENTERS = {0x41: 'Arm', 0x42: 'Broadcom', 0x43: 'Cavium', 0x46: 'Fujitsu', 0x48: 'HiSilicon',
                    0x4e: 'NVIDIA', 0x50: 'APM', 0x51: 'Qualcomm', 0x61: 'Apple', 0x6d: 'Microsoft',
                    0xc0: 'Ampere'}
ARM_PARTS = {
    0x41: {0xd03: 'Cortex-A53', 0xd04: 'Cortex-A35', 0xd05: 'Cortex-A55', 0xd07: 'Cortex-A57',
           0xd08: 'Cortex-A72', 0xd09: 'Cortex-A73', 0xd0a: 'Cortex-A75', 0xd0b: 'Cortex-A76',
           0xd0c: 'Neoverse N1', 0xd0d: 'Cortex-A77', 0xd0e: 'Cortex-A76AE', 0xd40: 'Neoverse V1',
           0xd41: 'Cortex-A78', 0xd42: 'Cortex-A78AE', 0xd44: 'Cortex-X1', 0xd46: 'Cortex-A510',
           0xd47: 'Cortex-A710', 0xd48: 'Cortex-X2', 0xd49: 'Neoverse N2', 0xd4b: 'Cortex-A78C',
           0xd4c: 'Cortex-X1C', 0xd4d: 'Cortex-A715', 0xd4e: 'Cortex-X3', 0xd4f: 'Neoverse V2',
           0xd80: 'Cortex-A520', 0xd81: 'Cortex-A720', 0xd82: 'Cortex-X4', 0xd83: 'Neoverse V3AE',
           0xd84: 'Neoverse V3', 0xd85: 'Cortex-X925', 0xd87: 'Cortex-A725', 0xd89: 'Cortex-A720AE',
           0xd8c: 'C1-Ultra', 0xd8e: 'Neoverse N3', 0xd90: 'C1-Premium'},
    0x43: {0x0a1: 'ThunderX', 0x0af: 'ThunderX2'},
    0x46: {0x001: 'A64FX'},
    0x48: {0xd01: 'TSV110', 0xd02: 'HIP09', 0xd06: 'HIP12'},
    0x4e: {0x003: 'Denver', 0x004: 'Carmel', 0x010: 'Olympus'},
    0x50: {0x000: 'X-Gene'},
    0x51: {0x001: 'Oryon X1', 0x800: 'Falkor V1', 0xc00: 'Falkor'},
    0x6d: {0xd49: 'Azure Cobalt 100'},
    0xc0: {0xac3: 'AmpereOne', 0xac4: 'AmpereOne A'},
}
MIDR_FIELDS = ('CPU implementer', 'CPU part', 'CPU variant', 'CPU revision')


def arm_cpu_name(cpuinfo):
    """Name the distinct AArch64 cores in /proc/cpuinfo text, or return None."""
    names = []
    for block in cpuinfo.split('\n\n'):
        fields = {}
        for line in block.splitlines():
            key, _, value = line.partition(':')
            if key.strip() in MIDR_FIELDS:
                fields[key.strip()] = int(value.strip(), 0)
        if len(fields) != len(MIDR_FIELDS):
            continue
        implementer, part, variant, revision = (fields[key] for key in MIDR_FIELDS)
        vendor = ARM_IMPLEMENTERS.get(implementer, 'AArch64')
        core = ARM_PARTS.get(implementer, {}).get(part, f'part {part:#05x}')
        name = f'{vendor} {core} (implementer {implementer:#04x}, part {part:#05x}, r{variant}p{revision})'
        if name not in names:
            names.append(name)
    return ' + '.join(names) or None


def lscpu_model():
    try:
        output = subprocess.run(['lscpu'], capture_output=True, text=True, timeout=30,
                                env=dict(os.environ, LC_ALL='C')).stdout
    except (OSError, subprocess.SubprocessError):
        return None
    fields = [line.partition(':') for line in output.splitlines()]
    vendor = next((value.strip() for key, _, value in fields if key.strip() == 'Vendor ID'), '')
    models = list(dict.fromkeys(value.strip() for key, _, value in fields if key.strip() == 'Model name'))
    return ' + '.join(f'{vendor} {model}'.strip() for model in models) or None


def cpu_model(cpuinfo='/proc/cpuinfo'):
    try:
        text = Path(cpuinfo).read_text()
    except OSError:
        text = ''
    for line in text.splitlines():
        if line.startswith('model name'):
            return line.split(':', 1)[1].strip()
    return arm_cpu_name(text) or lscpu_model() or platform.processor() or None


def run(arguments):
    manifest = load_manifest(arguments.manifest)
    target = getattr(arguments, 'target', None)
    metadata = None
    if target == 'aarch64-linux-gnu':
        require(platform.system() == 'Linux' and platform.machine() == 'aarch64',
                'Arm benchmarks require a native AArch64 Linux host')
        require(not arguments.no_clang and arguments.timing_rounds > 0,
                'Arm benchmarks require paired timings with GCC and Clang')
        manifest['levels'] = ['-O3']
        manifest['common_flags'].append('-ffp-contract=off')
        manifest['ldflags'] += ['-no-pie', '-fuse-ld=lld']
        metadata = dict(**source_metadata(ROOT), target=target, cppgm_sha256=timing.sha(Path(arguments.cppgm)))
    tools = dict(gcc=arguments.gxx, cppgm=str(Path(arguments.cppgm).resolve()))
    if not arguments.no_clang:
        tools['clang'] = arguments.clang
    context = argparse.Namespace(
        manifest=manifest, directory=Path(arguments.manifest).resolve().parent,
        cache=Path(arguments.cache).resolve(), work=Path(arguments.work).resolve(),
        gcc=arguments.gcc, gxx=arguments.gxx, tools=tools,
        count=not arguments.no_count)
    programs = manifest['programs']
    if arguments.only:
        programs = [p for p in programs if re.search(arguments.only, p['name'])]
    results = []
    with ThreadPoolExecutor(arguments.jobs) as pool:
        for result in pool.map(lambda p: run_program(context, p), programs):
            results.append(result)
            print(f'{result["name"]}: {result["status"]} {result.get("error", "")}',
                  flush=True)
    if arguments.timing_rounds:
        for program, result in zip(programs, results):
            time_runs(context, program, result, arguments.timing_rounds)
            print(f'{result["name"]}: paired timing {result["status"]}', flush=True)
    document = dict(
        environment=dict(cpu=cpu_model(),
                         gcc=tool_version([arguments.gxx, '--version']),
                         clang=tool_version([tools.get('clang', 'false'), '--version']),
                         valgrind=tool_version(['valgrind', '--version'])),
        programs=results)
    if metadata:
        require(timing.sha(Path(arguments.cppgm)) == metadata['cppgm_sha256'],
                'the Arm compiler changed during measurement')
        require(source_metadata(ROOT) == {key: metadata[key] for key in ('revision', 'dirty')},
                'the measured source checkout changed')
        document['environment'].update(metadata)
    Path(arguments.output).write_text(json.dumps(document, indent=1) + '\n')
    return int(bool(target and any(row['status'] != 'ok' or row.get('clang_error') for row in results)))


def geomean(ratios):
    return math.exp(sum(math.log(ratio) for ratio in ratios) / len(ratios)) if ratios else None


def ratio(result, metric, reference='gcc'):
    paired = result.get('timing', {}).get('pairs', {}).get(reference)
    if metric == 'run_cpu_O3' and paired:
        if min(paired['reference_cpu'], paired['candidate_cpu']) < MINIMUM_CPU:
            return None
        return paired['ratio']
    before = result.get(reference, {}).get(metric)
    after = result['cppgm'].get(metric)
    if not before or not after:
        return None
    if '_cpu' in metric and min(before, after) < MINIMUM_CPU:
        return None
    return after / before


def mean_ratio(results, metric, reference):
    """Return the geometric mean over the passing programs, and their number."""
    ratios = [ratio(r, metric, reference) for r in results if r['status'] == 'ok']
    ratios = [value for value in ratios if value]
    return geomean(ratios), len(ratios)


def badge_color(speed):
    """Interpolate continuously from parity green through yellow/orange to red."""
    stops = ((1.0, '14532d'), (0.85, 'eab308'), (0.65, 'f97316'), (0.50, 'b91c1c'))
    if speed >= stops[0][0]:
        return stops[0][1]
    for (upper, first), (lower, last) in zip(stops, stops[1:]):
        if speed >= lower:
            fraction = (upper - speed) / (upper - lower)
            colors = [(int(first[n:n+2], 16), int(last[n:n+2], 16)) for n in (0, 2, 4)]
            return ''.join(f'{round(a + fraction * (b-a)):02x}' for a, b in colors)
    return stops[-1][1]


def speed_text(mean, digits=2):
    """Return the speed of a cppgm over reference ratio, in the badge format."""
    return f'{1 / mean:.{digits}f}×' if mean else '-'


def speed_badge(label, mean, digits, failures):
    """Return the shields.io endpoint document for one speed."""
    if failures:
        message, color = f'{failures} failing', 'b91c1c'
    elif mean:
        message, color = speed_text(mean, digits), badge_color(1 / mean)
    else:
        message, color = 'no data', '475569'
    return dict(schemaVersion=1, label=label, message=message, color=color)


def badge(results, label, metric, digits):
    failures = sum(r['status'] != 'ok' for r in results)
    return speed_badge(label, mean_ratio(results, metric, 'gcc')[0], digits, failures)


def build_ratio(builds, key, reference):
    """Return the CPU of a build over the CPU of its reference build."""
    if not builds or builds.get('status') != 'ok':
        return None
    if key == 'inception' and reference == 'clang-built':
        paired = builds.get('paired_clang')
        return paired['comparison']['ratio'] if paired else None
    if not builds.get(reference):
        return None
    if key == 'inception' and reference == 'self' and builds.get('paired_self'):
        return builds['paired_self']['comparison']['ratio']
    return builds[key] / builds[reference]


def build_badge(builds, key, reference, label, digits):
    failed = 1 if builds and builds.get('status') != 'ok' else 0
    return speed_badge(label, build_ratio(builds, key, reference), digits, failed)


def compare_baseline(results, baseline):
    """Return the counts that changed by more than their tolerance."""
    changes = []
    programs = baseline.get('programs', {})
    for result in results:
        recorded = programs.get(result['name'], {})
        for metric, tolerance in TOLERANCE.items():
            before = recorded.get('cppgm', {}).get(metric)
            after = result['cppgm'].get(metric)
            if not before or not after:
                continue
            change = after / before - 1
            if abs(change) <= tolerance:
                continue
            gcc_before = recorded.get('gcc', {}).get(metric)
            gcc_after = result['gcc'].get(metric)
            drift = bool(gcc_before and gcc_after
                         and abs(gcc_after / gcc_before - 1) > DRIFT)
            changes.append(dict(name=result['name'], metric=metric, before=before,
                                after=after, change=change, drift=drift))
    return changes


def baseline_of(results):
    programs = {}
    for result in results:
        entry = {}
        for label in ('gcc', 'clang', 'cppgm'):
            facts = {metric: result[label][metric] for metric in TOLERANCE
                     if metric in result.get(label, {})}
            if facts:
                entry[label] = facts
        if result['status'] == 'ok' and entry:
            programs[result['name']] = entry
    return dict(programs=programs)


def cpu_text(value):
    return f'{value:,.3f}' if isinstance(value, (int, float)) else '—'


def timing_table(results, metric):
    lines = ['| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |',
             '| --- | ---: | ---: | ---: | ---: | ---: | --- |']
    for result in sorted(results, key=lambda row: row['name']):
        name = result['name'].replace('|', r'\|').replace('\n', ' ')
        cells = [name, cpu_text(result.get('cppgm', {}).get(metric))]
        for reference in ('gcc', 'clang'):
            cells.append(cpu_text(result.get(reference, {}).get(metric)))
            value = ratio(result, metric, reference) if result['status'] == 'ok' else None
            cells.append(speed_text(value) if value else '—')
        cells.append(result['status'].replace('|', r'\|').replace('\n', ' '))
        lines.append('| ' + ' | '.join(cells) + ' |')
    return lines


def timing_details(document, builds=None):
    lines = ['', '## Compile CPU times', '',
             'Times are CPU seconds, excluding linking. Speed is reference time divided by '
             'cppgm time; higher is better. Every program is listed. Missing times show a dash. '
             'Ratios are omitted for failed programs or when either time is below 10 ms.', '',
             'Compilation is measured once per compiler and level; the ABBA/BAAB repetitions '
             'apply to generated-program execution and self-built compiler speed.', '']
    for metric, title in (('compile_cpu_O0', 'O0 compilation'),
                          ('compile_cpu_O3', 'O3 compilation'),
                          ('frontend_cpu', 'Frontend only: -fsyntax-only')):
        lines += [f'### {title}', ''] + timing_table(document['programs'], metric) + ['']
    if builds:
        lines.append(selfhost_details(builds))
    return '\n'.join(lines)


def selfhost_details(builds):
    lines = ['### Building the compiler', '',
             '| Compiler doing the rebuild | CPU seconds |', '| --- | ---: |',
             f'| GCC | {cpu_text(builds.get("gcc"))} |',
             f'| Clang | {cpu_text(builds.get("clang"))} |',
             f'| GCC-built cppgm | {cpu_text(builds.get("self"))} |',
             f'| Self-built cppgm | {cpu_text(builds.get("inception"))} |', '',
             'These are the initial bootstrap builds. GCC and Clang are each measured once.']
    for key, reference in [('paired_self', 'GCC'), ('paired_clang', 'Clang')]:
        paired = builds.get(key, {})
        if not paired.get('comparison'):
            continue
        heading = 'Paired self-built compiler measurements' if key == 'paired_self' else 'Paired codegen measurements vs Clang-built compiler'
        lines += ['', '#### ' + heading, '', *paired_details(paired, reference, 'cppgm')]
    return '\n'.join(lines)


def paired_details(paired, reference, program):
    """The blocks in which `program` built by `reference` and by itself did the same rebuild."""
    lines = [f'| Block | {reference}-built {program} (s) | Self-built {program} (s) | Self-built speed ↑ |',
             '| ---: | ---: | ---: | ---: |']
    for index, block in enumerate(paired['comparison']['blocks'], 1):
        lines.append(f'| {index} | {cpu_text(block["reference_cpu"])} | '
                     f'{cpu_text(block["candidate_cpu"])} | {speed_text(block["ratio"])} |')
    lines += ['', 'Each block averages its two observations per compiler. '
              'The badge uses the median block ratio; calibration and every observation '
              'are retained in the raw results.']
    if paired.get('AA', {}).get('ratio') is not None:
        lines += ['', f'{reference}-built A/A CPU ratio: {paired["AA"]["ratio"]:.3f}. '
                  'A/A variation limits conclusions about small differences.']
    return lines


def selfhost_summary(builds):
    lines = ['# Compiler build and codegen benchmarks', '',
             'Speed is reference CPU time divided by cppgm CPU time; higher is better.', '']
    metadata = builds.get('metadata', {})
    for key, label in [('cpu', 'CPU'), ('revision', 'Measured compiler'),
                       ('gcc', 'GCC'), ('clang', 'Clang'), ('jobs', 'Build jobs')]:
        if key in metadata:
            lines += [f'{label}: {metadata[key]}.', '']
    lines += ['| Measure | vs GCC ↑ | vs Clang ↑ |', '| --- | ---: | ---: |',
              '| Building cppgm | ' + ' | '.join(speed_text(build_ratio(builds, 'self', r))
                                                    for r in ('gcc', 'clang')) + ' |',
              '| Self-built compiler speed | ' + ' | '.join(
                  speed_text(build_ratio(builds, 'inception', r))
                  for r in ('self', 'clang-built')) + ' |', '',
              'Building cppgm compares toolchains compiling the same sources. '
              'Self-built compiler speed compares fixed native-built and self-built cppgm '
              'binaries rebuilding identical inputs in paired ABBA/BAAB blocks. '
              'Every rebuild must produce identical objects and compiler binaries.', '']
    if builds.get('status') != 'ok':
        lines += [f'The self-hosted builds failed: {builds.get("status")}.', '']
    lines.append(selfhost_details(builds))
    return '\n'.join(lines) + '\n'


def report_selfhost(arguments):
    builds = json.loads(Path(arguments.results).read_text())
    text = selfhost_summary(builds)
    if arguments.details:
        Path(arguments.details).write_text(text)
    if arguments.summary:
        with open(arguments.summary, 'a') as stream:
            stream.write(text)
    if arguments.badges:
        directory = Path(arguments.badges)
        directory.mkdir(parents=True, exist_ok=True)
        for key, reference, name, label, digits, _ in BUILDS:
            data = build_badge(builds, key, reference, label, digits)
            (directory / f'{name}.json').write_text(json.dumps(data, indent=1) + '\n')
    print(text)
    return 0 if builds.get('status') == 'ok' else 1


def summary(document, changes, builds=None):
    results = document['programs']
    failures = [r for r in results if r['status'] != 'ok']
    lines = ['# Public benchmarks', '',
             f'{len(results) - len(failures)} of {len(results)} programs built '
             'with cppgm and g++ and agreed. Each number is the reference over '
             'cppgm, so above 1× means cppgm is smaller or faster.', '']
    cpu = document.get('environment', {}).get('cpu')
    if cpu:
        lines += [f'CPU: {cpu}.', '']
    lines += ['| Measure | vs g++ | Programs | vs clang++ | Programs |',
             '| --- | ---: | ---: | ---: | ---: |']
    for metric, title in METRICS:
        cells = []
        for reference, _ in REFERENCES:
            mean, count = mean_ratio(results, metric, reference)
            cells += [speed_text(mean), str(count)]
        if cells[1] != '0' or cells[3] != '0':
            lines.append(f'| {title} | {" | ".join(cells)} |')
    for key, reference, _, _, _, title in BUILDS:
        mean = build_ratio(builds, key, reference)
        if mean:
            cells = f'- | - | {speed_text(mean)} | -' if reference in ('clang', 'clang-built') else f'{speed_text(mean)} | - | - | -'
            lines.append(f'| {title} | {cells} |')
    calibrations = [r['timing']['AA']['ratio'] for r in results
                    if r.get('timing', {}).get('AA', {}).get('ratio')]
    if calibrations:
        lines += ['', 'O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios '
                  f'ranged from {min(calibrations):.3f} to {max(calibrations):.3f}; '
                  'raw observations and block ratios are retained in the artifact.']
    paired = builds.get('paired_self', {}) if builds else {}
    if paired.get('comparison'):
        values = [block['ratio'] for block in paired['comparison']['blocks']]
        lines += ['', f'Self-built / GCC-built compiler CPU: paired ratios '
                  f'{min(values):.3f}–{max(values):.3f}; '
                  f'A/A calibration {paired["AA"]["ratio"]:.3f}. '
                  'A/A variation limits conclusions about small changes.']
    if builds and builds.get('status') != 'ok':
        lines += ['', f'The self-hosted builds failed: {builds.get("status")}.']
    if failures:
        lines += ['', '## Failures', '', '| Program | Status | Detail |',
                  '| --- | --- | --- |']
        for result in failures:
            lines.append(f'| {result["name"]} | {result["status"]} | '
                         f'`{result.get("error", "")[:160]}` |')
    declined = [r for r in results if 'clang_error' in r]
    if declined:
        lines += ['', '## Left out of the clang++ column', '', '| Program | Detail |',
                  '| --- | --- |']
        lines += [f'| {r["name"]} | `{r["clang_error"][:160]}` |' for r in declined]
    if changes:
        lines += ['', '## Changes from the baseline', '',
                  '| Program | Measure | Baseline | Now | Change |',
                  '| --- | --- | ---: | ---: | ---: |']
        for change in sorted(changes, key=lambda c: -c['change']):
            note = ' (g++ moved too)' if change['drift'] else ''
            lines.append(f'| {change["name"]} | {change["metric"]} | {change["before"]:,} | '
                         f'{change["after"]:,} | {change["change"]:+.2%}{note} |')
    worst = [(ratio(r, 'run_instructions'), r['name']) for r in results if r['status'] == 'ok']
    worst = sorted(((value, name) for value, name in worst if value), reverse=True)[:10]
    if worst:
        lines += ['', '## Slowest generated code, by run-time instructions', '',
                  '| Program | vs g++ |', '| --- | ---: |']
        lines += [f'| {name} | {speed_text(value)} |' for value, name in worst]
    lines.append(timing_details(document, builds))
    return '\n'.join(lines) + '\n'


def report(arguments):
    return main_report(arguments.results, arguments.summary, arguments.baseline,
                       arguments.write_baseline, arguments.badges, arguments.selfhost,
                       arguments.details)


def main_report(results_path, summary_path=None, baseline_path=None, write_baseline=None,
                badges=None, selfhost_path=None, details_path=None):
    document = json.loads(Path(results_path).read_text())
    results = document['programs']
    builds = None
    if selfhost_path and Path(selfhost_path).is_file():
        builds = json.loads(Path(selfhost_path).read_text())
    if write_baseline:
        Path(write_baseline).write_text(
            json.dumps(baseline_of(results), indent=1, sort_keys=True) + '\n')
    if badges:
        Path(badges).mkdir(parents=True, exist_ok=True)
        documents = {name: badge(results, label, metric, digits)
                     for name, label, metric, digits in BADGES}
        for key, reference, name, label, digits, _ in BUILDS:
            documents[name] = build_badge(builds, key, reference, label, digits)
        for name, content in documents.items():
            (Path(badges) / f'{name}.json').write_text(json.dumps(content, indent=1) + '\n')
    baseline = {}
    if baseline_path and Path(baseline_path).is_file():
        baseline = json.loads(Path(baseline_path).read_text())
    changes = compare_baseline(results, baseline)
    text = summary(document, changes, builds)
    if details_path:
        Path(details_path).write_text(text)
    if summary_path:
        with open(summary_path, 'a') as stream:
            stream.write(text)
    print(text)
    for change in changes:
        if change['change'] > 0 and not change['drift']:
            print(f'::warning::{change["name"]}: {change["metric"]} '
                  f'{change["change"]:+.2%} from the baseline')
    failed = any(r['status'] != 'ok' for r in results)
    return 1 if failed or (builds and builds.get('status') != 'ok') else 0


def children_cpu():
    """The CPU seconds of the processes that this one started and waited for."""
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def build_cpu(command, log=None, root=None):
    """Return the CPU seconds of command and its children, or None if it fails."""
    before = children_cpu()
    with open(log if log else os.devnull, 'w') as output:
        completed = subprocess.run(command, cwd=root or ROOT, stdout=output,
                                   stderr=subprocess.PIPE, text=True, check=False)
    if log:
        Path(log).with_suffix('.stderr').write_text(completed.stderr)
    if completed.returncode != 0:
        print(completed.stderr[-2000:], file=sys.stderr)
        return None
    return round(children_cpu() - before, 2)


def selfhost_commands(work, jobs, clangxx='clang++', host='g++', rust_seed=None):
    """Build identical compiler sources at O3, with isolated objects per role."""
    work = Path(work).resolve()
    compiler = rust_seed or '../dev/cppgm'
    inception = 'cppgm-inception-from-restored-self' if rust_seed else 'cppgm-inception'
    pa35 = ['make', '-C', 'pa35', f'-j{jobs}', f'CXX={compiler}', f'CPPGM_HOST_CXX={host}',
            f'INCEPTION_OBJ_ROOT_BASE={work}/pa35', f'INCEPTION_BUILD_JOBS={jobs}',
            f'INCEPTION_OBJECT_BUILD_JOBS={jobs}']
    # An external compiler path would otherwise select the host/ output
    # directory. The second generation reads from bin/selfhost/.
    if rust_seed:
        pa35.append('INCEPTION_COMPILER_FLAVOR=selfhost')
    return (('gcc', ['make', '-C', 'dev', f'-j{jobs}', 'cppgm', f'OBJ={work}/gcc', f'CXX={host}', f'CPPGM_HOST_CXX={host}']),
            ('self', pa35 + ['cppgm-self']),
            ('inception', pa35 + [inception]),
            ('clang', ['make', '-C', 'dev', f'-j{jobs}', 'cppgm', f'OBJ={work}/clang',
                       f'CXX={clangxx}', f'CPPGM_HOST_CXX={host}']))


def paired_rebuilds(directory, jobs, seed, compiler, blocks, reference, root=None, host='g++'):
    return compare_rebuilds(timing.Rebuild(root or ROOT, directory, jobs, seed, compiler, measure, host),
                            blocks, reference)


def compare_rebuilds(rebuild, blocks, reference):
    """Time the two compilers of `rebuild` after a warmup and an A/A calibration."""
    paired = dict(method='ABBA/BAAB', reference=reference,
                  compiler_sha256=rebuild.hashes, samples=rebuild.samples)

    def rebuild_one(label, phase, block, position):
        row = rebuild.run(label, phase, block, position)
        print(f'{reference} {phase} block {block + 1}, {label}: {row["cpu"]:.3f} CPU s', flush=True)
        return row

    for position, label in enumerate(('seed', 'self')):
        rebuild_one(label, 'warmup', -1, position)
    paired['AA'] = timing.summarize(timing.observations(rebuild_one, 'seed', 'seed', 1, 'AA'))
    paired['comparison'] = timing.summarize(timing.observations(rebuild_one, 'seed', 'self', blocks))
    return paired


def compiler_source_hashes(root=None):
    root = root or ROOT
    return {str(p.relative_to(root)): timing.sha(p) for p in sorted((root / 'dev').rglob('*'))
            if p.is_file() and (p.suffix in ('.cpp', '.h', '.mk', '.pl') or p.name == 'Makefile')}


def selfhost(arguments, *, rust_seed=None, check_generations=None):
    builds = dict(status='ok')
    root = Path(getattr(arguments, 'repo_root', None) or ROOT).resolve()
    work = Path(arguments.work).resolve()
    work.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix='paired-', dir=work))
    bootstrap = directory / 'bootstrap'
    seed = directory / 'bootstrap-seed'
    clang_seed = directory / 'clang-seed'
    clangxx = getattr(arguments, 'clangxx', 'clang++')
    host = getattr(arguments, 'host_cxx', 'g++')
    inputs = compiler_source_hashes(root)
    builds['metadata'] = dict(cpu=cpu_model(), jobs=arguments.jobs,
                              revision=tool_version(['git', '-C', str(root), 'rev-parse', 'HEAD']),
                              gcc=tool_version(shlex.split(host) + ['--version']),
                              clang=tool_version(shlex.split(clangxx) + ['--version']),
                              configured_host=host, source_sha256=inputs)
    builds['metadata']['runner_sha256'] = {p.name: timing.sha(p) for p in
                                           [Path(__file__), Path(timing.__file__)]}
    builds['bootstrap'] = {}
    try:
        for key, command in selfhost_commands(bootstrap, arguments.jobs, clangxx, host, rust_seed):
            log = directory / f'bootstrap-{key}.log'
            builds[key] = build_cpu(command, log, root)
            builds['bootstrap'][key] = dict(command=command, cpu=builds[key], stdout=str(log),
                                           stderr=str(log.with_suffix('.stderr')))
            timing.retain(directory / 'bootstrap-observations.jsonl', builds['bootstrap'][key])
            if builds[key] is None:
                raise RuntimeError(f'{key} build failed')
            if key == 'gcc':
                shutil.copy2(root / 'dev/cppgm', seed)
                seed.chmod(0o555)
            if key == 'clang':
                shutil.copy2(root / 'dev/cppgm', clang_seed)
                clang_seed.chmod(0o555)
        configs = {name: timing.sha(bootstrap / name / 'generated/cppgm_builtin_host_config.h') for name in ('gcc', 'clang')}
        require(configs['gcc'] == configs['clang'], 'native compilers have different builtin host configurations')
        builds['metadata']['builtin_host_config_sha256'] = configs
        compiler = bootstrap / 'pa35/bin/selfhost/cppgm-self'
        inception = bootstrap / 'pa35/bin/inception/cppgm-inception'
        if rust_seed:
            # The comparison is outside the timed builds. Preserve differences
            # from the first generation even when the next two agree.
            comparison = check_generations(bootstrap / 'pa35', builds['bootstrap']['inception']['command'], root)
            builds['compatibility'] = comparison
            require(not comparison['convergence_differences'], 'bootstrap did not converge')
        else:
            require(timing.sha(compiler) == timing.sha(inception),
                    'self and inception compiler binaries differ')
        builds['paired_self'] = paired_rebuilds(directory, arguments.jobs, seed, compiler, arguments.paired_blocks, 'GCC-built cppgm', root, host)
        clang_directory = Path(tempfile.mkdtemp(prefix='paired-clang-', dir=work))
        builds['paired_clang'] = paired_rebuilds(clang_directory, arguments.jobs, clang_seed, compiler, arguments.paired_blocks, 'Clang-built cppgm', root, host)
        require(inputs and inputs == compiler_source_hashes(root), 'compiler source inputs changed during measurement')
    except (RuntimeError, ValueError, OSError) as error:
        builds['status'] = str(error)
    Path(arguments.output).write_text(json.dumps(builds, indent=1) + '\n')
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--manifest', default=str(MANIFEST))
    commands = parser.add_subparsers(dest='command', required=True)

    command = commands.add_parser('fetch')
    command.add_argument('--cache', required=True)
    command.add_argument('--gxx', default='g++')
    command.set_defaults(handler=fetch)

    command = commands.add_parser('run')
    command.add_argument('--cache', required=True)
    command.add_argument('--work', required=True)
    command.add_argument('--output', required=True)
    command.add_argument('--cppgm', default=str(ROOT / 'dev/cppgm'))
    command.add_argument('--gcc', default='gcc')
    command.add_argument('--gxx', default='g++')
    command.add_argument('--clang', default='clang++')
    command.add_argument('--target', choices=['aarch64-linux-gnu'],
                         help='use the full native Arm -O3 benchmark profile')
    command.add_argument('--no-clang', action='store_true',
                         help='compare with g++ alone')
    command.add_argument('--only', help='a regular expression of program names')
    command.add_argument('--no-count', action='store_true',
                         help='skip cachegrind, measuring CPU time alone')
    command.add_argument('-j', '--jobs', type=int, default=os.cpu_count())
    command.add_argument('--timing-blocks', '--timing-rounds', dest='timing_rounds',
                         type=int, default=TIMING_ROUNDS,
                         help='paired blocks for short programs (default: 2; 0: no pass)')
    command.set_defaults(handler=run)

    command = commands.add_parser('report')
    command.add_argument('results')
    command.add_argument('--baseline', default=str(BASELINE))
    command.add_argument('--summary', help='a file to append the summary to')
    command.add_argument('--details', help='write the complete Markdown report to this file')
    command.add_argument('--write-baseline', help='record these results as the baseline')
    command.add_argument('--badges', help='a directory to write the README badges to')
    command.add_argument('--selfhost', help='the output of the selfhost command')
    command.set_defaults(handler=report)

    command = commands.add_parser('selfhost')
    command.add_argument('--host-cxx', default='g++', help='GCC host compiler and link flags for the native target')
    command.add_argument('--repo-root', type=Path, help='compiler checkout to measure (default: this checkout)')
    command.add_argument('--work', required=True)
    command.add_argument('--output', required=True)
    command.add_argument('--clangxx', default='clang++', help='native Clang toolchain for compiler build/codegen comparisons')
    command.add_argument('-j', '--jobs', type=int, default=os.cpu_count())
    command.add_argument('--paired-blocks', type=int, default=2,
                         help='paired seed/self compiler rebuild blocks (default: 2)')
    command.set_defaults(handler=selfhost)

    command = commands.add_parser('report-selfhost')
    command.add_argument('results', help='the output of the selfhost command')
    command.add_argument('--summary', help='a file to append the summary to')
    command.add_argument('--details', help='write the complete Markdown report to this file')
    command.add_argument('--badges', help='a directory for the four compiler build/codegen badges')
    command.set_defaults(handler=report_selfhost)

    arguments = parser.parse_args()
    if getattr(arguments, 'timing_rounds', 0) < 0:
        parser.error('--timing-blocks must be nonnegative')
    if getattr(arguments, 'paired_blocks', 1) < 1:
        parser.error('--paired-blocks must be positive')
    return arguments.handler(arguments)


if __name__ == '__main__':
    sys.exit(main())
