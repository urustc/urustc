#!/usr/bin/env python3
"""Exercise the extracted commands and C ABI on the build host."""
import argparse
import os
from pathlib import Path
import subprocess
import tarfile
from tempfile import TemporaryDirectory

from release import COMMANDS, TAG, TARGETS, VERSION, WASI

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
    for (uint32_t abi = CPPGM_LOWIR_ABI_VERSION_MIN; abi <= CPPGM_LOWIR_ABI_VERSION; ++abi) {
        CppgmLowir* m = cppgm_lowir_create(abi, CPPGM_TARGET_LINUX);
        if (!m) return 1;
        cppgm_lowir_destroy(m);
    }
    return cppgm_lowir_abi_version() != CPPGM_LOWIR_ABI_VERSION ||
           cppgm_lowir_compile_with_flags(NULL, 0, CPPGM_CODE_FIXED, 0);
}
"""


RUST = """use std::collections::BTreeMap;
fn main() {
    let words = std::thread::spawn(|| "one two one".split(' ').map(str::to_owned).collect::<Vec<_>>());
    let mut counts = BTreeMap::new();
    for word in words.join().unwrap() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("{counts:?}");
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


def check_sections(root, name, cc, env):
    """Exercise both compile entry points and trace section reachability through ELF relocations."""
    arm = name == 'linux-aarch64'
    target = 'CPPGM_TARGET_AARCH64_LINUX' if arm else 'CPPGM_TARGET_LINUX'

    def run(*args):
        return subprocess.check_output(args, cwd=root, env=env)

    def dead_symbols(file):
        names = run('nm', '--defined-only', file).decode().splitlines()
        return {line.split()[-1] for line in names if ' dead_' in line}

    run(cc, '-std=c11', '-Wall', '-Wextra', '-Werror', '-Iinclude', '-DSECTION_TARGET=' + target,
        Path(__file__).with_name('check_lowir_sections.c').resolve(),
        '-Llib', '-lurc_c_api', '-Wl,-rpath,$ORIGIN/lib', '-o', 'sections')
    (root / 'host.c').write_text("""extern int live_fn(void), live_data, live_bss;
extern const int live_ro;
extern int *const live_ref;
extern _Thread_local int live_tls, live_tbss;
int main(void) {
    return live_fn() != 42 || live_ref != &live_data || live_ro != 42 ||
           live_tls != 42 || live_tbss != 0 || live_bss != 0;
}
""")
    all_dead = {'dead_fn', 'dead_data', 'dead_ro', 'dead_ref', 'dead_bss', 'dead_tls', 'dead_tbss'}
    for level, pic in [('0', '0'), ('3', '1')]:
        legacy = run('./sections', '-1', level, pic)
        for flags in range(4):
            obj = run('./sections', str(flags), level, pic)
            if not flags:
                require(obj == legacy, 'Zero flags changed the legacy object')
            (root / 'sections.o').write_bytes(obj)
            require(dead_symbols('sections.o') == all_dead, 'Missing definitions before linking')
            run(cc, 'host.c', 'sections.o', '-Wl,--gc-sections', '-no-pie' if pic == '0' else '-pie',
                '-o', 'linked')
            run('./linked')
            # A retained dead_fn still needs dead_data, even when data is split.
            expected = set() if arm or flags & 2 else all_dead - {'dead_fn'}
            if not flags & 1:
                expected.update(('dead_fn', 'dead_data'))
            actual = dead_symbols('linked')
            require(actual == expected, f'Unexpected survivors at -O{level}, flags={flags}: {actual}')


def plain_environment():
    return {name: os.environ[name] for name in ('PATH', 'HOME') if name in os.environ}


def rust_sources():
    """The original Rust sources: RUST_SRC, or those of the pinned toolchain."""
    folder = os.environ.get('RUST_SRC')
    if not folder:
        # In this repository rustup takes the pinned toolchain, elsewhere the user's default.
        pinned = subprocess.check_output(['rustc', '--print', 'sysroot'], text=True,
                                         cwd=Path(__file__).resolve().parent, env=plain_environment())
        folder = pinned.strip() + '/lib/rustlib/src/rust'
    folder = Path(folder)
    require((folder / 'library/std/src/lib.rs').is_file(), f'{folder} has no Rust sources')
    return folder


def check_rust(root):
    """Build the Rust libraries as the download's README says, then programs that use them."""
    def run(*args):
        return subprocess.run(args, check=True, cwd=root, env=plain_environment(),
                              stdout=subprocess.PIPE, text=True).stdout

    (root / 'lib/rustlib/src').mkdir(parents=True)
    (root / 'lib/rustlib/src/rust').symlink_to(rust_sources(), target_is_directory=True)
    run('bin/urustc', '--urustc-build-sysroot')
    (root / 'words.rs').write_text(RUST)
    for command in ('bin/urustc', 'bin/urc'):
        for panic in ('abort', 'unwind'):
            run(command, '--edition=2024', '-Copt-level=3', f'-Cpanic={panic}', 'words.rs',
                '-o', 'words')
            require(run('./words') == '{"one": 2, "two": 1}\n', f'Wrong {command} program')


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
        command = ['wasmtime', '--dir', '.', 'bin/urustc.wasm']
        require(run(*command, '--version').startswith('rustc 1.98.0 ('), 'Wrong WASI urustc version')
        (root / 'words.rs').write_text(RUST)
        require(run(*command, '--print', 'file-names', 'words.rs') == 'words\n', 'WASI Rust query')
        linked = subprocess.run([*command, 'words.rs'], cwd=root, stderr=subprocess.PIPE, text=True)
        require(linked.returncode == 1 and 'a WASI command cannot start the linker' in linked.stderr,
                f'WASI Rust linking: {linked.returncode} {linked.stderr}')
        return

    for tool in (*COMMANDS, 'install-wasm-headers', 'cppgm', 'cargo-urc'):
        path = root / 'bin' / tool
        check_machine(path, name)
        require(os.access(path, os.X_OK), f'{tool} is not executable')
    require(run('bin/urustc', '--version').startswith('rustc 1.98.0 ('), 'Wrong urustc version')
    require('--explain-reuse' in run('bin/cargo-urc', 'urc', '--help'), 'Wrong cargo-urc help')
    for alias in ('urc', 'cppgm'):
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
    if not mac:
        check_sections(root, name, cc, env)
    if name == 'linux-x86_64':
        check_rust(root)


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
