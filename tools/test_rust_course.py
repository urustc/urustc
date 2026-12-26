"""Check handout order, dependency and fixture guarantees without a private compiler."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch
import json
import os
import subprocess

import rust_course as course


class RustCourse(TestCase):
    def test_inventory_and_order(self):
        catalog = course.audit()
        rows = catalog['lessons']
        self.assertEqual(len(rows), 49)
        self.assertEqual(sum(bool(r['suite']) for r in rows), 12)
        self.assertEqual(sum(bool(r['cases']) for r in rows), 38)
        self.assertEqual(len(catalog['units']), 46)
        self.assertEqual(sum(len(x['depends_on']) for x in catalog['units']), 152)
        with patch.object(course, 'audit', return_value=catalog):
            index = course.export('rustgm', None)
        self.assertIn('(01-rust-tokens/README.md)', index)
        self.assertIn('(46-rust-incremental-builds/README.md)', index)
        self.assertIn('(47-rust-aarch64/README.md)', index)
        self.assertIn('(48-rust-wasi/README.md)', index)
        self.assertIn('(49-rust-frontend-acceptance/README.md)', index)
        self.assertIn('02-rust-literals', index)
        self.assertNotIn('pa1/', index)

    def test_unknown_and_cyclic_dependencies(self):
        first = dict(id='first', owner='tokens', depends_on=[], requirements=[])
        second = dict(id='second', owner='tokens', depends_on=['first'], requirements=[])
        info = dict(units=[first, second], requirements={})
        course.check_units(info, {'tokens'})
        for dep in ['second', 'missing']:
            first['depends_on'] = [dep]
            with self.subTest(dep=dep), self.assertRaises(ValueError):
                course.check_units(info, {'tokens'})

    def test_failed_audit_does_not_create_destination(self):
        with TemporaryDirectory() as tmp:
            dest = Path(tmp) / 'course'
            with patch.object(course, 'audit', side_effect=ValueError), self.assertRaises(ValueError):
                course.export('rustgm', dest)
            self.assertFalse(dest.exists())

    def test_missing_cases_and_inconsistent_status(self):
        with TemporaryDirectory() as tmp:
            group = Path(tmp)
            tests = group / 'tests'
            tests.mkdir()
            row = dict(cases=1, suite=None)
            case = dict(path='tests/t.rs', exit_status=0)
            (tests / 'manifest.json').write_text(json.dumps(dict(cases=[case])))
            with self.assertRaisesRegex(ValueError, 'Missing fixture'):
                course.check_cases(group, row, [])
            for suffix in ['', '.ref', '.ref.stderr']:
                (tests / ('t.rs' + suffix)).touch()
            (tests / 't.rs.ref.exit_status').write_text('1\n')
            with self.assertRaisesRegex(ValueError, 'Inconsistent status'):
                course.check_cases(group, row, [])

    def test_a_program_that_nothing_runs_is_refused(self):
        rows = [dict(feature=name, origin=name) for name in ('early', 'rust-std-bootstrap', 'late')]
        with TemporaryDirectory() as tmp:
            for name in ('early', 'late'):
                tests = Path(tmp) / name / 'tests'
                tests.mkdir(parents=True)
                (tests / 'hosted-one.json').touch()
            course.check_programs(rows, Path(tmp), ['early/tests/hosted-one.json'])
            with self.assertRaisesRegex(ValueError, 'early/tests/hosted-one.json'):
                course.check_programs(rows, Path(tmp), [])

    def test_missing_sources_and_incorrect_compiler_fail(self):
        for feature, flags, error in [
            ('rust-core-bootstrap', [], 'has no Rust 1.98.0 sources'),
            ('rust-literals', ['--case', 'unknown.rs'], 'no case has that name'),
            ('rust-literals', ['--hosted-only'], 'has no such checks'),
            ('rust-literals', [], 'differs'),
        ]:
            with self.subTest(feature=feature, flags=flags), TemporaryDirectory() as tmp:
                result = subprocess.run(['perl', course.COURSE / 'test.pl', '/usr/bin/true', *flags],
                                        cwd=course.SUITE / feature, capture_output=True, timeout=30,
                                        env=os.environ | {'RUST_SRC': tmp, 'RUST_WORK': tmp})
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(error.encode(), result.stderr)
