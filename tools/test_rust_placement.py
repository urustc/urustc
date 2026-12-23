"""Check what the placement audit finds in a source and how it judges a test."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase

import rust_placement as placement


class Placement(TestCase):
    def features(self, text):
        with TemporaryDirectory() as folder:
            path = Path(folder) / 'case.rs'
            path.write_text(text)
            return {feature: line for ((feature, _, _), _), line in placement.constructs(path).items()}

    def test_constructs(self):
        found = self.features('fn f(x: fn(u8)) {}\nfn g<F: Fn(u8)>(f: F) {}\n// union U { a: u8 }\nasync fn h() {}\n')
        self.assertEqual(found, {'callable trait bounds': 2, 'async lowering': 4})
        found = self.features('use std::ops::Index;\nm! { union U { a: u8 } }\nimpl core::ops::Index<u8> for T {}\n')
        self.assertEqual(found, {'overloaded indexing': 3})

    def test_judgment(self):
        def status(lesson, kind, reviews=(), admitted=()):
            evidence = [placement.Evidence('rust-closures', 'closure lowering', kind, 'a.rs', 1)]
            return placement.judge(lesson, 'a', evidence, reviews, admitted)['status']
        self.assertEqual(status('rust-drop', 'manifest', {'a': 'reason'}), 'early')
        self.assertEqual(status('rust-drop', 'source'), 'review')
        self.assertEqual(status('rust-drop', 'source', {'a': 'reason'}), 'reviewed')
        self.assertEqual(status('rust-drop', 'manifest', admitted={'rust-closures'}), 'placed')
        self.assertEqual(status('rust-closures', 'manifest'), 'placed')

    def test_units(self):
        units = [dict(id='a', owner='x', depends_on=['b']), dict(id='b', owner='y', depends_on=[]),
                 dict(id='c', owner='z', depends_on=['a'])]
        self.assertEqual(placement.prerequisites(units, ['a']), {'x', 'y'})
