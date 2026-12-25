"""Edit a workspace step by step, and check which crates a compiler compiles again.

A macro that every crate expands tells which of them were compiled, and a script in place of
the linker which programs were linked. The pinned toolchain builds each state first. What the
programs print and what the compilers report has to agree, and at the end every library and
program is the one that a build in an empty folder makes.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil

from cargo_suite import Pinned, package, plain, ran, same, touch
from installed import Failure, clean_environment, execute, install, shown

LINKER = '''#!/bin/sh
for word; do
    [ "$before" = -o ] && echo "${word##*/}" >> "$LINKED"
    before=$word
done
exec cc "$@"
'''
OUTPUT = re.compile(r'(?:lib)?(\w+)-[0-9a-f]{16}(?:\.so)?')
REPORTED = {'crate': str, 'test': bool, 'action': str, 'linked': bool, 'reason': str}


def taken(path):
    """The lines that a build wrote to `path`, which the next one begins anew."""
    lines = path.read_text().splitlines() if path.exists() else []
    path.unlink(missing_ok=True)
    return lines


class Workspace:
    """A copy of the workspace that one compiler builds."""

    def __init__(self, suite, compiler, case, folder):
        self.suite, self.case, self.own = suite, case, compiler == suite.driver
        self.folder, self.source, self.target = folder, folder / 'workspace', folder / 'target'
        shutil.copytree(suite.workspace, self.source)
        (folder / 'home').mkdir(parents=True)
        self.witness, self.linked, self.report = (folder / name for name in ('witness', 'linked', 'report'))
        linker = folder / 'linker'
        linker.write_text(LINKER)
        linker.chmod(0o755)
        self.env = clean_environment(
            RUSTC=str(compiler), CARGO_TARGET_DIR=str(self.target), CARGO_HOME=str(folder / 'home'),
            CARGO_TERM_COLOR='never', CARGO_BUILD_JOBS='4', WITNESS=str(self.witness),
            LINKED=str(self.linked), URUSTC_REUSE='1', CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=str(linker),
            **case.get('environment', {}))
        if case.get('report'):
            self.env['URUSTC_REUSE_REPORT'] = str(self.report)

    def build(self, command):
        """What Cargo and the compiler do, and what the workspace's program prints."""
        result = execute([self.suite.pinned.cargo, *command, '--offline', '--locked',
                          '--message-format=json'], self.source, self.env, timeout=600)
        messages, text = [], []
        for line in result.stdout.splitlines(keepends=True):
            if line.startswith(b'{"reason":'):
                messages.append(json.loads(line))
            else:
                text.append(line)
        reports = [[package(each), each['message']['level'], span['file_name'], span['line_start']]
                   for each in messages if each['reason'] == 'compiler-message'
                   for span in each['message']['spans'] if span['is_primary']]
        found = {'status': result.returncode, 'reports': sorted(reports), 'tests': plain(b''.join(text))}
        if command[0] == 'build' and result.returncode == 0:
            program = self.target / ('release' if '--release' in command else 'debug') / 'app'
            found['program'] = ran(program, (), self.source, {})
        done = {'started': sorted({package(each) for each in messages
                                   if each['reason'] == 'compiler-artifact' and not each['fresh']}),
                'compiled': taken(self.witness),
                'linked': [OUTPUT.fullmatch(name)[1] for name in taken(self.linked)],
                'report': [json.loads(line) for line in taken(self.report)],
                'stderr': shown(result.stderr[-1500:])}
        return found, done

    def change(self, step):
        """Makes the edit of a step. A changed file is newer than the last build."""
        changed = list(step.get('touch', ()))
        for name, order in ((step.get('edit'), 1), (step.get('undo'), -1)):
            for path, pairs in self.suite.outcomes['edits'][name].items() if name else ():
                file = self.source / path
                text = file.read_text()
                for old, new in (pair[::order] for pair in pairs[::order]):
                    if text.count(old) != 1:
                        raise Failure(f'{path} has {text.count(old)} places for the edit {name}')
                    text = text.replace(old, new)
                file.write_text(text)
                changed.append(path)
        for old, new in step.get('rename', {}).items():
            (self.source / new).parent.mkdir(exist_ok=True)
            (self.source / old).rename(self.source / new)
            changed.append(new)
        for path in changed:
            touch(self.source / path, self.target)
        for name, value in step.get('environment', {}).items():
            self.env.pop(name, None)
            if value is not None:
                self.env[name] = value
        # Another compiler's own files are not the subject.
        if 'damage' in step and self.own:
            self.damage(step['damage'])

    def damage(self, how):
        kept = [path for path in self.target.glob('*/incremental/**/*') if path.is_file()]
        if not kept:
            raise Failure('the compiler kept no files')
        for path in kept:
            data = bytearray(path.read_bytes())
            if how == 'cut':
                data = data[:len(data) // 2]
            elif data:
                data[len(data) // 2] ^= 1
            # An output may be another name of the same file, and is not damaged.
            path.unlink()
            path.write_bytes(data)

    def files(self):
        """Every library and program of the build, by name."""
        found = {}
        for path in self.target.glob('*/**/*'):
            library = path.suffix in ('.rlib', '.rmeta', '.so')
            program = not path.suffix and os.access(path, os.X_OK)
            if path.is_file() and (library or program) and 'incremental' not in path.parts:
                found[str(path.relative_to(self.target))] = hashlib.sha256(path.read_bytes()).digest()
        return found


class Suite:
    def __init__(self, lesson):
        tests = lesson.group / 'tests'
        self.outcomes = json.loads((tests / 'outcomes.json').read_bytes())
        self.workspace = tests / self.outcomes['workspace']
        self.pinned, self.driver = Pinned(), install(lesson.compiler)

    def steps(self, case):
        """The first build and the edits, each with the command that builds it."""
        command = case.get('command', ['build'])
        first = {'compiled': self.outcomes['crates'], 'first': True}
        return [(step, step.get('command', command)) for step in (first, *case['steps'])]

    def observe(self, case, folder):
        """What the pinned toolchain finds in each state."""
        workspace, found = Workspace(self, self.pinned.rustc, case, folder), []
        for step, command in self.steps(case):
            workspace.change(step)
            found.append(workspace.build(command)[0])
        return found

    def units(self, step, done):
        """Only the crates that a step names are compiled and linked."""
        crates = set(self.outcomes['crates'])
        for what, option in (('compiled', 'open'), ('linked', 'open_links')):
            found, needed = set(done[what]), set(step.get(what, ()))
            if step.get('first') and what == 'linked':
                continue
            if missing := needed - found:
                raise Failure(f'{sorted(missing)} had to be {what} again: {done["stderr"]}')
            if extra := found - needed - set(step.get(option, ())):
                raise Failure(f'{sorted(extra)} must not be {what} again')
        if done['report']:
            for line in done['report']:
                if wrong := [key for key, kind in REPORTED.items() if type(line.get(key)) is not kind]:
                    raise Failure(f'a line of the report has no proper {wrong}: {line}')
            lines = [line for line in done['report'] if line['crate'] in crates]
            same('the crates that the report has as compiled', sorted(set(done['compiled'])),
                 sorted({line['crate'] for line in lines if line['action'] == 'compiled'}))
            same('the crates that the report has as linked', sorted(set(done['linked']) & crates),
                 sorted({line['crate'] for line in lines if line['linked']}))
            same('the crates of the report', set(done['started']) & crates, {line['crate'] for line in lines})

    def check(self, case, folder):
        files = [path for path in self.workspace.rglob('*') if path.is_file()]
        state = [hashlib.sha256(Path(__file__).read_bytes()).hexdigest(), self.outcomes['edits'], case]
        expected = self.pinned.recall(state, files, lambda: self.observe(case, folder / 'pinned'))
        workspace, last = Workspace(self, self.driver, case, folder / 'own'), None
        for number, ((step, command), theirs) in enumerate(zip(self.steps(case), expected, strict=True)):
            workspace.change(step)
            ours, done = workspace.build(command)
            try:
                if ours['status'] != step.get('status', 0):
                    raise Failure(f"Cargo exited {ours['status']}: {done['stderr']}")
                same('the status', theirs, ours) if theirs['status'] != ours['status'] else None
                same('the errors and warnings', theirs['reports'], ours['reports'])
                same('the output of the tests', theirs['tests'], ours['tests'])
                same('the program', theirs.get('program'), ours.get('program'))
                if 'warns' in case and case['warns'] not in {unit for unit, *_ in ours['reports']}:
                    raise Failure(f"{case['warns']} has no warning")
                self.units(step, done)
                if case.get('report') and done['started'] and not done['report']:
                    raise Failure('there is no report')
            except Failure as failure:
                raise Failure(f'step {number} ({step.get("edit") or step.get("undo") or "build"}): {failure}') from None
            last = command if ours['status'] == 0 else None
        if last is None:
            return
        _, done = workspace.build(last)
        same('the units of one more build', [], done['started'])
        self.fresh(workspace, case)

    def fresh(self, workspace, case):
        """Builds the last state in an empty folder at the same place."""
        kept = workspace.files()
        workspace.target.rename(workspace.folder / 'kept')
        for command in dict.fromkeys(tuple(command) for _, command in self.steps(case)):
            workspace.build(list(command))
        built = workspace.files()
        if wrong := sorted(name for name, data in built.items() if kept.get(name) != data):
            raise Failure(f'not as in a new folder: {wrong}')


def incremental(lesson):
    """The edits of the incremental builds lesson."""
    suite = Suite(lesson)
    for case in suite.outcomes['cases']:
        yield f"reuse/{case['name']}", lambda folder, case=case: suite.check(case, folder)
