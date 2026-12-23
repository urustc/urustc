#!/usr/bin/env python3
"""Check Rust course observations with the student's compiler and the urustc tools."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from tempfile import TemporaryDirectory

from installed import Failure, work_folder
from native import observe, run, unwind
import suites

HERE = Path(__file__).resolve().parent
# These handouts explicitly grade the structure of the serialized program.
TEXT = {'rust-procedural-lowering', 'rust-aggregate-layout', 'rust-drop', 'rust-generics'}
WORK = re.compile(rb'(?m)^(match [^\n]* work=|eof [^\n]* coverage-work=)([0-9]+)(?=[ \n]|$)')


def environment(base, spec):
    env = base.copy()
    for key, value in spec.get('environment', {}).items():
        if value is None:
            env.pop(key, None)
        else:
            env[key] = value
    return env


def identity(info, is_lib, source):
    args = ['--crate-name', info['crate_name'], '--crate-disambiguator', info['disambiguator']]
    if is_lib:
        args.insert(0, '--crate-type=lib')
    if source:
        args[:0] = ['--source-core', f"{info['crate_name']}@{info['disambiguator']}"]
    return args


def externs(item, packages, files):
    args = []
    pending = list(item['externs'].values())
    for alias, name in item['externs'].items():
        args.extend(['--extern', f'{alias}={files[name]}'])
    reached = set()
    while pending:
        name = pending.pop()
        if name not in reached:
            reached.add(name)
            pending.extend(packages[name]['externs'].values())
    for name in files:
        if name in reached and name not in item['externs'].values():
            args.extend(['--dependency-metadata', files[name]])
    return args


def invalid_metadata(path, control):
    # These negative tests supply an unsupported version or foreign trait owner.
    data = bytearray(path.read_bytes())
    if control['kind'] == 'corrupt_version' and len(data) >= 15:
        data[13:15] = bytes([255, 255])
    elif control['kind'] == 'foreign_role':
        word = control['spelling'].encode()
        field = bytes([control['tag']]) + len(word).to_bytes(4, 'little') + word + bytes(4)
        if data.count(field) != 1:
            raise ValueError('expected exactly one local trait owner')
        data = data.replace(field, field[:-4] + (1).to_bytes(4, 'little'))
    else:
        raise ValueError('unsupported metadata control')
    path.write_bytes(data)


def crates(app, case, stage, cwd, folder, env):
    providers = {p['name']: p for p in case['crates']}
    files, units = {}, []
    for name, package in providers.items():
        idx = len(files)
        meta = folder / f'dep{idx}.rgm'
        args = [app, '--emit-lowir', '--edition=' + package.get('edition', '2024')]
        args += identity(package, True, package.get('source_core'))
        if 'source_profile' in package:
            args += ['--source-profile', package['source_profile']]
        if 'cap_lints' in package:
            args.append('--cap-lints=' + package['cap_lints'])
        for feature in package.get('features', []):
            args += ['--cfg', f'feature="{feature}"']
        for cfg in package.get('cfgs', []):
            args += ['--cfg', cfg]
        args += externs(package, providers, files)
        args += ['--metadata-output', meta, stage / package['path']]
        result = run(args, cwd, environment(env, package))
        if result.stderr or not meta.is_file():
            raise ValueError(f'{name} failed to publish clean metadata: {result.stderr[:180]!r}')
        files[name] = meta
        units.append(folder / f'dep{idx}.lowir')
        units[-1].write_bytes(result.stdout)
    if 'forge' in case:
        control = case['forge']
        invalid_metadata(files[control['provider']], control)
    flags = externs(case, providers, files)
    if 'source_client' in case:
        provider = providers[case['source_client']]
        crate = provider['crate_name']
        tag = provider['disambiguator'] + ('_mismatch' if case.get('source_client_mismatch') else '')
        flags += ['--source-client', f'{crate}@{tag}']
        if 'library' not in case:
            flags += ['--crate-name', 'consumer' if crate == 'client' else 'client',
                      '--crate-disambiguator', provider['disambiguator'] + '_client']
    return flags, units


def arguments(app, case, mode, stage, cwd, folder, env):
    """The command and input of `case`, with the LowIR of the crates it uses."""
    args = [app, mode, '--edition=' + case.get('edition', '2024'), *case.get('args', [])]
    if 'cap_lints' in case:
        args.extend(['--cap-lints', case['cap_lints']])
    if 'overflow_checks' in case:
        args.append('--overflow-checks=' + ('yes' if case['overflow_checks'] else 'no'))
    if case.get('object_view'):
        args.append('--object-view')
    if 'library' in case:
        lib = mode == '--emit-lowir' and not case.get('object_unit') and not case.get('source_program')
        args += identity(case['library'], lib, case.get('source_program') or case.get('source_provider'))
    if 'panic_strategy' in case:
        args.append('--panic=' + case['panic_strategy'])
    units = []
    if 'crates' in case:
        flags, units = crates(app, case, stage, cwd, folder, env)
        args.extend(flags)
    metadata = folder / 'provider.rgm'
    if 'source_profile' in case:
        args += ['--source-profile', case['source_profile'], '--metadata-output', metadata]
    path = stage / case['path']
    data = b''
    if case.get('input') == 'file':
        args.append(path)
    else:
        if 'prelude' in case:
            data = (cwd / stage / case['prelude']).read_bytes()
        data += (cwd / path).read_bytes()
    return args, data, units


def compile_case(app, case, mode, stage, cwd, folder, env):
    args, data, units = arguments(app, case, mode, stage, cwd, folder, env)
    result = run(args, cwd, env, data, allow=(0, 1))
    if result.returncode and (folder / 'provider.rgm').exists():
        raise ValueError('rejected program published metadata')
    return result, units


def pattern(data):
    counters = list(WORK.finditer(data))
    if not counters or not counters[-1][1].startswith(b'eof '):
        raise ValueError('missing coverage-work counter')
    total = int(counters[-1][2])
    if any(not row[1].startswith(b'match ') for row in counters[:-1]) or sum(
            int(row[2]) for row in counters[:-1]) != total:
        raise ValueError('inconsistent coverage work')
    return WORK.sub(rb'\g<1>0', data), total


def compare(case, mode, result, source, native):
    status = int(Path(str(source) + '.ref.exit_status').read_bytes())
    if result.returncode != case['exit_status'] or result.returncode != status:
        raise ValueError(f'expected exit {status}, got {result.returncode}: {result.stderr[:140]!r}')
    if result.stderr != Path(str(source) + '.ref.stderr').read_bytes():
        raise ValueError(f'diagnostic differs: {result.stderr[:140]!r}')
    if native:
        if not result.stdout.strip():
            raise ValueError('empty LowIR')
        return
    expected = Path(str(source) + '.ref').read_bytes()
    actual = result.stdout
    if mode == '--emit-patterns' and not status:
        expected, limit = pattern(expected)
        actual, work = pattern(actual)
        if max(work, limit) > case.get('max_coverage_work', limit):
            raise ValueError('coverage work exceeds limit')
    if actual != expected:
        at = next((i for i, (x, y) in enumerate(zip(expected, actual)) if x != y),
                  min(len(actual), len(expected)))
        raise ValueError(f'stdout differs at byte {at}')


def attempt(name, check):
    """Runs one check: what it returned or `held`, or `failed` with its failure reported."""
    try:
        return check() or 'held'
    except (Failure, OSError, ValueError, subprocess.SubprocessError, KeyError) as error:
        print(f'{name}: {error}', file=sys.stderr)
        return 'failed'


def grade(group, lesson, args):
    """Checks the cases of a lesson's manifest."""
    data = json.loads((group / 'tests/manifest.json').read_bytes())
    cases = [c for c in data['cases'] if not args.case or c['path'] == args.case]
    if not cases:
        return 0, 0
    with TemporaryDirectory(prefix='urc-course-') as temp:
        cwd = Path(temp)
        stage = Path(lesson['origin'])
        # File names and include paths are observable in several contracts.
        (cwd / stage).symlink_to(group, target_is_directory=True)

        def execution(case, mode):
            if mode != '--emit-lowir' or case['exit_status'] != 0:
                return None
            if 'unwind_execution' in case:
                return 'unwind'
            execute = 'native' in case and case['native'].get('kind', 'execute') == 'execute'
            exact = args.exact or lesson['feature'] in TEXT
            return 'native' if execute and not exact else None

        def check(case, mode, kind):
            env = environment(os.environ, case)
            with TemporaryDirectory(dir=cwd) as work:
                folder = Path(work)
                result, units = compile_case(args.compiler, case, mode, stage, cwd, folder, env)
                compare(case, mode, result, group / case['path'], kind == 'native')
                if kind == 'native':
                    observe(args.bin_dir, group, case['native'], result.stdout, units, folder, env)
                elif kind:
                    unwind(args.bin_dir, group, case, result.stdout, folder, env)
            return kind or 'text'

        def outcome(case):
            mode = case.get('mode', data['mode'])
            kind = execution(case, mode)
            name = f"{lesson['feature']} {case['path']}"
            return attempt(name, lambda: check(case, mode, kind))

        with ThreadPoolExecutor(max_workers=args.jobs) as pool:
            outcomes = list(pool.map(outcome, cases))
    passed = len(cases) - outcomes.count('failed')
    text = outcomes.count('text')
    print(f"{lesson['feature']}: {passed}/{len(cases)} passed ({text} text, {passed - text} native)",
          flush=True)
    return len(cases), len(cases) - passed


def grade_suites(group, lesson, args, groups):
    """Checks what a lesson has beside its manifest, with an installed compiler."""
    work = work_folder()
    work.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix='run-', dir=work))
    try:
        found = suites.checks(suites.Lesson(args.compiler, args.bin_dir, group, root, args.jobs), groups)
        found = [(name, check) for name, check in found if not args.case or name == args.case]

        def outcome(item):
            name, check = item
            folder = Path(tempfile.mkdtemp(dir=root))
            held = attempt(f"{lesson['feature']} {name}", lambda: check(folder))
            shutil.rmtree(folder)
            return held

        with ThreadPoolExecutor(max_workers=args.jobs) as pool:
            outcomes = list(pool.map(outcome, found))
    finally:
        shutil.rmtree(root)
    failed = outcomes.count('failed')
    if found:
        # A program that needs more than this processor has is only compiled.
        only = outcomes.count('compiled')
        print(f"{lesson['feature']}: {len(found) - failed}/{len(found)} installed checks passed"
              + (f' ({only} compiled only)' if only else ''), flush=True)
    return len(found), failed


def arguments_of_command():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    parser.add_argument('--bin-dir', type=Path)
    parser.add_argument('--case')
    parser.add_argument('--jobs', type=int, default=4)
    parser.add_argument('--manifest-only', action='store_true')
    parser.add_argument('--hosted-only', action='store_true',
                        help="run only the lesson's programs over the original std")
    parser.add_argument('--exact', action='store_true', help='compare stored LowIR text for every case')
    parser.add_argument('--all-manifests', action='store_true')
    parser.add_argument('--all-lessons', action='store_true',
                        help='run every check of every lesson but the self-hosting')
    args = parser.parse_args()
    args.compiler = args.compiler.resolve()
    if not args.compiler.is_file() or not os.access(args.compiler, os.X_OK):
        parser.error('set RUST_COMPILER to an executable Rust driver')
    if args.bin_dir:
        args.bin_dir = args.bin_dir.resolve()
    if (args.all_manifests or args.all_lessons) and args.case:
        parser.error('--case needs a single lesson')
    return parser, args


def main():
    parser, args = arguments_of_command()
    rows = json.loads((HERE / 'catalog.json').read_bytes())['lessons']
    here = Path.cwd().name
    selected = [r for r in rows if args.all_lessons or (
        r['cases'] if args.all_manifests else r.get('directory', r['feature']) == here)]
    if not selected:
        parser.error('run from a Rust lesson directory or use --all-manifests')
    ran = failed = 0
    for row in selected:
        group = HERE.parent / row.get('directory', row['feature'])
        counts = []
        if not args.hosted_only and (group / 'tests/manifest.json').is_file():
            counts.append(grade(group, row, args))
        if not (args.manifest_only or args.all_manifests):
            groups = ['hosted execution'] if args.hosted_only else suites.selected(row, rows)
            if args.all_lessons:
                groups = [name for name in groups if name != 'self-hosting']
            try:
                counts.append(grade_suites(group, row, args, groups))
            except Failure as error:
                print(f"{row['feature']}: {error}", file=sys.stderr)
                counts.append((1, 1))
        ran += sum(count for count, _ in counts)
        failed += sum(count for _, count in counts)
    if not ran:
        print('no case has that name' if args.case else 'the lesson has no such checks',
              file=sys.stderr)
    return int(failed > 0 or not ran)


if __name__ == '__main__':
    sys.exit(main())
