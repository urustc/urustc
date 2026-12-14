#!/usr/bin/env python3
"""Report where `unsafe` is written and check that it stays inside the unsafe crates.

The exact ledger (notes/unsafe.json) counts unsafe fns, blocks and impls.
The source census also counts unsafe attributes
(`#[unsafe(no_mangle)]`, `#[unsafe(link_section = ...)]`), which the
`unsafe_code` lint rejects too. This script counts every `unsafe` keyword in
the Rust sources, with comments, strings and character literals removed.

It also lists the macros an unsafe crate exports whose bodies contain
`unsafe`: rustc's `unsafe_code` lint does not look inside the expansion of a
macro defined in another crate, so such a macro moves unsafe code into a
crate that forbids it without any diagnostic.

usage: tools/unsafe_boundary.py [--json] [--files] [--check]

  --files   list every file outside the unsafe crates that contains unsafe
  --check   exit 1 if any code outside the unsafe crates contains
            unsafe, or if an unsafe crate exports an unsafe-expanding macro
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

from boundaries import UNSAFE

ROOT = Path(__file__).resolve().parents[1]

# Crates that may contain unsafe code, by source directory.
UNSAFE_CRATES = {
    f"crates/{name.removeprefix('urc-')}/": name for name in sorted(UNSAFE)
}
OTHER_SCOPES = (('crates/', 'safe crates'), ('tools/', 'tools'))
PRODUCTION = ('safe crates',)


def scope_of(relative):
    for prefix, name in UNSAFE_CRATES.items():
        if relative.startswith(prefix):
            return name
    for prefix, name in OTHER_SCOPES:
        if relative.startswith(prefix):
            return name
    return None


RAW_STRING = re.compile(r'(?:br|cr|r)(#*)"')
CHARACTER = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'\n])'")


def strip(text):
    """Replace comments, string literals and character literals with spaces.

    Newlines are kept so that offsets map to the same lines.
    """
    out = []
    i, n = 0, len(text)

    def blank(segment):
        out.append(''.join(c if c == '\n' else ' ' for c in segment))

    while i < n:
        c = text[i]
        if text.startswith('//', i):
            j = text.find('\n', i)
            j = n if j < 0 else j
            blank(text[i:j])
            i = j
        elif text.startswith('/*', i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith('/*', j):
                    depth, j = depth + 1, j + 2
                elif text.startswith('*/', j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            blank(text[i:j])
            i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == '\\' else 1
            blank(text[i:j + 1])
            i = j + 1
        elif c in 'rbc' and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == '_')):
            # Raw, byte and C string prefixes: r"", r#""#, b"", br#""#, c"", cr"".
            match = RAW_STRING.match(text, i)
            if match:
                closing = '"' + match.group(1)
                j = text.find(closing, match.end())
                j = n if j < 0 else j + len(closing)
                blank(text[i:j])
                i = j
                continue
            if c in 'bc' and i + 1 < n and text[i + 1] == '"':
                out.append(c)
                i += 1
                continue
            if c == 'b' and i + 1 < n and text[i + 1] == "'":
                out.append(' ')
                i += 1
                continue
            out.append(c)
            i += 1
        elif c == "'":
            # A character literal, or a lifetime / loop label.
            match = CHARACTER.match(text, i)
            if match:
                blank(match.group(0))
                i = match.end()
            else:
                out.append(c)
                i += 1
        else:
            out.append(c)
            i += 1
    return ''.join(out)


# `r#unsafe` is a raw identifier (a member the C++ names `unsafe`), not the keyword.
UNSAFE = re.compile(r'(?<!r#)\bunsafe\b')
KINDS = (
    ('attribute', re.compile(r'(?<!r#)\bunsafe\s*\(')),
    ('impl', re.compile(r'(?<!r#)\bunsafe\s+impl\b')),
    ('trait', re.compile(r'(?<!r#)\bunsafe\s+trait\b')),
    ('fn', re.compile(r'(?<!r#)\bunsafe\s+(?:extern\s+)?fn\b')),
    ('extern block', re.compile(r'(?<!r#)\bunsafe\s+extern\s*\{')),
    ('block', re.compile(r'(?<!r#)\bunsafe\s*\{')),
)
MACRO = re.compile(r'macro_rules\s*!\s*(\w+)\s*[\{\(\[]')


def classify(stripped_keeping_strings):
    counts = defaultdict(int)
    total = len(UNSAFE.findall(stripped_keeping_strings))
    seen = 0
    for name, pattern in KINDS:
        found = len(pattern.findall(stripped_keeping_strings))
        counts[name] = found
        seen += found
    counts['other'] = max(total - seen, 0)
    counts['total'] = total
    return counts


def macro_bodies(stripped):
    """Yield (name, exported, body) for each macro_rules! definition."""
    for match in MACRO.finditer(stripped):
        opener = stripped[match.end() - 1]
        closer = {'{': '}', '(': ')', '[': ']'}[opener]
        depth, j = 1, match.end()
        while j < len(stripped) and depth:
            if stripped[j] == opener:
                depth += 1
            elif stripped[j] == closer:
                depth -= 1
            j += 1
        start = max(stripped.rfind(';', 0, match.start()), stripped.rfind('}', 0, match.start()))
        head = stripped[start + 1:match.start()]
        # The attributes directly above the definition.
        attributes = re.findall(r'#\s*\[[^\]]*\]', head)
        exported = any('macro_export' in attribute for attribute in attributes)
        yield match.group(1), exported, stripped[match.end():j]


def sources():
    for base in ('crates', 'tools'):
        for path in sorted((ROOT / base).rglob('*.rs')):
            relative = path.relative_to(ROOT).as_posix()
            if '/target/' in relative or '/obj/' in relative:
                continue
            yield relative, path
        for path in sorted((ROOT / base).rglob('*.rs.inc')):
            yield path.relative_to(ROOT).as_posix(), path


def survey():
    scopes = defaultdict(lambda: defaultdict(int))
    outside = []
    macros = []
    for relative, path in sources():
        scope = scope_of(relative)
        if scope is None:
            continue
        text = path.read_text(errors='replace')
        if 'unsafe' not in text:
            scopes[scope]['all files'] += 1
            continue
        stripped = strip(text)
        counts = classify(stripped)
        scopes[scope]['all files'] += 1
        if counts['total']:
            scopes[scope]['files'] += 1
            for name, value in counts.items():
                scopes[scope][name] += value
            if scope not in UNSAFE_CRATES.values():
                outside.append((relative, scope, counts['total']))
        if scope in UNSAFE_CRATES.values():
            # A macro is reachable from another crate if it is exported by
            # attribute or re-exported by a `pub use` of its name.
            for name, exported, body in macro_bodies(stripped):
                tokens = len(UNSAFE.findall(body))
                if not tokens:
                    continue
                reexported = re.search(r'\bpub\s+use\s+[^;]*\b' + re.escape(name) + r'\b', stripped)
                if exported or reexported:
                    macros.append((relative, name, tokens))
    expected = set(UNSAFE_CRATES.values()) | {'safe crates'}
    if expected - scopes.keys():
        raise ValueError('missing source scopes: ' + ', '.join(sorted(expected - scopes.keys())))
    return scopes, outside, macros


def main():
    arguments = set(sys.argv[1:])
    unknown = arguments - {'--json', '--files', '--check'}
    if unknown:
        sys.exit(f'unknown argument: {" ".join(sorted(unknown))}\n{__doc__}')
    scopes, outside, macros = survey()
    production = [entry for entry in outside if entry[1] in PRODUCTION]
    if '--json' in arguments:
        print(json.dumps({
            'scopes': {name: dict(values) for name, values in scopes.items()},
            'outside': [dict(file=f, scope=s, tokens=t) for f, s, t in outside],
            'exported_unsafe_macros': [dict(file=f, macro=m, tokens=t) for f, m, t in macros],
        }, indent=1))
    else:
        kinds = ['total', 'block', 'fn', 'impl', 'trait', 'attribute', 'extern block', 'other']
        print(f'{"scope":<22}{"files":>7}' + ''.join(f'{kind:>14}' for kind in kinds))
        order = list(UNSAFE_CRATES.values()) + list(dict.fromkeys(name for _, name in OTHER_SCOPES))
        for name in order:
            if name not in scopes:
                continue
            row = scopes[name]
            print(f'{name:<22}{row["files"]:>7}' + ''.join(f'{row[kind]:>14}' for kind in kinds))
        print()
        print(f'production outside the unsafe crates: {sum(t for _, _, t in production)} '
              f'unsafe tokens in {len(production)} files')
        rest = [entry for entry in outside if entry[1] not in PRODUCTION]
        print(f'tests, examples and probes:           {sum(t for _, _, t in rest)} '
              f'unsafe tokens in {len(rest)} files')
        print(f'unsafe-expanding macros exported by an unsafe crate: {len(macros)}')
        for relative, name, tokens in macros:
            print(f'  {relative}: {name}! ({tokens} unsafe tokens in its body)')
        if '--files' in arguments:
            print()
            for relative, scope, tokens in sorted(outside, key=lambda entry: (entry[1] not in PRODUCTION, -entry[2])):
                print(f'{tokens:6d}  {relative}')
    if '--check' in arguments and (outside or macros):
        sys.exit(1)


if __name__ == '__main__':
    main()
