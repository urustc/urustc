"""A track may reorder handouts, but it may not change their contents."""
from pathlib import Path
import shutil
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
