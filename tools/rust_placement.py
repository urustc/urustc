#!/usr/bin/env python3
"""Check that the tests of each Rust lesson use nothing that a later lesson teaches.

The course order and the inspection modes come from the catalog. Declared features, crates and native providers and the
instructions of a reference output prove what a case needs, and `--fail-on-early` fails on those. The units that a case
selects admit the lessons they depend on. Syntax alone is reported for review: a rejected program may name a construct that
it never reaches, and a hosted program runs with the finished standard library. `placement.json` records why a reviewed test
stays where it is.

Adapted from RustGM's assignment placement audit to the named lessons.
"""
import argparse
from collections import Counter
from dataclasses import asdict, dataclass
from functools import cache
import json
import re
import sys

from features import ROOT, RUST_FEATURES, RUSTGM
from quality import parse

SUITE = ROOT / 'validation/suite'
REVIEWS = SUITE / 'rust-course/maintainer/placement.json'
NAMED = {f'pa{number}': name for name, number in RUSTGM.items()}
LOWIR = frozenset({'--emit-lowir'})
EXPANDED = frozenset({'--emit-expanded', '--emit-expanded-crate'})
UNTYPED = frozenset({'--emit-tokens', '--emit-literals', '--emit-token-trees', '--emit-ast', '--emit-crate-ast',
                     '--emit-names'})
OPAQUE = {'ERROR', 'token_tree', 'token_tree_pattern'}
CALLABLE = {b'Fn', b'FnMut', b'FnOnce'}
# Constructs by syntax node: the feature, the lesson that teaches it and whether it is only lowered there. The types of an
# earlier lesson may already need a construct whose LowIR a later one emits.
SYNTAX = {
    'macro_definition': ('macro matching and expansion', 'rust-macro-matching', False),
    'closure_expression': ('closure lowering', 'rust-closures', True),
    'abstract_type': ('impl Trait', 'rust-generic-bounds', False),
    'union_item': ('union semantics', 'rust-unsafe-semantics', False),
    'try_expression': ('Try protocol', 'rust-language-hooks', True),
    'variadic_parameter': ('C variadics', 'rust-ffi', False),
    'async_block': ('async lowering', 'rust-async-lowering', True),
    'await_expression': ('async lowering', 'rust-async-lowering', True),
}
ASYNC_FUNCTION = SYNTAX['async_block']
CALLABLE_BOUND = ('callable trait bounds', 'rust-closures', False)
INDEX_IMPL = ('overloaded indexing', 'rust-language-hooks', False)
# Names that only occur in hosted programs.
HOSTED = (
    (re.compile(rb'\bcatch_unwind\b|\bresume_unwind\b|\bpanic_any\b'), 'unwinding', 'rust-panic-unwinding'),
    (re.compile(rb'\b(?:global_|naked_)?asm!'), 'inline assembly', 'rust-target-features'),
    (re.compile(rb'#\s*\[\s*proc_macro'), 'procedural macros', 'rust-derive-and-attributes'),
)
INSTRUCTIONS = (
    (re.compile(rb'^    (?:%\w+ = )?atomic_(?:load|store|exchange|add_fetch|compare_exchange|fence)\b', re.M),
     'atomic operations', 'rust-intrinsics-and-atomics'),
    (re.compile(rb'^    (?:%\w+ = )?va_(?:start|arg|copy|end)\b', re.M), 'C variadics', 'rust-ffi'),
    (re.compile(rb'^assembly @asm\d+ (?:intel|att)\b[^}]*^  (?:text |use )', re.M), 'inline assembly',
     'rust-target-features'),
)


@dataclass(frozen=True, order=True)
class Evidence:
    """One reason why a test needs a lesson."""
    lesson: str
    feature: str
    kind: str
    path: str
    line: int | None = None


def nodes(root):
    """Walks a syntax tree without the parts that a macro still has to give a meaning."""
    pending = [root]
    while pending:
        node = pending.pop()
        if node.type not in OPAQUE:
            yield node
            pending.extend(reversed(node.named_children))


def construct(node):
    """The construct of `SYNTAX` that a node is, if any."""
    if node.type == 'function_modifiers':
        return ASYNC_FUNCTION if any(child.type == 'async' for child in node.children) else None
    if node.type == 'impl_item':
        trait = node.child_by_field_name('trait')
        if trait is not None and trait.type == 'generic_type':
            trait = trait.child_by_field_name('type')
        name = b'' if trait is None else b''.join(trait.text.split())
        return INDEX_IMPL if re.fullmatch(rb'(?:::)?(?:core|std)::ops::Index(?:Mut)?', name) else None
    if node.type == 'function_type':
        # A function pointer has no trait, even with a binder.
        trait = node.child_by_field_name('trait')
        name = trait and (trait.child_by_field_name('name') or trait)
        return CALLABLE_BOUND if name and name.text in CALLABLE else None
    return SYNTAX.get(node.type)


@cache
def constructs(path):
    """The constructs that a source file contains, each with its first line."""
    found = {}
    for node in nodes(parse(path.read_bytes())):
        rule = construct(node)
        if rule and not node.has_error:
            found.setdefault((rule, node.type), node.start_point.row + 1)
    return found


def shown(path):
    return path.relative_to(SUITE).as_posix()


def read(path):
    return json.loads(path.read_bytes())


def related(case):
    """The other source files that a case names."""
    native = case.get('native', {})
    return [*case.get('auxiliary', []), *(each['path'] for each in case.get('crates', [])),
            *filter(None, (case.get('prelude'), native.get('driver')))]


def required(case, mode, owner, manifest):
    """What a case declares."""
    yield Evidence(owner, mode, 'mode', manifest)
    for feature in case.get('features', []):
        origin, _, _ = feature.partition('.')
        if origin in NAMED:
            yield Evidence(NAMED[origin], feature, 'manifest', manifest)
    if case.get('crates'):
        yield Evidence('rust-crate-metadata', 'separate crate inputs', 'manifest', manifest)
    if case.get('native', {}).get('providers'):
        yield Evidence('rust-ffi', 'native C providers', 'manifest', manifest)


def case_evidence(group, case, mode, owner):
    """Everything that shows what a case of a manifest needs."""
    yield from required(case, mode, owner, f'{group.name}/tests/manifest.json')
    if mode in UNTYPED:
        return
    for name in dict.fromkeys([case['path'], *related(case)]):
        path = group / name
        if path.suffix != '.rs':
            continue
        for ((feature, lesson, lowered), kind), line in constructs(path).items():
            # In the 2015 edition a field may be called `await`.
            if kind == 'await_expression' and case.get('edition') == '2015':
                continue
            if feature.startswith('macro ') or mode not in EXPANDED and (not lowered or mode in LOWIR):
                yield Evidence(lesson, feature, 'source', shown(path), line)
    if case['exit_status'] == 0 and mode in LOWIR:
        path = group / (case['path'] + '.ref')
        text = path.read_bytes()
        for pattern, feature, lesson in INSTRUCTIONS:
            if found := pattern.search(text):
                yield Evidence(lesson, feature, 'reference', shown(path), text.count(b'\n', 0, found.start()) + 1)


def hosted_evidence(group, descriptor):
    """What the sources of a hosted program contain."""
    program = read(descriptor)
    names = [program.get('source'), *(each.get('source', each.get('path')) for each in program.get('crates', []))]
    if program.get('panic_strategy') == 'unwind':
        yield Evidence('rust-panic-unwinding', 'unwinding', 'source', shown(descriptor))
    for path in (group / 'tests' / name for name in names if name):
        if path.suffix != '.rs' or not path.is_file():
            continue
        for ((feature, lesson, _), _), line in constructs(path).items():
            yield Evidence(lesson, feature, 'source', shown(path), line)
        text = path.read_bytes()
        for pattern, feature, lesson in HOSTED:
            if found := pattern.search(text):
                yield Evidence(lesson, feature, 'source', shown(path), text.count(b'\n', 0, found.start()) + 1)


def prerequisites(units, selected):
    """The lessons that own the units a case selects and what those units depend on."""
    graph = {unit['id']: unit for unit in units}
    found, pending = set(), list(selected)
    while pending:
        unit = pending.pop()
        if unit not in found:
            found.add(unit)
            pending.extend(graph[unit]['depends_on'])
    return {graph[unit]['owner'] for unit in found}


def judge(lesson, path, evidence, reviews, admitted=()):
    """The result for one test: the evidence for later lessons, by how certain it is."""
    later = sorted((item for item in set(evidence)
                    if RUST_FEATURES[item.lesson] > RUST_FEATURES[lesson] and item.lesson not in admitted),
                   key=lambda item: (-RUST_FEATURES[item.lesson], item))
    if any(item.kind != 'source' for item in later):
        status = 'early'
    elif later:
        status = 'reviewed' if path in reviews else 'review'
    else:
        status = 'placed'
    return {'path': path, 'status': status, 'evidence': [asdict(item) for item in later]}


def audit(lessons, hosted):
    """The results of every test of the chosen lessons."""
    catalog = read(SUITE / 'rust-course/catalog.json')
    owners = {}
    for lesson in catalog['lessons']:
        for mode in (lesson['mode'], *lesson.get('additional_modes', [])):
            owners.setdefault(mode, lesson['feature'])
    reviews = read(REVIEWS)
    results = []
    for lesson in lessons:
        group = SUITE / lesson
        manifest = group / 'tests/manifest.json'
        if manifest.exists():
            data = read(manifest)
            for case in data['cases']:
                mode = case.get('mode', data['mode'])
                evidence = case_evidence(group, case, mode, owners[mode])
                admitted = prerequisites(catalog['units'], case.get('work_units', []))
                results.append(judge(lesson, f"{lesson}/{case['path']}", evidence, reviews, admitted))
        for descriptor in sorted(group.glob('tests/hosted-*.json')) if hosted else ():
            results.append(judge(lesson, shown(descriptor), hosted_evidence(group, descriptor), reviews))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('lesson', nargs='*', help='default: every lesson')
    parser.add_argument('--hosted', action='store_true', help='include the hosted programs')
    parser.add_argument('--quiet', action='store_true', help='print the cases that fail and the counts')
    parser.add_argument('--fail-on-early', action='store_true', help='exit 1 if a case is proved to be too early')
    options = parser.parse_args()
    if unknown := set(options.lesson) - set(RUST_FEATURES):
        parser.error(f"unknown lessons: {', '.join(sorted(unknown))}")
    results = audit(options.lesson or sorted(RUST_FEATURES, key=RUST_FEATURES.get), options.hosted)
    for result in results:
        if result['status'] == 'early' or result['status'] == 'review' and not options.quiet:
            first, *more = result['evidence']
            place = first['path'] + (f":{first['line']}" if first['line'] else '')
            rest = f' and {len(more)} more' if more else ''
            print(f"{result['status']:7}{result['path']}: {first['feature']} of {first['lesson']} in {place}{rest}")
    counts = Counter(result['status'] for result in results)
    print(f"{len(results)} tests, {counts['early']} early, {counts['review']} to review, {counts['reviewed']} reviewed")
    return int(options.fail_on_early and counts['early'] > 0)


if __name__ == '__main__':
    sys.exit(main())
