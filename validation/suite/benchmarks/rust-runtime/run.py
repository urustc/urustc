#!/usr/bin/env python3
"""Compare the speed of the code that urustc and rustc generate on the runtime benchmarks of rustc-perf.

Both compilers build each program with its dependencies in the same release profile, and the CPU time of the units that
both compile is the cost of compiling it. `--build-level` names levels that are only compiled. Then the two executables take
turns, one process at a time. Each process prepares its input and measures only the benchmarks: their CPU time, and the
user-mode instructions where the system gives a counter. The table shows medians. A ratio above 1 means that urustc's
program costs more. A program that urustc cannot build, or that ends or answers differently, is listed with the reason,
and the others are measured.

The programs come from rustc-perf at the commit of benchmarks/rustc-perf.json. They are fetched to `--cache` first and
built unchanged, over the `benchlib` of this folder in the place of the original one.

For another computer, `--target` and `--freeze` build the programs and keep them in a folder with their hashes. There
`--frozen` runs those files, without any compiler. With `--runner`, `--target` runs them here instead.
"""
import argparse
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

SUITE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(SUITE / 'scripts'))
sys.path.append(str(SUITE / 'rust-course'))
import benchmark_timing as timing
import cross
import public_benchmarks as public
import rust_linker
import rustc_perf

spec = importlib.util.spec_from_file_location('rust_crates', SUITE / 'benchmarks/rust-crates/run.py')
crates = importlib.util.module_from_spec(spec)
spec.loader.exec_module(crates)

LABELS = crates.LABELS
# The most seconds that one process of a program may take, with the preparation of its input.
TIMEOUT = 900
# Programs whose upstream benchmark closure returns a non-'static borrowed result (no Any downcasting possible).
BORROWED_RESULTS = frozenset({'css', 'parsing'})
# What `--freeze` writes beside the programs: their rows, each with the hashes of its two files.
FROZEN = 'programs.json'


class Unlike(Exception):
    """A program of urustc that does not do what rustc's does."""


def sources(cache, cargo, names, work, target=rustc_perf.TARGET):
    """Copies the programs beside this folder's `benchlib`, fetches their crates, and returns the folder of each."""
    root = rustc_perf.fetch_sources(cache)
    shutil.copytree(root / rustc_perf.PROGRAMS, work / 'programs')
    shutil.copytree(Path(__file__).resolve().parent / 'benchlib', work / 'benchlib')
    folders = {name: work / 'programs' / name for name in names}
    for folder in folders.values():
        rustc_perf.fetch_crates(folder, cache, cargo, update_lock=True, targets=dict.fromkeys([rustc_perf.TARGET, target]))
    return folders


def build(name, folder, label, level, args, directory):
    """The executable that one compiler makes, the CPU time of each unit and that of the clock, and the errors instead."""
    cargo_args = ['--features', 'benchlib/borrowed-results'] if name in BORROWED_RESULTS else []
    env, made = rustc_perf.environment(args.cache, args.cargo), directory / 'target/release'
    linker = args.linker
    if args.target:
        cargo_args += ['--target', args.target]
        made = directory / f'target/{args.target}/release'
        # lodepng's build script runs `make`, which knows no variable for one target.
        if args.target in cross.LINKERS:
            command = cross.tool(args.target, 'LINKER', cross.LINKERS[args.target])
            env['CC'] = ' '.join(option for option in command if not option.startswith('-fuse-ld'))
            linker = linker.through(*command)
        else:
            # Each compiler links a module itself, and needs no C compiler for that.
            sdk = os.environ['WASI_SDK_PATH']
            env |= dict(WASI_SDK_PATH=sdk, CC=f'{sdk}/bin/clang --target={args.target}', AR=f'{sdk}/bin/llvm-ar')
            linker = linker.unused()
    options = argparse.Namespace(workspace=folder, level=level, check=False, jobs=args.jobs, measure='cpu',
                                 linker=linker, cargo=cargo_args)
    directory.mkdir(parents=True)
    started = time.monotonic()
    done, failed = crates.costs.build(args.compilers[label], options, directory, env)
    elapsed = time.monotonic() - started
    log = (directory / 'log').read_text()
    if args.logs:
        args.logs.mkdir(parents=True, exist_ok=True)
        (args.logs / f'{name}-O{level}-{label}-build.log').write_text(log)
    suffix = '.wasm' if (args.target or '').startswith('wasm32-') else ''
    program, kept = made / f'{name}-bench{suffix}', directory / name
    cargo_failed = any(unit[0] == crates.costs.CARGO_FAILURE_NAME for unit in failed)
    if cargo_failed or not program.is_file():
        errs = crates.errors(log, folder)
        if not errs:
            errs = [f'error: {label} build failed for {name}']
        return None, {}, elapsed, errs
    program.rename(kept)
    shutil.rmtree(directory / 'target')
    return kept, {unit: line['cpu'] for unit, line in done.items()}, elapsed, []


def observe(program, folder, args):
    """Runs all benchmarks of a program in one process and returns the observations of each."""
    output, log = folder / 'output', folder / 'stderr'
    with output.open('wb') as stream:
        result = public.measure([*args.runner, str(program), str(args.iterations)], folder, TIMEOUT, log, stdout=stream)
    if result['code'] or result['timed_out']:
        reason = f'ran longer than {TIMEOUT} s' if result['timed_out'] else f'exited {result["code"]}'
        raise Unlike(f'the program {reason}: {public.first_error(log)}')
    found = {}
    for line in output.read_text().splitlines():
        parts = line.split('\t')
        if len(parts) != 4:
            raise Unlike(f'malformed benchmark output line: {line!r}')
        benchmark, nanoseconds, instructions, checksum = parts
        found.setdefault(benchmark, []).append(dict(
            cpu=int(nanoseconds) / 1e9, checksum=checksum,
            **({'instructions': int(instructions)} if instructions != '-' else {})))
    return found


def merge(processes, expected_iterations=None):
    """The median costs of each benchmark over all iterations of one compiler's processes, and its checksum."""
    if not processes or not processes[0]:
        raise Unlike('the program produced no benchmark observations')
    expected_names = set(processes[0].keys())
    for index, process in enumerate(processes[1:], start=1):
        actual_names = set(process.keys())
        if actual_names != expected_names:
            missing = sorted(expected_names - actual_names)
            extra = sorted(actual_names - expected_names)
            raise Unlike(f'process {index} benchmark set changed: missing={missing}, extra={extra}')
    merged = {}
    for name in sorted(expected_names):
        for index, process in enumerate(processes):
            count = len(process[name])
            if expected_iterations is not None and count != expected_iterations:
                raise Unlike(f'{name}: process {index} reported {count} samples, expected {expected_iterations}')
            if count == 0:
                raise Unlike(f'{name}: process {index} reported 0 samples')
        rows = [row for process in processes for row in process[name]]
        if len({row['checksum'] for row in rows}) != 1:
            raise Unlike(f'{name}: the result changes from run to run')
        cpu = [row['cpu'] for row in rows]
        if any(not math.isfinite(value) or value <= 0 for value in cpu):
            raise Unlike(f'{name}: non-positive or non-finite CPU duration {cpu}')
        checksum = rows[0]['checksum']
        merged[name] = dict(cpu=statistics.median(cpu), spread=(max(cpu) - min(cpu)) / min(cpu),
                            checksum=checksum, verified=(checksum != '-'))
        if all('instructions' in row for row in rows):
            instrs = [row['instructions'] for row in rows]
            if any(not math.isfinite(value) or value <= 0 for value in instrs):
                raise Unlike(f'{name}: non-positive or non-finite instruction count')
            merged[name]['instructions'] = statistics.median(instrs)
    return merged


def compare_found(found):
    """Compares benchmark inventories and checksums in both directions between rustc and urustc."""
    rustc_names, urustc_names = set(found['rustc'].keys()), set(found['urustc'].keys())
    if not rustc_names or rustc_names != urustc_names:
        missing = sorted(rustc_names - urustc_names)
        extra = sorted(urustc_names - rustc_names)
        raise Unlike(f'benchmark sets differ between compilers: missing={missing}, extra={extra}')
    benchmarks, verified_count, unverified_count = {}, 0, 0
    for benchmark in sorted(rustc_names):
        expected, actual = found['rustc'][benchmark], found['urustc'][benchmark]
        if actual['checksum'] != expected['checksum']:
            raise Unlike(f'{benchmark}: the result differs from that of rustc’s program')
        verified = expected['checksum'] != '-' and actual['checksum'] != '-'
        if verified:
            verified_count += 1
        else:
            unverified_count += 1
        benchmarks[benchmark] = {
            **{label: found[label][benchmark] for label in LABELS},
            'verified': verified,
        }
    return benchmarks, verified_count, unverified_count


def compiled(units):
    """What compiling the units that both compilers built cost each, and the units that only one of them built."""
    shared = units['urustc'].keys() & units['rustc'].keys()
    alone = sorted(f'{unit[0]} {unit[1]} ({label})' for label in LABELS for unit in units[label].keys() - shared)
    return dict(compile={label: sum(units[label][unit] for unit in shared) for label in LABELS},
                units=len(shared), **({'apart': alone} if alone else {}))


def built(name, folder, level, args, directory):
    """The row of a program at one level with what compiling it cost, and each compiler's executable."""
    row, programs, units = dict(name=name, level=level, elapsed={}, errors=[]), {}, {}
    for label in LABELS:
        programs[label], units[label], row['elapsed'][label], errors = build(name, folder, label, level, args,
                                                                             directory / label)
        if programs[label] is None and label == 'rustc':
            raise RuntimeError(f'rustc does not build {name}: {errors}')
        row['errors'] += errors
    if programs['urustc'] is None:
        return dict(row, status='failed'), {}
    return dict(row, **compiled(units), status='ok'), programs


def timed(row, programs, directory, args):
    """The row of a program with the costs of its benchmarks. Each executable runs in a folder of its own."""
    folders = {label: directory / f'run-{label}' for label in LABELS}
    for folder in folders.values():
        folder.mkdir()
    started, processes = time.monotonic(), {label: [] for label in LABELS}
    try:
        for turn in range(2 * args.blocks):
            for label in LABELS[::-1 if turn % 2 == 0 else 1]:
                processes[label].append(observe(programs[label], folders[label], args))
        found = {label: merge(processes[label], args.iterations) for label in LABELS}
        benchmarks, verified_count, unverified_count = compare_found(found)
    except Unlike as difference:
        return dict(row, status='failed', errors=[f'error: {difference}'])
    print(f'{row["name"]} at -O{row["level"]}: {time.monotonic() - started:.1f} s of runs '
          f'({verified_count} verified, {unverified_count} unverified)', flush=True)
    return dict(row, status='ok', benchmarks=benchmarks, verified=verified_count, unverified=unverified_count)


def freeze(row, programs, directory):
    """Keeps the executables of `row` in `directory`, and their hashes in the row."""
    files = {}
    for label, program in programs.items():
        kept = directory / label / f'{row["name"]}-O{row["level"]}'
        kept.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(program, kept)
        files[label] = dict(path=str(kept.relative_to(directory)), sha256=timing.sha(kept))
    return dict(row, files=files)


def thawed(row, directory):
    """The executables that `freeze` kept, unless they are others now. An archive may have lost their permissions."""
    programs = {}
    for label, file in row['files'].items():
        program = programs[label] = directory / file['path']
        if timing.sha(program) != file['sha256']:
            raise SystemExit(f'{program} is not the file that was built')
        program.chmod(0o755)
    return programs


def mean(row, cost='cpu'):
    """The geometric mean of a program's ratios of urustc to rustc."""
    return public.geomean([each['urustc'][cost] / each['rustc'][cost] for each in row['benchmarks'].values()])


def table(rows):
    print(f'{"program":36}{"units":>7}{"compile s u":>13}{"compile s r":>13}{"/":>8}')
    for row in rows:
        if costs := row.get('compile'):
            print(f'{row["name"] + " -O" + row["level"]:36}{row["units"]:7}{costs["urustc"]:13.2f}{costs["rustc"]:13.2f}'
                  f'{costs["urustc"] / costs["rustc"]:8.3f}')
    print(f'\n{"benchmark":36}{"CPU ms u":>11}{"CPU ms r":>11}{"/":>8}{"M instr u":>12}{"M instr r":>12}{"/":>8}')
    for row in rows:
        for error in row['errors']:
            print(f'{row["name"]} -O{row["level"]} failed: {error}')
        for name, each in row.get('benchmarks', {}).items():
            cells = ''
            for cost, scale, width in (('cpu', 1e-3, 11), ('instructions', 1e6, 12)):
                values = [each[label].get(cost) for label in LABELS]
                cells += (f'{values[0] / scale:{width}.2f}{values[1] / scale:{width}.2f}{values[0] / values[1]:8.3f}'
                          if all(values) else f'{"-":>{width}}{"-":>{width}}{"-":>8}')
            print(f'{name + " -O" + row["level"]:36}{cells}')


def main():
    known = rustc_perf.manifest()['programs']
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('urustc', nargs='?', help='urustc with its libraries')
    parser.add_argument('rustc', nargs='?', help='the rustc of the pinned toolchain, with Cargo beside it')
    parser.add_argument('--cache', type=Path, help='a folder for the sources, which a later run uses again')
    parser.add_argument('--target', choices=list(cross.RUNNERS),
                        help='build for this target; needs `--freeze` or `--runner`')
    parser.add_argument('--freeze', type=Path, help='keep the built programs in this new folder and run none')
    parser.add_argument('--frozen', type=Path, help='run the programs of this folder; no compiler is needed')
    parser.add_argument('--runner', type=str.split, default=[],
                        help='a command that runs the programs, such as an emulator, whose speed says little about a processor')
    parser.add_argument('--program', action='append', choices=known, help='default: every program')
    parser.add_argument('--level', action='append', help='an optimization level; default: 3')
    parser.add_argument('--build-level', action='append', default=[], help='a level at which the programs are compiled only')
    parser.add_argument('--blocks', type=int, default=1, help='blocks of four processes, two for each compiler')
    parser.add_argument('--iterations', type=int, default=5, help='measured runs of each benchmark in a process')
    parser.add_argument('--jobs', type=int, default=os.cpu_count(), help='compilations at once; programs run alone')
    parser.add_argument('--logs', type=Path, help='keep the output of the builds in this folder')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    args = parser.parse_args()
    if not args.frozen and not (args.urustc and args.rustc and args.cache):
        parser.error('building the programs needs both compilers and --cache')
    if args.target and not args.freeze and not args.runner:
        parser.error('--target needs --freeze or --runner')
    linker = json.loads((args.frozen / FROZEN).read_text()).get('linker') if args.frozen else None
    if not args.frozen:
        args.linker = rust_linker.bundled(args.rustc)
        linker = args.linker.identity
    rows = []
    with tempfile.TemporaryDirectory(prefix='rust-runtime-') as scratch:
        for row in (run_frozen if args.frozen else run)(args, Path(scratch).resolve(), known):
            rows.append(row)
            for path in filter(None, (args.json, args.freeze and args.freeze / FROZEN)):
                path.write_text(json.dumps(dict(rows=rows, linker=linker), indent=1) + '\n')
    table(rows)
    return 0


def run(args, work, known):
    """Builds the programs with both compilers, and runs or keeps them."""
    args.cache, args.cargo = args.cache.resolve(), Path(args.rustc).resolve().with_name('cargo')
    args.compilers = {'urustc': str(Path(args.urustc).resolve()), 'rustc': str(Path(args.rustc).resolve())}
    crates.limits()
    if args.freeze:
        args.freeze.mkdir(parents=True)
    found = sources(args.cache, args.cargo, args.program or known, work, args.target or rustc_perf.TARGET)
    measured = args.level or ['3']
    for level in [*(each for each in args.build_level if each not in measured), *measured]:
        for name, folder in found.items():
            print(f'{name} at -O{level}', flush=True)
            directory = work / f'{name}-O{level}'
            row, programs = built(name, folder, level, args, directory)
            if programs and level in measured:
                row = freeze(row, programs, args.freeze) if args.freeze else timed(row, programs, directory, args)
            shutil.rmtree(directory)
            yield row


def run_frozen(args, work, _):
    """Runs the programs that were built elsewhere."""
    crates.limits()
    directory = args.frozen.resolve()
    for row in json.loads((directory / FROZEN).read_text())['rows']:
        if not args.program or row['name'] in args.program:
            if row.get('files'):
                folder = work / f'{row["name"]}-O{row["level"]}'
                folder.mkdir()
                row = timed(row, thawed(row, directory), folder, args)
            yield row


if __name__ == '__main__':
    sys.exit(main())
