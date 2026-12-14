#!/usr/bin/env python3
"""Replay selected original cppgm student assignments in a temporary checkout."""
import argparse
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from features import ASSIGNMENTS, BASELINE, HISTORICAL
from validation import TOOLS, cargo_bin_dir


def checkout(directory):
    revision = BASELINE['assignments_revision']
    git = ['git', '-C', directory]
    subprocess.run([*git, 'init', '-q'], check=True)
    subprocess.run([*git, 'fetch', '-q', '--depth=1', '--no-tags', ASSIGNMENTS, revision],
                   check=True)
    subprocess.run([*git, 'checkout', '-q', '--detach', revision], check=True)
    manifest = (directory / 'reference-binaries/manifest.tsv').read_text().splitlines()
    if 'source_sha\t' + BASELINE['revision'] not in manifest:
        raise ValueError('Student export does not match the historical cppgm revision')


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
        if number in (35, 36) or f'pa{number}' not in HISTORICAL:
            parser.error(f'PA{number} requires a separate harness or is unavailable')
    bins = args.bin_dir or cargo_bin_dir()
    with TemporaryDirectory() as tmp:
        course = Path(tmp)
        checkout(course)
        run(course, bins, args.assignments)


if __name__ == '__main__':
    main()
