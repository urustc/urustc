#!/usr/bin/env python3
"""Compare the speed of the code that urustc and rustc generate on the runtime benchmarks of rustc-perf.

Both compilers build each program with its dependencies in the same release profile. Then the two executables take
turns, one process at a time. Each process prepares its input and measures only the benchmarks: their CPU time, and the
user-mode instructions where the system gives a counter. The table shows medians. A ratio above 1 means that urustc's
program costs more. A program that urustc cannot build, or that ends or answers differently, is listed with the reason,
and the others are measured.

The programs come from rustc-perf at the commit of benchmarks/rustc-perf.json. They are fetched to `--cache` first and
built unchanged, over the `benchlib` of this folder in the place of the original one.
"""
import argparse
import importlib.util
import json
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
import public_benchmarks as public
import rustc_perf

spec = importlib.util.spec_from_file_location('rust_crates', SUITE / 'benchmarks/rust-crates/run.py')
crates = importlib.util.module_from_spec(spec)
spec.loader.exec_module(crates)

LABELS = crates.LABELS
# The most seconds that one process of a program may take, with the preparation of its input.
TIMEOUT = 900


class Unlike(Exception):
    """A program of urustc that does not do what rustc's does."""


def sources(cache, cargo, names, work):
    """Copies the programs beside this folder's `benchlib`, fetches their crates, and returns the folder of each."""
    root = rustc_perf.fetch_sources(cache)
    shutil.copytree(root / rustc_perf.PROGRAMS, work / 'programs')
    shutil.copytree(Path(__file__).resolve().parent / 'benchlib', work / 'benchlib')
    folders = {name: work / 'programs' / name for name in names}
    for folder in folders.values():
        rustc_perf.fetch_crates(folder, cache, cargo)
    return folders


def build(name, folder, label, level, args, directory):
    """The executable that one compiler makes, what its build cost, and the errors instead."""
    options = argparse.Namespace(workspace=folder, level=level, check=False, jobs=args.jobs, measure='cpu', cargo=[])
    directory.mkdir(parents=True)
    done, _ = crates.costs.build(args.compilers[label], options, directory, rustc_perf.environment(args.cache, args.cargo))
    log = (directory / 'log').read_text()
    if args.logs:
        (args.logs / f'{name}-O{level}-{label}-build.log').write_text(log)
    program, kept = directory / f'target/release/{name}-bench', directory / name
    if not program.is_file():
        return None, None, crates.errors(log, folder)
    program.rename(kept)
    shutil.rmtree(directory / 'target')
    return kept, sum(line['cpu'] for line in done.values()), []


def observe(program, folder, args):
    """Runs all benchmarks of a program in one process and returns the observations of each."""
    output, log = folder / 'output', folder / 'stderr'
    with output.open('wb') as stream:
        result = public.measure([str(program), str(args.iterations)], folder, TIMEOUT, log, stdout=stream)
    if result['code'] or result['timed_out']:
        reason = f'ran longer than {TIMEOUT} s' if result['timed_out'] else f'exited {result["code"]}'
        raise Unlike(f'the program {reason}: {public.first_error(log)}')
    found = {}
    for line in output.read_text().splitlines():
        benchmark, nanoseconds, instructions, checksum = line.split('\t')
        found.setdefault(benchmark, []).append(dict(
            cpu=int(nanoseconds) / 1e9, checksum=checksum,
            **({'instructions': int(instructions)} if instructions != '-' else {})))
    return found


def merge(processes):
    """The median costs of each benchmark over all iterations of one compiler's processes, and its checksum."""
    merged = {}
    for name in processes[0]:
        rows = [row for process in processes for row in process[name]]
        if len({row['checksum'] for row in rows}) != 1:
            raise Unlike(f'{name}: the result changes from run to run')
        cpu = [row['cpu'] for row in rows]
        merged[name] = dict(cpu=statistics.median(cpu), spread=(max(cpu) - min(cpu)) / min(cpu), checksum=rows[0]['checksum'])
        if all('instructions' in row for row in rows):
            merged[name]['instructions'] = statistics.median(row['instructions'] for row in rows)
    return merged


def measure(name, folder, level, args, directory):
    """The row of a program at one level."""
    row, programs = dict(name=name, level=level, compile={}), {}
    for label in LABELS:
        programs[label], row['compile'][label], errors = build(name, folder, label, level, args, directory / label)
        if programs[label] is None and label == 'rustc':
            raise RuntimeError(f'rustc does not build {name}: {errors}')
        row['errors'] = row.get('errors', []) + errors
    if programs['urustc'] is None:
        return dict(row, status='failed')
    started, processes = time.monotonic(), {label: [] for label in LABELS}
    try:
        for turn in range(2 * args.blocks):
            for label in LABELS[::-1 if turn % 2 == 0 else 1]:
                processes[label].append(observe(programs[label], programs[label].parent, args))
        found = {label: merge(processes[label]) for label in LABELS}
        for benchmark, expected in found['rustc'].items():
            if found['urustc'].get(benchmark, {}).get('checksum') != expected['checksum']:
                raise Unlike(f'{benchmark}: the result differs from that of rustc’s program')
    except Unlike as difference:
        return dict(row, status='failed', errors=[f'error: {difference}'])
    benchmarks = {benchmark: {label: found[label][benchmark] for label in LABELS} for benchmark in found['rustc']}
    print(f'{name} at -O{level}: {time.monotonic() - started:.1f} s of runs', flush=True)
    return dict(row, status='ok', benchmarks=benchmarks)


def mean(row, cost='cpu'):
    """The geometric mean of a program's ratios of urustc to rustc."""
    return public.geomean([each['urustc'][cost] / each['rustc'][cost] for each in row['benchmarks'].values()])


def table(rows):
    print(f'{"benchmark":36}{"CPU ms u":>11}{"CPU ms r":>11}{"/":>8}{"M instr u":>12}{"M instr r":>12}{"/":>8}')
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
    parser.add_argument('urustc', help='urustc with its libraries')
    parser.add_argument('rustc', help='the rustc of the pinned toolchain, with Cargo beside it')
    parser.add_argument('--cache', type=Path, required=True, help='a folder for the sources, which a later run uses again')
    parser.add_argument('--program', action='append', choices=known, help='default: every program')
    parser.add_argument('--level', action='append', help='an optimization level; default: 3')
    parser.add_argument('--blocks', type=int, default=1, help='blocks of four processes, two for each compiler')
    parser.add_argument('--iterations', type=int, default=5, help='measured runs of each benchmark in a process')
    parser.add_argument('--jobs', type=int, default=os.cpu_count(), help='compilations at once; programs run alone')
    parser.add_argument('--logs', type=Path, help='keep the output of the builds in this folder')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    args = parser.parse_args()
    args.cache, args.cargo = args.cache.resolve(), Path(args.rustc).resolve().with_name('cargo')
    args.compilers = {'urustc': str(Path(args.urustc).resolve()), 'rustc': str(Path(args.rustc).resolve())}
    crates.limits()
    rows = []
    with tempfile.TemporaryDirectory(prefix='rust-runtime-') as scratch:
        work = Path(scratch).resolve()
        found = sources(args.cache, args.cargo, args.program or known, work)
        for level in args.level or ('3',):
            for name, folder in found.items():
                print(f'{name} at -O{level}', flush=True)
                directory = work / f'{name}-O{level}'
                rows.append(measure(name, folder, level, args, directory))
                shutil.rmtree(directory)
                if args.json:
                    args.json.write_text(json.dumps(dict(rows=rows), indent=1) + '\n')
    table(rows)
    return 0


if __name__ == '__main__':
    sys.exit(main())
