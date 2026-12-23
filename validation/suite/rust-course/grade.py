#!/usr/bin/env python3
"""Check Rust course observations with the student's compiler and the urustc tools."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
# These handouts explicitly grade the structure of the serialized program.
TEXT = {'rust-procedural-lowering', 'rust-aggregate-layout', 'rust-drop', 'rust-generics'}
WORK = re.compile(rb'(?m)^(match [^\n]* work=|eof [^\n]* coverage-work=)([0-9]+)(?=[ \n]|$)')


def run(command, cwd, env, data=b'', allow=(0,), timeout=30):
    result = subprocess.run(command, input=data, capture_output=True, timeout=timeout,
                            cwd=cwd, env=env)
    if result.returncode not in allow:
        raise ValueError(f'{Path(command[0]).name} exited {result.returncode}: '
                         f'{result.stderr[:220]!r}')
    return result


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


def observe(tools, group, native, program, units, folder, env):
    def build(tool, *args):
        run([tools / tool if tools else tool, *args], folder, env, timeout=60)

    source = folder / 'main.lowir'
    source.write_bytes(program)
    exe = folder / 'run'
    linked = units or native.get('driver') or native.get('providers')
    if linked:
        objects = []
        for i, unit in enumerate([*units, source]):
            obj = folder / f'module{i}.o'
            build('urc', '-O0', '-c', unit, '-o', obj)
            objects.append(obj)
        host = native.get('providers', [])
        if 'driver' in native:
            host = [native['driver']]
        for i, path in enumerate(host):
            obj = folder / f'host{i}.o'
            standard = '-std=c++17' if path.endswith('.cc') else '-std=c11'
            run(['cc', standard, '-O0', '-c', group / path, '-o', obj], folder, env)
            objects.append(obj)
        libs = ['-lstdc++'] if any(p.endswith('.cc') for p in host) else []
        run(['cc', *objects, *libs, '-lm', '-o', exe], folder, env)
    else:
        build('lowir', '-o', 'checked.lowir', source)
        build('lowir2native', '-O0', '-o', exe, 'checked.lowir')
    status = {'pass': 0, 'panic': -signal.SIGABRT if linked else 134}[native['outcome']]
    result = run([exe], folder, env, allow=(status,), timeout=10)
    if result.stderr or result.stdout != native.get('stdout', '').encode():
        raise ValueError(f'native output differs: {result.stdout[:100]!r}, {result.stderr[:100]!r}')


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


def grade(group, lesson, args):
    manifest = group / 'tests/manifest.json'
    if not manifest.exists():
        raise ValueError(f"{lesson['feature']} requires the separate {lesson['suite']} runner")
    data = json.loads(manifest.read_bytes())
    cases = [c for c in data['cases'] if not args.case or c['path'] == args.case]
    if not cases:
        raise ValueError('unknown case or empty manifest')
    with TemporaryDirectory(prefix='urc-course-') as temp:
        cwd = Path(temp)
        stage = Path(lesson['origin'])
        # File names and include paths are observable in several contracts.
        (cwd / stage).symlink_to(group, target_is_directory=True)

        def check(case):
            mode = case.get('mode', data['mode'])
            native = (not args.exact and lesson['feature'] not in TEXT and mode == '--emit-lowir'
                      and case['exit_status'] == 0 and 'native' in case
                      and case['native'].get('kind', 'execute') == 'execute')
            env = environment(os.environ, case)
            try:
                with TemporaryDirectory(dir=cwd) as work:
                    folder = Path(work)
                    result, units = compile_case(args.compiler, case, mode, stage, cwd, folder, env)
                    compare(case, mode, result, group / case['path'], native)
                    if native:
                        observe(args.bin_dir, group, case['native'], result.stdout, units, folder, env)
                return 'native' if native else 'text'
            except (OSError, ValueError, subprocess.TimeoutExpired, KeyError) as error:
                print(f"{lesson['feature']} {case['path']}: {error}", file=sys.stderr)
                return 'failed'

        with ThreadPoolExecutor(max_workers=args.jobs) as pool:
            outcomes = list(pool.map(check, cases))
    passed = len(cases) - outcomes.count('failed')
    print(f"{lesson['feature']}: {passed}/{len(cases)} passed "
          f"({outcomes.count('text')} text, {outcomes.count('native')} native)", flush=True)
    return passed == len(cases)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    parser.add_argument('--bin-dir', type=Path)
    parser.add_argument('--case')
    parser.add_argument('--jobs', type=int, default=4)
    parser.add_argument('--manifest-only', action='store_true')
    parser.add_argument('--exact', action='store_true', help='compare stored LowIR text for every case')
    parser.add_argument('--all-manifests', action='store_true')
    args = parser.parse_args()
    args.compiler = args.compiler.resolve()
    if not args.compiler.is_file() or not os.access(args.compiler, os.X_OK):
        parser.error('set RUST_COMPILER to an executable Rust driver')
    if args.bin_dir:
        args.bin_dir = args.bin_dir.resolve()
    rows = json.loads((HERE / 'catalog.json').read_bytes())['lessons']
    if args.all_manifests:
        if args.case:
            parser.error('--case needs a single lesson')
        selected = [r for r in rows if r['cases']]
    else:
        selected = [r for r in rows if r.get('directory', r['feature']) == Path.cwd().name]
    if not selected:
        parser.error('run from a Rust lesson directory or use --all-manifests')
    ok = True
    for row in selected:
        group = HERE.parent / row.get('directory', row['feature'])
        try:
            ok = grade(group, row, args) and ok
        except ValueError as error:
            print(error, file=sys.stderr)
            ok = False
        if row['cases'] and row.get('additional_checks') and not (args.case or args.manifest_only
                                                                 or args.all_manifests):
            print(f"{row['feature']} still needs {', '.join(row['additional_checks'])}", file=sys.stderr)
            ok = False
    return int(not ok)


if __name__ == '__main__':
    sys.exit(main())
