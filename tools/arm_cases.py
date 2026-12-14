#!/usr/bin/env python3
"""Inventory the PA39 entry points without mistaking whole-program checks for unit tests."""
import argparse
from collections import Counter
import json
from pathlib import Path

TESTS = Path(__file__).resolve().parents[1] / 'validation/cppgm/pa39/tests'


def cases(root):
    for test in sorted(root.rglob('*.t')):
        spec = json.loads(test.with_suffix('.arm-expect').read_text())
        inputs = [key for key in ('source', 'lowir') if spec.get(key)]
        if len(inputs) != 1:
            raise ValueError(f'Review the input contract for {test}')
        for name in spec.get('units', []):
            if not (test.parent / name).is_file():
                raise ValueError(f'Missing {name} used by {test}')
        yield dict(case=str(test.relative_to(root)), group=test.parent.name,
                   entry=inputs[0], target=spec.get('target', 'harness default'),
                   units=spec.get('units', []), flags=spec.get('flags', []),
                   checks=[key for key in ('hosted', 'llvm_interop', 'relocation',
                           'assemble_listing', 'quality', 'reject_link', 'apple_replay')
                           if spec.get(key)])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--json', action='store_true', help='list individual fixtures and dependencies')
    args = parser.parse_args()
    inventory = list(cases(TESTS))
    if not inventory:
        parser.error('Initialize the validation/cppgm submodule first')
    if args.json:
        print(json.dumps(inventory, indent=2))
        return
    counts = Counter((row['group'], row['entry']) for row in inventory)
    print('| PA39 group | Source | LowIR |')
    print('| --- | ---: | ---: |')
    for name in sorted({row['group'] for row in inventory}):
        print(f"| {name} | {counts[name, 'source']} | {counts[name, 'lowir']} |")


if __name__ == '__main__':
    main()
