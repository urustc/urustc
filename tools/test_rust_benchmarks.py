"""The Rust benchmark suites report what they measured, and publish complete results alone."""
import argparse
import contextlib
import io
import json
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch

import rust_benchmarks as rust
import benchmark_freshness
from godot_results import published_history

REVISION, RUN = 'a' * 40, 'https://github.com/urustc/urustc/actions/runs/7'


def rows(reference, candidate):
    """One ABBA block with these CPU seconds."""
    return [dict(label=label, side=side, block=0, position=at, cpu=cpu, elapsed=cpu / 2)
            for at, (label, side, cpu) in enumerate([
                ('rustc', 'A', reference), ('urustc', 'B', candidate),
                ('urustc', 'B', candidate), ('rustc', 'A', reference)])]


def self_build(cpu='AMD EPYC 7763 64-Core Processor', candidate=5.0, revision=REVISION):
    built = dict(rust.timing.summarize(rows(10.0, candidate)), elapsed=dict(rustc=5.0, urustc=candidate / 2))
    unit = dict(unit='urc_lowir 0.1 lib', costs=[2.0, 4.0], memory=[1e6, 2e6])
    paired = rust.timing.summarize(rows(4.0, 5.0))
    return dict(schema=1, suite='rust-self-build', status='complete',
                metadata=dict(revision=revision, dirty=False, cpu=cpu, rustc='rustc 1.98.0',
                              measure='cpu', jobs=4, measured_at='2026-12-23T00:00:00+00:00'),
                sysroot=dict(cpu=60.0, elapsed=20.0), builds={'3': built},
                units={'3': dict(total=dict(unit, unit='all 1 shared units'), largest=[unit], highest=[unit])},
                paired=dict(AA=paired, comparison=paired),
                speeds={'compile-O0': 3.0, 'compile-O3': 10.0 / candidate, 'runtime': 0.8})


def codegen(instructions, measure='cachegrind'):
    values = [dict(cpu=.1, instructions=instructions, spread=0), dict(cpu=.2, instructions=4e6, spread=0)]
    document = self_build()
    for name in ('builds', 'units', 'paired', 'sysroot'):
        del document[name]
    document['metadata']['measure'] = measure
    return dict(document, suite='rust-codegen', levels={'3': [
        dict(kind='run', name='scan', values=values),
        dict(kind='run', name='minimal', values=[dict(cpu=.003, spread=0), dict(cpu=.001, spread=0)]),
        dict(kind='compile', name='bench', values=[dict(cpu=.05, spread=0), dict(cpu=.025, spread=0)]),
        dict(kind='text', name='bench', values=[dict(bytes=300, spread=0), dict(bytes=200, spread=0)])]})


def rust_std(measure='instructions'):
    document = self_build()
    for name in ('builds', 'units', 'paired'):
        del document[name]
    document['metadata']['measure'] = measure
    core = dict(urustc=dict(cpu=4.0, seconds=2.0, instructions=8e9, memory=2e8, code=6e5),
                rustc=dict(cpu=10.0, seconds=8.0, instructions=20e9, memory=4e8, code=3e5))
    return dict(document, suite='rust-std', speeds={'compile-O3': 2.5},
                library=dict(crates={'core': core}, total=core,
                             apart=dict(urustc={'compiler_builtins': dict(cpu=0.4)}, rustc={})))


def rust_crates(failed=True, measure='instructions'):
    document = self_build()
    for name in ('builds', 'units', 'paired'):
        del document[name]
    document['metadata']['measure'] = measure
    ok_row = dict(name='syn-2.0.101', level='3', status='ok',
                  cpu=rust.timing.summarize(rows(10.0, 4.0)),
                  instructions=rust.timing.summarize(rows(20e9, 8e9)),
                  memory=dict(urustc=1.5e8, rustc=3e8),
                  elapsed=dict(urustc=3.0, rustc=7.0),
                  dependencies=dict(units=4, urustc=dict(cpu=2.0, instructions=4e9),
                                    rustc=dict(cpu=5.0, instructions=10e9)))
    crate_rows = [ok_row]
    if failed:
        crate_rows.append(dict(name='eza-0.21.2', level='3', status='failed',
                               errors=['error: trait bound not satisfied (eza/src/main.rs:1:1)'],
                               elapsed=dict(urustc=1.0, rustc=9.0),
                               dependencies=dict(units=2, urustc=dict(cpu=1.0, instructions=2e9),
                                                 rustc=dict(cpu=3.0, instructions=6e9))))
    out = dict(document, suite='rust-crates', crates=crate_rows)
    rust.judged(out, crate_rows, {'3': 'compile-O3'}, lambda row: row['cpu']['ratio'])
    out['failures']['compile-O0'] = 0
    out['speeds']['compile-O0'] = 2.0
    return out


def rust_runtime(failed=True):
    document = self_build()
    for name in ('builds', 'units', 'paired'):
        del document[name]
    ok_row = dict(name='parsing', level='3', status='ok', errors=[], mean=0.8,
                  benchmarks={'json': dict(urustc=dict(cpu=0.008, instructions=16e6),
                                           rustc=dict(cpu=0.010, instructions=20e6))})
    program_rows = [ok_row]
    if failed:
        program_rows.append(dict(name='svg', level='3', status='failed',
                                 errors=['error: index implementation is ambiguous']))
    out = dict(document, suite='rust-runtime', programs=program_rows)
    rust.judged(out, program_rows, {'3': 'runtime'}, lambda row: row['mean'])
    return out


class Reports(TestCase):
    def test_self_build_report_has_builds_units_and_generated_code(self):
        text = rust.markdown(self_build())
        self.assertIn('| `-O3` | 10.0 | 5.0 | 2.00× | 5.0 | 2.5 | 2.00× |', text)
        self.assertIn('60.0 CPU s, 20.0 s elapsed', text)
        self.assertIn('| urc_lowir 0.1 lib | 2.00 | 4.00 | 0.50 | 1 | 2 |', text)
        self.assertIn('| 1 | 4.000 | 5.000 | 0.80× |', text)
        self.assertNotIn('last published', text)

    def test_codegen_report_has_times_counts_and_sizes(self):
        text = rust.markdown(codegen(2e6))
        self.assertIn('| scan | 100.0 | 200.0 | 0.50 | 2.0 | 4.0 | 0.50 |', text)
        self.assertIn('| bench | 50.0 | 25.0 | 2.00 | 0.3 | 0.2 | 1.50 |', text)
        self.assertIn('Cachegrind counted', text)

    def test_means_leave_out_the_time_of_starting_a_process(self):
        rows = codegen(2e6)['levels']['3']
        self.assertEqual(rust.cpu_ratios(rows, 'run'), [0.5])
        self.assertEqual(rust.cpu_ratios(rows, 'compile'), [2.0])

    def test_a_failed_measurement_keeps_what_it_has(self):
        document = dict(self_build(), status='the -O3 build by urustc failed')
        del document['paired'], document['units'], document['speeds']
        self.assertIn('**The measurement failed:** the -O3 build', rust.markdown(document))

    def test_changes_compare_times_of_one_processor_only(self):
        now, old = self_build(candidate=6.0), self_build(revision='b' * 40)
        same = rust.changes(now, [self_build(cpu='AMD EPYC 9V74'), old])
        self.assertEqual(same['revision'], 'b' * 40)
        self.assertIn(['Build at `-O3`, CPU s', '5.0', '6.0', '+20.0%'], same['rows'])
        other = rust.changes(now, [self_build(cpu='AMD EPYC 9V74')])
        self.assertEqual([row[0] for row in other['rows']], [
            'Compiling at `-O0`', 'Compiling at `-O3`', 'Generated code at `-O3`'])
        self.assertIsNone(rust.changes(now, []))

    def test_changes_list_only_notable_counts_of_one_measure(self):
        found = rust.changes(codegen(3e6), [codegen(2e6)])
        self.assertIn(['`-O3` run scan, M instr', '2.0', '3.0', '+50.0%'], found['rows'])
        self.assertEqual(found['steady'], 1)
        self.assertEqual(rust.changes(codegen(3e6, 'perf'), [codegen(2e6)])['steady'], 0)

    def test_std_crates_and_runtime_reports_cover_tables_and_failures(self):
        std_text = rust.markdown(rust_std())
        self.assertIn('| core | 4.00 | 10.00 | 0.40 | 2.00 | 8.00 | 0.25 | 8,000 | 20,000 | 0.40 | 200 | 400 | 0.50 | 600 | 300 | 2.00 |', std_text)
        self.assertIn('`compiler_builtins` (urustc, 0.40 CPU s)', std_text)

        crates_text = rust.markdown(rust_crates(failed=True))
        self.assertIn('## Crates that fail', crates_text)
        self.assertIn('* **eza-0.21.2** at `-O3`', crates_text)
        self.assertIn('| syn-2.0.101 | 4.00 | 10.00 | 0.40 | 8,000 | 20,000 | 0.40 | 150 | 300 |', crates_text)
        self.assertIn('| eza-0.21.2 | fails | - | - | - | - | - | - | - |', crates_text)

        runtime_text = rust.markdown(rust_runtime(failed=True))
        self.assertIn('## Programs that fail', runtime_text)
        self.assertIn('* **svg** at `-O3`', runtime_text)
        self.assertIn('| parsing | 1.25× |', runtime_text)
        self.assertIn('| parsing: json | 8.00 | 10.00 | 0.80 | 16 | 20 | 0.80 |', runtime_text)

        self.assertNotIn('## Crates that fail', rust.markdown(rust_crates(failed=False)))
        self.assertNotIn('## Programs that fail', rust.markdown(rust_runtime(failed=False)))


class Publication(TestCase):
    def setUp(self):
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.artifact, self.target = Path(temporary.name, 'artifact'), Path(temporary.name, 'target')
        self.artifact.mkdir()
        self.target.mkdir()

    def publish(self, document, **changed):
        (self.artifact / 'results.json').write_text(json.dumps(document))
        rust.publish(argparse.Namespace(**dict(dict(artifact=self.artifact, target=self.target, revision=REVISION,
                                                    suite=document['suite'], run_url=RUN), **changed)))

    def test_writes_a_host_report_history_and_badges(self):
        self.publish(self_build())
        suite = self.target / 'rust-self-build'
        self.assertIn('0.80×', (suite / 'epyc-runtime-rustc.svg').read_text())
        self.assertIn('n/m', (suite / 'github-intel-runtime-rustc.svg').read_text())
        self.assertIn('n/m', (self.target / 'rust-codegen/epyc-compile-O0-rustc.svg').read_text())
        self.assertIn('epyc/report.md', (suite / 'report.md').read_text())
        self.assertIn(RUN, (suite / 'history' / REVISION / 'epyc/report.md').read_text())
        ages = benchmark_freshness.refresh(self.target, 'c' * 40, 'urustc/urustc', lambda *_: dict(
            commits_behind=12, status='ahead', measured_at='2026-12-23T00:00:00Z'))
        self.assertEqual([(row['workload'], row['host']) for row in ages], [('rust-self-build', 'epyc')])
        self.assertIn('0.80×*', (suite / 'epyc-runtime-rustc.svg').read_text())
        earlier = published_history(suite)
        self.assertEqual([document['metadata']['revision'] for _, document in earlier], [REVISION])

    def test_rejects_incomplete_dirty_and_foreign_results(self):
        document = self_build()
        for changed in (dict(status='failed'), dict(metadata=dict(document['metadata'], dirty=True))):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                self.publish(dict(document, **changed))
        for changed in (dict(revision='b' * 40), dict(suite='rust-codegen')):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                self.publish(document, **changed)
        invalid = rust_std()
        invalid['speeds']['compile-O3'] = 0.0
        with self.assertRaises(ValueError):
            self.publish(invalid)
        missing = rust_crates(failed=False)
        del missing['speeds']['compile-O3']
        with self.assertRaises(KeyError):
            self.publish(missing)
        self.assertEqual(list(self.target.iterdir()), [])

    def test_publishes_std_crates_and_runtime_badges_including_failures(self):
        self.publish(rust_std())
        self.assertIn('2.50×', (self.target / 'rust-std/epyc-compile-O3-rustc.svg').read_text())
        self.assertFalse((self.target / 'rust-std/epyc-compile-O0-rustc.svg').exists())

        self.publish(rust_crates(failed=True))
        self.assertIn('2.00×', (self.target / 'rust-crates/epyc-compile-O0-rustc.svg').read_text())
        self.assertIn('1 failing', (self.target / 'rust-crates/epyc-compile-O3-rustc.svg').read_text())

        self.publish(rust_runtime(failed=True))
        self.assertIn('1 failing', (self.target / 'rust-runtime/epyc-runtime-rustc.svg').read_text())

        self.publish(rust_runtime(failed=False))
        self.assertIn('1.25×', (self.target / 'rust-runtime/epyc-runtime-rustc.svg').read_text())


class Measurements(TestCase):
    def setUp(self):
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.folder = Path(temporary.name).resolve()

    def test_paired_rebuilds_share_libraries_and_require_equal_outputs(self):
        for name in ('seed.exe', 'self.exe'):
            (self.folder / name).write_text(name)
        (self.folder / 'lib').mkdir()
        paired = self.folder / 'paired'
        paired.mkdir()
        rebuild = rust.CargoRebuild(paired, 3, self.folder / 'seed.exe', self.folder / 'self.exe', 'cargo',
                                    self.folder / 'lib')
        self.assertEqual((paired / 'self/lib').resolve(), self.folder / 'lib')
        self.assertIn(f'RUSTC={paired}/self/bin/urustc', rebuild.command(rebuild.binaries['self']))
        made = iter([b'one', b'one', b'two'])

        def measure(command, *_, **__):
            release = paired / 'target/release'
            (release / 'deps').mkdir(parents=True)
            (release / 'urustc').write_bytes(next(made))
            (release / 'urustc').chmod(0o755)
            return dict(cpu=1.0, code=0, timed_out=False)

        rebuild.measure = measure
        rebuild.run('seed', 'AB', 0, 0)
        rebuild.run('self', 'AB', 0, 1)
        with self.assertRaisesRegex(RuntimeError, 'changed compiler output'):
            rebuild.run('self', 'AB', 0, 2)

    def test_cargo_costs_without_counters_are_cpu_times(self):
        package = self.folder / 'package'
        (package / 'src').mkdir(parents=True)
        (package / 'Cargo.toml').write_text('[package]\nname = "small"\nversion = "1.0.0"\nedition = "2024"\n[workspace]\n')
        (package / 'src/lib.rs').write_text('pub fn one() -> u32 { 1 }\n')
        (package / 'src/main.rs').write_text('fn main() { assert_eq!(small::one(), 1) }\n')
        cargo = shutil.which('cargo')
        rust.subprocess.run([cargo, 'generate-lockfile', '--offline'], cwd=package, check=True, capture_output=True)
        options = argparse.Namespace(workspace=package, level='0', check=False, cargo=[], jobs=2, measure='cpu',
                                     top=9, worst=9)
        with contextlib.redirect_stdout(io.StringIO()):
            builds = [rust.costs.build('rustc', options, self.folder / str(at)) for at in range(2)]
        found = rust.costs.compare(builds, options)
        self.assertEqual({row['unit'] for row in found['largest']}, {'small 1.0.0 lib', 'small 1.0.0 bin'})
        self.assertGreater(min(found['total']['costs']), 0)
        self.assertEqual(rust.costs.unfinished(['rustc', 'rustc'], builds), [])

    def test_ratios_of_units_below_the_clock_are_not_ranked(self):
        def done(*seconds):
            return {(name, '1', 'lib', '', 1): dict(cpu=cpu, memory=1) for name, cpu in zip('ab', seconds)}, []
        options = argparse.Namespace(measure='cpu', top=2, worst=2)
        found = rust.costs.compare([done(1.0, 0.02), done(2.0, 0.001)], options)
        self.assertEqual([row['unit'] for row in found['highest']], ['a 1 lib'])
        self.assertEqual(len(found['largest']), 2)

    def test_counters_fall_back_to_cachegrind_and_cpu_time(self):
        with patch.object(rust.timing, 'PERF', ('no-such-perf',)):
            self.assertFalse(rust.timing.has_counters())
            with patch.object(shutil, 'which', return_value=None):
                self.assertEqual(rust.programs.usual_method(), 'cpu')
            with patch.object(shutil, 'which', return_value='/usr/bin/valgrind'):
                self.assertEqual(rust.programs.usual_method(), 'cachegrind')

    def test_counter_file(self):
        path = self.folder / 'counts'
        path.write_text('# started\n\n1200,,instructions:u,5,100.00,,\n<not supported>,,cycles:u,0,100.00,,\n'
                        '12.50,msec,task-clock,5,100.00,,\n')
        self.assertEqual(rust.timing.hardware_counts(path), dict(instructions=1200, cpu=0.0125))

    def test_compilers_alternate_in_opposite_orders(self):
        with patch.object(rust.programs, 'measure', side_effect=lambda command, folder, method: command) as measured:
            runs = rust.programs.alternate(['a', 'b'], ['x', 'y'], argparse.Namespace(repeat=2, repeated='cpu'))
        self.assertEqual(runs, [['a', 'a'], ['b', 'b']])
        self.assertEqual([call.args[1] for call in measured.call_args_list], ['x', 'y', 'y', 'x'])

    def test_medians_keep_the_count_of_the_single_cachegrind_run(self):
        runs = [dict(cpu=cpu, output='x') for cpu in (1.0, 2.0, 1.5)]
        self.assertEqual(rust.programs.median(runs, [dict(instructions=7, output='x')]),
                         dict(cpu=1.5, instructions=7, spread=1.0))
