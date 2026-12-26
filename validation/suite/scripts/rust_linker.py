"""Use one Linux x86-64 linker for Rust benchmark builds, including Cargo's build scripts."""
import copy
from functools import cache
import os
from pathlib import Path
import subprocess

import benchmark_timing as timing


class Linker:
    def __init__(self, sysroot):
        tools = sysroot / 'lib/rustlib/x86_64-unknown-linux-gnu/bin'
        driver, binary = tools / 'gcc-ld/ld.lld', tools / 'rust-lld'
        for path in (driver, binary):
            if not path.is_file() or not os.access(path, os.X_OK):
                raise ValueError(f'Rust benchmarks require the reference toolchain’s linker at {path}')
        # The cc driver searches -B ahead of PATH. Request the same linker even
        # when only one compiler would select LLD by default.
        self.flags = [f'-Clink-arg=-B{driver.parent}', '-Clink-arg=-fuse-ld=lld']
        self.identity = dict(version=subprocess.check_output([driver, '--version'], text=True).strip(),
                             driver_sha256=timing.sha(driver), sha256=timing.sha(binary))

    def through(self, driver, *options):
        """The same linker for another target, whose C compiler `driver` starts it.

        Cargo ignores a target's own flags when it is given flags for every target, so these have to be all of them.
        """
        other = copy.copy(self)
        options = [f'-Clink-arg={option}' for option in options if not option.startswith('-fuse-ld')]
        other.flags = [f'-Clinker={driver}', *options, *self.flags]
        return other

    def unused(self):
        """For a target whose programs the compilers link themselves."""
        other = copy.copy(self)
        other.flags = []
        return other

    def cargo(self):
        """Keep a sysroot path with spaces in one argument."""
        return {'CARGO_ENCODED_RUSTFLAGS': '\x1f'.join(self.flags)}


@cache
def bundled(rustc):
    try:
        root = subprocess.check_output([rustc, '--print', 'sysroot'], text=True).strip()
        return Linker(Path(root).resolve())
    except (OSError, subprocess.CalledProcessError) as error:
        raise ValueError(f'could not identify the linker bundled with {rustc}: {error}') from error


def for_compilers(compilers):
    """An urustc-only comparison uses the active Rust toolchain."""
    return bundled(next((tool for tool in compilers if Path(tool).name == 'rustc'), 'rustc'))
