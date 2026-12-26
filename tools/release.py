#!/usr/bin/env python3
"""Create and verify release archives for the checked-out urustc revision."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
from tempfile import TemporaryDirectory
import tomllib

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
TAG = f'v{VERSION}'
TARGETS = {
    'linux-x86_64': ('Linux', 'x86_64'),
    'linux-aarch64': ('Linux', 'aarch64'),
    'macos-x86_64': ('Darwin', 'x86_64'),
    'macos-arm64': ('Darwin', 'arm64'),
}
WASI = 'wasm32-wasip1'
SOURCES = ('source', 'source-with-tests')
STAGES = ('pptoken', 'posttoken', 'ppexpr', 'preproc', 'abimangle', 'lowir', 'lowiropt', 'lowir2native')
COMMANDS = ('urc', 'urustc', *STAGES)
HEADERS = ('lowir_interface', 'lowir_c_vocabulary', 'lowir_records', 'lowir_model',
           'lowir_local_model', 'ir_symbol_model')
ABI5 = Path('validation/suite/dev/src')
API = Path('crates/c-api/include')


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def provenance(archive, revision, **fields):
    record = dict(schema=1, tag=TAG, source_sha=revision, archive=archive.name,
                  sha256=digest(archive), **fields)
    archive.with_name(archive.name.removesuffix('.tar.gz') + '-provenance.json').write_text(
        json.dumps(record, indent=2, sort_keys=True) + '\n')


def check_sources(archive, revision, full):
    # Check the actual archive against Git independently of pathspec matching.
    prefix = f'urustc-{TAG}/'
    with tarfile.open(archive, 'r|gz') as tar:
        paths = {member.name.removeprefix(prefix) for member in tar if not member.isdir()}
    tracked = output('git', 'ls-tree', '-r', '-z', '--name-only', revision, '--',
                     'crates', 'validation/suite', 'assignments', 'tools').rstrip('\0').split('\0')
    expected = set(tracked)
    if not full:
        expected = {p for p in tracked if p.startswith('crates/')
                    and p.split('/')[2] not in ('tests', 'examples')}
        expected.update(str(ABI5 / f'{name}.h') for name in HEADERS)
        expected.add('tools/wasm.sh')
    found = {p for p in paths if p.startswith(('crates/', 'validation/suite/', 'assignments/', 'tools/'))}
    if found != expected:
        raise ValueError(f'{archive.name} has unexpected or missing files: {sorted(found ^ expected)[:5]}')
    if any(p.startswith(('course/', 'validation/cppgm/', '.git/')) for p in paths):
        raise ValueError(f'{archive.name} includes historical or checkout files')


def sources(destination, revision):
    # Explicit roots keep the submodule, generated products and CI controls out.
    core = ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'rustfmt.toml', 'crates',
            'LICENSE', 'NOTICE', 'README.md', 'doc', 'Makefile', 'tools/wasm.sh']
    minimal = [':(exclude,glob)crates/*/tests/**', ':(exclude,glob)crates/*/examples/**',
               *(str(ABI5 / f'{name}.h') for name in HEADERS)]
    full = ['assignments', 'notes', 'tools', 'validation/suite', 'validation/README.md',
            'validation/features.toml', 'validation/baseline.json', 'validation/differences.json']
    for kind, extra in zip(SOURCES, (minimal, full), strict=True):
        archive = destination / f'urustc-{TAG}-{kind}.tar.gz'
        subprocess.run(['git', 'archive', '--format=tar.gz', '--prefix', f'urustc-{TAG}/',
                        '-o', archive, revision, '--', *core, *extra], cwd=ROOT, check=True)
        check_sources(archive, revision, full=kind == 'source-with-tests')
        provenance(archive, revision, variant=kind)


def runtime_notices(root):
    for name in ('LICENSE', 'NOTICE', 'doc/llvm-license.txt'):
        (root / name).parent.mkdir(exist_ok=True)
        shutil.copyfile(ROOT / name, root / name)
    path = Path('crates/runtime/src/wasi-c23/licenses')
    shutil.copytree(ROOT / path, root / path)
    rust = Path(output('rustc', '--print', 'sysroot')) / 'share/doc/rust'
    shutil.copytree(rust / 'licenses', root / 'licenses/rust/licenses')
    shutil.copyfile(rust / 'COPYRIGHT-library.html', root / 'licenses/rust/COPYRIGHT-library.html')
    licenses = ROOT / 'doc/release-licenses'
    for name, info in json.loads((licenses / 'sources.json').read_text()).items():
        if digest(licenses / name) != info['sha256']:
            raise ValueError(f'Wrong license file {name}')
    shutil.copytree(licenses, root / 'licenses/runtime')


def pack(root, archive, epoch):
    def normalize(entry):
        entry.uid = entry.gid = 0
        entry.uname = entry.gname = ''
        entry.mtime = epoch
        entry.mode = 0o755 if entry.isdir() or '/bin/' in entry.name else 0o644
        return entry

    with archive.open('wb') as sink, gzip.GzipFile(filename='', mode='wb', fileobj=sink,
                                                    mtime=0, compresslevel=6) as gz:
        with tarfile.open(mode='w|', fileobj=gz) as tar:
            tar.add(root, arcname=root.name, filter=normalize)


def rust_usage(name):
    if name.startswith('macos'):
        return ['The urustc command compiles Rust for x86-64 and Arm64 Linux and for WASI, not for macOS.']
    return ['The urustc command takes the options of rustc 1.98.0. Build its libraries once, from',
            'the rust-src component of that toolchain, in the folder with this file:',
            '  mkdir -p lib/rustlib/src',
            '  ln -s "$(rustc +1.98.0 --print sysroot)/lib/rustlib/src/rust" lib/rustlib/src/rust',
            '  bin/urustc --urustc-build-sysroot',
            'Then run bin/urustc --edition=2024 example.rs, or set RUSTC to its path for Cargo.',
            'For modules, set WASI_SDK_PATH to a WASI SDK and pass --target wasm32-wasip1 to both.']


def wasm_rust_usage():
    return ['The urustc command takes the options of rustc 1.98.0. It links programs for WASI, and',
            'writes libraries for x86-64 Linux. A WASI command cannot start another linker or a',
            'procedural macro. Build its standard library once, from the rust-src component of that',
            'toolchain, in the folder with this file:',
            '  mkdir -p lib/rustlib/src',
            '  sources="$(rustc +1.98.0 --print sysroot)/lib/rustlib/src/rust"',
            '  wasmtime --dir . --dir "$sources::lib/rustlib/src/rust" bin/urustc.wasm \\',
            '    --target wasm32-wasip1 --urustc-build-sysroot',
            'Then build a program with the C library of a WASI SDK, which WASI_SDK_PATH names:',
            '  wasmtime --dir . --dir "$WASI_SDK_PATH::/sdk" --env WASI_SDK_PATH=/sdk \\',
            '    bin/urustc.wasm --target wasm32-wasip1 --edition=2024 example.rs',
            'Without --target, both commands are for x86-64 Linux, where it compiles libraries only.',
            'A program that nests deeply can need wasmtime -W max-wasm-stack=16777216.']


def binary(destination, revision, name, build, cxx):
    wasm = name == WASI
    if not wasm and (platform.system(), platform.machine()) != TARGETS[name]:
        raise ValueError(f'{name} must be packaged on its native runner')
    with TemporaryDirectory() as temp:
        root = Path(temp) / f'urustc-{TAG}-{name}'
        (root / 'bin').mkdir(parents=True)
        runtime_notices(root)
        host = output(cxx, '--version').splitlines()[0]
        rust = output('rustc', '--version')
        lines = [f'urustc {TAG} for {name}', f'https://github.com/urustc/urustc/tree/{revision}',
                 rust, f'Host configuration: {host}', '']
        if wasm:
            for command in COMMANDS:
                file = command + '.wasm'
                shutil.copyfile(build / file, root / 'bin' / file)
            lines += ['WASI Preview 1 commands built with WASI SDK 34.',
                      'Run wasmtime bin/urc.wasm --version',
                      'Run wasmtime --dir . bin/urc.wasm --emit-lowir example.cpp -o example.lowir',
                      'Supply project headers and any target sysroot under an accessible directory.',
                      *wasm_rust_usage()]
        else:
            for command in (*COMMANDS, 'cppgm', 'cargo-urc', 'install-wasm-headers'):
                shutil.copyfile(build / command, root / 'bin' / command)
            (root / 'lib').mkdir()
            for ext in ('a', 'dylib' if name.startswith('macos') else 'so'):
                file = f'liburc_c_api.{ext}'
                shutil.copyfile(build / file, root / 'lib' / file)
            # Materialize the shared ABI 5 headers as ordinary files in native downloads.
            shutil.copytree(ROOT / API, root / 'include')
            lines += ['The urc and cppgm commands select the same C and C++ compiler.',
                      *rust_usage(name),
                      'Run bin/urc --version and bin/urc -O3 -c example.cpp -o example.o',
                      'Hosted builds use the system C++ toolchain and standard library headers.',
                      'Include lowir_interface.h and link liburc_c_api for the LowIR C API.']
        (root / 'README.txt').write_text('\n'.join(lines) + '\n')
        archive = destination / (root.name + '.tar.gz')
        pack(root, archive, int(output('git', 'show', '-s', '--format=%ct', revision)))
        provenance(archive, revision, platform=name, rustc=rust, host=host,
                   rust_target=WASI if wasm else output('rustc', '-vV').split('host: ')[1].splitlines()[0])


def verify(directory, revision):
    sums = []
    for kind in (*TARGETS, WASI, *SOURCES):
        prefix = f'urustc-{TAG}-{kind}'
        archive = directory / (prefix + '.tar.gz')
        record = directory / (prefix + '-provenance.json')
        info = json.loads(record.read_text())
        sha = digest(archive)
        if (info['source_sha'], info['tag'], info['archive'], info['sha256']) != (
                revision, TAG, archive.name, sha):
            raise ValueError(f'Wrong provenance for {archive.name}')
        sums.extend((f'{sha}  {archive.name}', f'{digest(record)}  {record.name}'))
    if {p.name for p in directory.iterdir() if p.name != 'SHA256SUMS'} != {s[66:] for s in sums}:
        raise ValueError('Unexpected release files')
    (directory / 'SHA256SUMS').write_text('\n'.join(sorted(sums, key=lambda s: s[66:])) + '\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('kind', choices=['sources', *TARGETS, WASI, 'verify'])
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--build', type=Path)
    parser.add_argument('--cxx', default='c++')
    parser.add_argument('--tag', default=TAG)
    args = parser.parse_args()
    revision = output('git', 'rev-parse', 'HEAD')
    if args.tag != TAG:
        parser.error(f'{args.tag} does not match workspace {TAG}')
    if output('git', 'status', '--porcelain', '--untracked-files=no'):
        parser.error('release inputs must match HEAD')
    folder = args.output.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    if args.kind == 'sources':
        sources(folder, revision)
    elif args.kind == 'verify':
        verify(folder, revision)
    elif args.build:
        binary(folder, revision, args.kind, args.build, args.cxx)
    else:
        parser.error('binary packages require --build')


if __name__ == '__main__':
    main()
