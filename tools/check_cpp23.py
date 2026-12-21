#!/usr/bin/env python3
"""Test the C++23 profile against the selected unmodified libstdc++."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

CASES = Path(__file__).resolve().parent / 'cpp23'


def headers(gcc):
    result = subprocess.run([gcc, '-std=c++23', '-x', 'c++', '-E', '-v', '/dev/null'],
                            capture_output=True, check=True, text=True)
    paths = result.stderr.split('#include <...> search starts here:')[1].split('End of search list.')[0]
    return ['-nostdinc', *(arg for path in paths.splitlines() if path.strip()
                           for arg in ('-isystem', path.strip()))]


def dialects(compiler, work):
    src = work / 'macros.cc'
    src.write_text('''__cplusplus __cpp_concepts __cpp_auto_cast __cpp_explicit_this_parameter
#ifdef __STRICT_ANSI__
strict
#else
gnu
#endif
''')
    modes = ('c++20', 'c++23', 'gnu++23', 'c++2b', 'gnu++2b', 'c++20')
    # Use one worker so a stale standard or feature flag affects the next check.
    requests = ''.join(f'{work}/{i}.out\t{work}/{i}.err\t-\t\t-E\t-P\t-std={mode}\t{src}\n'
                       for i, mode in enumerate(modes))
    statuses = subprocess.check_output([compiler, '--batch-stdin'], input=requests, text=True,
                                       env={**os.environ, 'WRAPPED_BATCH_STDIN': '1'})
    if statuses.split() != ['0'] * len(modes):
        raise SystemExit(f'Batch preprocessing failed {statuses!r}')
    for i, dialect in enumerate(modes):
        expected = ('202002L 201907L __cpp_auto_cast __cpp_explicit_this_parameter'
                    if dialect == 'c++20' else '202302L 202002L 202110L 202110L')
        mode = 'gnu' if dialect.startswith('gnu') else 'strict'
        out = (work / f'{i}.out').read_text()
        if out.split() != [*expected.split(), mode]:
            raise SystemExit(f'Unexpected language macros for {dialect} {out!r}')
    reject([compiler, '-E', '-std=c++24', src], 'c++24')


def reject(cmd, text):
    result = subprocess.run(cmd, capture_output=True, text=True)
    if result.returncode <= 0 or text not in result.stderr:
        raise SystemExit(f'Expected rejection containing {text!r} from {cmd[0]}\n{result.stderr}')


def interop(compiler, control, common, work, test):
    src = CASES / f'{test}.cc'
    program = work / 'example'
    provider, caller = work / 'provider.o', work / 'caller.o'
    for define, call in ((compiler, [control]), ([control], compiler)):
        subprocess.run([*define, *common, '-DPROVIDER', src, '-o', provider], check=True)
        subprocess.run([*call, *common, src, '-o', caller], check=True)
        subprocess.run([control, provider, caller, '-o', program], check=True)
        subprocess.run([program], check=True)


def hosted(compiler, gcc, work, print_test, clang):
    include = headers(gcc)
    program = work / 'example'
    obj = work / 'example.o'
    for level in ('-O0', '-O3'):
        common = [level, '-std=c++23', '-c']
        compile_cpp = [compiler, *include, *common]
        if clang:
            interop([compiler], clang, common, work, 'object')
        if print_test:
            subprocess.run([*compile_cpp, CASES / 'print.cc', '-o', obj], check=True)
            subprocess.run([gcc, obj, '-o', program], check=True)
            if subprocess.check_output([program]) != b'42':
                raise SystemExit('Incorrect std::print output')
            continue
        for name in ('library', 'views', 'format', 'templates'):
            subprocess.run([*compile_cpp, CASES / f'{name}.cc', '-o', obj], check=True)
            subprocess.run([gcc, obj, '-o', program], check=True)
            subprocess.run([program], check=True)
        reject([*compile_cpp, '-DINVALID', CASES / 'format.cc', '-o', obj], 'constant expression')
        interop([compiler, *include], gcc, common, work, 'expected')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    parser.add_argument('--gcc', default='g++')
    parser.add_argument('--clang', help='also check explicit object ABI with Clang 22')
    parser.add_argument('--print-only', action='store_true', help='exercise <print> on GCC 15')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        dialects(args.compiler, work)
        hosted(args.compiler, args.gcc, work, args.print_only, args.clang)
    print('C++23 profile passed at -O0 and -O3 with', args.gcc)


if __name__ == '__main__':
    main()
