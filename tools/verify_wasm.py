#!/usr/bin/env python3
"""Use the Rust WASI command to reproduce the historical cppgm release."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def release_inputs(package, inputs):
    revision = json.loads((ROOT / 'validation/baseline.json').read_bytes())['revision']
    manifest = json.loads((package / 'manifest.json').read_bytes())
    provenance = json.loads((package / 'wasm-reference-provenance.json').read_bytes())
    if (manifest['revision'] != revision or provenance['source_sha'] != revision
            or manifest['dirty'] or provenance['dirty']):
        raise ValueError('WASI reference does not match the pinned compiler revision')
    # Use the verified release archive's input extractor. It checks the
    # manifest, bundle and individual paths and hashes before unpacking.
    subprocess.run([sys.executable, package / 'unpack_wasi_inputs.py', package, inputs], check=True)
    expected = {row['source']: row['sha256'] for row in provenance['compilation']}
    # Provenance also covers the course tools, which have extra sources.
    return manifest, {source: expected[source] for source in manifest['sources']}


def build(args, inputs, manifest, compiler, expected=None):
    outputs = inputs / 'w1'
    outputs.mkdir()
    module = inputs.parent / 'compiler.cwasm'
    stack = ['-W', 'max-wasm-stack=8388608']
    subprocess.run([args.wasmtime, 'compile', *stack, compiler, '-o', module], check=True)
    # The precompiled file is private to this run and was just produced by
    # the same Wasmtime executable. Only the input tree is visible to WASI.
    command = [args.wasmtime, 'run', '--allow-precompiled', *stack, '--dir', f'{inputs}::.',
               module, *manifest['flags']]

    def compile_object(source):
        output = 'w1/' + source.replace('/', '__') + '.o'
        subprocess.run([*command, '-c', source, '-o', output],
                       cwd=inputs, check=True)
        if expected is not None and digest(inputs / output) != expected[source]:
            raise ValueError(f'Object mismatch for {source}')
        return output

    # The release links in manifest order, independent of job completion order.
    with ThreadPoolExecutor(args.jobs) as pool:
        objects = list(pool.map(compile_object, manifest['sources']))
    target = 'w1/cppgm.wasm'
    subprocess.run([*command, *objects, *manifest['link_flags'], '-o', target], cwd=inputs, check=True)
    return inputs / target


def reproduce(args, directory):
    inputs = directory / 'inputs'
    manifest, expected = release_inputs(args.package, inputs)
    if len(manifest['sources']) != len(expected) or set(manifest['sources']) != set(expected):
        raise ValueError('WASI source list differs from release provenance')
    seed = build(args, inputs, manifest, args.compiler)
    print(f'Rust-seeded cppgm.wasm ({digest(seed)})', flush=True)
    # The next compiler must read the same sources and produce fresh files.
    compiler = directory / 'seed.wasm'
    seed.rename(compiler)
    shutil.rmtree(inputs / 'w1')
    rebuilt = build(args, inputs, manifest, compiler, expected)
    actual = digest(rebuilt)
    if actual != digest(args.package / 'bin/cppgm.wasm'):
        raise ValueError(f'Linked compiler mismatch, got {actual}')
    print(f'{len(expected)} objects and linked cppgm.wasm matched ({actual})')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path, help='Rust WASI command built with make wasm')
    parser.add_argument('package', type=Path, help='verified, extracted official WASI release')
    parser.add_argument('--wasmtime', default='wasmtime', help='executable on PATH or absolute path')
    parser.add_argument('--jobs', type=int, default=4)
    parser.add_argument('--work-dir', type=Path, default=Path.cwd())
    args = parser.parse_args()
    with TemporaryDirectory(dir=args.work_dir.resolve(), prefix='wasm-check-') as temp:
        reproduce(args, Path(temp))


if __name__ == '__main__':
    main()
