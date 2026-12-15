#!/usr/bin/env python3
"""Check native PA35 convergence and record compatibility with the C++ seed."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def generation(root, name, binary):
    objects = root / name
    files = {str(p.relative_to(objects)): digest(p) for p in objects.rglob('*.o')}
    if not files:
        raise ValueError(f'No compiler objects in {objects}')
    files['compiler'] = digest(root / 'bin' / name / binary)
    return files


def compare(first, second):
    return sorted(key for key in first.keys() | second.keys() if first.get(key) != second.get(key))


def rebuild(tree, jobs, historical=False):
    root = tree / 'obj/pa35'
    if root.exists():
        raise ValueError('Use a fresh stage for the frozen PA35 comparison')
    command = ['make', '-C', str(tree / 'pa35'), f'-j{jobs}', 'CXX=../dev/cppgm',
               f'INCEPTION_BUILD_JOBS={jobs}', f'INCEPTION_OBJECT_BUILD_JOBS={jobs}',
               'CPPGM_HOST_CXX=' + os.environ.get('CPPGM_HOST_CXX', 'g++'),
               'CPPGM_STDLIB_FLAGS=' + os.environ.get('CPPGM_STDLIB_FLAGS', '')]
    # Only the Rust seed understands the opt-out. The two subsequent C++
    # generations already use the optimization policy of the frozen release.
    seed_flags = ['INCEPTION_EXTRA_CC_FLAGS=-fno-merge-functions'] if historical else []
    subprocess.run([*command, *seed_flags, 'cppgm-self'], check=True)
    # The restored-self target keeps the same paths and flags while letting
    # us compare every object after the build, including mismatched objects.
    again = [*command, 'cppgm-inception-from-restored-self']
    subprocess.run(again, check=True)
    return check_generations(root, again)


def check_generations(root, again, cwd=None):
    first = generation(root, 'selfhost', 'cppgm-self')
    second = generation(root, 'inception', 'cppgm-inception')
    historical = compare(first, second)
    if not historical:
        return report(first, second, None)
    # A revised seed may emit different bytes. Rebuild with generation two,
    # moving both its binary and objects so no products can be reused.
    for directory in (root, root / 'bin'):
        (directory / 'inception').rename(directory / 'second')
    compiler = root / 'bin/second/cppgm-inception'
    subprocess.run([*again, f'INCEPTION_RESTORED_CPPGM_SELF={compiler}'], cwd=cwd, check=True)
    return report(first, second, generation(root, 'inception', 'cppgm-inception'))


def report(first, second, third):
    historical = compare(first, second)
    drift = compare(second, third) if third is not None else historical
    return dict(compiler_hashes=[g['compiler'] for g in (first, second, third) if g],
                objects=len(first) - 1, historical_differences=historical,
                convergence_differences=drift)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jobs', type=int, default=2)
    parser.add_argument('--historical', action='store_true',
                        help='disable function merging for comparison with the frozen C++ seed')
    parser.add_argument('--report', type=Path, default=Path('bootstrap.json'))
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error('jobs must be positive')
    result = rebuild(Path.cwd(), args.jobs, args.historical)
    print(json.dumps(result, indent=2))
    args.report.write_text(json.dumps(result, indent=2) + '\n')
    if result['convergence_differences']:
        raise SystemExit('Bootstrap did not converge')


if __name__ == '__main__':
    main()
