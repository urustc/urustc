#!/usr/bin/env python3
"""Run assignment test targets on the Rust tools in a disposable copy of the course."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ('cppgm', 'pptoken', 'posttoken', 'ppexpr', 'preproc',
         'abimangle', 'lowir', 'lowir2native', 'lowiropt')


def cargo_bin_dir():
    subprocess.run(['cargo', 'build', '--locked', '--release', '--workspace', '--bins'],
                   cwd=ROOT, check=True)
    metadata = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--no-deps', '--format-version', '1', '--locked'], cwd=ROOT))
    return Path(metadata['target_directory']) / 'release'


def run(course, bins, assignments):
    for name in TOOLS:
        tool = bins / name
        if not tool.is_file() or not os.access(tool, os.X_OK):
            raise ValueError(f'missing executable {tool}')
        (course / 'dev' / name).symlink_to(tool.resolve())
    for number in assignments:
        subprocess.run(['make', '-C', course / f'pa{number}', 'test', 'TEST_DEPS=',
                        'CPPGM_SKIP_DEV_REBUILD=1', 'CPPGM_BATCH_TESTS=0'], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bin-dir', type=Path, help='use already built tools')
    parser.add_argument('assignments', nargs='+', type=int)
    args = parser.parse_args()
    for number in args.assignments:
        if number in (35, 36) or not (ROOT / 'course' / f'pa{number}' / 'Makefile').is_file():
            parser.error(f'PA{number} requires a separate harness or is unavailable')
    bins = args.bin_dir or cargo_bin_dir()
    with TemporaryDirectory() as tmp:
        # Keep the student's work, reference wrappers and ephemeral output separate.
        course = Path(tmp) / 'course'
        shutil.copytree(ROOT / 'course', course, symlinks=True,
                        ignore=shutil.ignore_patterns('obj', '*.my.*'))
        for name in TOOLS:
            (course / 'dev' / name).unlink(missing_ok=True)
        run(course, bins, args.assignments)


if __name__ == '__main__':
    main()
