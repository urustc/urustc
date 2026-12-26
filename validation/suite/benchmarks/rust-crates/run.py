#!/usr/bin/env python3
"""Compare what urustc and rustc cost on the crates that rustc-perf compiles.

Each crate is built cold with both compilers, its dependencies included. Then the compilers take turns at compiling the
crate alone, one process at a time. The first table gives the crate, the second its dependencies: CPU seconds, millions of
user-mode instructions where `perf` has hardware counters, and peak memory in megabytes. A ratio above 1 means that
urustc costs more. A crate that urustc cannot build is listed with the errors, and the others are measured.

The sources come from rustc-perf at the commit of benchmarks/rustc-perf.json. They are fetched to `--cache` first.
"""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import resource
import shutil
import sys
import tempfile
import time

SUITE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(SUITE / 'scripts'))
import benchmark_timing as timing
import public_benchmarks as public
import rust_linker
import rustc_perf

spec = importlib.util.spec_from_file_location('rust_cargo_costs', SUITE / 'benchmarks/rust-cargo/run.py')
costs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(costs)

LABELS = 'urustc', 'rustc'
# The most that one compiler process may use, which ends a compiler that does not come to an end.
MEMORY, SECONDS = 24 << 30, 900
# The errors of one crate that a result keeps.
ERRORS = 8


def limits():
    """Sets the limits, or keeps the lower ones that are already set."""
    for kind, limit in ((resource.RLIMIT_AS, MEMORY), (resource.RLIMIT_CPU, SECONDS), (resource.RLIMIT_CORE, 0)):
        _, most = resource.getrlimit(kind)
        limit = limit if most == resource.RLIM_INFINITY else min(limit, most)
        resource.setrlimit(kind, (limit, limit))


def own(line):
    """Whether the wrapper recorded the crate itself: a package that Cargo was told to build, without its build script."""
    return line['primary'] and not line['unit'][0].startswith('build_script_')


def errors(log, folder):
    """The first line of each compiler error in Cargo's output with the place that it names."""
    found = []
    for message in re.split(r'\n(?=error|warning)', '\n' + log):
        if message.startswith(('error: could not compile', 'error: build failed')) or not message.startswith('error'):
            continue
        place = re.search(r'^\s*--> (.*)', message, re.M)
        where = re.sub(r'.*/(?:registry/src/[^/]*|git/checkouts/[^/]*/[^/]*)/', '', place[1]) if place else ''
        text = message.partition('\n')[0][:300] + (f' ({where.replace(f"{folder}/", "")})' if where else '')
        if text not in found:
            found.append(text)
    return found[:ERRORS]


def outputs(target):
    """The digests of what a build made for its user."""
    release = target / 'release'
    if not release.is_dir():
        return {}
    return {path.name: timing.sha(path) for path in sorted(release.iterdir()) if path.is_file() and path.suffix != '.d'
            and not path.name.startswith('.')}


def touched(source, settings):
    """The file whose new date makes Cargo compile the crate again."""
    names = [settings['touch_file']] if 'touch_file' in settings else ['src/lib.rs', 'src/main.rs']
    return next(source / name for name in names if (source / name).is_file())


class Crate:
    """One crate at one level, built by both compilers in folders of their own."""

    def __init__(self, name, source, level, compilers, args, directory):
        self.name, self.level, self.compilers, self.args = name, level, compilers, args
        self.source, self.directory = directory / 'source', directory
        shutil.copytree(source, self.source, symlinks=True)
        self.settings = json.loads((source / 'perf-config.json').read_text())
        self.environment = rustc_perf.environment(args.cache, args.cargo)

    def options(self, jobs):
        return argparse.Namespace(workspace=self.source, level=self.level, check=False, jobs=jobs,
                                  measure=self.args.measure, linker=self.args.linker,
                                  cargo=self.settings.get('cargo_opts', '').split())

    def cold(self, label):
        """Builds everything, and returns the cost of each unit, failed units, outputs and elapsed seconds."""
        started = time.monotonic()
        folder = self.directory / label
        folder.mkdir()
        done, failed = costs.build(self.compilers[label], self.options(self.args.jobs), folder, self.environment)
        elapsed = time.monotonic() - started
        log = (folder / 'log').read_text()
        if self.args.logs:
            self.args.logs.mkdir(parents=True, exist_ok=True)
            (self.args.logs / f'{self.name}-O{self.level}-{label}.log').write_text(log)
        cargo_failed = [unit for unit in failed if unit[0] == costs.CARGO_FAILURE_NAME]
        unit_failed = [unit for unit in failed if unit[0] != costs.CARGO_FAILURE_NAME]
        found_errors = errors(log, self.source)
        if cargo_failed and not found_errors:
            found_errors = [f'error: cargo exited {cargo_failed[0][1]}']
        return dict(done=done, failed=unit_failed, cargo_failed=bool(cargo_failed), elapsed=elapsed,
                    errors=found_errors, outputs=outputs(folder / 'target'))

    def again(self, label, *_):
        """Compiles the crate alone once more."""
        file = touched(self.source, self.settings)
        # Cargo compares dates, and a build may end within the second that it began in.
        date = time.time() + 1
        os.utime(file, (date, date))
        lines, _, returncode = costs.run_cargo(self.compilers[label], self.options(1), self.directory / label,
                                               self.environment)
        if returncode:
            raise RuntimeError(f'{self.name}: {label} cargo exited {returncode} on rebuild')
        lines = [line for line in lines if own(line)]
        if not lines or any(line['status'] for line in lines):
            raise RuntimeError(f'{self.name}: {label} compiled the crate the first time only')
        row = {name: sum(line[name] for line in lines) for name in ('cpu', 'seconds', self.args.measure)}
        return dict(row, memory=max(line['memory'] for line in lines), outputs=outputs(self.directory / label / 'target'))

    def measure(self):
        builds = {label: self.cold(label) for label in LABELS}
        shared = set(builds['urustc']['done']) & set(builds['rustc']['done'])
        dependencies = [key for key in shared if not builds['rustc']['done'][key]['primary']]
        only_urustc = sorted(' '.join(str(p) for p in key[:3]) for key in set(builds['urustc']['done']) - shared)
        only_rustc = sorted(' '.join(str(p) for p in key[:3]) for key in set(builds['rustc']['done']) - shared)
        # Match build-script probes by full unit identity (name, version, kind, features, target), never bare name.
        rustc_probes = set(builds['rustc']['failed'])
        failed_units = sorted(set(builds['urustc']['failed']) - rustc_probes)
        failed = [' '.join(str(p) for p in unit[:3]).strip() for unit in failed_units]
        if builds['urustc']['cargo_failed'] and not failed:
            failed.append('cargo')
        rustc_primary = {key[:-1] for key, line in builds['rustc']['done'].items() if own(line)}
        urustc_primary = {key[:-1] for key, line in builds['urustc']['done'].items() if own(line)}
        missing_primary = sorted(' '.join(str(p) for p in key[:3]).strip() for key in rustc_primary - urustc_primary)
        row = dict(name=self.name, level=self.level, elapsed={label: builds[label]['elapsed'] for label in LABELS},
                   dependencies=dict(units=len(dependencies), only_urustc=only_urustc, only_rustc=only_rustc,
                                     **{label: {
                                         name: sum(builds[label]['done'][key][name] for key in dependencies)
                                         for name in ('cpu', self.args.measure)} for label in LABELS}))
        if builds['rustc']['cargo_failed'] or not rustc_primary:
            raise RuntimeError(f'rustc does not build {self.name}: {builds["rustc"]["errors"]}')
        if failed or builds['urustc']['cargo_failed'] or missing_primary:
            errs = list(builds['urustc']['errors'])
            if missing_primary and not errs:
                errs.append(f'error: missing primary targets: {", ".join(missing_primary)}')
            return dict(row, status='failed', failed=failed + missing_primary, errors=errs)
        expected_outputs = builds['urustc']['outputs']
        if not expected_outputs:
            return dict(row, status='failed', failed=[], errors=['error: urustc cold build produced no artifacts'])
        # rustc-perf runs its most expensive crates once, and here they get one run of each compiler.
        orders = ('AB', 'BA') if self.settings.get('runs') == 1 else ('ABBA', 'BAAB')
        rows = timing.observations(self.again, 'rustc', 'urustc', self.args.blocks, orders=orders)
        row['samples'] = [{name: value for name, value in each.items() if name != 'outputs'} for each in rows]
        row['runs'] = sum(1 for each in rows if each['label'] == 'urustc')
        # Compare every candidate rebuild against the independent cold build's non-empty artifact inventory.
        if any(not each['outputs'] or each['outputs'] != expected_outputs
               for each in rows if each['label'] == 'urustc'):
            return dict(row, status='failed', failed=[], errors=['error: two compilations by urustc differ'])
        for name in {'cpu', 'seconds', self.args.measure}:
            row[name] = timing.summarize([dict(each, cpu=each[name]) for each in rows])
        row['memory'] = {label: max(each['memory'] for each in rows if each['label'] == label) for label in LABELS}
        return dict(row, status='ok')


def table(rows, measure):
    """Prints the cost of each crate and of its dependencies."""
    names = ['cpu', *([measure] if measure != 'cpu' else [])]
    titles = [f'{title} {side}' for title in ('CPU s', 'M instr')[:len(names)] for side in ('u', 'r', '/')]
    print(f'{"crate":32}' + ''.join(f'{title:>11}' for title in [*titles, 'MB u', 'MB r', *[f'deps {each}' for each in titles]]))
    for row in rows:
        cells = []
        for name in names:
            scale = 1 if name == 'cpu' else 1e6
            if row['status'] == 'ok':
                found = row[name]
                cells += [f'{found["candidate_cpu"] / scale:11.2f}', f'{found["reference_cpu"] / scale:11.2f}',
                          f'{found["ratio"]:11.3f}']
            else:
                cells += [f'{"failed":>11}', *[f'{"-":>11}'] * 2]
        cells += [f'{row["memory"][label] / 1e6:11.0f}' if row['status'] == 'ok' else f'{"-":>11}' for label in LABELS]
        for name in names:
            scale = 1 if name == 'cpu' else 1e6
            first, other = (row['dependencies'][label][name] for label in LABELS)
            cells += [f'{first / scale:11.2f}', f'{other / scale:11.2f}', f'{first / other:11.3f}' if other else f'{"-":>11}']
        print(f'{row["name"]:28} -O{row["level"]}' + ''.join(cells))
        for error in row.get('errors', []):
            print(f'    {error}')


def main():
    known = rustc_perf.manifest()['crates']
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('urustc', help='urustc with its libraries')
    parser.add_argument('rustc', help='the rustc of the pinned toolchain, with Cargo beside it')
    parser.add_argument('--cache', type=Path, required=True, help='a folder for the sources, which a later run uses again')
    parser.add_argument('--crate', action='append', choices=list(known), help='default: every crate')
    parser.add_argument('--level', action='append', help='an optimization level; default: 0 and 3')
    parser.add_argument('--blocks', type=int, default=1, help='blocks of four compilations of each crate')
    parser.add_argument('--jobs', type=int, default=os.cpu_count(), help='compilations at once in the cold builds')
    parser.add_argument('--measure', choices=list(costs.MEASURES), help='default: instructions, or CPU time without `perf`')
    parser.add_argument('--logs', type=Path, help='keep the output of the builds in this folder')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    args = parser.parse_args()
    args.linker = rust_linker.bundled(args.rustc)
    args.measure = args.measure or ('instructions' if timing.has_counters() else 'cpu')
    args.cache, args.cargo = args.cache.resolve(), Path(args.rustc).resolve().with_name('cargo')
    compilers = {'urustc': str(Path(args.urustc).resolve()), 'rustc': str(Path(args.rustc).resolve())}
    limits()
    root, rows = rustc_perf.fetch_sources(args.cache) / rustc_perf.CRATES, []
    sources = {name: root / name for name in args.crate or known}
    for source in sources.values():
        rustc_perf.fetch_crates(source, args.cache, args.cargo)
    for level in args.level or ('0', '3'):
        for name, source in sources.items():
            print(f'{name} at -O{level}', flush=True)
            with tempfile.TemporaryDirectory(prefix='rust-crates-') as scratch:
                rows.append(Crate(name, source, level, compilers, args, Path(scratch).resolve()).measure())
            if args.json:
                result = dict(measure=args.measure, linker=args.linker.identity, rows=rows)
                args.json.write_text(json.dumps(result, indent=1) + '\n')
    table(rows, args.measure)
    return 0


if __name__ == '__main__':
    sys.exit(main())
