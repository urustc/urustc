#!/usr/bin/env python3
"""Check the workspace dependency direction and its three unsafe exceptions."""
import json
from pathlib import Path
import subprocess
import sys
import tomllib

# Only these crates may opt out of the workspace unsafe_code lint.
UNSAFE = {'urc-memory', 'urc-host', 'urc-c-api'}
# Direct local dependencies. Keep the frontends independent of one another,
# the C entry points, the driver and target dispatch.
IR = {'common', 'asm', 'lowir'}
MACHINE = IR | {'lowir-opt', 'machine'}
CODEGEN = IR | {'lowir-opt', 'codegen-native'}
ALLOWED = {
    'memory': set(),
    'host': set(),
    'common': {'memory', 'host'},
    'runtime': {'common'},
    'asm': {'common'},
    'lowir': {'memory', 'common', 'asm'},
    'lowir-opt': {'common', 'lowir'},
    'machine': {'common', 'lowir', 'lowir-opt'},
    'codegen-native': MACHINE | {'memory'},
    'codegen-wasm': MACHINE,
    'backend': CODEGEN | {'host', 'codegen-wasm'},
    'frontend-cpp': MACHINE | {'memory'},
    'frontend-rust': {'common', 'lowir'},
    'driver': CODEGEN | {'backend', 'codegen-wasm', 'frontend-cpp', 'frontend-rust', 'runtime'},
    'c-api': {'host', 'driver'},
}
PACKAGES = {'urc-' + name for name in ALLOWED}


def check_layers(metadata):
    root = Path(metadata['workspace_root'])
    members = {p['name']: p for p in metadata['packages']}
    for missing in sorted(PACKAGES - members.keys()):
        yield f'missing package {missing}'
    for name, package in members.items():
        if name not in PACKAGES:
            yield f'unassigned package {name}'
            continue
        directory = name.removeprefix('urc-')
        if Path(package['manifest_path']) != root / 'crates' / directory / 'Cargo.toml':
            yield f'{name} has moved outside its reviewed directory'
        allowed = {'urc-' + dep for dep in ALLOWED[directory]}
        for dep in package['dependencies']:
            target = dep['name']
            if target in members and target not in allowed:
                yield f'{name} cannot depend on {target}'


def check(metadata):
    root = Path(metadata['workspace_root'])
    workspace = tomllib.loads((root / 'Cargo.toml').read_text())['workspace']
    if workspace['lints']['clippy']['all']['level'] != 'warn':
        yield 'workspace must enable all standard Clippy warnings'
    if workspace['lints']['rust']['unsafe_code'] != 'forbid':
        yield 'workspace must forbid unsafe code'
    members = {p['name']: p for p in metadata['packages']}
    yield from check_layers(metadata)
    for name, package in members.items():
        path = Path(package['manifest_path'])
        lints = tomllib.loads(path.read_text()).get('lints', {})
        if name in UNSAFE:
            for group, key in (('rust', 'unsafe_op_in_unsafe_fn'),
                               ('clippy', 'undocumented_unsafe_blocks'),
                               ('clippy', 'missing_safety_doc')):
                if lints.get(group, {}).get(key) != 'deny':
                    yield f'{name} must deny {key}'
            for section in ('rust', 'clippy'):
                for key, level in workspace['lints'][section].items():
                    if key != 'unsafe_code' and lints.get(section, {}).get(key) != level:
                        yield f'{name} must retain the workspace rule for {key}'
        elif lints.get('workspace') is not True:
            yield f'{name} must inherit the workspace lint policy'


def main():
    metadata = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--no-deps', '--format-version', '1', '--locked', '--offline']))
    errors = list(check(metadata))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f'Checked dependencies and lints on {len(metadata["packages"])} packages', flush=True)
    return subprocess.run([sys.executable, 'tools/unsafe_boundary.py', '--check']).returncode


if __name__ == '__main__':
    sys.exit(main())
