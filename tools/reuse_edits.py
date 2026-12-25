#!/usr/bin/env python3
"""Edit a copy of a Cargo workspace at random and check that reused units are right.

Each edit is built with `-C incremental`. Half of the builds
also compile what they would reuse and compare the two (URUSTC_REUSE_CHECK).
After every --compare edits the workspace is built once more in an empty
folder at the same path, and every library and program is compared.

    python3 tools/reuse_edits.py WORKSPACE --urustc target/release/urustc --count 1000
"""
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'validation/suite/rust-course'))
from installed import with_libraries  # noqa: E402

# Text that holds no code: comments, strings and characters. A lifetime is
# not the start of a character.
OPAQUE = re.compile(r'''//[^\n]*|/\*.*?\*/|\bb?r(#*)".*?"\1|b?c?"(?:\\.|[^"\\])*"|b?'(?:\\[^\n]+?|[^'\\\n])\'''', re.S)
FUNCTION = re.compile(r'^([ \t]*)((?:pub(?:\([^)]*\))? )?(?:const |async |unsafe )*fn (\w+))\b', re.M)
CONSTANT = re.compile(r'\bconst \w+: \w+ = (\d+)(?=;)')
NUMBER = re.compile(r'(?<![\w.])\d+(?![\w.])')
STRUCT = re.compile(r'^pub(?:\(crate\))? struct (\w+)\s*[;{(]', re.M)


def masked(text):
    """`text` with everything that is not code blanked, line by line."""
    return OPAQUE.sub(lambda m: re.sub(r'[^\n]', ' ', m[0]), text)


def closing(code, at):
    """The place of the brace that closes the one at `at`, or None."""
    depth = 0
    for m in re.compile(r'[{}]').finditer(code, at):
        depth += 1 if m[0] == '{' else -1
        if depth == 0:
            return m.start()
    return None


def bodies(code):
    """Each function's name, and the places of its body's braces."""
    for m in FUNCTION.finditer(code):
        end = re.compile(r'[;{]').search(code, m.end())
        if end and end[0] == '{' and (close := closing(code, end.start())):
            yield m, end.start(), close


def gaps(code):
    """The places between items at the top of the file."""
    return [m.end() for m in re.finditer(r'^\}\n', code, re.M)
            if code.count('{', 0, m.end()) == code.count('}', 0, m.end())]


def insert(text, at, new):
    return text[:at] + new + text[at:]


def body(rng, text, code, n):
    found = list(bodies(code))
    if not found:
        return None
    _, start, _ = rng.choice(found)
    new = rng.choice([f' let _reuse{n} = {n}u32;', f' let _reuse{n} = |n: u32| n ^ {n};',
                      f' {{ let mut _reuse{n} = [0u8; 4]; _reuse{n}[1] = {n % 251}; }}',
                      f'\n    let _reuse{n} = "{n}";'])
    return insert(text, start + 1, new)


def number(rng, text, code, n):
    found = [m for _, start, close in bodies(code) for m in NUMBER.finditer(code, start, close)]
    if not found:
        return None
    m = rng.choice(found)
    return text[:m.start()] + str(int(m[0]) + 1) + text[m.end():]


def constant(rng, text, code, n):
    found = list(CONSTANT.finditer(code))
    if not found:
        return None
    m = rng.choice(found)
    return text[:m.start(1)] + str(int(m[1]) + 1) + text[m.end(1):]


def item(rng, text, code, n):
    at = gaps(code)
    if not at:
        return None
    new = rng.choice([f'#[allow(dead_code)] fn reuse{n}(n: u32) -> u32 {{ n.wrapping_mul({n}) }}\n',
                      f'#[allow(dead_code)] fn reuse{n}() -> Vec<u16> {{ vec![{n % 999}; 3] }}\n',
                      f'pub fn reuse{n}<T: Clone>(of: &T) -> [T; 2] {{ [of.clone(), of.clone()] }}\n',
                      f'#[allow(dead_code)] struct Reuse{n}(u8, String);\n',
                      f'pub struct Reuse{n} {{ pub a: u32, _b: [u8; {n % 60 + 1}] }}\n',
                      f'pub const REUSE{n}: u32 = {n};\n',
                      f'#[allow(unused_macros)] macro_rules! reuse{n} {{ () => {{ {n} }} }}\n'])
    return insert(text, rng.choice(at), new)


def implementation(rng, text, code, n):
    at, structs = gaps(code), STRUCT.findall(code)
    if not at:
        return None
    new = [f'pub trait Reuse{n} {{ fn reuse{n}(&self) -> u32 {{ {n} }} }}\nimpl<T: ?Sized> Reuse{n} for T {{}}\n']
    if structs:
        name = rng.choice(structs)
        new += [f'impl {name} {{ pub fn reuse{n}() -> u32 {{ {n} }} }}\n',
                f'impl {name} {{ #[allow(dead_code)] fn reuse{n}(&self) -> usize {{ size_of_val(self) + {n} }} }}\n']
    return insert(text, rng.choice(at), rng.choice(new))


def attribute(rng, text, code, n):
    found = list(FUNCTION.finditer(code))
    if not found:
        return None
    m = rng.choice(found)
    new = rng.choice(['#[inline]', '#[inline(never)]', '#[must_use]', '#[allow(dead_code)]', '#[cold]', '/// Reuse.'])
    return insert(text, m.start(), f'{m[1]}{new}\n')


def line(rng, text, code, n):
    at = gaps(code) + [start + 1 for _, start, _ in bodies(code)]
    if not at:
        return None
    return insert(text, rng.choice(at), rng.choice(['\n', '\n\n\n', f'\n// {n}\n']))


EDITS = [body, body, number, number, constant, item, item, implementation, attribute, line, line]


class Workspace:
    def __init__(self, args):
        self.args, self.rng = args, random.Random(args.seed)
        self.folder = args.output / f'{args.workspace.name}-{args.seed}'
        shutil.rmtree(self.folder, ignore_errors=True)
        self.source, self.target = self.folder / 'source', self.folder / 'target'

        def ignored(folder, names):
            # A module can have the name `target` too.
            top = Path(folder) == args.workspace
            return [name for name in names if name == '.git' or name == 'target'
                    and (top or (Path(folder) / name / 'CACHEDIR.TAG').exists())]

        shutil.copytree(args.workspace, self.source, symlinks=True, ignore=ignored)
        self.report = self.folder / 'report'
        self.results, self.reasons = collections.Counter(), collections.Counter()
        self.kinds, self.refused, self.times = collections.Counter(), 0, []
        self.log = []

    def cargo(self, *args):
        done = subprocess.run(['cargo', *args], cwd=self.source, capture_output=True, text=True, env=self.env(False))
        if done.returncode:
            raise SystemExit(done.stderr)
        return done.stdout

    def env(self, check):
        env = {k: v for k, v in os.environ.items() if not k.startswith(('URUSTC_', 'CARGO_', 'RUST'))}
        env.update(RUSTC=str(self.args.urustc), CARGO_TARGET_DIR=str(self.target), CARGO_INCREMENTAL='1',
                   URUSTC_REUSE_REPORT=str(self.report), CARGO_TERM_COLOR='never')
        for name in ('CARGO_HOME', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN'):
            if name in os.environ:
                env[name] = os.environ[name]
        if check:
            env['URUSTC_REUSE_CHECK'] = '1'
        return env

    def build(self, check):
        """Builds the workspace. Gives whether it has no error."""
        self.report.unlink(missing_ok=True)
        command = ['cargo', 'build', '--offline', '--locked', '--keep-going', *self.args.cargo]
        done = subprocess.run(command, cwd=self.source, capture_output=True, text=True, env=self.env(check))
        lines = self.report.read_text().splitlines() if self.report.exists() else []
        for unit in map(json.loads, lines):
            self.results[unit['action']] += 1
            self.results['linked'] += unit['linked']
            if unit['action'] == 'compiled':
                reason = re.sub(r'the crate \w+', 'the crate X', unit['reason'])
                self.reasons[re.sub(r'(file|variable) \S+', r'\1 X', reason)] += 1
            # A linker runs for longer than all else.
            if unit['action'] == 'reused' and not unit['linked']:
                self.times.append(unit['microseconds'] / 1000)
            if unit['action'] == 'differs':
                self.fail(f'{unit["crate"]}: {unit["reason"]}\n{done.stderr[-2000:]}')
        if done.returncode and ('internal' in done.stderr or 'panicked at' in done.stderr or 'link' in done.stderr):
            self.fail(done.stderr[-4000:])
        self.said = done.stderr
        return done.returncode == 0

    def fail(self, why):
        print('\n'.join(self.log[-12:]))
        sys.exit(f'FAILED after {len(self.log)} edits in {self.folder}: {why}')

    def files(self):
        """The Rust sources of the workspace's packages."""
        metadata = json.loads(self.cargo('metadata', '--offline', '--no-deps', '--format-version=1'))
        roots = {Path(t['src_path']).parent for p in metadata['packages'] for t in p['targets']
                 if set(t['kind']) & {'lib', 'rlib', 'proc-macro', 'bin'}}
        return sorted({f for root in roots for f in root.rglob('*.rs')})

    def edit(self, files, n):
        """Changes a file: gives it, its text before and after, and how."""
        while True:
            path, how = self.rng.choice(files), self.rng.choice(EDITS)
            text = path.read_text()
            after = how(self.rng, text, masked(text), n)
            if after and after != text:
                return path, text, after, how.__name__

    def outputs(self):
        found = {}
        for path in self.target.rglob('*'):
            inside = {'deps', 'build', 'examples'} & set(path.parts)
            wanted = path.suffix in ('.rlib', '.rmeta', '.so') or path.suffix == '' and os.access(path, os.X_OK)
            if inside and path.is_file() and wanted and 'incremental' not in path.parts and 'out' not in path.parts:
                found[str(path.relative_to(self.target))] = hashlib.sha256(path.read_bytes()).hexdigest()
        return found

    def compare(self):
        """Builds everything anew at the same path, and compares."""
        before, kept = self.outputs(), self.folder / 'kept'
        shutil.rmtree(kept, ignore_errors=True)
        self.target.rename(kept)
        if not self.build(False):
            self.fail(f'the workspace does not build anew: {self.said[-2000:]}')
        after = self.outputs()
        wrong = [name for name, value in after.items() if before.get(name) != value]
        if wrong:
            self.fail(f'{len(wrong)} of {len(after)} outputs differ from new ones (see {kept}): {" ".join(wrong[:8])}')
        # The older states serve the edits that follow.
        shutil.rmtree(self.target)
        kept.rename(self.target)
        return len(after)

    def run(self):
        if not self.build(False):
            sys.exit(self.said)
        files, recent, started, compared = self.files(), [], time.monotonic(), 0
        for n in range(1, self.args.count + 1):
            undone = [e for e in recent[-3:] if e[0].read_text() == e[2]]
            if undone and self.rng.random() < 0.15:
                path, after, before, _ = self.rng.choice(undone)
                edit = path, before, after, 'undo'
            else:
                edit = self.edit(files, n)
            path, before, after, how = edit
            path.write_text(after)
            check = self.rng.random() < 0.5
            self.log.append(f'{n} {how} {path.relative_to(self.source)}{" checked" if check else ""}')
            if self.build(check):
                self.kinds[how] += 1
                recent.append(edit)
            else:
                # The edit has an error, which is no concern here.
                self.refused += 1
                path.write_text(before)
                if not self.build(check):
                    self.fail(f'an edit taken back does not build: {self.said[-2000:]}')
            if n % self.args.compare == 0 or n == self.args.count:
                compared = self.compare()
                print(f'{n} edits, {time.monotonic() - started:.0f} s, {dict(self.results)}', flush=True)
        print(json.dumps(dict(edits=dict(self.kinds), refused=self.refused, units=dict(self.results),
                              reasons=dict(self.reasons.most_common()), outputs_compared=compared,
                              milliseconds_to_reuse=dict(zip(('median', '99 %', 'slowest'), self.spread()))), indent=1))

    def spread(self):
        """The time in which half, 99 % and all of the reused units were put back."""
        times = sorted(self.times) or [0]
        return [times[int(part * (len(times) - 1))] for part in (0.5, 0.99, 1)]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('workspace', type=Path)
    parser.add_argument('--urustc', type=Path, required=True, help='the compiler')
    parser.add_argument('--count', type=int, default=100)
    parser.add_argument('--seed', type=int, default=1)
    parser.add_argument('--compare', type=int, default=50, help='edits between two builds from nothing')
    parser.add_argument('--output', type=Path, default=Path('target/reuse-edits'))
    parser.add_argument('cargo', nargs='*', help='arguments of cargo build, after --')
    args = parser.parse_args()
    args.workspace, args.urustc, args.output = (p.resolve() for p in (args.workspace, args.urustc, args.output))
    args.urustc = with_libraries(args.urustc)
    Workspace(args).run()


if __name__ == '__main__':
    main()
