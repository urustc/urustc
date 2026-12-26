"""Measure urustc's Rust compiler for the benchmark queue.

self-build  Build this workspace with rustc and with urustc, then with the two compilers they made.
codegen     Compile and run the programs of benchmarks/rust-codegen.
std         Build the standard library with rustc and with urustc.
crates      Compile the well-known crates of rustc-perf.
runtime     Compile and run the runtime benchmarks of rustc-perf.
wasm        Compile the same benchmarks for WASI, and run them in Wasmtime.
arm         Compile the same benchmarks for Arm64, without running them.
time        Run the programs that `arm` left, on Arm64, and complete its result.
report      Write a result's report, with the change since the last published result.
publish     Put a result on the badge branch.
"""
import argparse
import datetime
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

from validation import ROOT, SOURCE

sys.path[1:1] = [str(SOURCE / 'scripts'), str(SOURCE / 'rust-course')]
import benchmark_hosts as hosts
import benchmark_timing as timing
from cargo_suite import Pinned
import cross
from godot_results import git_history
from installed import Target, clean_environment, install, install_for
import library_benchmark_badges as badges
import public_benchmarks as public
import rust_reports as reports
from rust_reports import STARTUP
import rust_linker
import rustc_perf


def load(name, path):
    """A script whose file name another module has."""
    spec = importlib.util.spec_from_file_location(name, SOURCE / path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


course = load('rust_course_bootstrap', 'rust-course/bootstrap.py')
costs = load('rust_cargo_costs', 'benchmarks/rust-cargo/run.py')
programs = load('rust_codegen_programs', 'benchmarks/rust-codegen/run.py')
runtimes = load('rust_runtime_programs', 'benchmarks/rust-runtime/run.py')

LEVELS = ('0', '3')
# The package whose executables are the compiler and its stage tools.
PACKAGE = ('-p', 'urc-c-api', '--bins')
BUILD_TIMEOUT = 3600
# The units that a report lists.
LARGEST, FURTHEST = 12, 8
# A change below this is not listed: of a count, and of the CPU time of a single crate.
NOTABLE, NOTABLE_TIME = 0.02, 0.1
ARM, WASI = 'aarch64-unknown-linux-gnu', 'wasm32-wasip1'
# Where the sources from rustc-perf stay between runs.
CACHE = ROOT / 'target/rustc-perf'


def cargo_build(cargo, compiler, level, target, jobs):
    """The command of a clean build of this workspace in its release profile."""
    env = clean_environment(RUSTC=str(compiler), CARGO_INCREMENTAL='0', CARGO_PROFILE_RELEASE_OPT_LEVEL=level)
    env |= rust_linker.bundled(Path(cargo).with_name('rustc')).cargo()
    return ['env', '-i', *(f'{name}={value}' for name, value in env.items()), str(cargo), 'build', '--release',
            '--offline', '--locked', *PACKAGE, '--jobs', str(jobs), '--target-dir', str(target)]


class CargoRebuild(timing.Rebuild):
    """Rebuild this workspace at -O3 with two executables of urustc over the same libraries."""

    def __init__(self, directory, jobs, seed, self_built, cargo, libraries):
        self.cargo, self.libraries = cargo, libraries
        super().__init__(ROOT, directory, jobs, seed, self_built, public.measure)
        self.build = self.directory / 'target'

    def install(self, label, source):
        (self.directory / label / 'bin').mkdir(parents=True)
        (self.directory / label / 'lib').symlink_to(self.libraries, target_is_directory=True)
        return super().install(f'{label}/bin/urustc', source)

    def intermediate(self):
        return self.build

    def command(self, compiler):
        return cargo_build(self.cargo, compiler, '3', self.build, self.jobs)

    def outputs(self):
        produced = course.outputs(self.build)
        return produced['urustc'], produced


def clean_builds(directory, compilers, level, args, cargo):
    """Time clean builds by rustc and urustc in turn, and keep the compiler that urustc makes."""
    made, target = [], directory / 'target'

    def run(label, phase, block, position):
        shutil.rmtree(target, ignore_errors=True)
        log = args.output / 'logs' / f'O{level}-{block}{position}-{label}.log'
        command = cargo_build(cargo, compilers[label], level, target, args.jobs)
        started = time.monotonic()
        with log.open('wb') as output:
            row = public.measure(command, ROOT, BUILD_TIMEOUT, log.with_suffix('.stderr'), stdout=output)
        row.update(elapsed=time.monotonic() - started, label=label, level=level, block=block, position=position)
        timing.retain(args.output / 'observations.jsonl', dict(row, command=command))
        print(f'-O{level} by {label}: {row["cpu"]:.1f} CPU s, {row["elapsed"]:.1f} s elapsed', flush=True)
        if row['code'] or row['timed_out']:
            raise RuntimeError(f'the -O{level} build by {label} failed: '
                               + public.first_error(log.with_suffix('.stderr')))
        if label == 'urustc':
            shutil.copy2(target / 'release/urustc', directory / f'urustc-O{level}')
            made.append(course.outputs(target))
            if different := course.differing(made[0], made[-1]):
                raise RuntimeError(f'two clean -O{level} builds by urustc differ: {", ".join(different)}')
        return row

    rows = timing.observations(run, 'rustc', 'urustc', args.blocks)
    shutil.rmtree(target)
    elapsed = {label: statistics.mean(row['elapsed'] for row in rows if row['label'] == label) for label in compilers}
    return dict(timing.summarize(rows), elapsed=elapsed, samples=rows)


def unit_costs(directory, compilers, level, args):
    """What each compiler costs on every unit of the same build."""
    options = argparse.Namespace(workspace=ROOT, level=level, check=False, cargo=PACKAGE, jobs=args.jobs,
                                 measure=args.measure, linker=args.linker, top=LARGEST, worst=FURTHEST)
    builds = []
    for at, compiler in enumerate(compilers):
        with TemporaryDirectory(dir=directory) as folder:
            builds.append(costs.build(str(compiler), options, Path(folder)))
    if missing := costs.unfinished(list(map(str, compilers)), builds):
        raise RuntimeError('; '.join(missing))
    return costs.compare(builds, options)


def metadata(compiler, pinned, **extra):
    return dict(hosts.source_metadata(ROOT), cpu=public.cpu_model(),
                rustc=public.tool_version([str(pinned.rustc), '--version']), urustc_sha256=timing.sha(compiler),
                measured_at=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'), **extra)


def installed(args, directory):
    """The compiler with a standard library that it builds, and what that costs."""
    if not args.compiler.is_file():
        raise SystemExit(f'{args.compiler} is missing. The archive of tested tools has to contain urustc.')
    before, started = public.children_cpu(), time.monotonic()
    driver = install(args.compiler.resolve(), folder=directory / 'toolchains')
    cost = dict(cpu=public.children_cpu() - before, elapsed=time.monotonic() - started)
    print(f'standard library: {cost["cpu"]:.1f} CPU s, {cost["elapsed"]:.1f} s elapsed', flush=True)
    return driver, cost


def unit_measure():
    return 'instructions' if timing.has_counters() else 'cpu'


def measured(args):
    """Run a suite in a scratch folder and write its results, also when it fails."""
    run, _, usual, _ = SUITES[args.suite]
    args.output, args.measure = args.output.resolve(), usual()
    (args.output / 'logs').mkdir(parents=True)
    pinned = Pinned()
    extra_meta = dict(measure=args.measure, jobs=args.jobs)
    if hasattr(args, 'blocks'):
        extra_meta['blocks'] = args.blocks
    if args.suite in ('rust-crates', 'rust-runtime', 'rust-wasm', 'rust-arm'):
        extra_meta['rustc_perf_commit'] = rustc_perf.manifest()['source']['commit']
    document = dict(schema=1, suite=args.suite, status='complete',
                    metadata=metadata(args.compiler, pinned, **extra_meta))
    print(f'measuring with {args.measure}', flush=True)
    try:
        with TemporaryDirectory(prefix='work-', dir=args.output) as directory:
            args.linker = rust_linker.bundled(pinned.rustc)
            document['metadata']['linker'] = args.linker.identity
            run(args, document, Path(directory), pinned)
    except (RuntimeError, ValueError, OSError, SystemExit) as error:
        document['status'] = str(error)
    (args.output / 'results.json').write_text(json.dumps(document, indent=1) + '\n')
    if document['status'] != 'complete':
        raise SystemExit(document['status'])


def self_build(args, document, directory, pinned):
    sources = course.frozen(pinned.cargo, ROOT)
    driver, document['sysroot'] = installed(args, directory)
    compilers = dict(rustc=pinned.rustc, urustc=driver)
    document['builds'], document['units'], document['speeds'] = {}, {}, {}
    for level in LEVELS:
        built = document['builds'][level] = clean_builds(directory, compilers, level, args, pinned.cargo)
        document['speeds'][f'compile-O{level}'] = 1 / built['ratio']
        document['units'][level] = unit_costs(directory, [driver, pinned.rustc], level, args)
    paired = directory / 'paired'
    paired.mkdir()
    try:
        rebuild = CargoRebuild(paired, args.jobs, driver, directory / 'urustc-O3', pinned.cargo,
                               driver.parents[1] / 'lib')
        document['paired'] = public.compare_rebuilds(rebuild, args.paired_blocks, 'rustc-built urustc')
        document['speeds']['runtime'] = 1 / document['paired']['comparison']['ratio']
        for row in document['paired']['samples']:
            del row['command'], row['object_sha256']
        if args.measure == 'instructions':
            document['paired']['instructions'] = unit_costs(directory, list(rebuild.binaries.values()), '3', args)
    finally:
        for path in [*paired.glob('*.jsonl'), *paired.glob('*.log'), *paired.glob('*.stderr')]:
            shutil.copy2(path, args.output / 'logs' / f'paired-{path.name}')
    if course.frozen(pinned.cargo, ROOT) != sources:
        raise RuntimeError('the workspace changed during the measurement')


def codegen(args, document, directory, pinned):
    driver, document['sysroot'] = installed(args, directory)
    document['levels'], document['speeds'] = {}, {}
    for level in LEVELS:
        rows = directory / f'O{level}.json'
        command = [sys.executable, SOURCE / 'benchmarks/rust-codegen/run.py', driver, pinned.rustc, '--level', level,
                   '--repeat', str(args.repeat), '--json', rows, '--measure', args.measure]
        with (args.output / 'logs' / f'O{level}.txt').open('w') as table:
            result = subprocess.run(command, stdout=table, stderr=subprocess.PIPE, text=True)
        if result.returncode:
            raise RuntimeError(f'-O{level}: {result.stderr[-2000:]}')
        document['levels'][level] = measured_rows(rows, args.linker)['rows']
        for kind, name in (('compile', f'compile-O{level}'), ('run', f'runtime-O{level}')):
            document['speeds'][name] = 1 / public.geomean(cpu_ratios(document['levels'][level], kind))
    document['speeds']['runtime'] = document['speeds'].pop('runtime-O3')


def measured_rows(path, linker):
    data = json.loads(path.read_text())
    if data.get('linker') != linker.identity:
        raise ValueError('benchmark did not report the same reference linker')
    return data


def script(args, directory, suite, *options):
    """Runs a suite's own script and returns what it measured. Its output is the log."""
    found = directory / f'{suite}.json'
    command = [sys.executable, SOURCE / f'benchmarks/{suite}/run.py', *options, '--json', found]
    log = args.output / 'logs' / f'{suite}.txt'
    with log.open('w') as output:
        # The builds go where the results are, not to a temporary folder that may be small.
        result = subprocess.run(command, stdout=output, stderr=subprocess.STDOUT, env=os.environ | {'TMPDIR': str(directory)})
    if result.returncode:
        raise RuntimeError(f'{suite} failed: {log.read_text()[-2000:]}')
    return measured_rows(found, args.linker)


def standard_library(args, document, directory, pinned):
    driver, document['sysroot'] = installed(args, directory)
    found = script(args, directory, 'rust-std', driver, pinned.rustc, '--blocks', str(args.blocks), '--measure', args.measure)
    document['library'] = {name: found[name] for name in ('crates', 'total', 'apart')}
    document['speeds'] = {'compile-O3': found['total']['rustc']['cpu'] / found['total']['urustc']['cpu']}


def judged(document, rows, names, ratio):
    """Records the speed over what works and the number of failures, for each level."""
    document['speeds'], document['failures'] = {}, {}
    for level, name in names.items():
        found = [row for row in rows if row['level'] == level]
        document['failures'][name] = sum(row['status'] != 'ok' for row in found)
        if ratios := [ratio(row) for row in found if row['status'] == 'ok']:
            document['speeds'][name] = 1 / public.geomean(ratios)


def crates(args, document, directory, pinned):
    driver, document['sysroot'] = installed(args, directory)
    document['crates'] = script(args, directory, 'rust-crates', driver, pinned.rustc, '--cache', args.cache, '--logs',
                                args.output / 'logs', '--jobs', str(args.jobs), '--blocks', str(args.blocks), '--measure',
                                args.measure)['rows']
    judged(document, document['crates'], {level: f'compile-O{level}' for level in LEVELS}, lambda row: row['cpu']['ratio'])


def runtime(args, document, directory, pinned, *options):
    driver, document['sysroot'] = installed(args, directory)
    document['programs'] = script(args, directory, 'rust-runtime', driver, pinned.rustc, '--cache', args.cache, '--logs',
                                  args.output / 'logs', '--jobs', str(args.jobs), '--blocks', str(args.blocks),
                                  '--build-level', '0', *options)['rows']
    judge_programs(document)


def wasm(args, document, directory, pinned):
    """The same for modules, which Wasmtime compiles before their clock starts."""
    if not os.environ.get('WASI_SDK_PATH'):
        raise ValueError('modules need the C library of a WASI SDK, which WASI_SDK_PATH names')
    runner, *_ = cross.tool(WASI, 'RUNNER', cross.RUNNERS[WASI])
    document['metadata']['host'] = subprocess.check_output([runner, '--version'], text=True).strip()
    install_for(args.compiler.resolve(), Target(WASI, (), ()), directory / 'toolchains')
    runtime(args, document, directory, pinned, '--target', WASI, f'--runner={runner} run')


def arm(args, document, directory, pinned):
    """Builds the programs and keeps them in the output. The computer that runs them completes the result."""
    driver, document['sysroot'] = installed(args, directory)
    install_for(args.compiler.resolve(), Target(ARM, (), ()), directory / 'toolchains')
    document['programs'] = script(args, directory, 'rust-runtime', driver, pinned.rustc, '--cache', args.cache, '--logs',
                                  args.output / 'logs', '--jobs', str(args.jobs), '--target', ARM, '--freeze',
                                  args.output / 'programs')['rows']


def time_programs(args):
    """Runs the programs of a result of `arm` here, and adds what they cost."""
    path = args.artifact / 'results.json'
    document = json.loads(path.read_text())
    if document['suite'] != 'rust-arm' or document['status'] != 'complete':
        raise SystemExit(f'{path} is not a complete result of the suite rust-arm')
    args.output, data = args.artifact, document['metadata']
    args.linker = argparse.Namespace(identity=data.get('linker'))
    data.update(built_on=data.get('built_on', data['cpu']), cpu=public.cpu_model(), blocks=args.blocks)
    with TemporaryDirectory(prefix='work-', dir=args.artifact) as directory:
        document['programs'] = script(args, Path(directory), 'rust-runtime', '--frozen', args.artifact / 'programs',
                                      '--blocks', str(args.blocks), '--iterations', str(args.iterations),
                                      *(['--runner', args.runner] if args.runner else []))['rows']
    judge_programs(document)
    path.write_text(json.dumps(document, indent=1) + '\n')
    if failed := [row['name'] for row in document['programs'] if row['status'] != 'ok']:
        raise SystemExit(f'failed: {", ".join(failed)}')


def judge_programs(document):
    """The speeds of compiling the programs and of what they do. One that is compiled may still fail when it runs."""
    rows = document['programs']
    for row in rows:
        if row.get('benchmarks'):
            row['mean'] = runtimes.mean(row)
    judged(document, [row for row in rows if row['level'] == '3'], {'3': 'runtime'}, lambda row: row['mean'])
    speeds, failures = document['speeds'], document['failures']
    judged(document, [dict(row, status='ok' if row.get('compile') else 'failed') for row in rows],
           {level: f'compile-O{level}' for level in LEVELS}, badges.compile_ratio)
    document['speeds'] |= speeds
    document['failures'] |= failures


def cpu_ratios(rows, kind):
    """The CPU ratios of urustc to rustc that a mean covers."""
    return [row['values'][0]['cpu'] / row['values'][1]['cpu'] for row in rows
            if row['kind'] == kind and (kind == 'compile' or row['name'] not in STARTUP)]


# What runs a suite, its title, what chooses how it counts, and its part of the report.
SUITES = {
    'rust-self-build': (self_build, 'Building urustc with rustc and with urustc', unit_measure, reports.self_build),
    'rust-codegen': (codegen, 'Rust code generation against rustc', programs.usual_method, reports.codegen),
    'rust-std': (standard_library, 'Building Rust’s standard library', unit_measure, reports.standard_library),
    'rust-crates': (crates, 'Compiling well-known crates', unit_measure, reports.crates),
    'rust-runtime': (runtime, 'Compiling and running programs of well-known crates', unit_measure, reports.runtime),
    'rust-wasm': (wasm, 'Compiling and running programs of well-known crates for WASI', lambda: 'cpu', reports.runtime),
    'rust-arm': (arm, 'Running programs of well-known crates on Arm64', lambda: 'cpu', reports.runtime)}


def absolute_costs(document):
    """Costs of urustc itself by name, whether they depend on the processor, and the least change that is listed."""
    found = {}
    if 'sysroot' in document:
        found['Standard library, CPU s'] = document['sysroot']['cpu'], True, 0
    for level, built in document.get('builds', {}).items():
        found[f'Build at `-O{level}`, CPU s'] = built['candidate_cpu'], True, 0
    for level, rows in document.get('levels', {}).items():
        for row in rows:
            for name, title, scale in (('instructions', 'M instr', 1e6), ('bytes', 'bytes', 1)):
                if row['values'][0].get(name):
                    found[f'`-O{level}` {row["kind"]} {row["name"]}, {title}'] = (
                        row['values'][0][name] / scale, False, NOTABLE)
    for name, costs_of in document.get('library', {}).get('crates', {}).items():
        found[f'{name}, CPU s'] = costs_of['urustc']['cpu'], True, NOTABLE_TIME
    for row in document.get('crates', []):
        if row['status'] == 'ok':
            found[f'`-O{row["level"]}` {row["name"]}, CPU s'] = row['cpu']['candidate_cpu'], True, NOTABLE_TIME
    for row in document.get('programs', []):
        # A failed build of an earlier result has no cost.
        if (cost := (row.get('compile') or {}).get('urustc')) is not None:
            found[f'`-O{row["level"]}` compile {row["name"]}, CPU s'] = cost, True, NOTABLE_TIME
        for name, each in row.get('benchmarks', {}).items():
            found[f'{row["name"]} {name}, CPU ms'] = each['urustc']['cpu'] * 1e3, True, NOTABLE_TIME
    return found


def _settings_compatible(before, now):
    """Whether the measured runs have comparable settings."""
    if before.get('cpu') != now.get('cpu'):
        return False, 'different processor'
    if before.get('measure') != now.get('measure'):
        return False, 'different measurement method'
    if before.get('jobs') != now.get('jobs'):
        return False, 'different job count'
    if before.get('linker') != now.get('linker'):
        return False, 'different linker or unrecorded linker'
    if before.get('rustc_perf_commit') != now.get('rustc_perf_commit'):
        return False, 'different rustc-perf commit'
    return True, None


def _workload_ratios(document):
    """Per-(speed_name, workload_name) cost ratios for suites with per-workload rows."""
    suite = document.get('suite')
    if suite == 'rust-crates':
        by_level = {}
        for row in document.get('crates', []):
            key = f'compile-O{row["level"]}'
            by_level.setdefault(key, {})[row['name']] = row['cpu']['ratio'] if row.get('status') == 'ok' else None
        return by_level
    if suite in ('rust-runtime', 'rust-wasm'):
        by_level = {}
        for row in document.get('programs', []):
            costs = row.get('compile') or {}
            by_level.setdefault(f'compile-O{row["level"]}', {})[row['name']] = (
                badges.compile_ratio(row) if costs.get('urustc') and costs.get('rustc') else None
            )
            if row['level'] == '3':
                by_level.setdefault('runtime', {})[row['name']] = (
                    runtimes.mean(row) if row.get('status') == 'ok' and row.get('benchmarks') else None
                )
        return by_level
    return None


def changes(document, earlier):
    """What moved since the last published result, comparing speeds only on compatible settings and shared workloads."""
    now = document['metadata']
    past = next((each for each in earlier if _settings_compatible(each['metadata'], now)[0]), None)
    if past is None:
        past = next((each for each in earlier if each['metadata']['cpu'] == now['cpu']), earlier[0] if earlier else None)
    if past is None:
        return None
    before = past['metadata']
    compatible, incompatible_reason = _settings_compatible(before, now)
    rows, gained, lost = [], [], []
    now_workloads, old_workloads = _workload_ratios(document), _workload_ratios(past)
    if now_workloads is not None and old_workloads is not None:
        for speed_name in sorted(set(now_workloads) | set(old_workloads)):
            cur, prev = now_workloads.get(speed_name, {}), old_workloads.get(speed_name, {})
            cur_ok = {k for k, v in cur.items() if v is not None}
            prev_ok = {k for k, v in prev.items() if v is not None}
            gained.extend(f'{speed_name}: {name}' for name in sorted(cur_ok - prev_ok))
            lost.extend(f'{speed_name}: {name}' for name in sorted(prev_ok - cur_ok))
            shared = sorted(cur_ok & prev_ok)
            if compatible and shared:
                old_speed = 1 / public.geomean([prev[name] for name in shared])
                new_speed = 1 / public.geomean([cur[name] for name in shared])
                rows.append([reports.SPEEDS[speed_name], f'{old_speed:.3f}×', f'{new_speed:.3f}×',
                             f'{new_speed / old_speed - 1:+.1%}'])
    elif compatible:
        rows = [[reports.SPEEDS[name], f'{past["speeds"][name]:.3f}×', f'{speed:.3f}×',
                 f'{speed / past["speeds"][name] - 1:+.1%}']
                for name, speed in document.get('speeds', {}).items() if past.get('speeds', {}).get(name)]
    old, steady = absolute_costs(past), 0
    costs = absolute_costs(document) if before.get('linker') == now.get('linker') else {}
    for name, (value, local, notable) in costs.items():
        if name not in old or (local and not compatible) or (
                not local and before.get('measure') != now.get('measure')):
            continue
        change = value / old[name][0] - 1
        if abs(change) >= notable:
            rows.append([name, f'{old[name][0]:,.1f}', f'{value:,.1f}', f'{change:+.1%}'])
        else:
            steady += 1
    result = dict(revision=before['revision'], cpu=before['cpu'], rows=rows, steady=steady,
                  gained=gained, lost=lost)
    if not compatible:
        result['incompatible'] = incompatible_reason
    return result


def markdown(document):
    data = document['metadata']
    lines = [f'# {SUITES[document["suite"]][1]}', '',
             f'Measured compiler: urustc at `{data["revision"][:9]}`{" with local changes" if data["dirty"] else ""}. '
             f'Reference: {data["rustc"]}. CPU: {data["cpu"]}. Jobs: {data["jobs"]}.', '']
    if linker := data.get('linker'):
        who = 'Both compilers use' if document['suite'] != 'rust-wasm' else 'urustc links modules itself. rustc uses'
        lines += [f'{who} `{linker["version"]}` (rust-lld SHA-256 `{linker["sha256"]}`).', '']
    if built_on := data.get('built_on'):
        lines += [f'The programs were compiled on {built_on}, which is what the cost of compiling refers to.', '']
    if document['status'] != 'complete':
        lines += [f'**The measurement failed:** {document["status"]}', '']
    lines += reports.table(['Speed against rustc ↑', 'CPU time'], [
        [reports.SPEEDS[name], public.speed_text(1 / speed)] for name, speed in document.get('speeds', {}).items()])
    lines += ['Speed is rustc’s CPU time divided by urustc’s; higher is better.', '']
    if past := document.get('changes'):
        lines += ['## Change since the last published result', '',
                  f'Against `{past["revision"][:9]}` on {past["cpu"]}. Advisory: hosted CPU times vary by several '
                  'percent between runs.', '']
        if reason := past.get('incompatible'):
            lines += [f'Speed deltas omitted ({reason}).', '']
        if past.get('gained'):
            lines += [f'Coverage gained: {", ".join(f"`{name}`" for name in past["gained"])}.', '']
        if past.get('lost'):
            lines += [f'Coverage lost: {", ".join(f"`{name}`" for name in past["lost"])}.', '']
        if past['rows']:
            lines += reports.table(['Figure', 'Then', 'Now', 'Change'], past['rows'])
        if past['steady']:
            lines += [f'{past["steady"]} other figures changed little: counts and sizes by less than {NOTABLE:.0%}, CPU '
                      f'times by less than {NOTABLE_TIME:.0%}.', '']
    return '\n'.join(lines + SUITES[document['suite']][3](document)) + '\n'


def report(args):
    path = args.artifact / 'results.json'
    document = json.loads(path.read_text())
    if args.history_ref and document['status'] == 'complete':
        try:
            document['changes'] = changes(document, [each for _, each in git_history(
                ROOT, args.history_ref, document['suite'])])
        except Exception as error:  # The comparison is advisory: nothing published may fail a measurement.
            print(f'No comparison with the published result: {error!r}', file=sys.stderr)
        path.write_text(json.dumps(document, indent=1) + '\n')
    text = markdown(document)
    (args.artifact / 'report.md').write_text(text)
    if args.summary:
        with args.summary.open('a') as summary:
            summary.write(text)


def publish(args):
    document = json.loads((args.artifact / 'results.json').read_text())
    data = document['metadata']
    if document['suite'] != args.suite or document['status'] != 'complete':
        raise ValueError('publication requires a complete result of the suite')
    if not re.fullmatch('[0-9a-f]{40}', args.revision) or data['revision'] != args.revision or data['dirty']:
        raise ValueError('results do not describe the clean measured revision')
    speeds = badges.RUST[args.suite][1]
    if missing := set(speeds) - document.get('failures', dict.fromkeys(speeds)).keys():
        raise ValueError(f'the result does not say what fails for {", ".join(sorted(missing))}')
    badges.metrics(args.suite, document)
    text = markdown(document) + f'\n[CI run and complete artifacts]({args.run_url}) · [Results](results.json)\n'
    platform, directory = hosts.hosted_platform(data['cpu']), args.target / args.suite
    for folder in (directory / platform, directory / 'history' / args.revision / platform):
        folder.mkdir(parents=True, exist_ok=True)
        (folder / 'results.json').write_text(json.dumps(document) + '\n')
        (folder / 'metadata.json').write_text(json.dumps(data) + '\n')
        (folder / 'report.md').write_text(text)
    badges.rust_badges(args.target)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest='command', required=True)
    for name in SUITES:
        command = commands.add_parser(name.removeprefix('rust-'))
        command.add_argument('--compiler', type=Path, required=True, help='the tested urustc')
        command.add_argument('--output', type=Path, required=True, help='a new folder for results and logs')
        command.set_defaults(suite=name)
        if name == 'rust-self-build':
            command.add_argument('--jobs', type=int, required=True)
            command.add_argument('--blocks', type=int, default=1, help='blocks of four clean builds per level')
            command.add_argument('--paired-blocks', type=int, default=2, help='blocks of four rebuilds')
        elif name == 'rust-std':
            command.add_argument('--blocks', type=int, default=1, help='blocks of four builds of the library')
            command.set_defaults(jobs=1)
        elif name in ('rust-crates', 'rust-runtime', 'rust-wasm', 'rust-arm'):
            command.add_argument('--jobs', type=int, required=True, help='compilations at once in the cold builds')
            command.add_argument('--cache', type=Path, default=CACHE, help='a folder for the fetched sources')
            if name == 'rust-arm':
                continue
            command.add_argument('--blocks', type=int, default=1, help='blocks of four processes of each program')
        else:
            command.add_argument('--repeat', type=int, default=10, help='timed runs of each command')
            command.set_defaults(jobs=1)
    command = commands.add_parser('time')
    command.add_argument('artifact', type=Path, help='the output folder of `arm`')
    command.add_argument('--blocks', type=int, default=1, help='blocks of four processes of each program')
    command.add_argument('--iterations', type=int, default=5, help='measured runs of each benchmark in a process')
    command.add_argument('--runner', help='a command that runs the programs, such as an emulator, to check their answers')
    command = commands.add_parser('report')
    command.add_argument('artifact', type=Path)
    command.add_argument('--summary', type=Path, help='a file to append the report to')
    command.add_argument('--history-ref', help='Git ref of the badge branch, such as origin/benchmark-badges')
    command = commands.add_parser('publish')
    command.add_argument('artifact', type=Path)
    command.add_argument('target', type=Path)
    command.add_argument('--suite', choices=list(badges.RUST), required=True)
    command.add_argument('--revision', required=True)
    command.add_argument('--run-url', required=True)
    args = parser.parse_args()
    if args.command == 'report':
        report(args)
    elif args.command == 'time':
        time_programs(args)
    elif args.command == 'publish':
        publish(args)
    else:
        measured(args)


if __name__ == '__main__':
    main()
