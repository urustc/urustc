#!/usr/bin/env python3
"""Run cppgm's pinned validation harness with the Rust compiler."""
import argparse
from contextlib import contextmanager
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from course import ROOT, TOOLS, cargo_bin_dir

SOURCE = ROOT / 'validation/cppgm'
LIBRARIES = {f'liburc_c_api.{ext}': f'libcppgm_lowir.{ext}' for ext in ('a', 'so')}


def git(directory, *args):
    return subprocess.check_output(['git', '-C', directory, *args], text=True).strip()


def extract(directory):
    pin = git(ROOT, 'rev-parse', ':validation/cppgm')
    if not (SOURCE / '.git').exists() or git(SOURCE, 'rev-parse', 'HEAD') != pin:
        raise SystemExit('Run git submodule update --init --depth 1 validation/cppgm')
    # Never copy local edits, generated files or binaries out of the submodule.
    directory.mkdir(parents=True)
    with subprocess.Popen(['git', '-C', SOURCE, 'archive', pin], stdout=subprocess.PIPE) as archive:
        subprocess.run(['tar', '-xf', '-', '-C', directory], stdin=archive.stdout, check=True)
        if archive.wait():
            raise SystemExit('Cannot extract cppgm validation tree')
    return pin


def stage(directory, bins, libraries=False):
    files = {name: name for name in TOOLS}
    if libraries:
        files.update(LIBRARIES)
    for name in files:
        path = bins / name
        if not path.is_file() or (name in TOOLS and not os.access(path, os.X_OK)):
            raise SystemExit(f'Missing built tool or library {path}')
    pin = extract(directory)
    dev = directory / 'dev'
    for name, destination in files.items():
        shutil.copy2(bins / name, dev / destination)
    # Keep the PA35 source and generated-header rules. Block accidental seed rebuilds.
    (dev / 'GNUmakefile').write_text('$(error Refusing to rebuild the Rust tools with make)\n')
    hashes = []
    for name in files.values():
        with (dev / name).open('rb') as stream:
            hashes.append(f'{hashlib.file_digest(stream, "sha256").hexdigest()}  dev/{name}\n')
    (directory / 'rust.sha256').write_text(''.join(hashes))
    print(f'cppgm {pin} with Rust tools from {bins}', flush=True)


@contextmanager
def destination(path):
    if path:
        yield path
    else:
        with tempfile.TemporaryDirectory() as temp:
            yield Path(temp) / 'validation'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--stage', type=Path, help='keep an isolated tree in a new directory')
    parser.add_argument('--bin-dir', type=Path, help='reuse an existing Rust release build')
    parser.add_argument('--libraries', action='store_true', help='include the Rust LowIR C libraries')
    parser.add_argument('command', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    bins = args.bin_dir or cargo_bin_dir()
    if args.libraries and not args.bin_dir:
        subprocess.run(['cargo', 'rustc', '--locked', '--release', '-p', 'urc-c-api',
                        '--lib', '--crate-type', 'staticlib,cdylib'], cwd=ROOT, check=True)
    with destination(args.stage) as root:
        stage(root, bins, args.libraries)
        if args.command or not args.stage:
            env = dict(os.environ, CPPGM_SKIP_DEV_REBUILD='1', CPPGM_LOWIR_DIRECT_TEXT_COMPARE='1')
            try:
                subprocess.run(args.command or ['make', 'test-report-nobuild'],
                               env=env, cwd=root, check=True)
            finally:
                subprocess.run(['sha256sum', '-c', 'rust.sha256'], cwd=root, check=True)


if __name__ == '__main__':
    main()
