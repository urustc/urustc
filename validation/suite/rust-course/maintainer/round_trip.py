#!/usr/bin/env python3
"""Check that public LowIR reproduces the objects of the direct Rust backend.

Each accepted course program is compiled in memory at every level. Separate
processes then compile the student's `--emit-lowir --object-view` text and the
program that the backend received, and every object must match byte for byte.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import grade  # noqa: E402

SUITE = HERE.parents[1]
LEVELS = range(4)
# A stored or returned integer, which the negative control changes.
CONSTANT = re.compile(rb'(?m)^(    (?:store|return) i(?:32|64) )([0-9]+)\b')


def reproduce(tools, case, stage, cwd, folder, env, levels):
    """Compare the direct objects of `case` with those of both texts."""
    def compile_as(mode, output, *options, **extra):
        args[1] = mode
        grade.run([*args, *library, *options, '-o', output], cwd, {**env, **extra}, data,
                  timeout=120)

    def replay(text, level):
        grade.run([tools / 'urc', f'-O{level}', '-c', text, '-o', again], folder, env, timeout=120)
        return again.read_bytes()

    emitted, program, again = (folder / name for name in ('emitted.lowir', 'program.lowir', 'again.o'))
    # The course asks for text, which a source without `main` also has.
    args, data, _ = grade.arguments(tools / 'urustc', dict(case, object_view=False), '--emit-lowir',
                                    stage, cwd, folder, env)
    direct, library = folder / 'direct.o', []
    try:
        compile_as('--emit-object', direct, '--object-opt-level=0')
    except ValueError as error:
        if 'requires a root main' not in str(error):
            raise
        library = ['--crate-type=lib']
        compile_as('--emit-object', direct, '--object-opt-level=0')
    plain = direct.read_bytes()
    for level in levels:
        # From -O1 a unit repeats the small bodies of other crates that it calls.
        request = f'--object-opt-level={level}'
        compile_as('--emit-lowir', emitted, '--object-view', request)
        compile_as('--emit-object', direct, request, URUSTC_LOWIR_PROGRAM=str(program))
        expected = direct.read_bytes()
        if level == 0 and expected != plain:
            raise ValueError('writing the program changes the object')
        for text in emitted, program:
            if replay(text, level) != expected:
                raise ValueError(f'the {text.stem} text makes another object at -O{level}')
    changed, count = CONSTANT.subn(lambda m: m[1] + str(int(m[2]) ^ 1).encode(),
                                   emitted.read_bytes(), count=1)
    if count:
        emitted.write_bytes(changed)
        return replay(emitted, levels[-1]) != expected
    return False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bin_dir', type=Path, help='directory of the built tools')
    parser.add_argument('--feature', action='append', help='a course directory (all by default)')
    parser.add_argument('--case', help='one case path of the chosen directory')
    parser.add_argument('--every', type=int, default=1, metavar='N', help='take each Nth case')
    parser.add_argument('--level', type=int, action='append', choices=LEVELS)
    parser.add_argument('--jobs', type=int, default=os.cpu_count())
    parser.add_argument('--keep', type=Path, help='directory for the files of failed cases')
    args = parser.parse_args()
    tools, levels = args.bin_dir.resolve(), args.level or LEVELS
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
        for group in {group for group, _ in work}:
            (cwd / group.name).symlink_to(group, target_is_directory=True)

        def check(at):
            group, case = work[at]
            folder = cwd / f'case{at}'
            folder.mkdir()
            try:
                return reproduce(tools, case, Path(group.name), cwd, folder,
                                 grade.environment(os.environ, case), levels)
            except (OSError, ValueError, subprocess.TimeoutExpired) as error:
                print(f'{group.name} {case["path"]}: {error}', file=sys.stderr)
                if args.keep:
                    shutil.copytree(folder, args.keep / f'{group.name}-{Path(case["path"]).stem}',
                                    dirs_exist_ok=True)
                return None
            finally:
                shutil.rmtree(folder)

        with ThreadPoolExecutor(args.jobs) as pool:
            outcomes = list(pool.map(check, range(len(work))))
    failed, controls = outcomes.count(None), sum(filter(None, outcomes))
    print(f'Rust LowIR round trip: {len(work) - failed}/{len(work)} programs reproduced at '
          f'-O{", -O".join(map(str, levels))}, {controls} changed constants caught')
    if failed or not controls:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
