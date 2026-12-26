"""The compile budget is per workload, on repeatable and equivalent work."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch

import compile_gate as gate


def samples(candidate=10_050):
    def observe(label, phase, _block, _position):
        return dict(label=label, phase=phase, instructions=10_000 if label == 'A' else candidate,
                    cpu=1, outputs={'out.o': 'same'}, stdout='', stderr='')

    return [observe('A', 'AA', 0, i) for i in range(2)] + gate.timing.observations(observe, 'A', 'B', 2)


class CompileBudget(TestCase):
    def test_half_percent_is_inclusive(self):
        self.assertEqual(gate.assess(samples()), (1.005, []))
        self.assertEqual(gate.assess(samples(10_051))[1], ['over budget'])

    def test_calibration_does_not_enter_ratios(self):
        rows = samples()
        rows[0]['instructions'] = 10_100
        self.assertEqual(gate.assess(rows), (1.005, ['unstable A']))

    def test_noisy_candidate_cannot_pass_on_a_speedup(self):
        rows = samples(9500)
        rows[-1]['instructions'] = 9600
        self.assertEqual(gate.assess(rows)[1], ['unstable B'])

    def test_changed_bytes_or_diagnostics_fail_even_one_run(self):
        for field in ('outputs', 'stdout', 'stderr'):
            with self.subTest(field=field):
                rows = samples()
                rows[3][field] = 'different'
                self.assertEqual(gate.assess(rows)[1], [f'different {field}'])

    def test_missing_duplicate_or_multiplexed_counters_fail(self):
        with TemporaryDirectory() as temp:
            counts = Path(temp) / 'perf'
            clock = '1.20,msec,task-clock,12,100.00,,\n'
            event = '1000,,instructions:u,12,100.00,,\n'
            counts.write_text(event + clock)
            self.assertEqual(gate.counters(counts)['instructions'], 1000)
            for invalid in ('', event * 2, event.replace('100.00', '98.00'),
                            event.replace('1000', '0'), event.replace('1000', '<not counted>')):
                with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                    counts.write_text(invalid + clock)
                    gate.counters(counts)

    def test_suites_keep_each_invocation_separate(self):
        rust = ['core-O3', 'models-O0', 'bench-O0', 'models-O3', 'bench-O3']
        cpp = ['cpp-O0', 'cpp-O3']
        for suite, expected in [('rust', rust), ('cpp', cpp), ('both', rust + cpp)]:
            self.assertEqual([name for name, *_ in gate.cases(suite)], expected)

    def test_only_the_rust_client_gets_link_flags(self):
        flags = ['-Clink-arg=-B/toolchain', '-Clink-arg=-fuse-ld=lld']
        for name, _, command, _ in gate.cases('both', flags):
            self.assertEqual([f for f in command if f in flags], flags if name.startswith('bench-') else [])

    def test_rust_sources_are_frozen(self):
        with TemporaryDirectory() as temp, patch.object(gate.installed, 'rust_library', return_value=Path(temp)):
            empty = gate.frozen.header_closure_digest({})
            with patch.dict(gate.RUST_INPUTS, library=empty):
                self.assertEqual(gate.inputs('rust'), {'rust': gate.RUST_INPUTS})
                (Path(temp) / 'extra.rs').touch()
                with self.assertRaisesRegex(ValueError, 'changed Rust input'):
                    gate.inputs('rust')
