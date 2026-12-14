#!/usr/bin/env python3
"""Review the staged compliance fixtures against the original urustc import."""
import json
import re
import subprocess

from validation import BASELINE, ROOT, SOURCE, git

FIXTURE = re.compile(r'pa[0-9]+/tests/.+')


def changes(original, current, reviews):
    """A review covers exactly one old/new blob pair and names a regression case."""
    pending = {}
    seen = set()
    for review in reviews:
        path = review['path']
        test = review['test']
        if path in seen:
            raise ValueError(f'Duplicate review for {path}')
        seen.add(path)
        if not review['reason'].strip():
            raise ValueError(f'Missing reason for {path}')
        if test not in current or not test.endswith('.t') or current[test][0] != '100644':
            raise ValueError(f'Missing regression case {test} for {path}')
        if review['before'] is None:
            # A newly demonstrated difference has no historical fixture.
            if (test in original or path in original or path != test[:-2] + '.ref'
                    or current.get(path) != ('100644', review['after'])):
                raise ValueError(f'Stale review for new case {test}')
        else:
            pending[path] = (review['before'], review['after'])
    for path, (mode, before) in original.items():
        if path not in current:
            raise ValueError(f'Deleted fixture {path}')
        new_mode, after = current[path]
        if mode != new_mode:
            raise ValueError(f'Changed file mode for {path}')
        if before != after and pending.pop(path, None) != (before, after):
            raise ValueError(f'Unreviewed change to {path} ({before} -> {after})')
    if pending:
        raise ValueError(f'Stale reviews for {sorted(pending)}')


def fixtures(tree):
    result = {}
    for row in git(ROOT, 'ls-tree', '-rz', tree).split('\0'):
        if row:
            info, path = row.split('\t', 1)
            if FIXTURE.fullmatch(path):
                mode, _, blob = info.split()
                result[path] = (mode, blob)
    return result


def main():
    imported = BASELINE['import']
    if git(ROOT, 'rev-parse', f'{imported}:validation/suite') != BASELINE['suite_tree']:
        raise SystemExit('Wrong urustc import tree')
    if git(ROOT, 'rev-parse', ':validation/cppgm') != BASELINE['revision']:
        raise SystemExit('Historical cppgm revision changed')
    if subprocess.call(['git', 'diff', '--quiet', '--', SOURCE], cwd=ROOT):
        raise SystemExit('Stage suite changes before checking compatibility')
    tree = git(ROOT, 'write-tree', '--prefix=validation/suite/')
    if git(ROOT, 'rev-parse', f'{tree}:dev') != BASELINE['dev_tree']:
        raise SystemExit('Frozen C++ bootstrap workload changed')
    original = fixtures(BASELINE['suite_tree'])
    current = fixtures(tree)
    reviews = json.loads((ROOT / 'validation/differences.json').read_text())
    changes(original, current, reviews)
    print(f'{len(original)} inherited files, {len(current) - len(original)} added, '
          f'documented differences = {len(reviews)}')


if __name__ == '__main__':
    main()
