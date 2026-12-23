"""The historical comparison must stay exact as urustc gains cases."""
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch

import validation
from compatibility import changes, check_replacements


class LanguageReferences(TestCase):
    def test_clang_review_sources_are_in_the_suite(self):
        report = validation.SOURCE / 'reports/cxx11-clang-language-adjudications.json'
        reviews = json.loads(report.read_text())
        sources = {(row['standard_source'], row['standard_sha256']) for row in reviews.values()}
        for path, expected in sources:
            with self.subTest(path=path):
                self.assertEqual(hashlib.sha256((validation.SOURCE / path).read_bytes()).hexdigest(),
                                 expected)


class Fixtures(TestCase):
    def setUp(self):
        self.original = {'x.ref': ('100644', 'old')}
        self.current = {'x.ref': ('100644', 'new'), 'x.t': ('100644', 'case')}
        self.review = dict(path='x.ref', before='old', after='new', test='x.t',
                           reason='Correct a pointer stride in a constant expression')

    def test_new_case_and_exact_review(self):
        changes({}, self.current, [])
        changes(self.original, self.current, [self.review])

    def test_rust_review_uses_the_source_and_its_appended_suffix(self):
        case = 'rust-literals/tests/spec/example.rs'
        output = case + '.ref'
        before = {case: ('100644', 'source'), output: ('100644', 'old')}
        after = {**before, output: ('100644', 'new')}
        review = dict(self.review, test=case, path=output)
        changes(before, after, [review])
        changes({}, after, [dict(review, before=None)])
        with self.assertRaisesRegex(ValueError, 'Unreviewed'):
            changes(before, after, [])
        with self.assertRaisesRegex(ValueError, 'Missing regression'):
            changes(before, {**after, **self.current}, [dict(review, test='x.t')])

    def test_documented_new_case_cannot_waive_an_old_reference(self):
        review = dict(self.review, before=None)
        changes({}, self.current, [review])
        with self.assertRaises(ValueError):
            changes(self.original, self.current, [review])
        with self.assertRaises(ValueError):
            changes({}, self.current, [dict(review, after='wrong')])

    def test_unexplained_or_stale_changes(self):
        for reviews in ([], [self.review, self.review], [dict(self.review, reason=' ')],
                        [dict(self.review, before='other')], [dict(self.review, after='other')],
                        [dict(self.review, test='missing.t')], [dict(self.review, test='x.ref')]):
            with self.subTest(reviews=reviews), self.assertRaises(ValueError):
                changes(self.original, self.current, reviews)
        with self.assertRaisesRegex(ValueError, 'Stale'):
            changes({}, self.current, [self.review])

    def test_old_inputs_cannot_return_under_new_names(self):
        historical = {f'{i}.t': ('100644', f'old{i}') for i in range(175)}
        clean = {f'{i}.t': ('100644', f'clean{i}') for i in range(175)}
        check_replacements(historical, clean, clean)
        with self.assertRaisesRegex(ValueError, 'Reintroduced'):
            check_replacements(historical, clean, {**clean, 'new.t': historical['1.t']})

    def test_no_deletions_or_mode_changes(self):
        for current in ({}, {'x.ref': ('120000', 'old')}):
            with self.assertRaises(ValueError):
                changes(self.original, current, [])

    def test_active_suite_uses_local_edits_and_is_isolated(self):
        with TemporaryDirectory() as tmp:
            local = Path(tmp) / 'suite'
            local.mkdir()
            for name in validation.STAGED:
                (local / name).mkdir()
            case = local / 'new.t'
            case.write_text('local')
            stage = Path(tmp) / 'staged'
            with patch.object(validation, 'SOURCE', local):
                validation.extract(stage)
                self.assertFalse((stage / 'rust-tokens').exists())
                with self.assertRaises(FileExistsError):
                    validation.extract(stage)
                with self.assertRaises(SystemExit):
                    validation.extract(local / 'recursive')
            self.assertEqual((stage / 'new.t').read_text(), 'local')
            (stage / 'new.t').write_text('modified')
            self.assertEqual(case.read_text(), 'local')


class Bootstrap(TestCase):
    def test_seed_and_fixed_point_are_reported_separately(self):
        from bootstrap import report

        first = {'compiler': 'a', 'a.o': '1'}
        second = {'compiler': 'a', 'a.o': '2'}
        self.assertEqual(report(first, first, None)['historical_differences'], [])
        changed = report(first, second, second)
        self.assertEqual(changed['historical_differences'], ['a.o'])
        self.assertEqual(changed['convergence_differences'], [])
        unstable = report(first, second, {'compiler': 'b'})
        self.assertEqual(unstable['convergence_differences'], ['a.o', 'compiler'])

    def test_drift_triggers_a_clean_third_build(self):
        from bootstrap import check_generations

        with TemporaryDirectory() as tmp:
            root = Path(tmp)

            def write_generation(name, executable, content):
                (root / name).mkdir()
                (root / name / 'a.o').write_bytes(content)
                binary = root / 'bin' / name / executable
                binary.parent.mkdir(parents=True)
                binary.write_bytes(content)

            def third(command, **kwargs):
                self.assertIn(f'INCEPTION_RESTORED_CPPGM_SELF={root}/bin/second/cppgm-inception', command)
                self.assertEqual((root / 'second/a.o').read_bytes(), b'fixed point')
                write_generation('inception', 'cppgm-inception', b'fixed point')

            write_generation('selfhost', 'cppgm-self', b'original')
            write_generation('inception', 'cppgm-inception', b'fixed point')
            with patch('bootstrap.subprocess.run', side_effect=third) as make:
                result = check_generations(root, ['make'])
                make.assert_called_once()
            self.assertEqual(result['historical_differences'], ['a.o', 'compiler'])
            self.assertEqual(result['convergence_differences'], [])

    def test_independent_rebuild_checks_objects_and_link(self):
        from bootstrap import compare_frozen

        with TemporaryDirectory() as tmp:
            root = Path(tmp)

            def write_generation(content):
                (root / 'inception').mkdir()
                (root / 'inception/a.o').write_bytes(content)
                (root / 'bin/inception').mkdir(parents=True)
                (root / 'bin/inception/cppgm-inception').write_bytes(b'same executable')

            def rebuild(command, check):
                self.assertTrue(check)
                self.assertIn(f'INCEPTION_RESTORED_CPPGM_SELF={root}/bin/host/cppgm-self', command)
                write_generation(b'host output')

            write_generation(b'converged output')
            result = {}
            with patch('bootstrap.subprocess.run', side_effect=rebuild):
                compare_frozen(root, ['make'], result)
            self.assertEqual(result['reference_differences'], ['a.o'])


class WasiBootstrap(TestCase):
    def test_rebuild_uses_fresh_outputs_and_checks_the_archived_objects(self):
        from types import SimpleNamespace
        from verify_wasm import digest, reproduce

        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'bin').mkdir()
            (root / 'inputs').mkdir()
            archived = root / 'bin/cppgm.wasm'
            archived.write_bytes(b'frozen')
            args = SimpleNamespace(compiler=root / 'urc.wasm', package=root, jobs=1, wasmtime='wasmtime')
            manifest = dict(sources=['a.cpp'], flags=['-O3'], link_flags=[])
            expected = {'a.cpp': digest(archived)}
            builds = []

            def run(command, **kwargs):
                self.assertTrue(kwargs['check'])
                if command[1] == 'compile':
                    compiler = command[command.index('-o') - 1]
                    if builds:
                        self.assertEqual(compiler.read_bytes(), b'first')
                    else:
                        self.assertEqual(compiler, args.compiler)
                    builds.append(compiler)
                    return
                self.assertIn('-O3', command)
                self.assertNotIn('-fno-merge-functions', command)
                output = kwargs['cwd'] / command[-1]
                self.assertFalse(output.exists())
                output.write_bytes(b'first' if len(builds) == 1 else b'frozen')

            with patch('verify_wasm.release_inputs', return_value=(manifest, expected)), \
                    patch('verify_wasm.subprocess.run', side_effect=run):
                reproduce(args, root)
                self.assertEqual(len(builds), 2)
