#!/usr/bin/env python3
"""Compare what Rust compilers cost on every crate of a Cargo workspace.

Builds the workspace cold with each compiler and measures each compiler process with everything it starts, the linker
included. The first compiler is measured against each of the others, for example a new urustc against an old one and rustc.
The table gives user-mode instructions in millions, or CPU seconds where `perf` has no hardware counters, and peak memory in
megabytes. A ratio above 1 means that the first compiler costs more. Totals cover the units that every compiler finished;
the others are listed.

The workspace is not written to. Its dependencies must be available offline (`cargo fetch --locked`).
"""
import argparse
import collections
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import benchmark_timing as timing
import rust_linker

RECORDS = 'RUST_CARGO_COSTS'
MEASURE = 'RUST_CARGO_MEASURE'
# The CPU seconds from which two units are compared.
SHORTEST = 0.05
# A measure's column, and how much of it the column counts as one.
MEASURES = {'instructions': ('M instr', 1e6), 'cpu': ('CPU s', 1)}


# Environment variables allowed from the host when building cleanly (never RUSTFLAGS/CARGO_*/RUSTC*).
ALLOWED_ENV = ('PATH', 'HOME', 'RUSTUP_HOME', 'TMPDIR', 'LC_ALL', 'LANG', 'TERM', 'USER',
               'PKG_CONFIG', 'PKG_CONFIG_PATH', 'PKG_CONFIG_LIBDIR', 'CC', 'CXX', 'AR', 'LD',
               'SSL_CERT_FILE', 'SSL_CERT_DIR')
CARGO_FAILURE_NAME = '<cargo>'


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
    targets = option(arguments, '--target')
    target = targets[-1] if targets else 'host'
    return [names[0], os.environ.get('CARGO_PKG_VERSION', ''), '+'.join(kinds), ' '.join(features), target]


def observe(command, folder, measure, **options):
    """Runs a command, and returns its exit status and what it cost. A signal gives the status that a shell reports."""
    with tempfile.NamedTemporaryFile(dir=folder, suffix='.counts') as counts:
        counted = [*timing.PERF, counts.name, '--'] if measure == 'instructions' else []
        started = time.monotonic()
        child = subprocess.Popen([*counted, *command], **options)
        _, status, usage = os.wait4(child.pid, 0)
        seconds = time.monotonic() - started
        events = timing.hardware_counts(counts.name)
    child.returncode = code = os.waitstatus_to_exitcode(status)
    return {'status': code if code >= 0 else 128 - code, 'seconds': seconds, 'cpu': usage.ru_utime + usage.ru_stime,
            'memory': usage.ru_maxrss * 1024, **events}


def wrapper(records, command):
    """Runs as Cargo's compiler wrapper: executes the compiler and appends what it cost."""
    found = unit(command[1:])
    if found is None:
        os.execvp(command[0], command)
    record = {'unit': found, 'primary': 'CARGO_PRIMARY_PACKAGE' in os.environ,
              **observe(command, records, os.environ[MEASURE])}
    with open(records / 'units', 'a', encoding='utf-8') as out:
        out.write(json.dumps(record) + '\n')
    return record['status']


def run_cargo(compiler, options, folder, extra=()):
    """Builds the workspace and returns recorded units, elapsed seconds, and Cargo's exit code.

    What an earlier call left in `folder` is not built again. Uses an explicit allowlist environment so ambient
    RUSTFLAGS, CARGO_*, or RUSTUP_TOOLCHAIN cannot leak into the build.
    """
    records = folder / 'records'
    records.mkdir(parents=True, exist_ok=True)
    (records / 'units').unlink(missing_ok=True)
    profile = {'OPT_LEVEL': options.level, 'DEBUG': '0', 'LTO': 'off', 'CODEGEN_UNITS': '1', 'STRIP': 'none',
               'INCREMENTAL': 'false', 'BUILD_OVERRIDE_OPT_LEVEL': '0'}
    env = {name: os.environ[name] for name in ALLOWED_ENV if name in os.environ}
    if 'CARGO_HOME' in os.environ:
        env['CARGO_HOME'] = os.environ['CARGO_HOME']
    env |= dict(extra)
    # Strip any ambient flag overrides even if passed inadvertently; only explicit profile/wrapper vars apply.
    for forbidden in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTDOCFLAGS', 'RUSTUP_TOOLCHAIN'):
        env.pop(forbidden, None)
    env |= options.linker.cargo()
    env |= {f'CARGO_PROFILE_RELEASE_{name}': value for name, value in profile.items()}
    # LLVM recurses deeply over large functions in one codegen unit.
    env |= {'RUST_MIN_STACK': str(256 << 20), 'RUSTC': compiler, 'RUSTC_WRAPPER': str(Path(__file__).resolve()),
            RECORDS: str(records), MEASURE: options.measure}
    command = ['cargo', 'check' if options.check else 'build', '--release', '--offline', '--locked', '--keep-going',
               '--target-dir', str(folder / 'target'), *(['--jobs', str(options.jobs)] if options.jobs else []),
               *options.cargo]
    effective = dict(command=command, profile=profile, compiler=compiler, linker=options.linker.identity)
    (folder / 'effective.json').write_text(json.dumps(effective, indent=1) + '\n')
    started = time.monotonic()
    run = subprocess.run(command, cwd=options.workspace, env=env, capture_output=True, text=True)
    seconds = time.monotonic() - started
    (folder / 'log').write_text(run.stdout + run.stderr)
    if not (records / 'units').exists():
        if run.returncode:
            return [], seconds, run.returncode
        raise SystemExit(f'{compiler} compiled nothing:\n{run.stderr[-3000:]}')
    lines = map(json.loads, (records / 'units').read_text().splitlines())
    return sorted(lines, key=lambda line: line['unit']), seconds, run.returncode


def build(compiler, options, folder, extra=()):
    """Builds the workspace and returns the cost of each unit that succeeded, and the ones that failed.

    A non-zero outer Cargo exit (such as a failed build script or Cargo abort) is always recorded in `failed`.
    """
    lines, seconds, returncode = run_cargo(compiler, options, folder, extra)
    done, failed, seen = {}, [], collections.Counter()
    for line in lines:
        # A package that both the host and the target need is compiled twice.
        name = tuple(line['unit'])
        seen[name] += 1
        if line['status'] or options.measure not in line:
            failed.append(name)
        else:
            done[(*name, seen[name])] = line
    if returncode:
        failed.append((CARGO_FAILURE_NAME, str(returncode), 'cargo', '', 'host'))
    print(f'{compiler}: {len(done)} units in {seconds:.1f} s', flush=True)
    return done, failed


def compare(builds, options):
    """The units that every compiler finished: the total, the largest and those with the highest ratios to the last.

    A row has the unit's name and, for each compiler, its cost and its peak memory in bytes.
    """
    shared = set.intersection(*(set(done) for done, _ in builds))

    def cost(key, at=0):
        return builds[at][0][key][options.measure]

    def row(key):
        return {'unit': f'{key[0]} {key[1]} {key[2]}', 'costs': [cost(key, at) for at in range(len(builds))],
                'memory': [done[key]['memory'] for done, _ in builds]}

    # CPU time has a resolution, below which a ratio says nothing.
    measurable = [key for key in shared if options.measure != 'cpu' or min(cost(key), cost(key, -1)) >= SHORTEST]
    highest = sorted(measurable, key=lambda key: -cost(key) / cost(key, -1)) if len(builds) > 1 else []
    return {'total': {'unit': f'all {len(shared)} shared units',
                      'costs': [sum(cost(key, at) for key in shared) for at in range(len(builds))],
                      'memory': [max((done[key]['memory'] for key in shared), default=0) for done, _ in builds]},
            'largest': [row(key) for key in sorted(shared, key=lambda key: -cost(key))[:options.top]],
            'highest': [row(key) for key in highest[:options.worst]]}


def unfinished(compilers, builds):
    """What each compiler failed to build, and what it missed because of that."""
    everything = set.union(*(set(done) for done, _ in builds)) if builds else set()
    # A build script may try a feature and expect the failure; never treat top-level Cargo failures as probes.
    unit_failed = [{name for name in failed if name[0] != CARGO_FAILURE_NAME} for _, failed in builds]
    probes = set.intersection(*unit_failed) if unit_failed else set()
    lines = []
    for compiler, (done, failed) in zip(compilers, builds):
        missing = sorted({key[0] for key in everything - set(done)})
        bad = sorted({name[0] if name[0] != CARGO_FAILURE_NAME else f'cargo(exit={name[1]})'
                      for name in failed if name not in probes})
        if bad or missing:
            lines.append(f'{compiler}: failed {bad}, missing {missing}')
    return lines


def table(compilers, builds, options):
    """Prints the largest units that all finished, the totals and the highest ratios."""
    found, (measure, scale) = compare(builds, options), MEASURES[options.measure]
    ratios = [f'/{at}' for at in range(2, len(compilers) + 1)]
    columns = [f'{measure} {at}' for at in range(1, len(compilers) + 1)] + ratios + ['MB 1', 'MB last']
    print(f'\n{"unit":44}' + ''.join(f'{name:>12}' for name in columns))

    def line(row):
        first, *others = row['costs']
        cells = [f'{cost / scale:12.{1 if scale > 1 else 2}f}' for cost in row['costs']]
        cells += [f'{first / other:12.3f}' if other else f'{"-":>12}' for other in others]
        cells += [f'{row["memory"][at] / 1e6:12.0f}' for at in (0, -1)]
        print(f'{row["unit"][:43]:44}' + ''.join(cells))

    for row in [*found['largest'], found['total']]:
        line(row)
    if found['highest']:
        print('\nhighest ratios to the last compiler')
        for row in found['highest']:
            line(row)
    for each in unfinished(compilers, builds):
        print(each)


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
    parser.add_argument('--measure', choices=list(MEASURES),
                        help='default: instructions, or CPU time where `perf` cannot count them')
    parser.add_argument('--top', type=int, default=25, help='the number of large units to print')
    parser.add_argument('--worst', type=int, default=10, help='the number of units with the highest ratios to print')
    parser.add_argument('--keep', type=Path, help='keep the builds and logs in this empty folder')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    options = parser.parse_args()
    options.measure = options.measure or ('instructions' if timing.has_counters() else 'cpu')
    compilers = [str(Path(path).resolve()) if '/' in path else path for path in options.compiler]
    options.linker = rust_linker.for_compilers(compilers)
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
