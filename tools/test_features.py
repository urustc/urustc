"""Check the public feature names and their isolated runner paths."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase

import features
from validation import SOURCE, feature_command


class Features(TestCase):
    def test_layout_and_index(self):
        directories = {p.name for p in SOURCE.iterdir() if p.is_dir() and not p.is_symlink()}
        features.check_layout(directories)
        self.assertIn(features.index_text(), features.INDEX.read_text())
        for name in features.STAGED:
            self.assertTrue((SOURCE / name / 'Makefile').is_file(), name)
        revision = features.BASELINE['assignments_revision']
        self.assertRegex(revision, r'^[a-f0-9]{40}$')
        for alias in features.HISTORICAL:
            self.assertIn(f'/blob/{revision}/{alias}/README.md)', features.index_text())

    def test_new_feature_needs_no_number(self):
        self.assertEqual(features.names({'group': {'lexer': {}}}), {'lexer': 'lexer'})

    def test_course_numbers_are_scoped(self):
        groups = {'C++': {'cpp': {'cppgm': 1}}, 'Rust': {'rust': {'rustgm': 1}}}
        self.assertEqual(features.names(groups), {'cpp': 'pa1', 'rust': 'rust'})
        self.assertEqual(features.HISTORICAL['pa1'], 'preprocessing-tokens')
        self.assertEqual(features.RUST_FEATURES['rust-tokens'], 1)
        self.assertIn('[RustGM PA1](rust-tokens/README.md)', features.index_text())
        for extra in [{'rustgm': 1}, {'rustgm': 0}, {'rustgm': True}, {'cppgm': 2, 'rustgm': 2}]:
            with self.subTest(extra=extra), self.assertRaises(ValueError):
                features.names({**groups, 'another': {'two': extra}})

    def test_ambiguous_names_are_rejected(self):
        for extra in [{'one': {}}, {'two': {'cppgm': 1}}, {'pa3': {}}, {'../dev': {}}]:
            with self.subTest(extra=extra), self.assertRaises(ValueError):
                features.names({'group': {'one': {'cppgm': 1}}, 'other': extra})
        for layout in [{'pa1', 'one'}, {'two'}]:
            with self.assertRaises(ValueError):
                features.check_layout(layout, {'one': 'pa1'})

    def test_cross_group_links(self):
        # Compare both directions, and ensure our source checkout has no dangling case links.
        for name in features.STAGED:
            for path in (SOURCE / name / 'tests').rglob('*'):
                if not path.is_symlink():
                    continue
                self.assertTrue(path.is_file(), path)
                rel = path.relative_to(SOURCE).as_posix()
                old = os.readlink(path)
                staged = features.translate_link(rel, old, features.STAGED)
                alias = features.STAGED[name] + '/' + rel.partition('/')[2]
                self.assertEqual(features.translate_link(alias, staged, features.HISTORICAL), old)

    def test_staging_rewrites_only_group_targets(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in features.STAGED:
                (root / name).mkdir()
            group = root / 'machine-optimization'
            (group / 'driver.t').symlink_to('../lowir-optimization/example.t')
            (group / 'self.t').symlink_to('driver.t')
            (group / 'tool').symlink_to('../dev/cppgm')
            (group / 'README.md').write_text('[IR](../lowir/lowir.md) and lowir')
            features.stage_features(root)
            moved = root / 'pa34'
            self.assertEqual(os.readlink(moved / 'driver.t'), '../pa33/example.t')
            self.assertEqual(os.readlink(moved / 'self.t'), 'driver.t')
            self.assertEqual(os.readlink(moved / 'tool'), '../dev/cppgm')
            self.assertEqual((moved / 'README.md').read_text(), '[IR](../pa8/lowir.md) and lowir')

    def test_selectors(self):
        self.assertEqual(feature_command('rust-tokens', '/opt/compiler'),
                         ['make', '-C', 'rust-tokens', 'test', 'RUST_COMPILER=/opt/compiler'])
        self.assertEqual(feature_command('template-deduction'), ['make', '-C', 'pa18', 'test'])
        self.assertIn('correctness', feature_command('compiler-performance'))
        self.assertTrue(feature_command('cppgm-bootstrap')[1].endswith('/bootstrap.py'))
