#!/usr/bin/env python3
"""Compare what Rust compilers cost on every crate of a Cargo workspace.

Builds the workspace cold with each compiler and measures each compiler process with everything it starts, the linker
included. The first compiler is measured against each of the others, for example a new urustc against an old one and rustc.
The table gives user-mode instructions in millions and peak memory in megabytes. A ratio above 1 means that the first
compiler costs more. Totals cover the units that every compiler finished; the others are listed.

The workspace is not written to. Its dependencies must be available offline (`cargo fetch --locked`).
"""
import argparse
import collections
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

RECORDS = 'RUST_CARGO_COSTS'


def option(arguments, name):
    """The values of an option written `NAME VALUE` or `NAME=VALUE`."""
    after = [value for flag, value in zip(arguments, arguments[1:]) if flag == name]
    return after + [value[len(name) + 1:] for value in arguments if value.startswith(name + '=')]


def unit(arguments):
    """What identifies one compilation for every compiler, or None for a probe of the compiler."""
    names = option(arguments, '--crate-name')
    if not names or names == ['___'] or names[0].startswith('autocfg_') or option(arguments, '--print'):
        return None
    kinds = ['test'] if '--test' in arguments else sorted(option(arguments, '--crate-type'))
    features = sorted(value for value in option(arguments, '--cfg') if value.startswith('feature='))
    return [names[0], os.environ.get('CARGO_PKG_VERSION', ''), '+'.join(kinds), ' '.join(features)]


def wrapper(records, command):
    """Runs as Cargo's compiler wrapper: executes the compiler and appends what it cost."""
    found = unit(command[1:])
    if found is None:
        os.execvp(command[0], command)
    with tempfile.NamedTemporaryFile(dir=records, suffix='.counts') as counts:
        measured = ['perf', 'stat', '-x,', '-e', 'instructions:u,cycles:u', '-o', counts.name, '--', *command]
        started = time.monotonic()
        child = subprocess.Popen(measured)
        _, status, usage = os.wait4(child.pid, 0)
        seconds = time.monotonic() - started
        text = Path(counts.name).read_text()
    events = {name: int(count) for count, name in re.findall(r'^(\d+),,(instructions|cycles)', text, re.M)}
    code = os.waitstatus_to_exitcode(status)
    record = {'unit': found, 'status': code, 'seconds': seconds, 'memory': usage.ru_maxrss * 1024, **events}
    with open(records / 'units', 'a', encoding='utf-8') as out:
        out.write(json.dumps(record) + '\n')
    return code if code >= 0 else 128 - code


def build(compiler, options, folder):
    """Builds the workspace and returns the cost of each unit that succeeded, and the ones that failed."""
    records = folder / 'records'
    records.mkdir(parents=True)
    profile = {'OPT_LEVEL': options.level, 'DEBUG': '0', 'LTO': 'off', 'CODEGEN_UNITS': '1', 'STRIP': 'none',
               'INCREMENTAL': 'false', 'BUILD_OVERRIDE_OPT_LEVEL': '0'}
    env = {name: value for name, value in os.environ.items() if not name.startswith(('RUSTC', 'CARGO_'))}
    env |= {f'CARGO_PROFILE_RELEASE_{name}': value for name, value in profile.items()}
    # LLVM recurses deeply over large functions in one codegen unit.
    env |= {'RUST_MIN_STACK': str(256 << 20), 'RUSTC': compiler, 'RUSTC_WRAPPER': str(Path(__file__).resolve()), RECORDS: str(records)}
    if 'CARGO_HOME' in os.environ:
        env['CARGO_HOME'] = os.environ['CARGO_HOME']
    command = ['cargo', 'check' if options.check else 'build', '--release', '--offline', '--locked', '--keep-going',
               '--target-dir', folder / 'target', *(['--jobs', str(options.jobs)] if options.jobs else []),
               *options.cargo]
    started = time.monotonic()
    run = subprocess.run(command, cwd=options.workspace, env=env, capture_output=True, text=True)
    seconds = time.monotonic() - started
    (folder / 'log').write_text(run.stdout + run.stderr)
    if not (records / 'units').exists():
        raise SystemExit(f'{compiler} compiled nothing:\n{run.stderr[-3000:]}')
    done, failed, seen = {}, [], collections.Counter()
    lines = sorted(map(json.loads, (records / 'units').read_text().splitlines()), key=lambda line: line['unit'])
    for line in lines:
        # A package that both the host and the target need is compiled twice.
        name = tuple(line['unit'])
        seen[name] += 1
        if line['status'] or 'instructions' not in line:
            failed.append(name)
        else:
            done[(*name, seen[name])] = line
    print(f'{compiler}: {len(done)} units in {seconds:.1f} s', flush=True)
    return done, failed


def table(compilers, builds, options):
    """Prints the largest units that all finished and the totals."""
    shared = set.intersection(*(set(done) for done, _ in builds))
    first = builds[0][0]
    rows = sorted(shared, key=lambda key: -first[key]['instructions'])
    total = [sum(done[key]['instructions'] for key in shared) for done, _ in builds]
    ratios = [f'/{at}' for at in range(2, len(compilers) + 1)]
    columns = [f'M instr {at}' for at in range(1, len(compilers) + 1)] + ratios + ['MB 1', 'MB last']
    print(f'\n{"unit":44}' + ''.join(f'{name:>12}' for name in columns))

    def line(name, counts, memory):
        cells = [f'{count / 1e6:12.1f}' for count in counts]
        cells += [f'{counts[0] / other:12.3f}' for other in counts[1:]]
        print(f'{name[:43]:44}' + ''.join(cells) + ''.join(f'{size / 1e6:12.0f}' for size in memory))

    for key in rows[:options.top]:
        found = [done[key] for done, _ in builds]
        line(f'{key[0]} {key[1]} {key[2]}', [each['instructions'] for each in found],
             [found[0]['memory'], found[-1]['memory']])
    largest = [max((done[key]['memory'] for key in shared), default=0) for done, _ in builds]
    line(f'all {len(shared)} shared units', total, [largest[0], largest[-1]])
    if options.worst and len(builds) > 1:
        last = builds[-1][0]
        print('\nhighest ratios to the last compiler')
        rows.sort(key=lambda key: -first[key]['instructions'] / last[key]['instructions'])
        for key in rows[:options.worst]:
            found = [done[key] for done, _ in builds]
            line(f'{key[0]} {key[1]} {key[2]}', [each['instructions'] for each in found],
                 [found[0]['memory'], found[-1]['memory']])
    everything = set.union(*(set(done) for done, _ in builds))
    # A build script may try a feature and expect the failure.
    probes = set.intersection(*(set(failed) for _, failed in builds))
    for compiler, (done, failed) in zip(compilers, builds):
        missing = sorted({key[0] for key in everything - set(done)})
        failed = sorted({name[0] for name in set(failed) - probes})
        if failed or missing:
            print(f'{compiler}: failed {failed}, missing {missing}')


def main():
    if RECORDS in os.environ:
        return wrapper(Path(os.environ[RECORDS]), sys.argv[1:])
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('workspace', type=Path)
    parser.add_argument('compiler', nargs='+', help='urustc or rustc, with its libraries')
    parser.add_argument('--level', default='3', help='optimization level of the release profile')
    parser.add_argument('--check', action='store_true', help='run `cargo check`: metadata alone, without code')
    parser.add_argument('--cargo', action='append', default=[], metavar='ARG', help='an argument for Cargo')
    parser.add_argument('--jobs', type=int)
    parser.add_argument('--top', type=int, default=25, help='the number of large units to print')
    parser.add_argument('--worst', type=int, default=10, help='the number of units with the highest ratios to print')
    parser.add_argument('--keep', type=Path, help='keep the builds and logs in this empty folder')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    options = parser.parse_args()
    compilers = [str(Path(path).resolve()) if '/' in path else path for path in options.compiler]
    with tempfile.TemporaryDirectory(prefix='rust-cargo-') as scratch:
        folder = (options.keep or Path(scratch)).resolve()
        builds = [build(compiler, options, folder / str(at)) for at, compiler in enumerate(compilers, 1)]
        table(compilers, builds, options)
        if options.json:
            options.json.write_text(json.dumps(
                {compiler: [{**cost, 'unit': list(key)} for key, cost in sorted(done.items())]
                 for compiler, (done, _) in zip(compilers, builds)}, indent=1) + '\n')
    return 0


if __name__ == '__main__':
    sys.exit(main())
