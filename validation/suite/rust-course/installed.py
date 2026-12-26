"""Install a Rust compiler over the original libraries and run programs built with it.

The suites of whole programs give the compiler the command line that people and
Cargo give rustc. The compiler first builds its own sysroot from the Rust sources.
"""
from collections import namedtuple
import contextlib
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import signal
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
# What programs are compiled for: the target's name, the compiler's options that choose its
# linker, the command that runs a program of it here, and the status of one that aborts.
Target = namedtuple('Target', 'name linking runner abort', defaults=(-signal.SIGABRT,))
HOST = Target(f'{platform.machine()}-unknown-linux-gnu', (), ())
# The target that the programs of most lessons declare.
TARGET = 'x86_64-unknown-linux-gnu'
RUST = '1.98.0'
KEPT = 2
IDLE = 3600


class Failure(Exception):
    """A check that did not hold."""


def digest(*parts):
    state = hashlib.sha256()
    for part in parts:
        state.update(len(part).to_bytes(8, 'little') + part)
    return state.hexdigest()


def work_folder():
    """Where installations, crates and the pinned compiler's results are kept."""
    if named := os.environ.get('RUST_WORK'):
        return Path(named).resolve()
    root = HERE.parents[2]
    return root / 'target/rust-suites' if (root / 'Cargo.toml').is_file() else HERE.parent / 'work'


def pinned_rustc():
    """The rustc of the pinned toolchain, whatever toolchain is the default here."""
    path = ''
    if rustup := shutil.which('rustup'):
        path = subprocess.run([rustup, 'which', '--toolchain', RUST, 'rustc'],
                              capture_output=True, text=True).stdout.strip()
    return path or shutil.which('rustc') or 'rustc'


def rust_library():
    """The `library` folder of the pinned rust-src component."""
    folder = os.environ.get('RUST_SRC')
    if folder is None:
        root = subprocess.run([pinned_rustc(), '--print', 'sysroot'], capture_output=True, text=True)
        folder = Path(root.stdout.strip() or '/') / 'lib/rustlib/src/rust'
    library = Path(folder).resolve() / 'library'
    if not (library / 'core/src/lib.rs').is_file() or not (library / 'vendor').is_dir():
        raise Failure(f'{library} has no Rust {RUST} sources. Run `rustup component add rust-src '
                      f'--toolchain {RUST}` or set RUST_SRC to the folder that has `library`.')
    return library


def clean_environment(**extra):
    """The variables a compiler or program may depend on, and no others."""
    kept = ('PATH', 'HOME', 'RUSTUP_HOME', 'CARGO_HOME', 'RUSTUP_TOOLCHAIN', 'TMPDIR', 'WASI_SDK_PATH')
    env = {name: os.environ[name] for name in kept if name in os.environ}
    return env | {'LC_ALL': 'C.UTF-8'} | extra


def execute(command, cwd, env, data=b'', timeout=120):
    """Runs a command in a process group of its own, which a timeout ends whole."""
    child = subprocess.Popen(command, cwd=cwd, env=env, stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    try:
        out, err = child.communicate(data, timeout=timeout)
    except subprocess.TimeoutExpired:
        os.killpg(child.pid, signal.SIGKILL)
        child.communicate()
        raise Failure(f'{Path(command[0]).name} ran longer than {timeout} s') from None
    return subprocess.CompletedProcess(command, child.returncode, out, err)


def shown(data):
    """The start of some output, for a report."""
    return data[:300].decode(errors='replace').strip()


def prune(folder):
    """Removes all but the installations used last."""
    found = []
    for used in folder.glob('*/used'):
        # Another suite may be removing the same ones.
        with contextlib.suppress(FileNotFoundError):
            found.append((used.stat().st_mtime, used.parent))
    for last, root in sorted(found, reverse=True)[KEPT:]:
        if time.time() - last > IDLE:
            shutil.rmtree(root, ignore_errors=True)


def install(compiler, last=None, folder=None):
    """The path of `compiler` in a sysroot that it built, up to the library `last`."""
    library, folder = rust_library(), folder or work_folder() / 'toolchains'
    root = folder / digest(compiler.read_bytes(), (last or '').encode(), bytes(library))[:20]
    driver = root / 'bin/urustc'
    if not (root / 'used').exists():
        folder.mkdir(parents=True, exist_ok=True)
        prune(folder)
        with tempfile.TemporaryDirectory(dir=folder) as temp:
            built = Path(temp) / 'toolchain'
            (built / 'bin').mkdir(parents=True)
            shutil.copy2(compiler, built / 'bin/urustc')
            sources = built / 'lib/rustlib/src/rust'
            sources.mkdir(parents=True)
            (sources / 'library').symlink_to(library, target_is_directory=True)
            build = ['--urustc-build-sysroot', *([f'--urustc-last-library={last}'] if last else [])]
            result = execute([built / 'bin/urustc', *build], built, clean_environment(), timeout=900)
            if result.returncode:
                raise Failure(f'the sysroot build exited {result.returncode}: '
                              f'{shown(result.stderr)}')
            (built / 'used').touch()
            if not root.exists():
                built.rename(root)
    (root / 'used').touch()
    return driver


def install_for(compiler, target, folder=None):
    """The path of `compiler` in a sysroot that has the libraries of `target` too."""
    driver = install(compiler, folder=folder)
    libraries = driver.parents[1] / 'lib/rustlib' / target.name
    if not libraries.exists():
        with tempfile.TemporaryDirectory(dir=driver.parents[2]) as temp:
            built = Path(temp) / 'lib/rustlib'
            built.mkdir(parents=True)
            (built / 'src').symlink_to(libraries.with_name('src'), target_is_directory=True)
            result = execute([driver, '--sysroot', temp, '--target', target.name,
                              '--urustc-build-sysroot'], temp, clean_environment(), timeout=900)
            if result.returncode:
                raise Failure(f'the sysroot build for {target.name} exited {result.returncode}: '
                              f'{shown(result.stderr)}')
            # Another suite may have been faster.
            with contextlib.suppress(OSError):
                (built / target.name).rename(libraries)
    return driver


def with_libraries(compiler):
    """The path of `compiler` if it has its libraries beside it, else that of its own installation."""
    beside = compiler.resolve().parents[1] / 'lib/rustlib' / HOST.name / 'lib'
    return compiler.resolve() if beside.is_dir() else install(compiler)


def installed_files(driver):
    """What a sysroot build left, by name."""
    libraries = driver.parents[1] / 'lib/rustlib' / HOST.name / 'lib'
    return {str(path.relative_to(libraries)): digest(path.read_bytes())
            for path in sorted(libraries.rglob('*')) if path.is_file()}


def compile_program(command, cwd, env=None, status=0, message=None):
    """Runs a compiler and checks its exit status and part of its diagnostics."""
    result = execute(command, cwd, env or clean_environment())
    if result.returncode != status:
        raise Failure(f'the compiler exited {result.returncode}, expected {status}: '
                      f'{shown(result.stderr)}')
    if message and message.encode() not in result.stderr:
        raise Failure(f'the diagnostics lack {message!r}: {shown(result.stderr)}')
    return result


def run_program(program, spec, stdout, repeats=1, target=HOST):
    """Runs a program in an empty folder and compares what it does."""
    expected = target.abort if spec.get('status') == 'abort' else spec.get('status', 0)
    env = spec.get('env', {})
    for _ in range(repeats):
        with tempfile.TemporaryDirectory(prefix='run-', dir=program.parent) as folder:
            result = execute([*target.runner, program, *spec.get('args', [])], folder, env,
                             spec.get('stdin', '').encode())
            left = os.listdir(folder)
        if result.returncode != expected:
            raise Failure(f'the program exited {result.returncode}, expected {expected}: '
                          f'{shown(result.stderr)}')
        if stdout is not None and result.stdout != stdout:
            at = next((i for i, pair in enumerate(zip(result.stdout, stdout)) if pair[0] != pair[1]),
                      min(len(result.stdout), len(stdout)))
            raise Failure(f'the output differs at byte {at}: {shown(result.stdout[at:])!r}, '
                          f'expected {shown(stdout[at:])!r}')
        errors = spec.get('stderr')
        if isinstance(errors, str) and result.stderr != errors.encode():
            raise Failure(f'standard error differs: {shown(result.stderr)}')
        if isinstance(errors, dict):
            for text in errors['contains']:
                if text.encode() not in result.stderr:
                    raise Failure(f'standard error lacks {text!r}: {shown(result.stderr)}')
        if left:
            raise Failure(f'the program left {left}')


DEFINITION = re.compile(r'^(?:declare )?function (@[^\s(]+)\(')
NAMED = re.compile(r'@[^\s(),]+')


class Listing:
    """The functions of a LowIR text."""

    def __init__(self, text):
        self.text, self.bodies, name = text, {}, None
        for line in text.splitlines():
            if not line.startswith((' ', '\t', '}', '^')) and line:
                found = DEFINITION.match(line)
                name = found[1] if found and not line.startswith('declare') else None
            if name:
                self.bodies.setdefault(name, []).append(line)
        self.bodies = {name: '\n'.join(lines) for name, lines in self.bodies.items()}

    def reached(self, name):
        """The texts of `name` and the functions of the module it names."""
        seen, pending = {name}, [name]
        while pending:
            for other in NAMED.findall(self.bodies[pending.pop()]):
                if other in self.bodies and other not in seen:
                    seen.add(other)
                    pending.append(other)
        return '\n'.join(self.bodies[name] for name in sorted(seen))

    def check(self, rule):
        """Checks `NAME has|lacks|reaches|avoids PATTERN`."""
        name, relation, pattern = rule.split(' ', 2)
        if name != '*' and name not in self.bodies:
            raise Failure(f'the LowIR has no function {name}')
        if name == '*':
            text = self.text
        else:
            text = self.reached(name) if relation in ('reaches', 'avoids') else self.bodies[name]
        if bool(re.search(pattern, text, re.M)) != (relation in ('has', 'reaches')):
            raise Failure(f'the LowIR does not satisfy: {rule}')


def features_of_host():
    """The processor's features as Linux names them, for x86 and for Arm."""
    try:
        flags = re.search(r'^(?:flags|Features)\s*:(.*)$', Path('/proc/cpuinfo').read_text(), re.M)
    except OSError:
        return frozenset()
    return frozenset(flags[1].split()) if flags else frozenset()


def hosted(driver, path, folder, target=HOST, stdout=None):
    """Checks one manifest of a program over the original standard library. `stdout` is what it
    writes on `target`, if that is not what the manifest says.

    An emulator has every feature. A program for x86-64 without any is one for all targets.
    """
    spec = json.loads(path.read_bytes())
    if spec['target'] not in (TARGET, target.name):
        raise Failure(f"unknown target {spec['target']}")
    needed = spec.get('required_cpu_features', ())
    runs = bool(target.runner) or features_of_host().issuperset(needed)
    env = clean_environment(**({'RUSTC_BOOTSTRAP': '1'} if spec.get('rustc_bootstrap') else {}))
    guests = spec.get('guests') or [{'name': 'main', 'edition': spec['edition'],
                                     'source': spec['source']}]
    for level in (0, 3) if spec.get('also_test_installed_o3') else (0,):
        checked = level == 0 or spec.get('installed_o3_overflow_checks', True)
        shared = [f"-Cpanic={spec['panic_strategy']}", f'-Copt-level={level}',
                  f"-Coverflow-checks={'on' if checked else 'off'}"]
        shared += [item for name in spec.get('cfg', ()) for item in ('--cfg', name)]
        shared += [f'--target={target.name}', *target.linking] if target != HOST else []

        def command(guest, *options):
            before = guests[:guests.index(guest)]
            return [driver, '--crate-name', guest['name'], f"--edition={guest['edition']}", *shared,
                    *(item for other in before for item in
                      ('--extern', f"{other['name']}={folder}/lib{other['name']}.rlib")),
                    *options, path.parent / guest['source']]

        for guest in guests[:-1]:
            compile_program(command(guest, '--crate-type=lib', '--out-dir', folder), folder, env)
        if rejected := spec.get('compile_error'):
            compile_program(command(guests[-1], '-o', folder / 'main'), folder, env,
                            1, rejected['rustgm'])
            continue
        for opponent in spec.get('opponents', ()):
            compile_program(command(guests[-1], '--cfg', opponent['cfg'], '-o', folder / 'main'),
                            folder, env, 1, opponent['oracle'])
        compile_program(command(guests[-1], '-o', folder / 'main'), folder, env)
        if runs:
            run_program(folder / 'main', {'status': 'abort' if spec.get('expected_abort') else 0},
                        (stdout or spec['stdout']).encode(), target=target)
        # They name the parameters that the calling convention of the declared target makes.
        if level and 'lowir_checks' in spec and spec['target'] == target.name:
            text = folder / 'main.ll'
            compile_program(command(guests[-1], '--emit=llvm-ir', '-o', text), folder, env)
            listing = Listing(text.read_text())
            for rule in spec['lowir_checks']:
                listing.check(rule)
    return 'run' if runs else 'compiled'
