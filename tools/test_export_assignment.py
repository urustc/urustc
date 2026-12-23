"""A track may reorder handouts, but it may not change their contents."""
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch

import export_assignment as lessons


def contents(root):
    return {p.relative_to(root).as_posix(): p.read_bytes()
            for p in root.rglob('*') if p.is_file()}


class Export(TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name).resolve()
        self.track = self.root / 'track.toml'
        self.dest = self.root / 'out'

    def test_track_matches_standalone(self):
        lessons.export('utf8-decode', self.root / 'single')
        track = lessons.LESSONS / 'tracks/foundations.toml'
        lessons.export(track, self.dest, track=True)
        single = contents(self.root / 'single')
        self.assertEqual(set(single), {'Cargo.toml', 'Cargo.lock', 'README.md', 'src/lib.rs',
                                      'src/decode.rs', 'src/cases.rs', *lessons.COMMON})
        self.assertEqual(contents(self.dest / '01-utf8-decode'), single)
        self.assertIn('01-utf8-decode/README.md', (self.dest / 'README.md').read_text())
        with self.assertRaises(FileExistsError):
            lessons.export(track, self.dest, track=True)

    def test_track_order_is_explicit(self):
        for name in ('alpha', 'beta'):
            starter = self.root / name
            shutil.copytree(lessons.LESSONS / 'utf8-decode', starter, ignore=shutil.ignore_patterns('target'))
            path = starter / 'lesson.toml'
            path.write_text(path.read_text().replace('utf8-decode', name))
        self.track.write_text('title = "Test"\nlessons = ["beta", "alpha"]')
        with patch.object(lessons, 'LESSONS', self.root):
            lessons.export(self.track, self.dest, track=True)
        self.assertEqual(contents(self.dest / '01-beta'), contents(self.dest / '02-alpha'))
        self.assertIn('02-alpha/README.md', (self.dest / 'README.md').read_text())

    def test_rust_token_contract(self):
        lessons.export('rust-tokens', self.dest)
        self.assertEqual(contents(self.dest / 'tests'),
                         contents(lessons.ROOT / 'validation/suite/rust-tokens/tests'))
        self.assertTrue((self.dest / 'licenses/rustgm/third_party/rust/COPYRIGHT').is_file())
        result = self.grade('--check')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('51 cases registered', result.stdout)
        # An empty compiler response misses normal output, errors and exit codes.
        for path, expected in [('tests/spec/100-bom.rs', 'stdout differs'),
                               ('tests/spec/300-open-comment.rs', 'exit 0, stderr differs')]:
            result = self.grade(shutil.which('true'), path)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn(expected, result.stderr)

    def grade(self, *args):
        return subprocess.run(['perl', 'test.pl', *args], cwd=self.dest, text=True,
                              capture_output=True, timeout=15)

    def test_token_inventory_rejects_drift(self):
        for path, data, reason in [
            ('tests/unregistered.rs', b'', 'Unregistered fixture'),
            ('tests/spec/100-bom.rs.ref', None, 'Missing fixture'),
            ('tests/spec/100-bom.rs.ref.exit_status', b'1\n', 'inconsistent exit status'),
            ('tests/upstream/rust/unterminated-nested-comment.rs', b'', 'Upstream mismatch'),
        ]:
            with self.subTest(path=path):
                self.dest = self.root / Path(path).name
                lessons.export('rust-tokens', self.dest)
                target = self.dest / path
                if data is None:
                    target.unlink()
                else:
                    target.write_bytes(data)
                result = self.grade('--check')
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(reason, result.stderr)

    def test_unknown_token_service_stops_export(self):
        starter = self.root / 'rust-tokens'
        shutil.copytree(lessons.LESSONS / 'rust-tokens', starter)
        path = starter / 'lesson.toml'
        path.write_text(path.read_text().replace('[support.token-cases]', '[support.other]'))
        with patch.object(lessons, 'LESSONS', self.root), self.assertRaisesRegex(
                ValueError, 'Missing support for token-cases'):
            lessons.export('rust-tokens', self.dest)
        self.assertFalse(self.dest.exists())

    def test_validate_before_writing(self):
        for names in ['[]', '["utf8-decode", "utf8-decode"]',
                      '["utf8-decode", "missing"]', '["../utf8-decode"]']:
            self.track.write_text(f'title = "Test"\nlessons = {names}')
            with self.subTest(names=names), self.assertRaises(ValueError):
                lessons.export(self.track, self.dest, track=True)
            self.assertFalse(self.dest.exists())

    def test_dependency_closure(self):
        service = {'files': ['types.rs']}
        lesson = dict(implements=['student'], supplied=['tests'],
                      support={'types': service, 'tests': {'requires': ['types'], 'files': ['cases.rs']}})
        self.assertEqual(list(lessons.dependencies(lesson)), ['types', 'tests'])
        for requirement in ['tests', 'unknown', 'student']:
            service['requires'] = [requirement]
            with self.subTest(requirement=requirement), self.assertRaises(ValueError):
                lessons.dependencies(lesson)

    def test_files_must_be_regular_and_local(self):
        (self.root / 'link').symlink_to(lessons.ROOT / 'LICENSE')
        for name in ('link', '../LICENSE', str(lessons.ROOT / 'LICENSE')):
            with self.subTest(name=name), self.assertRaises(ValueError):
                lessons.check_file(self.root, name)
