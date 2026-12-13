#!/usr/bin/env python3
"""Format, lint, measure Rust definitions and report possible shared implementations."""
import argparse
from bisect import bisect_left, bisect_right
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from hashlib import blake2b
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from tree_sitter import Language, Parser
import tree_sitter_rust

PARSER = Parser(Language(tree_sitter_rust.language()))
LIMITS = {'implementation': 3000, 'interface': 2400, 'model': 1800}
DEFINITIONS = {'function_item', 'closure_expression', 'macro_definition'}
COMMENTS = {'line_comment', 'block_comment'}
FORMATTER = ['rustup', 'run', '1.98.0', 'rustfmt', '--config-path', 'rustfmt.toml',
             '--config', 'skip_children=true', '--color', 'never']


def walk(root):
    nodes = [root]
    while nodes:
        node = nodes.pop()
        if node.type not in COMMENTS:
            yield node
            nodes.extend(reversed(node.children))


def parse(data):
    # The pinned grammar predates Rust 2024 unsafe extern blocks and misreads
    # some variables called raw. Match the v1sol audit's two offset-preserving repairs.
    data = re.sub(rb'\bunsafe(\s+extern\s+"[^"\n]*"\s*\{)', rb'      \1', data)
    tree = PARSER.parse(data).root_node
    if tree.has_error:
        repaired = bytearray(data)
        for node in walk(tree):
            if node.is_error and node.text in (b'raw', b'&raw'):
                repaired[node.end_byte - 3:node.end_byte] = b'r_a'
        if repaired != data:
            tree = PARSER.parse(bytes(repaired)).root_node
    return tree


def dispatch(node):
    return any(n.type == 'match_block' and
               sum(c.type == 'match_arm' for c in n.named_children) >= 8 for n in walk(node))


def fingerprints(body):
    """Compare whole function bodies. Normalize local names separately for review."""
    identifiers = {}
    exact, similar = blake2b(digest_size=16), blake2b(digest_size=16)
    for node in walk(body):
        if node.child_count:
            continue
        value = node.text
        exact.update(value + b'\0')
        if node.type == 'identifier':
            value = b'$' + str(identifiers.setdefault(value, len(identifiers))).encode()
        similar.update(value + b'\0')
    return exact.digest(), similar.digest()


def inspect(item):
    path, role, compare = item
    data = path.read_bytes()
    tree = parse(data)
    issues, functions = [], []
    if tree.has_error:
        issues.append('Rust syntax could not be audited')
    if re.search(rb'\brustfmt\s*::\s*skip\b|\brustfmt_skip\b', data):
        issues.append('formatting exemption')
    if path.stem.endswith(('_h', '_ccp', '_cpp')):
        issues.append('use a name that describes the module')
    rows, definitions = set(), []
    for node in walk(tree):
        if not node.child_count:
            rows.update(range(node.start_point.row, node.end_point.row + 1))
        if node.type in DEFINITIONS:
            definitions.append(node)
    rows = sorted(rows)
    if len(rows) > LIMITS[role]:
        issues.append(f'{len(rows)} code lines exceeds {role} cap {LIMITS[role]}')
    for node in definitions:
        first, last = node.start_point.row, node.end_point.row
        count = bisect_right(rows, last) - bisect_left(rows, first)
        if count > 240:
            limit = 360 if dispatch(node) else 240
            if count > limit:
                issues.append(f'line {first + 1}: {node.type} has {count} code lines (limit {limit})')
        if compare and count >= 15 and node.type == 'function_item':
            body = node.child_by_field_name('body')
            if body and body.end_point.row - body.start_point.row >= 10:
                name = node.child_by_field_name('name').text.decode()
                functions.append((count, f'{path}:{first + 1} {name}', *fingerprints(body)))
    return issues, functions


def related(functions):
    matches = defaultdict(list)
    for count, where, exact, similar in functions:
        matches[similar].append((count, where, exact))
    groups = [group for group in matches.values() if len(group) >= 2]
    for group in sorted(groups, key=lambda g: -sum(x[0] for x in g[1:])):
        kind = 'identical tokens' if len({row[2] for row in group}) == 1 else 'similar identifiers'
        print(kind, *(f'  {where} ({n} lines)' for n, where, _ in group), sep='\n')
    print(f'{len(groups)} groups for review. Matching tokens do not prove equivalent behavior.')


def audit(paths, compare, all_paths):
    roles = json.loads(Path('notes/rust-module-roles.json').read_text())
    if set(roles) - set(map(str, all_paths)) or set(roles.values()) - LIMITS.keys():
        raise ValueError('module roles contain unknown files or roles')
    items = [(p, roles.get(str(p), 'implementation'), compare) for p in paths]
    errors, functions = [], []
    with ProcessPoolExecutor(max_workers=min(6, getattr(os, "process_cpu_count", os.cpu_count)() or 1)) as pool:
        for path, (issues, rows) in zip(paths, pool.map(inspect, items, chunksize=4)):
            errors.extend(f'{path}: {message}' for message in issues)
            functions.extend(rows)
    if compare:
        related(functions)
    else:
        for error in errors:
            print(error)
        print(f'Rust size audit: {len(paths)} files, {len(errors)} findings')
    return bool(errors) and not compare


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['fmt', 'format-check', 'sizes', 'duplicates', 'lint', 'check'])
    parser.add_argument('--files', nargs='+', type=Path, help='focus format-check or sizes on these files')
    args = parser.parse_args()
    action = args.action
    all_paths = sorted(Path('crates').rglob('*.rs'))
    if args.files and (action not in ('format-check', 'sizes') or set(args.files) - set(all_paths)):
        parser.error('select crate-relative Rust paths for format-check or sizes only')
    paths = sorted(set(args.files)) if args.files else all_paths
    if not paths or any(p.is_symlink() or not p.is_file() for p in paths):
        parser.error('expected regular Rust files under crates/')
    if action == 'fmt':
        subprocess.run([*FORMATTER, *paths], check=True)
    if action in ('check', 'format-check', 'fmt'):
        if subprocess.run([*FORMATTER, '--check', '--files-with-diff', *paths]).returncode:
            return 1
        print(f'Formatting passed for {len(paths)} files', flush=True)
    failed = False
    if action in ('sizes', 'duplicates', 'check'):
        failed = audit(paths, action == 'duplicates', all_paths)
    if action in ('check', 'lint'):
        status = subprocess.run(['cargo', 'clippy', '--workspace', '--all-targets', '--all-features',
                                 '--locked', '--', '-D', 'warnings']).returncode
        failed |= status != 0
    return int(failed)


if __name__ == '__main__':
    sys.exit(main())
