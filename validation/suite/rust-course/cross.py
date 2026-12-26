"""Compile for another target than this computer's, link with its linker, and run its programs.

Cargo's variables `CARGO_TARGET_<TARGET>_LINKER` and `CARGO_TARGET_<TARGET>_RUNNER` name the
tools. Without them the usual ones are looked for. A computer of the target needs neither.
"""
import json
import os
import shutil

from cargo_suite import Pinned, plain, same
from installed import (HERE, HOST, Failure, Target, clean_environment, compile_program, execute,
                       hosted, install_for, shown)

LINKERS = {'aarch64-unknown-linux-gnu': (
    ['aarch64-linux-gnu-gcc'], ['clang', '--target=aarch64-linux-gnu', '-fuse-ld=lld'])}
RUNNERS = {'aarch64-unknown-linux-gnu': (['qemu-aarch64', '-L', '/usr/aarch64-linux-gnu'],)}


def tool(target, kind, usual):
    """The command that a variable of Cargo names, or the first of the usual ones here."""
    variable = f"CARGO_TARGET_{target.upper().replace('-', '_')}_{kind}"
    if named := os.environ.get(variable):
        return named.split()
    for command in usual:
        if shutil.which(command[0]):
            return command
    names = ' or '.join(command[0] for command in usual)
    raise Failure(f'programs for {target} need {names}, or another command in {variable}')


def tools(name):
    """How programs for the target `name` are linked and run."""
    if name == HOST.name:
        return HOST
    linker, *options = tool(name, 'LINKER', LINKERS[name])
    linking = (f'-Clinker={linker}', *(f'-Clink-arg={option}' for option in options))
    return Target(name, linking, tuple(tool(name, 'RUNNER', RUNNERS[name])))


def other_target(driver, target, folder):
    """A library for one target is refused in a program for the other."""
    known = (HOST.name, target.name) if target != HOST else (HOST.name, 'x86_64-unknown-linux-gnu')
    (folder / 'part.rs').write_text('pub fn one() -> u32 { 1 }\n')
    (folder / 'main.rs').write_text('fn main() { std::process::exit(part::one() as i32) }\n')
    compile_program([driver, '--crate-type=rlib', 'part.rs'], folder)
    compile_program([driver, f'--target={known[1]}', '--extern=part=libpart.rlib', 'main.rs'], folder,
                    status=1, message=f"couldn't find crate `part` with expected target triple {known[1]}")


def workspace(driver, target, source, folder):
    """Cargo builds a script and a macro for the host, and the rest of `source` for `target`."""
    shutil.copytree(source, folder / 'workspace')
    variable = f"CARGO_TARGET_{target.name.upper().replace('-', '_')}"
    env = clean_environment(RUSTC=str(driver), CARGO_HOME=str(folder / 'home'), CARGO_TERM_COLOR='never',
                            CARGO_TARGET_DIR=str(folder / 'target'))
    if target.linking:
        env[f'{variable}_RUSTFLAGS'] = ' '.join(target.linking)
    if target.runner:
        env[f'{variable}_RUNNER'] = ' '.join(target.runner)
    declared = json.loads((source / 'expected.json').read_bytes())
    for command, text in declared.items():
        verb, *rest = command.split()
        result = execute([Pinned().cargo, verb, '--offline', '--locked', '--quiet',
                          '--target', target.name, *rest], folder / 'workspace', env, timeout=600)
        if result.returncode:
            raise Failure(f'cargo {command} exited {result.returncode}: {shown(result.stderr)}')
        same(f'cargo {command}', text, plain(result.stdout))


def cross(lesson):
    """The checks of a lesson about one target, with the earlier lessons' programs for it."""
    suite = json.loads((lesson.group / 'tests/suite.json').read_bytes())
    target = tools(suite['target'])
    driver = install_for(lesson.compiler, target)
    tests = lesson.group / 'tests'
    for path in sorted(tests.glob('hosted-*.json')):
        yield str(path.relative_to(lesson.group)), lambda work, path=path: hosted(driver, path, work, target)
    yield 'another target', lambda work: other_target(driver, target, work)
    yield 'tests/workspace', lambda work: workspace(driver, target, tests / 'workspace', work)
    left_out = {name for names in suite['left_out'].values() for name in names}
    rows = json.loads((HERE / 'catalog.json').read_bytes())['lessons']
    for row in rows[:[row['feature'] for row in rows].index(suite['stage'])]:
        folder = lesson.group.parent / row.get('directory', row['feature'])
        for path in sorted((folder / 'tests').glob('hosted-*.json')):
            name = f"{row['origin']}/{path.stem.removeprefix('hosted-')}"
            if name in left_out:
                left_out.remove(name)
                continue
            yield (str(path.relative_to(lesson.group.parent)),
                   lambda work, path=path: hosted(driver, path, work, target))
    if left_out:
        raise Failure(f"no program has the name {', '.join(sorted(left_out))}")
