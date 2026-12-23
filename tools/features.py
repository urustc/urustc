#!/usr/bin/env python3
"""Index named features and adapt the inherited cppgm staging paths."""
import argparse
import json
import os
from pathlib import Path
import posixpath
import re
import tomllib

ROOT = Path(__file__).resolve().parents[1]

BASELINE = json.loads((ROOT / 'validation/baseline.json').read_bytes())
ASSIGNMENTS = 'https://github.com/vishvananda/cppgm-assignments'
CATALOG = ROOT / 'validation/features.toml'
GROUPS = tomllib.loads(CATALOG.read_text())
INDEX = ROOT / 'assignments/feature-map.md'
START = '<!-- features:start -->'
END = '<!-- features:end -->'


def names(groups):
    result = {}
    origins = set()
    for section in groups.values():
        for name, info in section.items():
            if (not re.fullmatch('[a-z][a-z0-9]*(-[a-z0-9]+)*', name)
                    or re.fullmatch('pa[0-9]+', name) or name in result):
                raise ValueError(f'Invalid or duplicate feature {name}')
            if 'cppgm' in info and 'rustgm' in info:
                raise ValueError(f'Ambiguous runner for {name}')
            for course in ('cppgm', 'rustgm'):
                if course in info:
                    number = info[course]
                    if type(number) is not int or number < 1 or (course, number) in origins:
                        raise ValueError(f'Invalid or duplicate {course} number for {name}')
                    origins.add((course, number))
            # Only the inherited C++ runner requires numbered directories.
            target = f'pa{info["cppgm"]}' if 'cppgm' in info else name
            if target in result.values():
                raise ValueError(f'Duplicate harness directory {target}')
            result[name] = target
    return result


STAGED = names(GROUPS)
RUST_FEATURES = {name: info['rustgm'] for group in GROUPS.values()
                 for name, info in group.items() if 'rustgm' in info}
HISTORICAL = {alias: name for name, alias in STAGED.items() if name != alias}


def check_layout(directories, expected=STAGED):
    missing = set(expected) - directories
    numbered = {name for name in directories if re.fullmatch('pa[0-9]+', name)}
    if missing or numbered:
        raise ValueError(f'Missing features {sorted(missing)}, unexpected aliases {sorted(numbered)}')


def translate_link(path, target, mapping):
    """Translate a relative link crossing feature roots. Leave all other bytes intact."""
    parent = posixpath.dirname(path)
    root, _, suffix = posixpath.normpath(posixpath.join(parent, target)).partition('/')
    if root not in mapping or root == path.partition('/')[0] or root == mapping[root]:
        return target
    return posixpath.relpath(posixpath.join(mapping[root], suffix), parent)


def translate_documents(directory, mapping):
    """Keep links in the inherited handouts usable in both layouts."""
    def replace(match):
        prefix, name = match.groups()
        return prefix + mapping.get(name, name)

    for folder in [directory, *(directory / name for name in mapping.values())]:
        if folder.is_symlink():
            continue
        for path in folder.glob('*.md'):
            if path.is_symlink():
                continue
            text = path.read_bytes().decode()
            result = re.sub(r'(\]\((?:\.\./)?)([a-z0-9-]+)(?=/)', replace, text)
            if text != result:
                path.write_bytes(result.encode())


def stage_features(directory, mapping=STAGED):
    check_layout({p.name for p in directory.iterdir() if p.is_dir() and not p.is_symlink()}, mapping)
    for name, alias in mapping.items():
        if name != alias:
            (directory / name).rename(directory / alias)
    translate_documents(directory, mapping)
    for base, dirs, files in os.walk(directory):
        for item in dirs + files:
            path = os.path.join(base, item)
            if os.path.islink(path):
                old = os.readlink(path)
                new = translate_link(os.path.relpath(path, directory), old, mapping)
                if new != old:
                    os.unlink(path)
                    os.symlink(new, path)


def handout(alias):
    return f'{ASSIGNMENTS}/blob/{BASELINE["assignments_revision"]}/{alias}/README.md'


def rust_handout(name):
    # The independent token scaffold has its own README.
    return f'{name}/course.md' if name == 'rust-tokens' else f'{name}/README.md'


def index_text():
    lines = [START]
    for section, items in GROUPS.items():
        lines += ['', f'### {section}', '', '| Feature | Origin | Coverage |', '| --- | --- | --- |']
        for name, info in items.items():
            origin = f'[PA{info["cppgm"]}]({handout(STAGED[name])})' if 'cppgm' in info else 'urustc'
            if name in RUST_FEATURES:
                origin = f'[RustGM PA{RUST_FEATURES[name]}]({rust_handout(name)})'
            lines.append(f'| [{name}](../validation/suite/{name}/) | {origin} | {info["coverage"]} |')
    return '\n'.join([*lines, '', END])


def update_index():
    before, region = INDEX.read_text().split(START)
    _, after = region.split(END)
    INDEX.write_text(before + index_text() + after)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group()
    action.add_argument('--write-index', action='store_true', help='refresh the feature directory table')
    action.add_argument('--course', nargs='?', choices=['cppgm', 'rustgm'], const='cppgm',
                        help='print the imported reading order as Markdown (default cppgm)')
    args = parser.parse_args()
    if args.write_index:
        update_index()
    elif args.course == 'rustgm':
        for name, number in sorted(RUST_FEATURES.items(), key=lambda item: item[1]):
            print(f'* [RustGM PA{number} · {name}](assignments/{rust_handout(name)})')
    elif args.course:
        for alias in sorted(HISTORICAL, key=lambda key: int(key[2:])):
            print(f'* [{alias.upper()} · {HISTORICAL[alias]}]({handout(alias)})')
    else:
        for section, items in GROUPS.items():
            print(section)
            for name, info in items.items():
                print(f'  {name:30} {info["coverage"]}')


if __name__ == '__main__':
    main()
