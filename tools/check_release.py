#!/usr/bin/env python3
"""Exercise the extracted commands and C ABI on the build host."""
import argparse
import os
from pathlib import Path
import subprocess
import tarfile
from tempfile import TemporaryDirectory

from release import COMMANDS, STAGES, TAG, TARGETS, VERSION, WASI

MACHINES = {
    'linux-x86_64': (b'\x7fELF\x02\x01', 18, b'\x3e\0'),
    'linux-aarch64': (b'\x7fELF\x02\x01', 18, b'\xb7\0'),
    'macos-x86_64': (b'\xcf\xfa\xed\xfe', 4, b'\x07\0\0\x01'),
    'macos-arm64': (b'\xcf\xfa\xed\xfe', 4, b'\x0c\0\0\x01'),
    WASI: (b'\0asm', 4, b'\x01\0\0\0'),
}

SAMPLE = """constexpr long double x = 2.5L;
static_assert(x * x == 6.25L, "long double");
int main() { return int(x*x) - 6; }
"""
API = """#include "lowir_interface.h"
#include <stdio.h>
int main(void) {
    puts(cppgm_lowir_version());
    return cppgm_lowir_abi_version() != CPPGM_LOWIR_ABI_VERSION;
}
"""


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def check_machine(file, name):
    with file.open('rb') as binary:
        data = binary.read(24)
    magic, offset, cpu = MACHINES[name]
    require(data.startswith(magic) and data[offset:].startswith(cpu), f'Wrong {name} file {file}')


def check(root, name, cc, cxx):
    def run(*args, **kwargs):
        return subprocess.run(args, check=True, cwd=root, stdout=subprocess.PIPE,
                              text=True, **kwargs).stdout

    (root / 'test.cpp').write_text(SAMPLE)
    (root / 'sample.t').write_text('type int\n')
    mangle = (['wasmtime', '--dir', '.', 'bin/abimangle.wasm'] if name == WASI
              else ['bin/abimangle'])
    run(*mangle, '-o', 'symbol', 'sample.t')
    require((root / 'symbol').read_text() == 'i\n', 'ABI vocabulary initialization failed')
    if name == WASI:
        for tool in COMMANDS:
            check_machine(root / 'bin' / (tool + '.wasm'), name)
        command = ['wasmtime', '--dir', '.', 'bin/urc.wasm']
        require(run(*command, '--version').startswith(f'urc {VERSION} '), 'Wrong WASI version')
        run(*command, '--emit-lowir', 'test.cpp', '-o', 'sample.lowir')
        require('main' in (root / 'sample.lowir').read_text(), 'Missing WASI LowIR')
        require('alpha' in run('wasmtime', 'bin/pptoken.wasm', input='alpha\n'), 'WASI tokenizer')
        return

    for tool in (*STAGES, 'install-wasm-headers', 'urc', 'cppgm', 'urustc'):
        path = root / 'bin' / tool
        check_machine(path, name)
        require(os.access(path, os.X_OK), f'{tool} is not executable')
    for alias in ('urc', 'cppgm', 'urustc'):
        cmd = 'bin/' + alias
        require(run(cmd, '--version').startswith(f'urc {VERSION} '), f'Wrong {alias} version')
        run(cmd, '--emit-lowir', 'test.cpp', '-o', alias + '.lowir')
        require((root / (alias + '.lowir')).read_bytes() == (root / 'urc.lowir').read_bytes(),
                f'Different {alias} LowIR')
    require('alpha' in run('bin/pptoken', input='alpha\n'), 'Native tokenizer')
    run('bin/install-wasm-headers', 'wasm-freestanding', 'freestanding')
    require((root / 'freestanding/include/stdint.h').is_file(), 'Missing stdint.h')
    run('bin/urc', '-O3', '-c', 'test.cpp', '-o', 'main.o')
    check_machine(root / 'main.o', name)
    run(cxx, 'main.o', '-o', 'main')
    run('./main')
    (root / 'hosted.cpp').write_text('#include <cstdio>\nint main(){std::puts("hosted");}\n')
    run('bin/urc', 'hosted.cpp', '-o', 'hosted')
    require(run('./hosted') == 'hosted\n', 'Hosted C++ failed')
    mac = name.startswith('macos')
    shared = 'liburc_c_api.' + ('dylib' if mac else 'so')
    check_machine(root / 'lib' / shared, name)
    env = os.environ.copy()
    env.pop('DYLD_LIBRARY_PATH' if mac else 'LD_LIBRARY_PATH', None)
    if mac:
        identity = run('otool', '-D', 'lib/' + shared).splitlines()
        require(identity[-1].strip() == '@rpath/' + shared, 'Non-relocatable dylib install name')
    rpath = '@loader_path/lib' if mac else '$ORIGIN/lib'
    (root / 'abi.c').write_text(API)
    (root / 'abi.cpp').write_text(API)
    run(cc, '-Iinclude', 'abi.c', '-Llib', '-lurc_c_api', '-Wl,-rpath,' + rpath, '-o', 'shared')
    run(cxx, '-std=c++17', '-Iinclude', 'abi.cpp', 'lib/liburc_c_api.a',
        '-ldl', '-lpthread', '-lm', '-o', 'static')
    for tool in ['./static', './shared']:
        require(run(tool, env=env).strip() == VERSION, f'Wrong {tool} version')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('platform', choices=[*TARGETS, WASI])
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--cc', default='cc')
    parser.add_argument('--cxx', default='c++')
    args = parser.parse_args()
    name = f'urustc-{TAG}-{args.platform}'
    with TemporaryDirectory() as temp:
        with tarfile.open(args.output / (name + '.tar.gz')) as archive:
            archive.extractall(temp, filter='data')
        check(Path(temp) / name, args.platform, args.cc, args.cxx)
    print(f'{name} verified')


if __name__ == '__main__':
    main()
