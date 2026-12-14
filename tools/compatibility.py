#!/usr/bin/env python3
"""Review the staged compliance fixtures against the original urustc import."""
import json
import re
import subprocess

from features import CATALOG, HISTORICAL, STAGED, check_layout, translate_link
from validation import BASELINE, ROOT, SOURCE, git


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


def link_blob(path, blob):
    # Git stores the literal target. Only the feature directory can change.
    raw = subprocess.check_output(['git', 'cat-file', 'blob', blob], cwd=ROOT)
    target = translate_link(path, raw.decode(), HISTORICAL).encode()
    if target == raw:
        return blob
    return subprocess.check_output(['git', 'hash-object', '--stdin'], cwd=ROOT,
                                   input=target).decode().strip()


def fixtures(tree, historical=False):
    directories = set(git(ROOT, 'ls-tree', '-d', '--name-only', tree).splitlines())
    if historical:
        numbered = {d for d in directories if re.fullmatch('pa[0-9]+', d)}
        if numbered != HISTORICAL.keys():
            raise ValueError('Catalog does not cover the original cppgm groups exactly')
    else:
        check_layout(directories)
    result = {}
    for row in git(ROOT, 'ls-tree', '-rz', tree).split('\0'):
        if row:
            info, path = row.split('\t', 1)
            group, _, rest = path.partition('/')
            if not rest.startswith('tests/') or group == 'scripts':
                continue
            mode, _, blob = info.split()
            if historical:
                if mode == '120000':
                    blob = link_blob(path, blob)
                path = f'{HISTORICAL[group]}/{rest}'
            elif group not in STAGED:
                raise ValueError(f'Unregistered feature {group}')
            result[path] = (mode, blob)
    return result


def check_replacements(historical, clean, current):
    # A filename change must not bring a withdrawn input back into the suite.
    def inputs(files):
        return {blob for path, (_, blob) in files.items() if path.endswith('.t')}

    retired = inputs(historical) - inputs(clean)
    if len(retired) != 175 or len(inputs(clean) - inputs(historical)) != 175:
        raise ValueError('Expected 175 clean-room replacements')
    for path, (_, blob) in current.items():
        if blob in retired:
            raise ValueError(f'Reintroduced historical test input {path}')


def main():
    for prefix in ('', 'clean_'):
        imported = BASELINE[prefix + 'import']
        if git(ROOT, 'rev-parse', f'{imported}:validation/suite') != BASELINE[prefix + 'suite_tree']:
            raise SystemExit('Wrong urustc import tree')
        if git(ROOT, 'rev-parse', f'{imported}:validation/suite/dev') != BASELINE['dev_tree']:
            raise SystemExit('Wrong bootstrap inputs in historical import')
    if git(ROOT, 'rev-parse', ':validation/cppgm') != BASELINE['revision']:
        raise SystemExit('Historical cppgm revision changed')
    if subprocess.call(['git', 'diff', '--quiet', '--', SOURCE, CATALOG], cwd=ROOT):
        raise SystemExit('Stage suite changes before checking compatibility')
    tree = git(ROOT, 'write-tree', '--prefix=validation/suite/')
    if git(ROOT, 'rev-parse', f'{tree}:dev') != BASELINE['dev_tree']:
        raise SystemExit('Frozen C++ bootstrap workload changed')
    historical = fixtures(BASELINE['suite_tree'], historical=True)
    original = fixtures(BASELINE['clean_suite_tree'], historical=True)
    current = fixtures(tree)
    check_replacements(historical, original, current)
    reviews = json.loads((ROOT / 'validation/differences.json').read_text())
    changes(original, current, reviews)
    print(f'{len(original)} inherited files, {len(current) - len(original)} added, '
          f'documented differences = {len(reviews)}')


if __name__ == '__main__':
    main()
