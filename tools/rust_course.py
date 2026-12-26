"""Audit the Rust handouts, independent course order and unit graph before export."""
from graphlib import TopologicalSorter
import hashlib
import json
from pathlib import Path
import re
import shutil

from features import BASELINE, ROOT, RUST_FEATURES, RUSTGM, rust_handout

SUITE = ROOT / 'validation/suite'
COURSE = SUITE / 'rust-course'
LESSONS = ROOT / 'assignments'
LINK = re.compile(r'\]\(([^)]+)\)')


def read(path):
    return json.loads(path.read_bytes())


def required(path, root):
    if not path.is_file() or not path.resolve().is_relative_to(root.resolve()):
        raise ValueError(f'Missing or out-of-tree file {path}')
    return path


def verify_hash(path, digest):
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError(f'Upstream input changed: {path}')


def check_links(path, root):
    for target in LINK.findall(path.read_text()):
        filename = target.partition('#')[0]
        if not filename or '://' in filename:
            continue
        dest = (path.parent / filename).resolve()
        if not dest.is_relative_to(root.resolve()) or not dest.exists():
            raise ValueError(f'Broken link in {path}: {target}')


def check_units(catalog, by_name):
    units = catalog['units']
    graph = {u['id']: u['depends_on'] for u in units}
    if len(units) != len(graph):
        raise ValueError('Duplicate Rust unit')
    for unit in units:
        if unit['owner'] not in by_name or set(unit['depends_on']) - graph.keys():
            raise ValueError(f"Unknown owner or prerequisite for {unit['id']}")
        if set(unit['requirements']) - catalog['requirements'].keys():
            raise ValueError(f"Unknown requirement for {unit['id']}")
    # Teaching order and the implementation graph are deliberately independent.
    tuple(TopologicalSorter(graph).static_order())


def check_cases(group, row, units):
    tests = group / 'tests'
    manifest = tests / 'manifest.json'
    if manifest.exists() != bool(row['cases']):
        raise ValueError(f'Unexpected or missing manifest for {group.name}')
    cases = read(manifest)['cases'] if row['cases'] else []
    paths = {c['path'] for c in cases}
    if len(cases) != row['cases'] or len(cases) != len(paths):
        raise ValueError(f'Missing or duplicate cases in {group.name}')
    members = set()
    for unit in units:
        descriptor = required(group / unit['manifest'], tests)
        if descriptor.name != 'suite.json':
            members.update(c['path'] for c in read(descriptor)['cases'])
    if members and members != paths:
        raise ValueError(f'Unit and lesson membership differ in {group.name}')
    for case in cases:
        name = case['path']
        if not name.startswith('tests/') or '..' in Path(name).parts:
            raise ValueError(f'Invalid case {name}')
        path = group / name
        for suffix in ('', '.ref', '.ref.stderr'):
            file = Path(str(path) + suffix)
            if not file.is_file():
                raise ValueError(f'Missing fixture {file}')
        status = Path(str(path) + '.ref.exit_status').read_bytes()
        if case['exit_status'] not in (0, 1) or status != f"{case['exit_status']}\n".encode():
            raise ValueError(f'Inconsistent status for {path}')
        aux = list(case.get('auxiliary', []))
        aux.extend(p['path'] for p in case.get('crates', []))
        native = case.get('native', {})
        aux.extend(native.get('providers', []))
        for other in [*aux, case.get('prelude'), native.get('driver')]:
            if other:
                required(group / other, tests)
    for p in tests.rglob('*'):
        if p.is_symlink():
            required(p, tests)
    if row['suite']:
        suite = read(tests / 'suite.json')
        if (suite['stage'], suite['kind']) != (row['origin'], row['suite']):
            raise ValueError(f'Wrong suite descriptor for {group.name}')
        for section in [suite, *suite.get('groups', [])]:
            for key in ('outcomes', 'oracles', 'configuration', 'lint_manifest'):
                if key in section:
                    read(required(group / section[key], group))
            if 'programs_dir' in section and not (group / section['programs_dir']).is_dir():
                raise ValueError(f'Missing programs for {group.name}')


def check_programs(rows, suite, listed):
    """Refuses a program over std that nothing runs.

    A lesson before `rust-std-bootstrap` has no std to run its own with, so the
    Cargo lesson's list names them.
    """
    for row in rows:
        if row['feature'] == 'rust-std-bootstrap':
            break
        for path in sorted((suite / row['feature'] / 'tests').glob('hosted-*.json')):
            name = f"{row['origin']}/tests/{path.name}"
            if name not in listed:
                raise ValueError(f'hosted/regressions.json does not list {name}')


def audit():
    catalog = read(COURSE / 'catalog.json')
    if catalog['revision'] != BASELINE['rustgm']['revision']:
        raise ValueError('Wrong RustGM revision')
    rows = catalog['lessons']
    # A lesson of our own has no number, and its descriptor names its feature.
    expected = [(name, f'pa{RUSTGM[name]}' if name in RUSTGM else name) for name in RUST_FEATURES]
    if [(r['feature'], r['origin']) for r in rows] != expected:
        raise ValueError('Course and Rust feature order disagree')
    check_units(catalog, RUST_FEATURES)
    origins = {r['origin']: r['feature'] for r in rows}
    for row in rows:
        name = row['feature']
        brief = LESSONS / rust_handout(name)
        check_links(brief, ROOT)
        group = SUITE / name
        for key in row['inputs']:
            if key not in ('tests', 'hosted', 'configuration.json') or not (group / key).exists():
                raise ValueError(f'Unknown or missing course material {name}/{key}')
        check_cases(group, row, [u for u in catalog['units'] if u['owner'] == name])
    check_programs(rows, SUITE,
                   read(SUITE / 'rust-cargo-builds/hosted/regressions.json')['fixtures'])
    for item in read(COURSE / 'sources.json')['files']:
        origin, relative = item['destination'].split('/', 1)
        verify_hash(SUITE / origins[origin] / relative, item['sha256'])
    for item in read(COURSE / 'reference/upstream.json')['files']:
        verify_hash(COURSE / 'reference' / item['path'], item['sha256'])
    reductions = COURSE / 'maintainer/reductions'
    for item in read(reductions / 'manifest.json'):
        verify_hash(required(reductions / item['input'], SUITE), item['sha256'])
    return catalog


def original_sources():
    """The course guide's section on the sources that the later lessons compile."""
    guide = (LESSONS / 'rustgm.md').read_text()
    section = guide[guide.index('## Original sources\n'):guide.index('## Reviewing changes\n')]
    section = section.replace('](../validation/suite/rust-course/', '](rust-course/')
    return section.replace('validation/suite/rust-course/', 'rust-course/').replace(
        'target/rust-suites', 'work').strip()


def course_index(rows):
    lines = ['# Rust compiler course', '',
             'Use Rust 1.98.0 for Linux x86-64. Set `RUST_COMPILER` to the absolute path of your '
             'compiler and `BIN_DIR` to the directory containing `urc`, `lowir` and `lowir2native`.',
             '', 'Run `make -C DIRECTORY test` from here. Use `test-manifest` to run just the '
             'manifest in a lesson with additional checks, and `test-hosted` for its programs over '
             'the original standard library. The last lesson builds your compiler with itself, '
             'so set `RUST_COMPILER_SOURCE` to its Cargo workspace. '
             'The original RustGM host tools and compiler are outside this export. '
             '[Get the original sources](#original-sources) before `rust-core-bootstrap`.',
             '', 'The [unit graph](rust-course/catalog.json) describes prerequisites and exit checks. '
             'The [Rust Reference](rust-course/reference/src/SUMMARY.md) is available offline. '
             'See [RustGM notices](licenses/rustgm/NOTICE) and [fixture origins](rust-course/sources.json).',
             '', '| Lesson | Manifest cases | Additional contracts |', '| --- | ---: | --- |']
    for row in rows:
        extra = row.get('additional_checks', []) or ([row['suite']] if row['suite'] else [])
        label = f"{row['directory']} · {row['title']}"
        lines.append(f"| [{label}]({row['directory']}/README.md) | {row['cases'] or '—'} | "
                     f"{', '.join(extra) or '—'} |")
    return '\n'.join([*lines, '', original_sources()]) + '\n'


def export_text(row, directories):
    text = (LESSONS / rust_handout(row['feature'])).read_text()
    text = text.replace('../rustgm.md#running-tests', '../README.md')
    text = text.replace('../rustgm.md', '../README.md')
    text = text.replace(' For an independent exercise with a supplied driver, see the [lexer starter](README.md).', '')
    text = text.replace('../../validation/suite/host-objects/tests/lowir-library/client.c',
                        '../rust-course/lowir-client.c')
    text = text.replace('../../validation/suite/rust-course/', '../rust-course/')
    text = text.replace('target/rust-suites', 'work')
    for name, folder in directories.items():
        text = text.replace(f'../{rust_handout(name)}', f'../{folder}/README.md')
        text = text.replace(f'../../validation/suite/{name}/', f'../{folder}/')
        text = text.replace(f'validation/suite/{name}/', f'{folder}/')
        text = text.replace(f'make validation FEATURES={name}', f'make -C {folder} test')
        text = text.replace(f'make -C validation/suite/{name} ', f'make -C {folder} ')
    return text


def export(course, destination):
    if course != 'rustgm':
        raise ValueError('Use --course rustgm for the full Rust handouts and fixtures')
    catalog = audit()
    rows = catalog['lessons']
    directories = {}
    for number, row in enumerate(rows, 1):
        name = row['feature']
        row['directory'] = directories[name] = f'{number:02}-{name}'
        row['handout'] = 'README.md'
    index = course_index(rows)
    if destination is None:
        return index
    if destination.resolve().is_relative_to(SUITE.resolve()):
        raise ValueError('Export outside the test suite')
    destination.mkdir(parents=True)
    (destination / 'README.md').write_text(index)
    for file in ('LICENSE', 'NOTICE', 'rust-toolchain.toml'):
        shutil.copyfile(ROOT / file, destination / file)
    shutil.copytree(SUITE / 'third_party/rustgm', destination / 'licenses/rustgm')
    shared = destination / 'rust-course'
    shutil.copytree(COURSE, shared, ignore=shutil.ignore_patterns('maintainer', '__pycache__', '*.pyc'))
    shutil.copyfile(SUITE / 'host-objects/tests/lowir-library/client.c', shared / 'lowir-client.c')
    (shared / 'catalog.json').write_text(json.dumps(catalog, indent=2, ensure_ascii=False) + '\n')
    for row in rows:
        folder = destination / row['directory']
        source = SUITE / row['feature']
        folder.mkdir()
        (folder / 'README.md').write_text(export_text(row, directories))
        for key in [*row['inputs'], 'Makefile']:
            if (source / key).is_dir():
                shutil.copytree(source / key, folder / key, symlinks=True)
            else:
                shutil.copyfile(source / key, folder / key)
        if row['feature'] == 'rust-tokens':
            for key in ('test.pl', 'provenance.json'):
                shutil.copyfile(source / key, folder / key)
    for folder in [*directories.values(), '.']:
        check_links(destination / folder / 'README.md', destination)


if __name__ == '__main__':
    course = audit()
    lessons = course['lessons']
    print(f"{len(lessons)} lessons, {sum(r['cases'] for r in lessons)} manifest cases, "
          f"{sum(bool(r['suite']) for r in lessons)} suite descriptors, {len(course['units'])} units")
