"""Build a compiler with itself, and require that it then reproduces itself.

The compiler under test is the seed. Cargo builds the compiler's own workspace with it
(stage 1), then the same sources with that result (stage 2). Each stage compiles against a
standard library that its compiler built. Both stages must have the same bytes, and stage 1
must pass every ordinary check of the course.
"""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import threading

from cargo_suite import Pinned
from installed import (HERE, Failure, clean_environment, digest, execute, install,
                       installed_files, prune, shown, work_folder)

# What a compiler prints for something that it left unproven or gave a stub.
RECORD = re.compile(rb'(?m)^bringup-[a-z]+\t.*$')
# A command that Cargo ran: its environment, then the program.
RUNNING = re.compile(r'(?ms)^ +Running `(.*?)`$')
VARIABLE = re.compile(r"[A-Za-z_][A-Za-z0-9_]*=(?:'[^']*'|\\.|[^' \\])* ")
LIMIT = 3600


def source_folder():
    """The workspace of the compiler under test."""
    root = HERE.parents[2]
    folder = Path(os.environ.get('RUST_COMPILER_SOURCE') or root).resolve()
    if not (folder / 'Cargo.toml').is_file() or not (folder / 'Cargo.lock').is_file():
        raise Failure('set RUST_COMPILER_SOURCE to the Cargo workspace of the compiler')
    return folder


def frozen(cargo, folder):
    """A digest of the workspace's own packages, which must not change between the stages."""
    command = [cargo, 'metadata', '--no-deps', '--offline', '--locked', '--format-version=1']
    result = execute(command, folder, clean_environment())
    if result.returncode:
        raise Failure(f'cargo metadata exited {result.returncode}: {shown(result.stderr)}')
    paths = {folder / 'Cargo.toml', folder / 'Cargo.lock', folder / '.cargo/config.toml'}
    for package in json.loads(result.stdout)['packages']:
        manifest = Path(package['manifest_path'])
        paths.add(manifest)
        for target in package['targets']:
            source = Path(target['src_path'])
            within = source.parent if source.parent != manifest.parent else source
            paths.update(within.rglob('*') if within.is_dir() else [within])
    files = sorted(path for path in paths if path.is_file())
    return digest(*(part for path in files for part in (bytes(path), path.read_bytes())))


def outputs(target):
    """The executables, libraries and macro crates of a build, by name."""
    release = target / 'release'
    found = [path for path in release.iterdir() if path.is_file() and os.access(path, os.X_OK)]
    found += [path for path in (release / 'deps').iterdir() if path.suffix in ('.rlib', '.so')]
    found += release.glob('build/*/build-script-build')
    return {str(path.relative_to(release)): digest(path.read_bytes()) for path in found}


def differing(first, second):
    return sorted(name for name in first.keys() | second.keys()
                  if first.get(name) != second.get(name))


def program(command):
    """The program that one of Cargo's commands starts, after its variables."""
    at = 0
    while found := VARIABLE.match(command, at):
        at = found.end()
    return command[at:].split(' ', 1)[0]


def check_log(log, driver):
    """Every unit was compiled by `driver`, and none has a bring-up record."""
    if record := RECORD.search(log):
        raise Failure(f'a unit left a bring-up record: {shown(record[0])}')
    programs = [program(command) for command in RUNNING.findall(log.decode(errors='replace'))]
    other = {name for name in programs
             if name != str(driver) and Path(name).name != 'build-script-build'}
    if other or str(driver) not in programs:
        raise Failure(f'the stage also ran {", ".join(sorted(other)) or "no compiler"}')


def build(cargo, driver, source, target):
    """Builds the workspace with `driver` in the release profile."""
    env = clean_environment(RUSTC=str(driver), CARGO_INCREMENTAL='0')
    command = [cargo, 'build', '-vv', '--release', '--workspace', '--bins', '--offline',
               '--locked', '--target-dir', target]
    result = execute(command, source, env, timeout=LIMIT)
    if result.returncode:
        errors = re.findall(rb'(?m)^error.*(?:\n.*){0,3}', result.stderr)
        raise Failure(f'cargo build exited {result.returncode}: '
                      f'{shown(errors[0] if errors else result.stderr[-300:])}')
    check_log(result.stderr, driver)
    return result.stderr


class Bootstrap:
    """The two stages, built at one path. Stage 1 is kept for later runs of its checks."""

    def __init__(self, lesson):
        self.lesson, self.source, self.cargo = lesson, source_folder(), Pinned().cargo
        self.sources = frozen(self.cargo, self.source)
        key = digest(lesson.compiler.read_bytes(), self.sources.encode(), bytes(self.source))
        self.root = work_folder() / 'stages' / key[:20]
        self.lock, self.failed = threading.Lock(), False

    def build(self, driver, name):
        """Builds a stage and gives its folder a name."""
        target, kept = self.root / 'target', self.root / name
        for folder in (target, kept):
            shutil.rmtree(folder, ignore_errors=True)
        log = build(self.cargo, driver, self.source, target)
        target.rename(kept)
        return kept, log

    def stage1(self):
        """The folder of stage 1, which the first check that needs it builds."""
        with self.lock:
            if self.failed:
                raise Failure('stage 1 did not build')
            if not (self.root / 'used').exists():
                self.failed = True
                self.root.mkdir(parents=True, exist_ok=True)
                prune(self.root.parent)
                _, log = self.build(install(self.lesson.compiler), 'stage1')
                (self.root / 'log').write_bytes(log)
                self.failed = False
            (self.root / 'used').touch()
            return self.root / 'stage1'

    def compiler(self, target):
        """The stage's build of the compiler under test."""
        path = target / 'release' / self.lesson.compiler.name
        if not path.is_file():
            raise Failure(f'the workspace builds no executable {self.lesson.compiler.name}')
        return path

    def libraries(self, _):
        """The seed and stage 1 build the same standard library."""
        target = self.stage1()
        first = installed_files(install(self.lesson.compiler))
        second = installed_files(install(self.compiler(target)))
        if different := differing(first, second):
            raise Failure(f"stage 1 builds other libraries than the seed: {', '.join(different)}")

    def ladder(self, _):
        """Stage 1 passes the ordinary checks of every lesson."""
        target = self.stage1()
        release = target / 'release'
        tools = release if (release / 'lowir2native').is_file() else self.lesson.tools
        command = [sys.executable, HERE / 'grade.py', self.compiler(target), '--all-lessons',
                   '--jobs', str(self.lesson.jobs), *(['--bin-dir', tools] if tools else [])]
        env = os.environ | {'RUST_WORK': str(work_folder())}
        result = subprocess.run(command, env=env, capture_output=True, timeout=LIMIT)
        if result.returncode:
            raise Failure(f'stage 1 fails ordinary checks:\n{result.stderr.decode()[-4000:]}')

    def reproduced(self, _):
        """Stage 2 is stage 1, and the comparison notices what it has to."""
        target = self.stage1()
        again, _ = self.build(install(self.compiler(target)), 'stage2')
        if frozen(self.cargo, self.source) != self.sources:
            raise Failure('the sources changed between the stages')
        first, second = outputs(target), outputs(again)
        if different := differing(first, second):
            raise Failure(f"stage 2 differs from stage 1 in {', '.join(different)}")
        self.controls(again, first)
        shutil.rmtree(again)

    def controls(self, target, first):
        """A changed executable and a bring-up record are both rejected."""
        path = self.compiler(target)
        with path.open('r+b') as stream:
            stream.seek(path.stat().st_size // 2)
            byte = stream.read(1)[0]
            stream.seek(-1, os.SEEK_CUR)
            stream.write(bytes([byte ^ 1]))
        if differing(first, outputs(target)) != [path.name]:
            raise Failure('the comparison does not notice a changed executable')
        log = (self.root / 'log').read_bytes()
        try:
            check_log(log + b'bringup-unproven\tnegative\tcontrol\n', install(self.lesson.compiler))
        except Failure:
            return
        raise Failure('the build accepts a bring-up record')


def self_hosting(lesson):
    """The checks of a compiler that builds itself. They share stage 1."""
    stages = Bootstrap(lesson)
    yield 'stage1', lambda _: stages.stage1() and None
    yield 'stage1/libraries', stages.libraries
    yield 'stage1/ordinary-checks', stages.ladder
    yield 'stage2', stages.reproduced
