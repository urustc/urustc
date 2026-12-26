"""The benchmarks of rustc-perf at a pinned commit, with the crates that their lock files name."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

import public_benchmarks as public

MANIFEST = Path(__file__).resolve().parents[1] / 'benchmarks/rustc-perf.json'
CRATES, PROGRAMS = 'collector/compile-benchmarks', 'collector/runtime-benchmarks'
TARGET = 'x86_64-unknown-linux-gnu'
RETRIES = 3


def manifest():
    return json.loads(MANIFEST.read_text())


def environment(cache, cargo):
    """The variables with which Cargo uses the crates of `cache`, and no configuration of the user."""
    kept = {name: os.environ[name] for name in ('HOME', 'RUSTUP_HOME', 'TMPDIR') if name in os.environ}
    return {**kept, 'LC_ALL': 'C.UTF-8', 'PATH': f'{Path(cargo).parent}:{os.environ["PATH"]}',
            'CARGO_HOME': str(cache / 'cargo-home'), 'GIT_CONFIG_GLOBAL': '/dev/null', 'GIT_CONFIG_NOSYSTEM': '1',
            'CARGO_NET_GIT_FETCH_WITH_CLI': 'true'}


def fetch_sources(cache):
    """Fetches the pinned commit, which Git verifies, and returns its folder."""
    pinned = manifest()
    source = dict(pinned['source'], paths=[*pinned['source']['paths'], *(f'{CRATES}/{name}/' for name in pinned['crates'])])
    cache.mkdir(parents=True, exist_ok=True)
    public.fetch_source('rustc-perf', source, MANIFEST.parent, cache)
    return cache / 'rustc-perf'


def locked(folder):
    """The packages of a lock file that come from elsewhere, with their versions and checksums."""
    packages = tomllib.loads((folder / 'Cargo.lock').read_text())['package']
    return {(each['name'], each['version'], each['source'], each.get('checksum')) for each in packages if 'source' in each}


def fetch_crates(folder, cache, cargo, update_lock=False, targets=(TARGET,)):
    """Fetches the crates that the lock file of `folder` names without mutating the shared source tree.

    Tries `--locked` first. If Cargo needs to prune unused lockfile entries, runs inside a disposable copy and verifies
    against the immutable original `Cargo.lock` on every attempt so no new package can ever be accepted or cached.
    When `update_lock` is true (for a caller-owned private working copy whose local path dependency changed), copies
    the verified pruned `Cargo.lock` back so subsequent `--locked` builds succeed.
    """
    before = locked(folder)
    env = environment(cache, cargo)
    targets = [argument for target in targets for argument in ('--target', target)]
    for _ in range(RETRIES):
        run = subprocess.run([cargo, 'fetch', '--locked', *targets], cwd=folder, env=env,
                             capture_output=True, text=True)
        if not run.returncode:
            return
        with tempfile.TemporaryDirectory(prefix='rustc-perf-fetch-') as scratch:
            root = Path(scratch)
            # Preserve relative path-dependencies such as `../../benchlib` in runtime benchmarks.
            if (folder.parent.parent / 'benchlib').is_dir():
                (root / 'benchlib').symlink_to(folder.parent.parent / 'benchlib', target_is_directory=True)
                copy = root / 'programs' / folder.name
                copy.parent.mkdir(parents=True, exist_ok=True)
            else:
                copy = root / folder.name
            shutil.copytree(folder, copy, symlinks=True)
            run = subprocess.run([cargo, 'fetch', *targets], cwd=copy, env=env,
                                 capture_output=True, text=True)
            if not run.returncode:
                if added := locked(copy) - before:
                    raise RuntimeError(f'{folder.name}: the lock file does not name {sorted(each[:2] for each in added)}')
                if update_lock:
                    shutil.copyfile(copy / 'Cargo.lock', folder / 'Cargo.lock')
                return
    raise RuntimeError(f'{folder.name}: the crates are not available: {run.stderr[-1000:]}')
