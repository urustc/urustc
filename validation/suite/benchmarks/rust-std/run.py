#!/usr/bin/env python3
"""Compare what urustc and rustc cost on the crates of Rust's standard library.

rustc compiles them as Cargo's `-Z build-std` tells it, which needs RUSTC_BOOTSTRAP=1. urustc compiles them as when it
installs its own library, with one process for each crate. Both read the same sources with the same features, and make
optimized code. The compilers take turns at the whole library, one process at a time. The table gives CPU seconds,
elapsed seconds, millions of user-mode instructions where `perf` has hardware counters, peak memory and the machine code.
A ratio above 1 means that urustc costs more.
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

SUITE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(SUITE / 'scripts'))
import benchmark_timing as timing
import rust_linker

spec = importlib.util.spec_from_file_location('rust_cargo_costs', SUITE / 'benchmarks/rust-cargo/run.py')
costs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(costs)

LABELS = 'urustc', 'rustc'
TARGET = 'x86_64-unknown-linux-gnu'
# urustc has its library in this folder of the target's, for programs that unwind.
SET = 'unwind'
# urustc replaces this crate by its own.
REPLACED = ['compiler_builtins']
MANIFEST = '[package]\nname = "client"\nversion = "1.0.0"\nedition = "2024"\n\n[workspace]\n'


def environment(directory, **extra):
    kept = {name: os.environ[name] for name in ('PATH', 'HOME', 'RUSTUP_HOME', 'TMPDIR') if name in os.environ}
    return {**kept, 'LC_ALL': 'C.UTF-8', 'CARGO_HOME': str(directory / 'cargo-home'), **extra}


def code_size(library):
    """The bytes of code and read-only data in a library, as `size` counts them."""
    listed = subprocess.run(['size', library], capture_output=True, text=True).stdout.splitlines()
    return sum(int(line.split()[0]) for line in listed if line.split()[0].isdigit())


def sources(root):
    """The digests of the library's Rust sources in a sysroot."""
    library = (root / 'lib/rustlib/src/rust/library').resolve()
    return {str(path.relative_to(library)): timing.sha(path) for path in library.rglob('*.rs')}


REQUIRED_CRATES = frozenset({'core', 'alloc', 'std', 'test'})


def validate_std_crates(done, failed, label):
    """Requires a clean Cargo build containing all declared standard-library targets (`core`, `alloc`, `std`, `test`)."""
    built = {key[0] if isinstance(key, tuple) else key for key in done}
    missing = sorted(REQUIRED_CRATES - built)
    if failed or missing:
        raise RuntimeError(f'{label} standard library build incomplete: failed={failed}, missing={missing}')


class Library:
    """The builds of the library by both compilers, in a folder of their own."""

    def __init__(self, args, directory):
        self.directory, self.measure, self.linker = directory, args.measure, args.linker
        self.rustc = Path(args.rustc).resolve()
        source = Path(args.urustc).resolve()
        installed = source.parents[1] / 'lib'
        self.urustc = directory / 'urustc/bin/urustc'
        self.urustc.parent.mkdir(parents=True)
        shutil.copy2(source, self.urustc)
        # Each measured compilation installs the crate again, which must not change the given compiler's library.
        shutil.copytree(installed, directory / 'urustc/lib', symlinks=True)
        self.folder = directory / 'urustc/lib/rustlib' / TARGET / 'lib' / SET
        root = Path(subprocess.check_output([self.rustc, '--print', 'sysroot'], text=True).strip())
        if sources(installed.parent) != sources(root):
            raise SystemExit(f'urustc has not built its library from the sources in {root}')
        # Cargo takes the crates from the folder that urustc reads, not from the network.
        self.vendored = ['--config', 'source.crates-io.replace-with="vendored"', '--config',
                         f'source.vendored.directory="{root}/lib/rustlib/src/rust/library/vendor"']
        self.expected = self.outputs()
        self.client = directory / 'client'
        (self.client / 'src').mkdir(parents=True)
        (self.client / 'src/lib.rs').write_text('')
        (self.client / 'Cargo.toml').write_text(MANIFEST)
        self.cargo = {'PATH': f'{self.rustc.parent}:{os.environ["PATH"]}', 'RUSTC_BOOTSTRAP': '1'}
        subprocess.run(['cargo', 'generate-lockfile', '--offline'], cwd=self.client, check=True, capture_output=True,
                       env=environment(directory, **self.cargo))

    def outputs(self):
        return {path.name: timing.sha(path) for path in sorted(self.folder.iterdir())}

    def by_rustc(self):
        """What rustc costs on each crate."""
        folder = self.directory / 'rustc'
        shutil.rmtree(folder, ignore_errors=True)
        options = argparse.Namespace(
            workspace=self.client, level='3', check=False, jobs=1, measure=self.measure, linker=self.linker,
            cargo=[*self.vendored, '-Zbuild-std=std,test', '-Zbuild-std-features=panic-unwind', '--target', TARGET])
        done, failed = costs.build(str(self.rustc), options, folder, environment(self.directory, **self.cargo))
        try:
            validate_std_crates(done, failed, 'rustc')
        except RuntimeError as error:
            raise SystemExit(f'{error}\n{(folder / "log").read_text()[-3000:]}') from error
        sizes = {path.name.rpartition('-')[0].removeprefix('lib'): code_size(path)
                 for path in (folder / 'target' / TARGET / 'release/deps').glob('*.rlib')}
        found = {key[0]: dict(line, code=sizes[key[0]]) for key, line in done.items() if key[0] in sizes}
        validate_std_crates(found, [], 'rustc-artifacts')
        return found

    def by_urustc(self):
        """What urustc costs on each crate, whose files must become what they were."""
        found = {}
        for name in sorted(path.stem.removeprefix('lib') for path in self.folder.glob('*.rlib')):
            log = self.directory / f'{name}.log'
            with log.open('w') as output:
                row = costs.observe([self.urustc, f'--urustc-build-library={SET}:{name}'], self.directory, self.measure,
                                    cwd=self.directory, env=environment(self.directory), stdin=subprocess.DEVNULL,
                                    stdout=output, stderr=output)
            if row['status']:
                raise SystemExit(f'urustc does not build {name}: {log.read_text()[-3000:]}')
            found[name] = dict(row, code=code_size(self.folder / f'lib{name}.rlib'))
        if self.outputs() != self.expected:
            raise SystemExit('urustc builds two different libraries from the same sources')
        validate_std_crates(found, [], 'urustc')
        return found

    def run(self, label, _phase, block, position):
        found = self.by_urustc() if label == 'urustc' else self.by_rustc()
        total = sum(row['cpu'] for row in found.values())
        print(f'{label} {block}{position}: {len(found)} crates in {total:.1f} CPU s', flush=True)
        return dict(cpu=total, crates=found)


def compare(rows, measure):
    """The median costs of each crate that both compilers build from the same source, and their sums."""
    builds = {label: [row['crates'] for row in rows if row['label'] == label] for label in LABELS}
    shared = sorted(set(builds['urustc'][0]) & set(builds['rustc'][0]) - set(REPLACED))
    names = {'cpu', 'seconds', measure}

    def costs_of(label, crate):
        found = [build[crate] for build in builds[label]]
        return {**{name: statistics.mean(each[name] for each in found) for name in names},
                'memory': max(each['memory'] for each in found), 'code': found[0]['code']}

    crates = {crate: {label: costs_of(label, crate) for label in LABELS} for crate in shared}
    total = {label: {name: (max if name == 'memory' else sum)(crates[crate][label][name] for crate in shared)
                     for name in (*names, 'memory', 'code')} for label in LABELS}
    apart = {label: {crate: costs_of(label, crate) for crate in sorted(set(builds[label][0]) - set(shared))}
             for label in LABELS}
    return dict(crates=dict(sorted(crates.items(), key=lambda item: -item[1]['rustc']['cpu'])), total=total, apart=apart)


def table(found, measure):
    columns = [('cpu', 'CPU s', 1, 2), ('seconds', 's', 1, 2), *([(measure, 'M instr', 1e6, 0)] if measure != 'cpu' else []),
               ('memory', 'MB', 1e6, 0), ('code', 'KB code', 1e3, 0)]
    print(f'{"crate":28}' + ''.join(f'{f"{title} u":>11}{f"{title} r":>11}{"/":>7}' for _, title, _, _ in columns))
    for name, each in [*found['crates'].items(), ('total', found['total'])]:
        cells = ''
        for column, _, scale, digits in columns:
            first, other = (each[label][column] / scale for label in LABELS)
            cells += f'{first:11.{digits}f}{other:11.{digits}f}' + (f'{first / other:7.2f}' if other else f'{"-":>7}')
        print(f'{name:28}{cells}')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('urustc', help='urustc with its libraries')
    parser.add_argument('rustc', help='the rustc of the pinned toolchain, with Cargo beside it and its rust-src component')
    parser.add_argument('--blocks', type=int, default=1, help='blocks of four builds of the library')
    parser.add_argument('--measure', choices=list(costs.MEASURES), help='default: instructions, or CPU time without `perf`')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    args = parser.parse_args()
    args.linker = rust_linker.bundled(args.rustc)
    args.measure = args.measure or ('instructions' if timing.has_counters() else 'cpu')
    with tempfile.TemporaryDirectory(prefix='rust-std-') as scratch:
        library = Library(args, Path(scratch).resolve())
        rows = timing.observations(library.run, 'rustc', 'urustc', args.blocks)
    found = compare(rows, args.measure)
    if args.json:
        result = dict(measure=args.measure, linker=args.linker.identity, **found, samples=rows)
        args.json.write_text(json.dumps(result, indent=1) + '\n')
    table(found, args.measure)
    return 0


if __name__ == '__main__':
    sys.exit(main())
