"""Compare a compiler with the pinned rustc on command lines and in Cargo's builds.

The outcomes file declares what each case shows. The pinned toolchain runs it first and
has to agree; its results are kept by their inputs. The compiler runs it every time.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import threading
import time
import tomllib

from graphs import crate_source
from installed import (RUST, TARGET, Failure, clean_environment, execute, install, shown,
                       work_folder)

NOTE = 'note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n'
RESULT = re.compile(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;')
HEADER = re.compile(r'(error|warning)(?:\[(E\d{4})\])?: \S')
ARROW = re.compile(r' +--> (.+):(\d+):(\d+)$')
SHORT = re.compile(r'(.+):(\d+):(\d+): (error|warning)(?:\[(E\d{4})\])?: \S')
CLOSING = re.compile(r'aborting due to|\d+ warnings? emitted')
# What every message, span and other notice of `--error-format=json` has.
MESSAGE = {'$message_type', 'message', 'code', 'level', 'spans', 'children', 'rendered'}
SPAN = {'file_name', 'byte_start', 'byte_end', 'line_start', 'line_end', 'column_start',
        'column_end', 'is_primary', 'text'}
NOTICES = {'artifact': {'artifact', 'emit'}, 'future_incompat': {'future_incompat_report'}}


def plain(data):
    """Output without what differs between two runs of one program."""
    text = re.sub(r"thread '([^']*)' \(\d+\)", r"thread '\1'", data.decode(errors='replace'))
    return re.sub(r'finished in \d+\.\d+s', 'finished in T', text).replace(NOTE, '')


def ran(program, args, folder, env):
    result = execute([program, *args], folder, clean_environment(**env), timeout=60)
    return [result.returncode, plain(result.stdout), plain(result.stderr)]


def same(what, expected, found):
    if expected != found:
        raise Failure(f'{what}: rustc has {str(expected)[-1200:]}, the compiler {str(found)[-1200:]}')


class Pinned:
    """The pinned rustc and Cargo, and what they did before."""

    def __init__(self):
        found = subprocess.run(['rustup', 'which', '--toolchain', RUST, 'rustc'],
                               capture_output=True, text=True)
        path = found.stdout.strip() or shutil.which('rustc') or 'rustc'
        self.rustc, self.cargo = Path(path), Path(path).with_name('cargo')
        versions = [subprocess.run([tool, '-vV'], capture_output=True).stdout
                    for tool in (self.rustc, self.cargo)]
        if not versions[0].startswith(f'rustc {RUST} '.encode()):
            raise Failure(f'the comparisons need rustc and Cargo {RUST}')
        self.identity = b''.join(versions) + Path(__file__).read_bytes()

    def recall(self, case, files, observe):
        """What `observe` returns, which `case` and its `files` decide."""
        state = hashlib.sha256(self.identity + json.dumps(case, sort_keys=True).encode())
        for path in sorted(files):
            state.update(hashlib.sha256(path.read_bytes()).digest() + os.fspath(path.name).encode())
        path = work_folder() / 'pinned' / f'{state.hexdigest()}.json'
        if not path.is_file():
            path.parent.mkdir(parents=True, exist_ok=True)
            partial = path.with_suffix(f'.{os.getpid()}-{threading.get_ident()}')
            partial.write_text(json.dumps(observe()))
            partial.replace(path)
        return json.loads(path.read_text())


def library_only(driver, folder):
    """A sysroot with the compiled libraries of `driver` alone, without any source."""
    rustlib = folder / 'installed/lib/rustlib'
    rustlib.mkdir(parents=True)
    (rustlib / TARGET).symlink_to(driver.parents[1] / 'lib/rustlib' / TARGET)
    return folder / 'installed'


class Suite:
    def __init__(self, lesson):
        self.tests, self.root = lesson.group / 'tests', lesson.root
        self.outcomes = json.loads((self.tests / 'outcomes.json').read_bytes())
        self.pinned, self.driver = Pinned(), install(lesson.compiler)

    # Command lines.

    def steps(self, case):
        return case.get('steps') or [{'args': case['args'], 'status': case['status']}]

    def runs(self, case):
        return case.get('runs') or ([case['run']] if 'run' in case else [])

    def commands(self, compiler, case, base, folder):
        """What the steps of `case` print and leave, and what its programs do."""
        for name in case.get('directories', ()):
            (folder / name).mkdir(parents=True, exist_ok=True)
        for name in case.get('files', ()):
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(base / name, folder / name)
        env = clean_environment(**case.get('environment', {}))
        sysroot = execute([compiler, '--print=sysroot'], folder, env).stdout.decode().strip()
        extra = []
        if case.get('installed_only') and compiler == self.driver:
            extra = ['--sysroot', library_only(compiler, folder.with_name('library'))]
        stdin = (base / case['stdin']).read_bytes() if 'stdin' in case else b''
        steps = []
        for step in self.steps(case):
            for name in step.get('remove', ()):
                (folder / name).unlink()
            result = execute([compiler, *extra, *step['args']], folder, env, stdin)
            lines = result.stdout.decode(errors='replace').replace(sysroot, 'SYSROOT').splitlines()
            steps.append([result.returncode,
                          [line for line in lines if not line.startswith('LLVM version: ')],
                          result.stderr.decode(errors='replace')])
        left = sorted(str(path.relative_to(folder)) for path in folder.rglob('*') if path.is_file())
        found = {'steps': steps, 'files': [name for name in left if name not in case.get('files', ())]}
        built = all(status == 0 for status, _, _ in steps)
        found['runs'] = [ran(folder / each['program'], each.get('args', ()), folder,
                             each.get('environment', {})) for each in self.runs(case) if built]
        return found

    def command_case(self, family, case, folder):
        base = self.tests / case.get('base', family)
        files = [base / name for name in (*case.get('files', ()), case.get('stdin')) if name]
        (folder / 'pinned').mkdir()
        (folder / 'own').mkdir()
        expected = self.pinned.recall([family, case], files, lambda: self.commands(
            self.pinned.rustc, case, base, folder / 'pinned'))
        found = self.commands(self.driver, case, base, folder / 'own')
        declared = [step['status'] for step in self.steps(case)]
        self.statuses('rustc', declared, expected)
        if difference := case.get('difference'):
            self.statuses('the compiler', [difference['status']], found)
            if difference['names'] not in found['steps'][-1][2]:
                raise Failure(f"the refusal does not name {difference['names']}: "
                              f"{found['steps'][-1][2][:300]}")
            return
        self.statuses('the compiler', declared, found)
        getattr(self, f'compare_{family}')(case, expected, found)

    def statuses(self, who, declared, found):
        statuses = [status for status, _, _ in found['steps']]
        if statuses != declared:
            raise Failure(f"{who} exited {statuses}, declared {declared}: "
                          f"{found['steps'][-1][2][:600]}")

    def compare_options(self, case, expected, found):
        if case['compare'] == 'stdout':
            same('standard output', expected['steps'][-1][1], found['steps'][-1][1])
        elif case['compare'] == 'files':
            same('the files left', expected['files'], found['files'])

    def compare_direct(self, case, expected, found):
        same('the files left', expected['files'], found['files'])
        for each, theirs, ours in zip(self.runs(case), expected['runs'], found['runs'], strict=True):
            if theirs[0] != each['status']:
                raise Failure(f"rustc's {each['program']} exited {theirs[0]}")
            declared_results(each.get('results'), theirs[1])
            same(' '.join([each['program'], *each.get('args', ())]), theirs, ours)

    def compare_diagnostics(self, case, expected, found):
        level = case.get('level', 'error')
        texts = [side['steps'][-1][2] for side in (expected, found)]
        both = [[message for message in reported(text, case['format']) if message['level'] == level]
                for text in texts]
        if not all(both):
            raise Failure(f'no {level} in {both}: {texts[1][:600]}')
        theirs, ours = both[0][0], both[1][0]
        if 'position' in case:
            same('the declared position', case['position'], theirs['position'])
            same('the position', theirs['position'], ours['position'])
        same("the primary span's file", theirs['file'], ours['file'])
        if ours['code'] is not None or 'code' in case:
            same('the code', theirs['code'], ours['code'])
        if level == 'error' and 'aborting due to' not in texts[1]:
            raise Failure('no last line counts the errors')

    # Workspaces.

    def registry(self, workspace, folder):
        """Cargo's options for a source of the locked crates, if a workspace has any."""
        locked = tomllib.loads((workspace / 'Cargo.lock').read_text()).get('package', [])
        crates = [f"{crate['name']}-{crate['version']}" for crate in locked if 'source' in crate]
        if not crates:
            return []
        folder.mkdir()
        for name in crates:
            (folder / name).symlink_to(crate_source(name))
        return ['--config', 'source.crates-io.replace-with="locked"',
                '--config', f'source.locked.directory="{folder}"']

    def workspace(self, compiler, case, replaced, folder):
        """What Cargo builds of a workspace with `compiler`, and what the programs do."""
        workspace, target, home = (folder / name for name in ('workspace', 'target', 'home'))
        shutil.copytree(self.tests / case['path'], workspace)
        for name, source in replaced.items():
            shutil.copyfile(self.tests / source, workspace / name)
        home.mkdir()
        env = clean_environment(RUSTC=str(compiler), CARGO_TARGET_DIR=str(target), CARGO_HOME=str(home),
                                CARGO_TERM_COLOR='never', CARGO_BUILD_JOBS='4')
        if case.get('installed_only') and compiler == self.driver:
            env['CARGO_ENCODED_RUSTFLAGS'] = f'--sysroot={library_only(compiler, folder)}'
        command = case['command']
        split = command.index('--') if '--' in command else len(command)
        command = [self.pinned.cargo, *command[:split], '--offline', '--locked',
                   '--message-format=json', *self.registry(workspace, folder / 'registry'),
                   *command[split:]]

        def build():
            result = execute(command, workspace, env, timeout=600)
            messages, text = [], []
            for line in result.stdout.splitlines(keepends=True):
                if line.startswith(b'{"reason":'):
                    messages.append(json.loads(line))
                else:
                    text.append(line)
            return result, messages, plain(b''.join(text))

        result, messages, text = build()
        errors = [message['message'] | {'unit': package(message)} for message in messages
                  if message['reason'] == 'compiler-message' and message['message']['level'] == 'error'
                  and message['message']['spans']]
        found = {'status': result.returncode, 'stderr': shown(result.stderr[-1500:]),
                 'units': units(messages, stale=False), 'text': text if command[1] == 'test' else '',
                 'failed': sorted(re.findall(r'could not compile `([^`]+)`', result.stderr.decode())),
                 'errors': [[each['unit'], *(span['file_name'] for span in each['spans']
                                             if span['is_primary'])] for each in errors]}
        if result.returncode == 0:
            found['programs'] = [ran(target / 'debug' / each['name'], (), workspace, {})
                                 for each in case.get('programs', ())]
            again = [lambda: None] if case.get('rebuilds') else []
            again += [lambda path=workspace / each['touch']: touch(path, target)
                      for each in case.get('rebuilds', ())]
            found['rebuilt'] = []
            for change in again:
                change()
                found['rebuilt'].append(units(build()[1], stale=True))
        return found

    def workspace_case(self, case, folder, failure=None):
        case = case | {'command': (failure or case).get('command', case['command'])}
        replaced = failure['replace'] if failure else {}
        files = [path for path in (self.tests / case['path']).rglob('*') if path.is_file()]
        files += [self.tests / path for path in replaced.values()]
        (folder / 'pinned').mkdir()
        (folder / 'own').mkdir()
        expected = self.pinned.recall([case, failure], files, lambda: self.workspace(
            self.pinned.rustc, case, replaced, folder / 'pinned'))
        found = self.workspace(self.driver, case, replaced, folder / 'own')
        declared = failure or case
        for who, side in (('rustc', expected), ('the compiler', found)):
            if side['status'] != declared['status']:
                raise Failure(f"Cargo exited {side['status']} with {who}, declared "
                              f"{declared['status']}: {side['stderr']}")
        declared_results(declared.get('results'), expected['text'])
        same('the output of the tests', expected['text'], found['text'])
        if failure:
            same('the declared failures', failure['failing'], sorted({e[0] for e in expected['errors']}))
            same('the failures', failure['failing'], sorted({e[0] for e in found['errors']}))
            same('the units that Cargo reports', expected['failed'], found['failed'])
            if found['errors'] and found['errors'][0] not in expected['errors']:
                same('the first error', expected['errors'], found['errors'][0])
            return
        same('the units', expected['units'], found['units'])
        for each, theirs in zip(case.get('programs', ()), expected['programs'], strict=True):
            same(f"the declared status of {each['name']}", each['status'], theirs[0])
        same('the programs', expected['programs'], found['programs'])
        if rebuilds := case.get('rebuilds'):
            same('the declared rebuilds', [[], *(sorted(each['rebuilt']) for each in rebuilds)],
                 expected['rebuilt'])
        same('the rebuilt units', expected['rebuilt'], found['rebuilt'])

    def checks(self):
        for family in ('options', 'direct', 'diagnostics'):
            for case in self.outcomes[family]:
                yield (f"{family}/{case['name']}",
                       lambda folder, family=family, case=case: self.command_case(family, case, folder))
        workspaces = {case['name']: case for case in self.outcomes['workspaces']}
        for name, case in workspaces.items():
            yield f'workspaces/{name}', lambda folder, case=case: self.workspace_case(case, folder)
        for failure in self.outcomes['failures']:
            case = workspaces[failure['workspace']]
            yield (f"failures/{failure['name']}",
                   lambda folder, case=case, failure=failure: self.workspace_case(case, folder, failure))


def declared_results(declared, text):
    """The pinned toolchain's test programs count what the outcomes declare."""
    if declared is not None:
        same('the declared test results', declared,
             [[int(count) for count in found] for found in RESULT.findall(text)])


def package(message):
    """The package's name in Cargo's identifier: `…#name@version` or `…/name#version`."""
    location, _, fragment = message['package_id'].rpartition('#')
    return fragment.split('@')[0] if '@' in fragment else location.rstrip('/').rsplit('/', 1)[-1]


def units(messages, stale):
    """The units Cargo has, or the packages whose units it compiled again."""
    built = [message for message in messages if message['reason'] == 'compiler-artifact']
    if stale:
        return sorted({package(message) for message in built if not message['fresh']})
    return sorted(f"{package(message)} {message['target']['name']} {message['target']['kind']}"
                  for message in built)


def touch(path, target):
    """Makes `path` newer than all that the last build wrote, and not newer than now."""
    newest = max(file.stat().st_mtime for file in target.rglob('*') if file.is_file())
    while time.time() <= newest + 1:
        time.sleep(0.2)
    os.utime(path)


def reported(text, form):
    """The level, code and place of each message in rustc's `form`."""
    found, lines = [], text.splitlines()
    for number, line in enumerate(lines):
        if form == 'json':
            message = json.loads(line)
            kind = message.get('$message_type')
            missing = NOTICES.get(kind, MESSAGE) - message.keys()
            for span in message.get('spans', ()):
                missing |= SPAN - span.keys()
            if missing:
                raise Failure(f'a message lacks {sorted(missing)}: {line[:300]}')
            if kind in NOTICES or CLOSING.search(message['message']):
                continue
            place = next(([span['file_name'], span['line_start'], span['column_start']]
                          for span in message['spans'] if span['is_primary']), None)
            code = message['code'] and message['code']['code']
            found.append([message['level'], code if code and code[0] == 'E' else None, place])
        elif form == 'short':
            if match := SHORT.match(line):
                found.append([match[4], match[5], match.groups()[:3]])
        elif (match := HEADER.match(line)) and not CLOSING.search(line):
            arrow = ARROW.match(lines[number + 1]) if number + 1 < len(lines) else None
            found.append([*match.groups(), arrow and arrow.groups()])
    return [{'level': level, 'code': code, 'file': place and place[0],
             'position': place and ':'.join(map(str, place))} for level, code, place in found]


def cargo(lesson):
    """The command lines and workspaces of the Cargo lesson."""
    yield from Suite(lesson).checks()
