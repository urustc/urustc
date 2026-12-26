"""Compile small crate graphs, with their build scripts and macros, as Cargo would.

A graph declares its crates in the form of the host tool suites' outcomes.json:
a crate or package folder with an edition, features, dependencies, macros and script.
"""
import hashlib
import io
import json
import os
from pathlib import Path
import re
import sys
import tarfile
import threading
import tomllib

from installed import (HERE, HOST, Failure, clean_environment, compile_program, execute, shown,
                       work_folder)

# The original crates of rust-upstream-crates, by group.
SERDE_CORE = {'crate': 'serde_core-1.0.228', 'edition': '2021', 'script': 'serde_core'}
ITOA = {'crate': 'itoa-1.0.18', 'edition': '2021'}
UPSTREAM = {
    'core-crates': {'itoa': ITOA, 'serde_core': SERDE_CORE},
    'alloc-crates': {
        'itoa': ITOA,
        'memchr': {'crate': 'memchr-2.7.6', 'edition': '2021', 'features': ['alloc']},
        'zmij': {'crate': 'zmij-1.0.23', 'edition': '2021', 'script': 'zmij'},
        'serde_core': SERDE_CORE | {'features': ['alloc']},
        'serde_json': {'crate': 'serde_json-1.0.151', 'edition': '2021', 'features': ['alloc'],
                       'script': 'serde_json',
                       'dependencies': ['itoa', 'memchr', 'serde_core', 'zmij']},
    },
    'unicode-crates': {
        'unicode_ident': {'crate': 'unicode-ident-1.0.24', 'edition': '2021'},
        'tinyvec_macros': {'crate': 'tinyvec_macros-0.1.1', 'edition': '2018'},
        'tinyvec': {'crate': 'tinyvec-1.10.0', 'edition': '2018',
                    'features': ['alloc', 'default', 'tinyvec_macros'],
                    'dependencies': ['tinyvec_macros']},
        'unicode_normalization': {'crate': 'unicode-normalization-0.1.25', 'edition': '2018',
                                  'features': ['default', 'std'], 'dependencies': ['tinyvec']},
    },
}
PROBE = '''import json, os, subprocess, sys
command = [os.environ['PROBED_RUSTC'], *sys.argv[1:]]
data = sys.stdin.buffer.read() if '-' in sys.argv[1:] else None
result = subprocess.run(command, input=data)
with open(os.environ['PROBE_LOG'], 'a') as log:
    log.write(json.dumps([sys.argv[1:], data and data.decode(), result.returncode]) + '\\n')
sys.exit(result.returncode)
'''


def locked_crates():
    crates = json.loads((HERE / 'sources.json').read_bytes())['crates']
    return {f"{crate['name']}-{crate['version']}": crate['sha256'] for crate in crates}


def archive(name, sha256):
    """The verified bytes of a crate's original archive."""
    home = Path(os.environ.get('CARGO_HOME') or Path.home() / '.cargo')
    folders = [Path(os.environ['RUST_CRATES'])] if 'RUST_CRATES' in os.environ else []
    folders += [work_folder() / 'archives', *(home / 'registry/cache').glob('*')]
    for folder in folders:
        try:
            data = (folder / f'{name}.crate').read_bytes()
        except OSError:
            continue
        if hashlib.sha256(data).hexdigest() == sha256:
            return data
    raise Failure(f'no archive of {name} matches its lock. Run '
                  f'`python3 {HERE / "graphs.py"} --fetch` or set RUST_CRATES to a folder with it.')


UNPACKING = threading.Lock()


def crate_source(name):
    """The folder of an original crate, unpacked from its locked archive."""
    sha256 = locked_crates()[name]
    folder = work_folder() / 'crates' / sha256[:16] / name
    with UNPACKING:
        if not (folder / '.cargo-checksum.json').exists():
            with tarfile.open(fileobj=io.BytesIO(archive(name, sha256))) as files:
                files.extractall(folder.parent, filter='data')
            # Cargo takes the folder as a source of registry packages with this.
            (folder / '.cargo-checksum.json').write_text(
                json.dumps({'files': {}, 'package': sha256}))
    return folder


def fetch():
    """Downloads the locked archives that this machine lacks."""
    from urllib.request import urlopen
    folder = work_folder() / 'archives'
    folder.mkdir(parents=True, exist_ok=True)
    for name, sha256 in locked_crates().items():
        try:
            archive(name, sha256)
        except Failure:
            crate, version = re.fullmatch(r'(.*?)-(\d.*)', name).groups()
            with urlopen(f'https://static.crates.io/crates/{crate}/{crate}-{version}.crate') as response:
                data = response.read()
            if hashlib.sha256(data).hexdigest() != sha256:
                raise Failure(f'the download of {name} does not match its lock') from None
            (folder / f'{name}.crate').write_bytes(data)
            print(f'fetched {name}')


def lesson_folder(group, origin):
    """The folder beside `group` of the lesson with this original name."""
    lessons = json.loads((HERE / 'catalog.json').read_bytes())['lessons']
    lesson = next(row for row in lessons if row['origin'] == origin)
    return group.parent / lesson.get('directory', lesson['feature'])


def package_folder(group, path):
    """A package of the suite, or of the lesson whose original folder it names."""
    if original := re.match(r'\.\./(pa\d+)/', path):
        group, path = lesson_folder(group, original[1]), path[original.end():]
    return (group / path).resolve()


def package(item, group):
    """A declared item's folder and the package variables of its manifest."""
    if 'crate' in item:
        folder = crate_source(item['crate'])
        manifest = tomllib.loads((folder / 'Cargo.toml').read_text())['package']
    else:
        folder = package_folder(group, item['package'])
        manifest = {'name': folder.name, 'version': '0.0.0'}
    version, _, pre = manifest['version'].partition('+')[0].partition('-')
    major, minor, patch = version.split('.')
    fields = {'name': manifest['name'], 'version': manifest['version'], 'version_major': major,
              'version_minor': minor, 'version_patch': patch, 'version_pre': pre,
              'authors': ':'.join(manifest.get('authors', []))}
    for name in ('description', 'homepage', 'repository', 'license', 'rust-version', 'readme'):
        value = manifest.get(name, '')
        fields[name.replace('-', '_')] = value if isinstance(value, str) else ''
    fields['license_file'] = manifest.get('license-file', '')
    env = {f'CARGO_PKG_{name.upper()}': str(value) for name, value in fields.items()}
    return folder, env | {'CARGO_MANIFEST_DIR': str(folder),
                          'CARGO_MANIFEST_PATH': str(folder / 'Cargo.toml')}


class Graph:
    """The crates of one suite, each compiled when first asked for.

    As Cargo does, it compiles what a macro crate or a build script uses apart, for the
    host. Those unwind, as far as the compiler can.
    """

    def __init__(self, driver, group, declared, folder):
        self.driver, self.group, self.folder = driver, group, folder
        self.libraries = declared.get('libraries', {})
        self.macros = {macro['name']: macro for macro in declared.get('macros', [])}
        self.scripts = {script['name']: script for script in declared.get('scripts', [])}
        self.built, self.lock = {}, threading.RLock()

    def once(self, kind, name, build):
        with self.lock:
            if (kind, name) not in self.built:
                self.built[kind, name] = build()
            return self.built[kind, name]

    def features(self, item):
        return [part for name in item.get('features', ())
                for part in ('--cfg', f'feature="{name}"')]

    def options(self, item, host=False):
        """How a crate names what it uses: its libraries and macro crates."""
        used = [(name, self.library(name, host)) for name in
                (*item.get('dependencies', ()), *item.get('crates', ()))]
        used += [(name, self.macro(name)) for name in item.get('macros', ())]
        named = [part for name, path in used for part in ('--extern', f'{name}={path}')]
        folders = [self.output(host), self.output(True)]
        return [f"-Cpanic={'unwind' if host else 'abort'}",
                *(part for folder in folders for part in ('-L', f'dependency={folder}')), *named]

    def output(self, host):
        folder = self.folder / ('host' if host else 'target')
        folder.mkdir(exist_ok=True)
        return folder

    def compile(self, name, item, crate_type, host):
        source, env = package(item, self.group)
        output = self.output(host) / f"lib{name}.{'so' if crate_type == 'proc-macro' else 'rlib'}"
        script = self.run_script(item['script'], item) if 'script' in item else None
        # A named linker is the system's, also on a machine with LLVM's. Both have to leave a library its metadata.
        extra = ['-Clinker=cc'] if crate_type == 'proc-macro' else []
        if script:
            env['OUT_DIR'] = script['out_dir']
            for line in script['stdout'].splitlines():
                key, _, value = re.sub(r'^cargo::?', '', line).partition('=')
                if key == 'rustc-cfg':
                    extra += ['--cfg', value]
                elif key == 'rustc-env':
                    env.update([value.split('=', 1)])
        compile_program(
            [self.driver, '--crate-name', name, f"--edition={item['edition']}",
             f'--crate-type={crate_type}', '--cap-lints=allow', *self.features(item), *extra,
             *self.options(item, host), source / item.get('root', 'src/lib.rs'), '-o', output],
            source, clean_environment(RUSTC_BOOTSTRAP='1', CARGO_CRATE_NAME=name, **env))
        return output

    def library(self, name, host=False):
        item = self.libraries[name]
        return self.once(host, name, lambda: self.compile(name, item, 'lib', host))

    def macro(self, name):
        item = self.macros[name]
        return self.once('macro', name, lambda: self.compile(name, item, 'proc-macro', True))

    def run_script(self, name, item=None):
        """Compiles and runs a build script under the contract of Cargo."""
        return self.once('script', name, lambda: self.script(name, item or self.scripts[name]))

    def script(self, name, item):
        source, env = package(item, self.group)
        folder = self.folder / f'script-{name}'
        (folder / 'out').mkdir(parents=True)
        program, log, probe = folder / 'build', folder / 'probes', folder / 'rustc'
        compile_program(
            [self.driver, '--crate-name', 'build_script_build', f"--edition={item['edition']}",
             '--cap-lints=allow', *self.features(item), source / 'build.rs',
             '-o', program],
            source, clean_environment(CARGO_CRATE_NAME='build_script_build', **env))
        (folder / 'probe.py').write_text(PROBE)
        probe.write_text(f'#!/bin/sh\nexec "{sys.executable}" "{folder}/probe.py" "$@"\n')
        probe.chmod(0o755)
        env |= {f"CARGO_FEATURE_{feature.upper().replace('-', '_')}": '1'
                for feature in item.get('features', ())}
        env |= {'OUT_DIR': str(folder / 'out'), 'TARGET': HOST.name, 'HOST': HOST.name, 'NUM_JOBS': '1',
                'OPT_LEVEL': '0', 'DEBUG': 'false', 'PROFILE': 'debug', 'CARGO': 'cargo',
                'RUSTC': str(probe), 'PROBED_RUSTC': str(self.driver), 'PROBE_LOG': str(log)}
        result = execute([program], source, clean_environment(**self.target_options(), **env))
        out = folder / 'out'
        probes = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
        return {'status': result.returncode, 'stdout': result.stdout.decode(),
                'stderr': result.stderr.decode(errors='replace'), 'out_dir': str(out),
                'probes': probes, 'source': source,
                'files': {str(path.relative_to(out)): hashlib.sha256(path.read_bytes()).hexdigest()
                          for path in sorted(out.rglob('*')) if path.is_file()}}

    def target_options(self):
        """The target's configuration as the variables of a build script."""
        def ask():
            result = execute([self.driver, '--print=cfg', '-Cpanic=abort'], self.folder,
                             clean_environment())
            if result.returncode:
                raise Failure(f'--print=cfg: {shown(result.stderr)}')
            values = {}
            for line in result.stdout.decode().splitlines():
                key, _, value = line.partition('=')
                values.setdefault(key.upper().replace('-', '_'), []).append(value.strip('"'))
            return {f'CARGO_CFG_{key}': ','.join(found) for key, found in values.items()}
        return self.once('options', '', ask)


if __name__ == '__main__':
    if sys.argv[1:] != ['--fetch']:
        sys.exit(f'usage: {sys.argv[0]} --fetch')
    fetch()
