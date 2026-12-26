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


def rust_crates(failed=True, measure='instructions', failed_names=None, ratio_by_name=None):
    document = self_build()
    for name in ('builds', 'units', 'paired'):
        del document[name]
    document['metadata']['measure'] = measure
    manifest = rust.rustc_perf.manifest()
    document['metadata']['rustc_perf_commit'] = manifest['source']['commit']
    fail_set = set(failed_names) if failed_names is not None else ({'eza-0.21.2'} if failed else set())
    ratios = ratio_by_name or {}
    crate_rows = []
    for level in ('0', '3'):
        for name in manifest['crates']:
            if level == '3' and name in fail_set:
                crate_rows.append(dict(name=name, level=level, status='failed',
                                       errors=[f'error: trait bound not satisfied ({name}/src/main.rs:1:1)'],
                                       elapsed=dict(urustc=1.0, rustc=9.0),
                                       dependencies=dict(units=2, urustc=dict(cpu=1.0, instructions=2e9),
                                                         rustc=dict(cpu=3.0, instructions=6e9))))
            else:
                cand = 4.0 * ratios.get(name, 1.0) if level == '3' else 5.0 * ratios.get(name, 1.0)
                crate_rows.append(dict(name=name, level=level, status='ok',
                                       cpu=rust.timing.summarize(rows(10.0, cand)),
                                       instructions=rust.timing.summarize(rows(20e9, 8e9)),
                                       memory=dict(urustc=1.5e8, rustc=3e8),
                                       elapsed=dict(urustc=3.0, rustc=7.0),
                                       dependencies=dict(units=4, urustc=dict(cpu=2.0, instructions=4e9),
                                                         rustc=dict(cpu=5.0, instructions=10e9))))
    out = dict(document, suite='rust-crates', crates=crate_rows)
    rust.judged(out, crate_rows, {'0': 'compile-O0', '3': 'compile-O3'}, lambda row: row['cpu']['ratio'])
    return out


def rust_runtime(failed=True, failed_names=None, cpu_by_name=None, verified_by_name=None, compiles=True):
    """A result, without what compiling costs as v0.16.2 published it if `compiles` is false."""
    document = self_build()
    for name in ('builds', 'units', 'paired'):
        del document[name]
    manifest = rust.rustc_perf.manifest()
    document['metadata']['rustc_perf_commit'] = manifest['source']['commit']
    fail_set = set(failed_names) if failed_names is not None else ({'svg'} if failed else set())
    cpus = cpu_by_name or {}
    verified_map = verified_by_name or {}
    program_rows = []
    built = dict(units=7, elapsed=dict(urustc=1.0, rustc=9.0), compile=dict(urustc=2.0, rustc=8.0))
    if compiles:
        program_rows += [dict(built, name=name, level='0', status='ok', errors=[]) for name in manifest['programs']]
    else:
        built = dict(compile=dict(urustc=2.0, rustc=8.0))
    for name in manifest['programs']:
        if name in fail_set:
            program_rows.append(dict(name=name, level='3', status='failed', elapsed=built.get('elapsed'),
                                     errors=[f'error: build failed for {name}']))
        else:
            is_verified = verified_map.get(name, name != 'css')
            u_cpu = cpus.get(name, 0.008)
            checksum = '12345' if is_verified else '-'
            program_rows.append(dict(
                built, name=name, level='3', status='ok', errors=[], mean=u_cpu / 0.010,
                verified=1 if is_verified else 0, unverified=0 if is_verified else 1,
                benchmarks={'bench': dict(
                    urustc=dict(cpu=u_cpu, instructions=16e6, checksum=checksum, verified=is_verified),
                    rustc=dict(cpu=0.010, instructions=20e6, checksum=checksum, verified=is_verified),
                    verified=is_verified)}))
    out = dict(document, suite='rust-runtime', programs=program_rows)
    if compiles:
        rust.judge_programs(out)
    else:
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

    def test_changes_require_the_same_linker_even_for_instruction_counts(self):
        old = codegen(1e6)
        old['metadata']['revision'] = 'b' * 40
        now = codegen(2e6)
        now['metadata']['linker'] = dict(version='LLD 22', sha256='a' * 64, driver_sha256='b' * 64)
        self.assertIn('LLD 22', rust.markdown(now))
        for previous in (None, dict(now['metadata']['linker'], sha256='c' * 64)):
            old['metadata']['linker'] = previous
            changes = rust.changes(now, [old])
            self.assertIn('linker', changes['incompatible'])
            self.assertEqual(changes['rows'], [])
        old['metadata']['linker'] = now['metadata']['linker']
        self.assertTrue(rust.changes(now, [old])['rows'])

    def test_means_include_every_compile_and_omit_short_runtime_cases(self):
        rows = codegen(2e6)['levels']['3']
        self.assertEqual(rust.cpu_ratios(rows, 'run'), [0.5])
        rows.append(dict(kind='compile', name='minimal', values=[dict(cpu=.3), dict(cpu=.1)]))
        self.assertEqual([round(n) for n in rust.cpu_ratios(rows, 'compile')], [2, 3])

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
        self.assertEqual(other['rows'], [])
        self.assertEqual(other['incompatible'], 'different processor')
        diff_measure = rust.changes(now, [dict(old, metadata=dict(old['metadata'], measure='instructions'))])
        self.assertEqual(diff_measure['rows'], [])
        self.assertEqual(diff_measure['incompatible'], 'different measurement method')
        self.assertIsNone(rust.changes(now, []))

    def test_changes_compare_shared_workload_intersection_and_report_coverage(self):
        # When a slow program ('nes') fails in `now`, the surviving programs have identical times (0.0% change),
        # so the delta MUST be 0.0% rather than a false speedup, and `lost` lists `nes`.
        past = rust_runtime(failed=False, cpu_by_name={'nes': 0.020})
        now = rust_runtime(failed_names={'nes'}, cpu_by_name={'nes': 0.020})
        found = rust.changes(now, [past])
        self.assertEqual(found['lost'], ['compile-O3: nes', 'runtime: nes'])
        self.assertEqual(found['gained'], [])
        self.assertIn(['Generated code at `-O3`', '1.250×', '1.250×', '+0.0%'], found['rows'])
        # Conversely, when a program starts passing, it appears in `gained` without distorting shared speed.
        recovered = rust.changes(past, [now])
        self.assertEqual(recovered['gained'], ['compile-O3: nes', 'runtime: nes'])
        self.assertEqual(recovered['lost'], [])
        self.assertIn(['Generated code at `-O3`', '1.250×', '1.250×', '+0.0%'], recovered['rows'])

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
        self.assertIn('| parsing | 1.25× | 1 | 0 |', runtime_text)
        self.assertIn('| css | 1.25× | 0 | 1 |', runtime_text)
        self.assertIn('| parsing: bench | 8.00 | 10.00 | 0.80 | 16 | 20 | 0.80 | verified |', runtime_text)
        self.assertIn('| css: bench | 8.00 | 10.00 | 0.80 | 16 | 20 | 0.80 | unverified |', runtime_text)

        self.assertIn('## Compiling at `-O0`', runtime_text)
        self.assertIn('| svg | 7 | 2.00 | 8.00 | 0.25 | 1.0 | 9.0 |', runtime_text)
        self.assertIn('| svg | fails | - | - | - | - | - |', runtime_text)
        self.assertNotIn('## Programs at `-O0`', runtime_text)
        self.assertNotIn('## Compiling', rust.markdown(rust_runtime(compiles=False)))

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
        # Missing or duplicate workload rows must be rejected at publication.
        short_runtime = rust_runtime(failed=False)
        short_runtime['programs'] = short_runtime['programs'][:1]
        with self.assertRaises(ValueError):
            self.publish(short_runtime)
        dup_runtime = rust_runtime(failed=False)
        dup_runtime['programs'].append(dup_runtime['programs'][0])
        with self.assertRaises(ValueError):
            self.publish(dup_runtime)
        self.assertEqual(list(self.target.iterdir()), [])

    def test_publishes_std_crates_and_runtime_badges_including_failures(self):
        self.publish(rust_std())
        self.assertIn('2.50×', (self.target / 'rust-std/epyc-compile-O3-rustc.svg').read_text())
        self.assertFalse((self.target / 'rust-std/epyc-compile-O0-rustc.svg').exists())

        self.publish(rust_crates(failed=True))
        self.assertIn('2.00×', (self.target / 'rust-crates/epyc-compile-O0-rustc.svg').read_text())
        self.assertIn('1 failing', (self.target / 'rust-crates/epyc-compile-O3-rustc.svg').read_text())

        all_failed_runtime = rust_runtime(failed_names=rust.rustc_perf.manifest()['programs'])
        self.assertEqual(all_failed_runtime['speeds'], {'compile-O0': 4.0})
        self.publish(all_failed_runtime)
        self.assertIn('12 failing', (self.target / 'rust-runtime/epyc-runtime-rustc.svg').read_text())

        self.publish(rust_runtime(failed=True))
        self.assertIn('1 failing', (self.target / 'rust-runtime/epyc-runtime-rustc.svg').read_text())

        self.publish(rust_runtime(failed=False))
        self.assertIn('1.25×', (self.target / 'rust-runtime/epyc-runtime-rustc.svg').read_text())
        self.assertIn('4.00×', (self.target / 'rust-runtime/epyc-compile-O0-rustc.svg').read_text())
        self.assertIn('4.00×', (self.target / 'rust-runtime/epyc-compile-O3-rustc.svg').read_text())

    def test_modules_are_a_suite_of_their_own(self):
        document = dict(rust_runtime(failed=False), suite='rust-wasm')
        document['metadata'] = dict(document['metadata'], host='wasmtime 1.2.3')
        text = rust.markdown(document)
        self.assertIn('wasmtime 1.2.3 runs them', text)
        self.assertNotIn('Both compilers use', text)
        self.publish(document)
        self.assertIn('1.25×', (self.target / 'rust-wasm/epyc-runtime-rustc.svg').read_text())
        past = rust.changes(document, [dict(document)])
        self.assertIn(['Generated code at `-O3`', '1.250×', '1.250×', '+0.0%'], past['rows'])

    def test_a_program_that_compiles_and_then_fails_counts_as_compiled(self):
        document = rust_runtime(failed=False)
        svg = next(row for row in document['programs'] if row['name'] == 'svg' and row['level'] == '3')
        del svg['benchmarks'], svg['mean']
        svg |= dict(status='failed', errors=['error: the program exited 1'])
        rust.judge_programs(document)
        self.assertEqual(document['failures'], {'runtime': 1, 'compile-O0': 0, 'compile-O3': 0})
        self.publish(document)
        self.assertIn('1 failing', (self.target / 'rust-runtime/epyc-runtime-rustc.svg').read_text())
        self.assertIn('4.00×', (self.target / 'rust-runtime/epyc-compile-O3-rustc.svg').read_text())

    def test_results_without_compile_speeds_stay_but_are_not_published_again(self):
        old = rust_runtime(failed=False, compiles=False)
        with self.assertRaises(ValueError):
            self.publish(old)
        host = self.target / 'rust-runtime/github-intel'
        host.mkdir(parents=True)
        (host / 'results.json').write_text(json.dumps(old))
        (host / 'metadata.json').write_text(json.dumps(old['metadata']))
        self.publish(rust_runtime(failed=False))
        directory = self.target / 'rust-runtime'
        self.assertIn('1.25×', (directory / 'github-intel-runtime-rustc.svg').read_text())
        self.assertIn('n/m', (directory / 'github-intel-compile-O3-rustc.svg').read_text())
        self.assertIn('4.00×', (directory / 'epyc-compile-O3-rustc.svg').read_text())
        past = rust.changes(rust_runtime(failed=False), [old])
        self.assertIn('compile-O0: svg', past['gained'])
        self.assertEqual({row[0] for row in past['rows'] if ' at ' in row[0]},
                         {'Compiling at `-O3`', 'Generated code at `-O3`'})


class Measurements(TestCase):
    def setUp(self):
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.folder = Path(temporary.name).resolve()

    def test_missing_bundled_linker_does_not_fall_back_to_path(self):
        with self.assertRaisesRegex(ValueError, 'gcc-ld/ld.lld'):
            rust.rust_linker.Linker(self.folder)

    def test_direct_and_cargo_links_use_the_same_driver_including_spaces(self):
        root = self.folder / 'tool chain'
        tools = root / 'lib/rustlib/x86_64-unknown-linux-gnu/bin'
        (tools / 'gcc-ld').mkdir(parents=True)
        for name in ('gcc-ld/ld.lld', 'rust-lld'):
            (tools / name).write_text('#!/bin/sh\necho LLD\n')
            (tools / name).chmod(0o755)
        linker = rust.rust_linker.Linker(root)
        options = argparse.Namespace(linker=linker, level='0')
        expected = [f'-Clink-arg=-B{tools}/gcc-ld', '-Clink-arg=-fuse-ld=lld']
        self.assertEqual(linker.cargo()['CARGO_ENCODED_RUSTFLAGS'].split('\x1f'), expected)
        for name in ('urustc', 'rustc'):
            commands = rust.programs.compilations(name, ['minimal'], self.folder, options)
            self.assertEqual([v for v in commands['minimal'] if str(v).startswith('-Clink-arg')], expected)
            self.assertNotIn(expected[0], commands['models'])
        with patch.object(rust.rust_linker, 'bundled', return_value=linker):
            cmd = rust.cargo_build('cargo', 'urustc', '3', self.folder, 1)
        self.assertIn('CARGO_ENCODED_RUSTFLAGS=' + '\x1f'.join(expected), cmd)
        # A C compiler that would use another LLD is told once which one.
        arm = linker.through('clang', '--target=aarch64-linux-gnu', '-fuse-ld=lld')
        self.assertEqual(arm.flags, ['-Clinker=clang', '-Clink-arg=--target=aarch64-linux-gnu', *expected])
        self.assertEqual((arm.identity, linker.flags), (linker.identity, expected))
        # A module takes none of them: urustc has its own linker, and refuses options for another.
        self.assertEqual((linker.unused().flags, linker.unused().identity), ([], linker.identity))

    def test_mismatched_measurement_is_rejected(self):
        report = self.folder / 'rows.json'
        report.write_text(json.dumps(dict(linker=dict(sha256='other'), rows=[])))
        with self.assertRaisesRegex(ValueError, 'reference linker'):
            rust.measured_rows(report, argparse.Namespace(identity=dict(sha256='selected')))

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
                                     linker=rust.rust_linker.bundled('rustc'), top=9, worst=9)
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

    def test_runtime_merge_and_compare_validate_inventory_checksums_and_durations(self):
        p1 = {'a': [dict(cpu=0.1, checksum='10'), dict(cpu=0.2, checksum='10')]}
        p2 = {'a': [dict(cpu=0.15, checksum='10'), dict(cpu=0.2, checksum='10')]}
        merged = rust.runtimes.merge([p1, p2], expected_iterations=2)
        self.assertTrue(merged['a']['verified'])
        # Extra benchmark in second process must fail, not disappear silently.
        p2_extra = dict(p2, extra=[dict(cpu=0.1, checksum='1'), dict(cpu=0.1, checksum='1')])
        with self.assertRaises(rust.runtimes.Unlike):
            rust.runtimes.merge([p1, p2_extra], expected_iterations=2)
        # Missing benchmark in second process must fail cleanly with Unlike (not KeyError).
        with self.assertRaises(rust.runtimes.Unlike):
            rust.runtimes.merge([p2_extra, p1], expected_iterations=2)
        # Wrong sample count (duplicate or missing sample) must fail.
        with self.assertRaises(rust.runtimes.Unlike):
            rust.runtimes.merge([p1, p2], expected_iterations=3)
        # Zero CPU duration must fail cleanly (no ZeroDivisionError).
        with self.assertRaises(rust.runtimes.Unlike):
            rust.runtimes.merge([{'a': [dict(cpu=0.0, checksum='10')]}], expected_iterations=1)
        # Two absent checksums ('-') must be explicitly marked unverified, never verified.
        dash = {'a': [dict(cpu=0.1, checksum='-')]}
        both_dash = dict(rustc=rust.runtimes.merge([dash], 1), urustc=rust.runtimes.merge([dash], 1))
        benchmarks, verified_n, unverified_n = rust.runtimes.compare_found(both_dash)
        self.assertEqual((verified_n, unverified_n), (0, 1))
        self.assertFalse(benchmarks['a']['verified'])
        # Checksum mismatch must fail.
        mismatch = dict(
            rustc=rust.runtimes.merge([{'a': [dict(cpu=0.1, checksum='10')]}], 1),
            urustc=rust.runtimes.merge([{'a': [dict(cpu=0.1, checksum='99')]}], 1),
        )
        with self.assertRaises(rust.runtimes.Unlike):
            rust.runtimes.compare_found(mismatch)
        # Extra row on urustc side must fail.
        extra_u = dict(
            rustc=rust.runtimes.merge([{'a': [dict(cpu=0.1, checksum='10')]}], 1),
            urustc=rust.runtimes.merge([{'a': [dict(cpu=0.1, checksum='10')], 'b': [dict(cpu=0.1, checksum='10')]}], 1),
        )
        with self.assertRaises(rust.runtimes.Unlike):
            rust.runtimes.compare_found(extra_u)

    def arm_result(self, answers):
        """A result of `arm` whose programs are scripts with the times and `answers` of urustc and rustc."""
        artifact, kept = self.folder / 'arm', []
        (artifact / 'logs').mkdir(parents=True)
        for name, answer in answers.items():
            programs = {label: self.folder / f'{name}-{label}' for label in ('urustc', 'rustc')}
            for (label, program), microseconds, checksum in zip(programs.items(), (3000, 2000), answer):
                line = f'work\\t{microseconds}000\\t-\\t{checksum}\\n'
                program.write_text(f'#!/bin/sh\nfor i in $(seq "$1"); do printf "{line}"; done\n')
            row = dict(name=name, level='3', status='ok', errors=[], units=1, elapsed=dict(urustc=1.0, rustc=1.0),
                       compile=dict(urustc=1.0, rustc=4.0))
            kept.append(rust.runtimes.freeze(row, programs, artifact / 'programs'))
        kept.append(dict(name='broken', level='3', status='failed', errors=['error: no'], elapsed={}))
        (artifact / 'programs/programs.json').write_text(json.dumps(dict(rows=kept)))
        document = dict(rust_runtime(), suite='rust-arm', programs=kept)
        del document['speeds'], document['failures']
        (artifact / 'results.json').write_text(json.dumps(document))
        return argparse.Namespace(artifact=artifact, blocks=1, iterations=2, runner=None, history_ref=None, summary=None)

    def test_frozen_programs_run_without_compilers_and_complete_the_result(self):
        args = self.arm_result(dict(same=(7, 7), other=(7, 8)))
        with patch.object(rust.public, 'cpu_model', return_value='Neoverse-N2'), self.assertRaises(SystemExit) as failed:
            rust.time_programs(args)
        self.assertIn('other, broken', str(failed.exception))
        document = json.loads((args.artifact / 'results.json').read_text())
        self.assertAlmostEqual(document['speeds']['runtime'], 2 / 3)
        self.assertEqual(document['failures']['runtime'], 2)
        self.assertEqual(document['metadata']['cpu'], 'Neoverse-N2')
        rust.report(args)
        text = (args.artifact / 'report.md').read_text()
        self.assertIn('compiled on AMD EPYC', text)
        self.assertIn('CPU: Neoverse-N2', text)
        self.assertIn('0.67×', text)

    def test_a_frozen_program_must_be_the_file_that_was_built(self):
        args = self.arm_result(dict(same=(7, 7)))
        with (args.artifact / 'programs/rustc/same-O3').open('a') as program:
            program.write('# changed\n')
        with self.assertRaisesRegex(RuntimeError, 'not the file that was built'):
            rust.time_programs(args)

    def test_cargo_build_catches_failed_build_script_and_strips_ambient_rustflags(self):
        package = self.folder / 'failing_build_rs'
        (package / 'src').mkdir(parents=True)
        (package / 'Cargo.toml').write_text('[package]\nname = "bad"\nversion = "1.0.0"\nedition = "2024"\n[workspace]\n')
        (package / 'build.rs').write_text('fn main() { std::process::exit(1); }\n')
        (package / 'src/lib.rs').write_text('pub fn x() -> u32 { 1 }\n')
        cargo = shutil.which('cargo')
        rust.subprocess.run([cargo, 'generate-lockfile', '--offline'], cwd=package, check=True, capture_output=True)
        options = argparse.Namespace(workspace=package, level='0', check=False, cargo=[], jobs=1, measure='cpu',
                                     linker=rust.rust_linker.bundled('rustc'), top=9, worst=9)
        ambient = dict(RUSTFLAGS='--bogus-ambient-flag', CARGO_ENCODED_RUSTFLAGS='--bogus-ambient-flag')
        with patch.dict(rust.os.environ, ambient), contextlib.redirect_stdout(io.StringIO()):
            done, failed = rust.costs.build('rustc', options, self.folder / 'bad-run')
        self.assertTrue(any(u[0] == rust.costs.CARGO_FAILURE_NAME for u in failed))
        self.assertTrue(rust.costs.unfinished(['rustc'], [(done, failed)]))
        # Ambient RUSTFLAGS must NOT appear in build failure log (build.rs itself compiled and exited 1).
        self.assertNotIn('--bogus-ambient-flag', (self.folder / 'bad-run/log').read_text())

    def test_std_validation_requires_both_std_and_test(self):
        rust_std_mod = rust.load('rust_std_runner', 'benchmarks/rust-std/run.py')
        with self.assertRaises(RuntimeError):
            rust_std_mod.validate_std_crates({('core', '0', 'rlib', '', 't', 1): {}, ('alloc', '0', 'rlib', '', 't', 1): {},
                                              ('std', '0', 'rlib', '', 't', 1): {}}, [], 'rustc')
        rust_std_mod.validate_std_crates({('core', '0', 'rlib', '', 't', 1): {}, ('alloc', '0', 'rlib', '', 't', 1): {},
                                          ('std', '0', 'rlib', '', 't', 1): {}, ('test', '0', 'rlib', '', 't', 1): {}},
                                         [], 'rustc')

    def test_crate_runner_validates_cold_vs_single_rebuild_and_full_unit_identity(self):
        crates_mod = rust.load('rust_crates_runner', 'benchmarks/rust-crates/run.py')
        src = self.folder / 'crate_src'
        (src / 'src').mkdir(parents=True)
        (src / 'src/lib.rs').write_text('pub fn f() {}\n')
        (src / 'perf-config.json').write_text(json.dumps({'runs': 1}))
        args = argparse.Namespace(cache=self.folder, cargo=Path('cargo'), jobs=1, blocks=1, measure='cpu', logs=None)
        # 1) One-run workload: changed artifact between cold and single rebuild must fail!
        crate = crates_mod.Crate('demo', src, '3', {'urustc': 'u', 'rustc': 'r'}, args, self.folder / 'run1')
        cold_done = {('demo', '1.0', 'rlib', '', 'host', 1): dict(
            unit=['demo', '1.0', 'rlib', '', 'host'], cpu=1.0, seconds=1.0, primary=True, memory=100)}
        crate.cold = lambda label: dict(done=cold_done, failed=[], cargo_failed=False, elapsed=1.0, errors=[],
                                        outputs={'libdemo.rlib': 'aaa'})
        crate.again = lambda label, *_: dict(cpu=1.0, seconds=1.0, memory=100,
                                             outputs={'libdemo.rlib': 'bbb' if label == 'urustc' else 'aaa'})
        res = crate.measure()
        self.assertEqual(res['status'], 'failed')
        self.assertIn('two compilations by urustc differ', res['errors'][0])
        # 2) Empty cold artifact inventory must fail!
        crate.cold = lambda label: dict(done=cold_done, failed=[], cargo_failed=False, elapsed=1.0, errors=[], outputs={})
        res_empty = crate.measure()
        self.assertEqual(res_empty['status'], 'failed')
        # 3) Two versions with same crate name: rustc failing v1.0 must NOT excuse urustc failing v2.0!
        crate.cold = lambda label: dict(
            done=cold_done,
            failed=[('dup', '2.0', 'rlib', '', 'host')] if label == 'urustc' else [('dup', '1.0', 'rlib', '', 'host')],
            cargo_failed=False, elapsed=1.0, errors=['error: v2 failed'] if label == 'urustc' else [],
            outputs={'libdemo.rlib': 'aaa'},
        )
        res_ver = crate.measure()
        self.assertEqual(res_ver['status'], 'failed')
        self.assertTrue(any('dup 2.0' in f for f in res_ver['failed']))

    def test_fetch_crates_preserves_immutable_lockfile_on_retry_and_rejects_additions(self):
        pkg = self.folder / 'immutable_pkg'
        pkg.mkdir()
        lock_text = 'version = 3\n[[package]]\nname = "orig"\nversion = "1.0.0"\nsource = "registry+x"\nchecksum = "aa"\n'
        (pkg / 'Cargo.lock').write_text(lock_text)
        calls = {'n': 0}

        def fake_run(cmd, cwd, **__):
            calls['n'] += 1
            if '--locked' in cmd:
                return argparse.Namespace(returncode=1, stderr='lockfile needs update')
            # Simulate Cargo adding an undeclared crate in the disposable copy.
            (Path(cwd) / 'Cargo.lock').write_text(
                lock_text + '[[package]]\nname = "rogue"\nversion = "0.1.0"\nsource = "registry+x"\nchecksum = "bb"\n')
            return argparse.Namespace(returncode=0, stderr='')

        with patch.object(rust.rustc_perf.subprocess, 'run', side_effect=fake_run):
            with self.assertRaisesRegex(RuntimeError, 'rogue'):
                rust.rustc_perf.fetch_crates(pkg, self.folder, Path('/usr/bin/cargo'))
        # Original Cargo.lock in shared cache must remain byte-for-byte untouched!
        self.assertEqual((pkg / 'Cargo.lock').read_text(), lock_text)

    def test_fetch_crates_preserves_benchlib_symlink_and_updates_private_lockfile(self):
        # Layout mirrors runtime-benchmarks: root/benchlib alongside root/programs/demo.
        benchlib = self.folder / 'benchlib'
        benchlib.mkdir()
        (benchlib / 'marker.txt').write_text('ok')
        pkg = self.folder / 'programs/demo'
        pkg.mkdir(parents=True)
        before_lock = (
            'version = 3\n'
            '[[package]]\nname = "kept"\nversion = "1.0.0"\nsource = "registry+x"\nchecksum = "aa"\n'
            '[[package]]\nname = "pruned"\nversion = "0.2.0"\nsource = "registry+x"\nchecksum = "bb"\n'
        )
        pruned_lock = (
            'version = 3\n'
            '[[package]]\nname = "kept"\nversion = "1.0.0"\nsource = "registry+x"\nchecksum = "aa"\n'
        )
        (pkg / 'Cargo.lock').write_text(before_lock)
        seen_benchlib = []

        def fake_run(cmd, cwd, **__):
            if '--locked' in cmd:
                return argparse.Namespace(returncode=1, stderr='lockfile needs update')
            rel_benchlib = Path(cwd).parent.parent / 'benchlib'
            seen_benchlib.append((rel_benchlib.is_symlink(), (rel_benchlib / 'marker.txt').read_text()))
            (Path(cwd) / 'Cargo.lock').write_text(pruned_lock)
            return argparse.Namespace(returncode=0, stderr='')

        with patch.object(rust.rustc_perf.subprocess, 'run', side_effect=fake_run):
            rust.rustc_perf.fetch_crates(pkg, self.folder, Path('/usr/bin/cargo'), update_lock=False)
        self.assertEqual(seen_benchlib, [(True, 'ok')])
        self.assertEqual((pkg / 'Cargo.lock').read_text(), before_lock)

        with patch.object(rust.rustc_perf.subprocess, 'run', side_effect=fake_run):
            rust.rustc_perf.fetch_crates(pkg, self.folder, Path('/usr/bin/cargo'), update_lock=True)
        self.assertEqual(seen_benchlib, [(True, 'ok'), (True, 'ok')])
        self.assertEqual((pkg / 'Cargo.lock').read_text(), pruned_lock)
