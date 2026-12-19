"""Coverage and timing checks for the separate complete WASI rebuild campaign."""
import argparse
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import wasm_selfbuild_benchmarks as bench


class SelfBuildTests(unittest.TestCase):
    def test_paired_cpu_ratios_use_cpu_not_wall_and_require_complete_blocks(self):
        rows = [dict(slot=slot, seconds=wall, cpu_seconds=cpu)
                for slot, wall, cpu in zip([0, 1, 1, 0], [20, 3, 5, 60], [2, 6, 10, 6])]
        self.assertEqual(bench.paired(rows, 'cpu_seconds')['speedup'], 2)
        self.assertEqual(bench.paired(rows, 'seconds')['speedup'], .1)
        with self.assertRaises(ValueError):
            bench.paired(rows[:-1], 'cpu_seconds')
        rows[0]['slot'] = 1
        with self.assertRaises(ValueError):
            bench.paired(rows, 'cpu_seconds')

    def test_producers_share_headers_feature_defines_and_aliasing_profile(self):
        flags = ['--target=wasm32-wasip1', '--sysroot=sysroot', '-resource-dir=resource',
                 '-include', 'wasi_host.h', '-D__cpp_exceptions=199711L', '-D__cpp_rtti=199711L', '-O3']
        manifest = dict(flags=flags)
        candidate, reference = bench.matched_flags(manifest), bench.matched_flags(manifest, True)
        self.assertEqual(reference[:len(candidate)], candidate)
        self.assertIn('-fno-strict-aliasing', candidate)
        self.assertIn('-matomics', candidate)
        self.assertIn('sysroot/include/wasm32-wasip1/eh/c++/v1', reference)
        self.assertIn('-fwasm-exceptions', reference)
        self.assertEqual(manifest['flags'], flags)

    def campaign(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        package = root / 'package'
        inputs = package / 'inputs'
        inputs.mkdir(parents=True)
        for name in ('a.cpp', 'b.cpp'):
            (inputs / name).write_text(name)
        compiler = package / 'native-compiler'
        compiler.write_text('''#!/usr/bin/env python3
import pathlib, sys
args = sys.argv[1:]
out = pathlib.Path(args[args.index('-o')+1])
if '-c' in args:
    producer = pathlib.Path(sys.argv[0]).name == 'native-compiler'
    out.write_bytes((b'urc:' if producer else b'cppgm:') + pathlib.Path(args[args.index('-c')+1]).read_bytes())
else:
    out.write_bytes(b''.join(pathlib.Path(p).read_bytes() for p in args if p.endswith('.o')))
''')
        compiler.chmod(0o755)
        guest = root / 'guest'
        guest.symlink_to(compiler)
        args = argparse.Namespace(output=root, jobs=2, timeout=10)
        manifest = dict(sources=['a.cpp', 'b.cpp'], flags=['-O3'], link_flags=[])
        return bench.Campaign(args, package, manifest), guest

    def test_default_compares_with_producer_and_rejects_different_guest(self):
        campaign, guest = self.campaign()
        candidate = campaign.native_producer(None)
        self.assertEqual(candidate, campaign.expected['cppgm.wasm'])
        with self.assertRaisesRegex(RuntimeError, 'byte mismatch'):
            campaign.build([str(guest)], 'mismatch', campaign.flags)

    def test_separate_native_check_preserves_producer_and_checks_every_output(self):
        campaign, guest = self.campaign()
        candidate = campaign.native_producer(guest)
        self.assertEqual(candidate.read_bytes(), b'urc:a.cppurc:b.cpp')
        self.assertEqual(campaign.expected['cppgm.wasm'].read_bytes(), b'cppgm:a.cppcppgm:b.cpp')
        _, outputs, row = campaign.build([str(guest)], 'same', campaign.flags)
        self.assertEqual(set(outputs), {'a.cpp', 'b.cpp', 'cppgm.wasm'})
        self.assertEqual(row['sources'], 2)
        rows = json.loads((campaign.args.output / 'observations.json').read_text())
        self.assertEqual([r['name'] for r in rows], ['cppgm-producer', 'native-comparison', 'same'])
        with self.assertRaisesRegex(RuntimeError, 'output set'):
            bench.outputs_equal(campaign.expected, {'cppgm.wasm': outputs['cppgm.wasm']})
        (outputs['b.cpp']).write_bytes(b'changed object')
        with self.assertRaises(RuntimeError):
            bench.outputs_equal(campaign.expected, outputs)
        _, outputs, _ = campaign.build([str(guest)], 'again', campaign.flags)
        outputs['cppgm.wasm'].write_bytes(b'changed link')
        with self.assertRaises(RuntimeError):
            bench.outputs_equal(campaign.expected, outputs)


if __name__ == '__main__':
    unittest.main()
