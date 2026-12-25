#!/usr/bin/env python3
"""Check that public LowIR reproduces the objects of the direct Rust backend.

Each accepted course program is compiled in memory at every level. Separate
processes compile the public `--emit-lowir --object-view` text, the program
that the backend received and a lowiropt -O0 rewrite of the public text.
Every object must match byte for byte.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import grade  # noqa: E402

SUITE = HERE.parents[1]
LEVELS = range(4)
EMPTY = 'rust-procedural-lowering/tests/spec/entry/empty.rs'


def same(expected, file):
    """Compare whole ELF objects, including section order, symbols and padding."""
    actual = file.read_bytes()
    if expected != actual:
        end = min(len(expected), len(actual))
        at = next((i for i, (a, b) in enumerate(zip(expected, actual)) if a != b), end)
        raise ValueError(f'{file.parent.name}/{file.name} differs at byte {at} '
                         f'({len(actual)} vs {len(expected)} bytes)')


def object_bytes(file):
    data = file.read_bytes()
    if len(data) < 64 or not data.startswith(b'\x7fELF'):
        raise ValueError(f'{file.name} is not an ELF object')
    return data


def rewrite(tools, folder, env, text):
    result = folder / 'rewritten.lowir'
    grade.run([tools / 'lowiropt', '-O0', '-o', result, text], folder, env, timeout=120)
    return result


def reproduce(tools, case, stage, cwd, folder, env, levels, against):
    """Keep the Rust invocation fixed, including the level for imported bodies."""
    args, data, _ = grade.arguments(tools / 'urustc', dict(case, object_view=False), '--emit-lowir',
                                    stage, cwd, folder, env)
    library = []

    def compile_as(mode, output, *options, app=args[0], **extra):
        grade.run([app, mode, *args[2:], *library, *options, '-o', output], cwd,
                  {**env, **extra}, data, timeout=120)
        return output

    # The course asks for text, which a source without main also has.
    default = folder / 'default.o'
    try:
        compile_as('--emit-object', default)
    except ValueError as error:
        if 'requires a root main' not in str(error):
            raise
        library = ['--crate-type=lib']
        compile_as('--emit-object', default)
    object_bytes(default)
    for level in levels:
        dest = folder / f'O{level}'
        dest.mkdir()
        request = f'--object-opt-level={level}'
        expected = object_bytes(compile_as('--emit-object', dest / 'direct.o', request))
        if level == 0:
            same(expected, default)
        if against:
            same(expected, compile_as('--emit-object', dest / 'baseline.o', request, app=against))
        program = dest / 'program.lowir'
        same(expected, compile_as('--emit-object', dest / 'observed.o', request,
                                  URUSTC_LOWIR_PROGRAM=str(program)))
        public = compile_as('--emit-lowir', dest / 'emitted.lowir', '--object-view', request)
        if against:
            previous = compile_as('--emit-lowir', dest / 'baseline.lowir', '--object-view',
                                  request, app=against)
            same(previous.read_bytes(), public)
        for text in public, program, rewrite(tools, dest, env, public):
            replayed = text.with_suffix('.o')
            grade.run([tools / 'urc', f'-O{level}', '-c', text, '-o', replayed], dest, env, timeout=120)
            same(expected, replayed)


def controls(tools, cwd, levels, env):
    """Use a known live value even for a filtered run with no constant in its cases."""
    text = cwd / 'entry.lowir'
    grade.run([tools / 'urustc', '--emit-lowir', '--object-view', '--edition=2024',
               SUITE / EMPTY, '-o', text], cwd, env)
    source = text.read_bytes()
    if source.count(b'return i64 0') != 1:
        raise ValueError('missing the unique return in the empty entry')
    changed = cwd / 'changed.lowir'
    changed.write_bytes(source.replace(b'return i64 0', b'return i64 1'))
    for level in levels:
        for path in text, changed:
            grade.run([tools / 'urc', f'-O{level}', '-c', path, '-o', path.with_suffix('.o')], cwd, env)
        if object_bytes(text.with_suffix('.o')) == object_bytes(changed.with_suffix('.o')):
            raise ValueError(f'changed entry produced the same object at -O{level}')
    invalid, rejected = cwd / 'invalid.lowir', cwd / 'invalid.o'
    invalid.write_bytes(b'function @main(\n')
    grade.run([tools / 'urc', '-c', invalid, '-o', rejected], cwd, env, allow=(1,))
    if rejected.exists():
        raise ValueError('invalid text produced an object')


def archive_object(raw, expected, dest, env):
    """Only the ELF symbol string table gets the Rust personality name."""
    rows = grade.run(['readelf', '-SW', raw], dest, env).stdout.splitlines()
    [table] = [row.split(b']', 1)[1].split() for row in rows if b'] .strtab ' in row]
    start = int(table[3], 16)
    end = start + int(table[4], 16)
    names = expected[start:end].replace(b'__gxx_personality_v0\0', b'rust_eh_personality\0\0')
    return expected[:start] + names + expected[end:]


def installed(tools, sysroot, cwd, levels, env, against):
    """Compare before personality binding, then check the published library or run the binary."""
    reader = tools / 'examples/rust_lowir_replay'
    functions = 'rust-ffi/tests/spec/members/local-dyn-inherent/forwarded-virtual.rs'
    symbols = ('observed_forward', 'observed_item')
    for kind, path, exports, name in (
        ('lib', functions, symbols, 'libsample.rlib'),
        ('lib', 'rust-ffi/tests/spec/statics/exports.rs',
         ('ffi_readonly', 'ffi_pair', 'ffi_mutable'), 'libsample.rlib'),
        ('cdylib', functions, symbols, 'libsample.so'),
        ('bin', EMPTY, (), 'sample'),
    ):
        for level in levels:
            dest = cwd / 'installed' / kind / Path(path).stem / str(level)
            dest.mkdir(parents=True)
            output = dest / name
            args = ['--sysroot', sysroot, '--edition=2024', '--crate-name=sample',
                    f'--crate-type={kind}', '--emit=link', f'-Copt-level={level}',
                    SUITE / path, '-o', output]
            if against:
                grade.run([against, *args], dest, env, timeout=120)
                baseline = output.read_bytes()
                output.unlink()
            grade.run([tools / 'urustc', *args], dest, env, timeout=120)
            if against:
                same(baseline, output)
            ordinary = output.read_bytes()
            output.unlink()
            program, raw = dest / 'program.lowir', dest / 'direct.o'
            observed = dict(env, URUSTC_LOWIR_PROGRAM=str(program), URUSTC_LOWIR_OBJECT=str(raw))
            grade.run([tools / 'urustc', *args], dest, observed, timeout=120)
            same(ordinary, output)
            expected = object_bytes(raw)
            # Asking for both products also exercises the listing path.
            public = dest / 'emitted.lowir'
            mixed = [f'--emit=link,llvm-ir={public}' if arg == '--emit=link' else arg for arg in args]
            output.unlink()
            grade.run([tools / 'urustc', *mixed], dest, env, timeout=120)
            same(ordinary, output)
            for text in program, public, rewrite(tools, dest, env, public):
                replayed = text.with_suffix('.o')
                grade.run([reader, kind, str(level), text, replayed], dest, env, timeout=120)
                same(expected, replayed)
            if kind == 'lib':
                member = grade.run(['ar', 'p', output, 'unit.o'], dest, env).stdout
                if member != archive_object(raw, expected, dest, env):
                    raise ValueError(f'{output} does not contain the compiled object')
            if exports:
                symbols = grade.run(['readelf', '-Ws', raw], dest, env).stdout.decode()
                sections = {row[6] for row in map(str.split, symbols.splitlines())
                            if len(row) >= 8 and row[-1] in exports}
                if len(sections) != len(exports) or not all(i.isdecimal() for i in sections):
                    raise ValueError(f'expected separate sections for {exports}')
            else:
                ran = grade.run([output], dest, env)
                if ran.stdout or ran.stderr:
                    raise ValueError('unexpected output from empty entry')
    print('Installed Rust LowIR round trip passed for rlib, cdylib and the empty entry')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bin_dir', type=Path, help='directory of the built tools')
    parser.add_argument('--sysroot', type=Path, help='also exercise installed Rust libraries and binaries')
    parser.add_argument('--against', type=Path, help='also compare with this pre-change urustc')
    parser.add_argument('--feature', action='append', help='a course directory (all by default)')
    parser.add_argument('--case', help='one case path of the chosen directory')
    parser.add_argument('--every', type=int, default=1, metavar='N', help='take each Nth case')
    parser.add_argument('--level', type=int, action='append', choices=LEVELS)
    parser.add_argument('--jobs', type=int, default=os.cpu_count() or 1)
    parser.add_argument('--keep', type=Path, help='directory for the files of failed cases')
    args = parser.parse_args()
    tools, levels = args.bin_dir.resolve(), args.level or LEVELS
    if args.jobs < 1 or args.every < 1 or len(set(levels)) != len(levels):
        parser.error('use positive jobs and sampling interval, and distinct levels')
    against = args.against.resolve(strict=True) if args.against else None
    env = os.environ.copy()
    env.pop('URUSTC_LOWIR_PROGRAM', None)
    env.pop('URUSTC_LOWIR_OBJECT', None)
    work = []
    for manifest in sorted(SUITE.glob('rust-*/tests/manifest.json')):
        group = manifest.parents[1]
        data = json.loads(manifest.read_bytes())
        if not args.feature or group.name in args.feature:
            work += [(group, case) for case in data.get('cases', [])
                     if case.get('mode', data.get('mode')) == '--emit-lowir'
                     and case['exit_status'] == 0 and args.case in (None, case['path'])]
    work = work[::args.every]
    if not work:
        parser.error('no accepted LowIR case matches')
    with TemporaryDirectory(prefix='urc-round-trip-') as temp:
        cwd = Path(temp)
        try:
            controls(tools, cwd, levels, env)
            if args.sysroot:
                installed(tools, args.sysroot.resolve(strict=True), cwd, levels, env, against)
        except (OSError, ValueError, subprocess.TimeoutExpired) as error:
            if args.keep:
                shutil.copytree(cwd, args.keep / 'controls', dirs_exist_ok=True)
            raise SystemExit(error) from error
        for group in {group for group, _ in work}:
            (cwd / group.name).symlink_to(group, target_is_directory=True)

        def check(at):
            group, case = work[at]
            folder = cwd / f'case{at}'
            folder.mkdir()
            try:
                reproduce(tools, case, Path(group.name), cwd, folder,
                          grade.environment(env, case), levels, against)
                return True
            except (OSError, ValueError, subprocess.TimeoutExpired) as error:
                print(f'{group.name} {case["path"]}: {error}', file=sys.stderr)
                if args.keep:
                    shutil.copytree(folder, args.keep / group.name / case['path'],
                                    dirs_exist_ok=True)
                return None
            finally:
                shutil.rmtree(folder)

        with ThreadPoolExecutor(args.jobs) as pool:
            outcomes = list(pool.map(check, range(len(work))))
    failed = outcomes.count(None)
    print(f'Rust LowIR round trip: {len(work) - failed}/{len(work)} programs reproduced at '
          f'-O{", -O".join(map(str, levels))}, {len(levels)} changed constants caught')
    if failed:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
