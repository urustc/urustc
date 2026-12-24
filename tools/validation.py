#!/usr/bin/env python3
"""Run the urustc compliance suite with the Rust compiler."""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

from features import BASELINE, ROOT, RUST_FEATURES, STAGED, stage_features

SOURCE = ROOT / 'validation/suite'
VERSION = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
SHARED = 'dylib' if sys.platform == 'darwin' else 'so'
LIBRARIES = {f'liburc_c_api.{ext}': f'libcppgm_lowir.{ext}' for ext in ('a', SHARED)}
TOOLS = ('cppgm', 'pptoken', 'posttoken', 'ppexpr', 'preproc',
         'abimangle', 'lowir', 'lowir2native', 'lowiropt')


def cargo_bin_dir():
    subprocess.run(['cargo', 'build', '--locked', '--release', '--workspace', '--bins'],
                   cwd=ROOT, check=True)
    metadata = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--no-deps', '--format-version', '1', '--locked'], cwd=ROOT))
    return Path(metadata['target_directory']) / 'release'


def git(directory, *args):
    return subprocess.check_output(['git', '-C', directory, *args], text=True).strip()


def extract(directory, baseline=False, rust=()):
    if not baseline:
        # Include local edits and new cases before they are committed.
        if directory.resolve().is_relative_to(SOURCE.resolve()):
            raise SystemExit('Stage validation outside the source suite')
        # Avoid copying the Rust course into every C++ benchmark and bootstrap.
        omit = RUST_FEATURES.keys() - set(rust)
        if not rust:
            omit.add('rust-course')
        caches = shutil.ignore_patterns('__pycache__', '*.pyc')

        def ignore(folder, names):
            return omit if Path(folder) == SOURCE else caches(folder, names)

        shutil.copytree(SOURCE, directory, symlinks=True, ignore=ignore)
        stage_features(directory, {key: value for key, value in STAGED.items() if key not in omit})
        shutil.copytree(ROOT / 'crates/c-api/include', directory / 'include')
        return
    # Replay the original import in urustc history without contacting cppgm.
    tree = BASELINE['suite_tree']
    directory.mkdir(parents=True)
    with subprocess.Popen(['git', '-C', ROOT, 'archive', tree], stdout=subprocess.PIPE) as archive:
        subprocess.run(['tar', '-xf', '-', '-C', directory], stdin=archive.stdout, check=True)
        if archive.wait():
            raise SystemExit('Cannot extract historical tests. Fetch the urustc import commit.')


def stage(directory, bins, libraries=False, baseline=False, rust=()):
    tools = (*TOOLS, 'urustc')
    files = {name: name for name in tools}
    if libraries:
        files.update(LIBRARIES)
    for name in files:
        path = bins / name
        if not path.is_file() or (name in tools and not os.access(path, os.X_OK)):
            raise SystemExit(f'Missing built tool or library {path}')
    extract(directory, baseline, rust)
    (directory / 'urc-version').write_text(VERSION + '\n')
    dev = directory / 'dev'
    for name, destination in files.items():
        (dev / destination).unlink(missing_ok=True)
        shutil.copy2(bins / name, dev / destination)
    # Keep the PA35 source and generated-header rules. Block accidental seed rebuilds.
    (dev / 'GNUmakefile').write_text('$(error Refusing to rebuild the Rust tools with make)\n')
    hashes = []
    for name in files.values():
        with (dev / name).open('rb') as stream:
            hashes.append(f'{hashlib.file_digest(stream, "sha256").hexdigest()}  dev/{name}\n')
    (directory / 'rust.sha256').write_text(''.join(hashes))
    label = f"cppgm v{BASELINE['version']} replay" if baseline else 'urustc suite'
    print(f'{label} with urc {VERSION} from {bins}', flush=True)


@contextmanager
def destination(path):
    if path:
        yield path
    else:
        with tempfile.TemporaryDirectory() as temp:
            yield Path(temp) / 'validation'


def feature_command(name, rust_compiler=None, bins=None):
    if name == 'cppgm-bootstrap':
        return ['python3', str(ROOT / 'tools/bootstrap.py')]
    if name == 'compiler-performance':
        return ['perl', 'pa36/scripts/check.pl', '--group', 'correctness', '--seed', 'dev/cppgm']
    command = ['make', '-C', STAGED[name], 'test']
    if name in RUST_FEATURES and rust_compiler is not None:
        # Override relative command-line paths inherited through MAKEFLAGS.
        command.append(f'RUST_COMPILER={rust_compiler}')
        if bins:
            command.append(f'BIN_DIR={bins.resolve()}')
    return command


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline', action='store_true', help='replay the frozen cppgm suite')
    parser.add_argument('--stage', type=Path, help='keep an isolated tree in a new directory')
    parser.add_argument('--bin-dir', type=Path, help='reuse an existing Rust release build')
    parser.add_argument('--rust-compiler', type=Path, default=os.environ.get('RUST_COMPILER'),
                        help='integrated Rust driver for Rust features (also RUST_COMPILER)')
    parser.add_argument('--libraries', action='store_true', help='include the Rust LowIR C libraries')
    parser.add_argument('--feature', choices=sorted(STAGED), action='append',
                        help='run a named feature in the active suite (repeatable)')
    parser.add_argument('command', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if args.feature and (args.command or args.baseline):
        parser.error('--feature selects active tests and cannot accompany a command or --baseline')
    env = dict(os.environ, CPPGM_SKIP_DEV_REBUILD='1', CPPGM_LOWIR_DIRECT_TEXT_COMPARE='1')
    selected = set(args.feature or ())
    bins, compiler = args.bin_dir, None
    if selected.intersection(RUST_FEATURES):
        bins = bins or (None if args.rust_compiler else cargo_bin_dir())
        compiler = args.rust_compiler or bins / 'urustc'
        if not compiler.is_file() or not os.access(compiler, os.X_OK):
            parser.error(f'Missing Rust compiler {compiler}. Set RUST_COMPILER to a candidate '
                         'or build the workspace.')
        compiler = compiler.resolve()
    rust = selected.intersection(RUST_FEATURES)
    # Rust-only validation reads fixtures in place.
    if compiler and selected.issubset(RUST_FEATURES) and not args.stage and not args.libraries:
        for name in args.feature:
            subprocess.run(feature_command(name, compiler, bins), cwd=SOURCE, env=env, check=True)
        return
    bins = bins or cargo_bin_dir()
    if args.libraries and not args.bin_dir:
        subprocess.run(['make', 'library'], cwd=ROOT, check=True)
    with destination(args.stage) as root:
        stage(root, bins, args.libraries, args.baseline, rust)
        if args.command or args.feature or not args.stage:
            try:
                commands = ([feature_command(name, compiler, bins) for name in args.feature] if args.feature
                            else [args.command or ['make', 'test-report-nobuild']])
                for command in commands:
                    subprocess.run(command, env=env, cwd=root, check=True)
            finally:
                subprocess.run(['sha256sum', '-c', 'rust.sha256'], cwd=root, check=True)


if __name__ == '__main__':
    main()
