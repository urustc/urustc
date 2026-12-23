#!/usr/bin/env python3
"""Measure how the cost of compiling the Rust inputs grows, for one compiler or several.

Each input is compiled at three successive doublings. The table gives the user-mode
instructions and peak memory at the largest size, and the growth of the added cost from
one doubling to the next. A growth of 2 is linear.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import resource
import subprocess
import tempfile

from rust import CASES, FIRST, source


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (24 << 30, 24 << 30))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


def measure(compiler, path, output, level):
    command = ['/usr/bin/time', '-f', 'peak %M', 'perf', 'stat', '-x,', '-e', 'instructions:u',
               compiler, '--edition=2024', '-Awarnings', '--crate-type=lib', '--crate-name=case',
               '--emit=link', f'-Copt-level={level}', '-Ccodegen-units=1', path, '-o', output]
    try:
        run = subprocess.run(command, capture_output=True, text=True, timeout=100, preexec_fn=limits)
    except subprocess.TimeoutExpired:
        return None, 'timed out'
    count = re.search(r'^(\d+),,instructions', run.stderr, re.M)
    peak = re.search(r'^peak (\d+)', run.stderr, re.M)
    if run.returncode or not count or not peak:
        return None, run.stderr.strip()[:300]
    return int(count[1]), int(peak[1]) // 1024


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('compiler', nargs='+', help='urustc or rustc, with a sysroot')
    parser.add_argument('--case', action='append', choices=sorted(CASES))
    parser.add_argument('--level', default='0')
    parser.add_argument('--jobs', type=int, default=8)
    args = parser.parse_args()
    cases = args.case or list(CASES)
    sizes = {case: [FIRST.get(case, 256) << step for step in range(3)] for case in cases}
    with tempfile.TemporaryDirectory(prefix='rust-growth-') as folder, ThreadPoolExecutor(args.jobs) as pool:
        runs = {}
        for case in cases:
            for size in sizes[case]:
                path = Path(folder) / f'{case}-{size}.rs'
                path.write_text(source(case, size))
                for index, compiler in enumerate(args.compiler):
                    output = path.with_suffix(f'.{index}.rlib')
                    runs[case, size, index] = pool.submit(measure, compiler, path, output, args.level)
        results = {key: run.result() for key, run in runs.items()}
    print(f'{"case":20} {"units":>6}', *(f'| {"G instr":>8} {"MB":>6} {"growth":>6}' for _ in args.compiler))
    for case in cases:
        cells = []
        for index in range(len(args.compiler)):
            points = [results[case, size, index] for size in sizes[case]]
            failed = next((reason for count, reason in points if count is None), None)
            if failed:
                cells.append(f'| failed: {failed}')
                continue
            first, second, third = (count for count, _ in points)
            growth = (third - second) / max(second - first, 1)
            cells.append(f'| {third / 1e9:8.3f} {points[2][1]:6} {growth:6.2f}')
        print(f'{case:20} {sizes[case][2]:6}', *cells)


if __name__ == '__main__':
    main()
