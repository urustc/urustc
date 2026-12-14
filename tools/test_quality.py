"""Exercise the RustGM size boundaries, including nested expressions and tables."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main
from unittest.mock import patch

import safety

from boundaries import ALLOWED, UNSAFE, check
from quality import LIMITS, inspect


class Limits(TestCase):
    def scan(self, text, role='implementation', name='topic.rs'):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / name
            path.write_text(text)
            return inspect((path, role, False))[0]

    def test_roles(self):
        for role, cap in LIMITS.items():
            self.assertEqual(self.scan('const _: i32 = 0;\n' * cap, role), [])
            self.assertEqual(len(self.scan('const _: i32 = 0;\n' * (cap + 1), role)), 1)

    def test_function_and_comments(self):
        text = 'fn f() {\n' + '// hello\n\nlet _ = 1;\n' * 238
        self.assertEqual(self.scan(text + '}'), [])
        self.assertIn('limit 240', self.scan(text + 'return;\n}')[0])

    def test_needs_eight_arms(self):
        def example(arms, lines):
            return ('fn f() {\nmatch 1 {\n' + '1 => (),\n' * arms + '}\n' +
                    'let _ = 2;\n' * (lines - arms - 4) + '}')
        self.assertIn('limit 240', self.scan(example(7, 241))[0])
        self.assertEqual(self.scan(example(8, 360)), [])
        self.assertIn('limit 360', self.scan(example(8, 361))[0])

    def test_nested_closure_and_macro(self):
        block = 'let _ = 1;\n' * 239
        errors = self.scan('fn f() {\nlet g = || {\n' + block + '};\n}')
        self.assertTrue(any('closure_expression' in e for e in errors))
        errors = self.scan('macro_rules! x {\n() => {{\n' + block + '}};\n}')
        self.assertTrue(any('macro_definition' in e for e in errors))

    def test_bad_input(self):
        self.assertTrue(self.scan('fn invalid('))
        self.assertTrue(self.scan('#[rustfmt::skip]\nfn f() {}'))
        for suffix in ('cpp', 'ccp', 'h'):
            self.assertTrue(self.scan('fn f() {}', name=f'thing_{suffix}.rs'))


class Safety(TestCase):
    def test_macro_definition(self):
        macro = b'macro_rules! read { ($p:expr) => {{ unsafe { *$p } }} }'
        [(node, key)] = safety.sites(macro)
        self.assertEqual(node.type, 'macro_definition')
        self.assertNotEqual(key, next(safety.sites(macro.replace(b'*$p', b'*$p.add(1)')))[1])
        self.assertEqual(list(safety.sites(b'macro_rules! text { () => { "unsafe" } }')), [])

    def test_missing_stale_and_duplicate(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / 'leaf.rs'
            path.write_text('fn f(p: *const u8) -> u8 { unsafe { *p } }')
            with patch.object(safety, 'files', return_value=[path]):
                [(node, key)] = safety.sites(path.read_bytes())
                review = dict(file=str(path), line=1, kind=node.type, sha256=key, source='fixture',
                              reason='Read the first byte', invariants='Pointer to one valid byte',
                              validation='Checked by this unit test')
                self.assertEqual(list(safety.check([review])), [])
                self.assertEqual(len(list(safety.check([review, review]))), 1)
                self.assertEqual(len(list(safety.check([]))), 1)
                path.write_text('fn f(p: *const u8) -> u8 { unsafe { *p.add(1) } }')
                self.assertEqual(len(list(safety.check([review]))), 2)


class Boundaries(TestCase):
    def test_edges_and_lints(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'Cargo.toml').write_text('[workspace.lints.rust]\nunsafe_code="forbid"\n'
                                            '[workspace.lints.clippy]\nall={level="warn"}\n')
            packages = []
            for name in ALLOWED:
                path = root / 'crates' / name / 'Cargo.toml'
                path.parent.mkdir(parents=True)
                if 'urc-' + name not in UNSAFE:
                    path.write_text('[lints]\nworkspace=true\n')
                else:
                    path.write_text('[lints.rust]\nunsafe_op_in_unsafe_fn="deny"\n'
                                    '[lints.clippy]\nall={level="warn"}\nundocumented_unsafe_blocks="deny"\n'
                                    'missing_safety_doc="deny"\n')
                packages.append(dict(name='urc-' + name, manifest_path=path, dependencies=[]))
            metadata = dict(workspace_root=root, packages=packages)
            self.assertEqual(list(check(metadata)), [])
            members = {p['name']: p for p in packages}
            for user, dep in [('memory', 'common'), ('driver', 'c-api'),
                              ('frontend-rust', 'frontend-cpp'), ('lowir', 'codegen-native'),
                              ('frontend-cpp', 'codegen-native'), ('codegen-wasm', 'codegen-native'),
                              ('machine', 'codegen-native'), ('machine', 'codegen-wasm'),
                              ('lowir-opt', 'asm')]:
                members['urc-' + user]['dependencies'].append(dict(name='urc-' + dep))
            members['urc-driver']['manifest_path'].write_text('')
            self.assertEqual(len(list(check(metadata))), 10)
            members['urc-asm']['manifest_path'] = members['urc-lowir']['manifest_path']
            self.assertIn('urc-asm has moved outside its reviewed directory', list(check(metadata)))
            packages.pop()
            self.assertIn('missing package urc-c-api', list(check(metadata)))


if __name__ == '__main__':
    main()
