#!/usr/bin/env python3
"""Export an explicit set of student files into a new directory."""
import argparse
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[1]
ASSIGNMENTS = {
    'utf8-decode': ('Cargo.toml', 'Cargo.lock', 'README.md', 'src/lib.rs',
                    'src/decode.rs', 'src/cases.rs'),
}


def export(name, destination):
    starter = ROOT / 'assignments' / name
    files = [(starter, item) for item in ASSIGNMENTS[name]]
    files.extend((ROOT, item) for item in ('LICENSE', 'NOTICE', 'rust-toolchain.toml'))
    for directory, item in files:
        source = directory / item
        if not source.is_file() or source.resolve() != source:
            raise ValueError(f'Expected a regular starter file at {source}')
    destination.mkdir(parents=True)
    for directory, item in files:
        target = destination / item
        target.parent.mkdir(exist_ok=True, parents=True)
        shutil.copyfile(directory / item, target)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('assignment', choices=ASSIGNMENTS)
    parser.add_argument('destination', type=Path)
    args = parser.parse_args()
    export(args.assignment, args.destination)
