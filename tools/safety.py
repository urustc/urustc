#!/usr/bin/env python3
"""Verify the exact unsafe reviews for the three boundary packages."""
from collections import Counter
from hashlib import sha256
import json
import re
from pathlib import Path
import sys

from boundaries import UNSAFE
from quality import parse, walk


def sites(data):
    """Keep the literal audit's syntax kinds and offset-sensitive source hashes."""
    root = parse(data)
    if root.has_error:
        raise ValueError('cannot audit invalid Rust')
    for node in walk(root):
        # Macro bodies are token trees. Review each entire definition that
        # emits unsafe code, including the arguments it forwards to asm!.
        unsafe_macro = node.type == 'macro_definition' and any(
            token.type == 'unsafe' for token in walk(node))
        if unsafe_macro or node.type in ('unsafe_block', 'foreign_mod_item') or (
                node.type in ('function_modifiers', 'impl_item', 'trait_item') and
                node.text.lstrip().startswith(b'unsafe')):
            start = node.start_byte
            if node.type == 'foreign_mod_item':
                # The size check's Rust 2024 compatibility pass blanks this keyword.
                qualifier = re.search(rb'\bunsafe\s+$', data[:start])
                if qualifier:
                    start = qualifier.start()
            key = sha256(str(start).encode() + b'\0' + data[start:node.end_byte]).hexdigest()
            yield node, key


def files():
    for package in sorted(UNSAFE):
        yield from sorted((Path('crates') / package.removeprefix('urc-')).rglob('*.rs'))


def check(entries):
    counts = Counter((item['file'], item['line'], item['kind'], item['sha256']) for item in entries)
    for item in entries:
        if not all(isinstance(item.get(k), str) and len(item[k].split()) >= 4
                   for k in ('reason', 'invariants', 'validation')) or not item.get('source'):
            yield f"{item['file']}: incomplete safety review"
    for path in files():
        for node, key in sites(path.read_bytes()):
            identity = str(path), node.start_point.row + 1, node.type, key
            if not counts[identity]:
                yield f'{path}:{node.start_point.row + 1}: missing review for {node.type}'
            else:
                counts[identity] -= 1
    for (path, line, kind, key), count in counts.items():
        if count:
            yield f'{path}:{line}: stale or duplicate review {key}'


def main():
    entries = json.loads(Path('notes/unsafe.json').read_text())['entries']
    errors = list(check(entries))
    for error in errors:
        print(error, file=sys.stderr)
    print(f'{len(entries)} unsafe reviews, {len(errors)} findings')
    return int(bool(errors))


if __name__ == '__main__':
    sys.exit(main())
