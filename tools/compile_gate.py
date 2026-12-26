#!/usr/bin/env python3
"""Compare two release bin directories on the frozen compile workloads. See doc/change-review.md."""
import argparse
import hashlib
from pathlib import Path
import platform
import shutil
import sys
import tempfile

from validation import SOURCE

sys.path[1:1] = [str(SOURCE / 'scripts'), str(SOURCE / 'rust-course')]
import benchmark_timing as timing
import installed
import public_benchmarks as public
import rust_linker
import validate_perf_regression as frozen

# SHA-256 of the Rust 1.98.0 rust-src library tree (relative paths and file hashes),
# and of the two rust-codegen inputs. Change the workload separately from a compiler change.
RUST_INPUTS = {
    'library': 'c92cfbe0191d7057e64160246684e268c6a7d934b9d6eb7d452c9931436c147a',
    'models.rs': '7f39be5ec659248b411c07833e8980d104308a7af22692ea40b4ad056329bf81',
    'bench.rs': '0d909b573f4e086cf18988a510ea8ae982e11395d61ae886556b7fd13597f6a2',
}
CLIENTS = SOURCE / 'benchmarks/rust-codegen'
CLIENT_FILES = ('models.rs', 'bench.rs')
LIMIT = 1.005


def inputs(suite):
    found = {}
    if suite != 'cpp':
        library = installed.rust_library()
        files = {str(p.relative_to(library)): timing.sha(p) for p in library.rglob('*') if p.is_file()}
        rust = {'library': frozen.header_closure_digest(files)}
        rust.update({name: timing.sha(CLIENTS / name) for name in CLIENT_FILES})
        if rust != RUST_INPUTS:
            raise ValueError(f'changed Rust input or rust-src version: {rust}')
        found['rust'] = rust
    if suite != 'rust':
        found['cpp'] = frozen.validate_frozen_workload(SOURCE, frozen.DEFAULT_COMMAND)
    return found


def cases(suite, link_flags=()):
    if suite != 'cpp':
        lib = f'core/lib/rustlib/{installed.TARGET}/lib/abort/libcore'
        core = ['--sysroot', 'core', '--urustc-build-library=abort:core']
        yield 'core-O3', 'urustc', core, [lib + '.rlib', lib + '.rmeta']
        for level in (0, 3):
            flags = ['--edition=2024', f'-Copt-level={level}', '-Cpanic=abort', '-Ccodegen-units=1',
                     '-Coverflow-checks=no', '-Cdebug-assertions=no', '-Awarnings']
            library = [*flags, '--crate-type=lib', 'models.rs', '-o', 'libmodels.rlib']
            client = [*flags, *link_flags, '--extern', 'models=libmodels.rlib', 'bench.rs', '-o', 'bench']
            yield f'models-O{level}', 'urustc', library, ['libmodels.rlib']
            yield f'bench-O{level}', 'urustc', client, ['bench']
    if suite != 'rust':
        for level in (0, 3):
            flags = [f'-O{level}', '-I', str(SOURCE / frozen.FROZEN_WORKLOAD_INCLUDE_ROOT),
                     '-c', str(SOURCE / frozen.FROZEN_WORKLOAD_SOURCE), '-o', 'out.o']
            yield f'cpp-O{level}', 'urc', flags, ['out.o']


def prepare(directory, folder, suite):
    """Each compiler gets a private cwd and libraries built outside the counters."""
    folder.mkdir()
    tools = {}
    if suite != 'cpp':
        driver = installed.install(directory / 'urustc', folder=folder / 'install')
        tools['urustc'] = driver
        sources = folder / 'core/lib/rustlib/src/rust'
        sources.mkdir(parents=True)
        (sources / 'library').symlink_to(installed.rust_library(), target_is_directory=True)
        (folder / 'core/lib/rustlib' / installed.TARGET / 'lib/abort').mkdir(parents=True)
        for name in CLIENT_FILES:
            shutil.copyfile(CLIENTS / name, folder / name)
            if timing.sha(folder / name) != RUST_INPUTS[name]:
                raise ValueError(f'changed input: {name}')
    if suite != 'rust':
        tools['urc'] = shutil.copy2(directory / 'urc', folder / 'urc')
    return tools


def counters(path):
    costs = timing.hardware_counts(path)
    events = [line.split(',') for line in path.read_text().splitlines() if ',instructions:u,' in line]
    if (len(events) != 1 or len(events[0]) < 5 or float(events[0][4]) != 100
            or not costs.get('instructions') or 'cpu' not in costs):
        raise ValueError(f'unreliable instruction counter: {path.read_text()}')
    return costs


def measure(folder, command, outputs):
    for name in outputs:
        (folder / name).unlink(missing_ok=True)
    counts = folder / 'counts'
    counts.unlink(missing_ok=True)
    env = installed.clean_environment(URUSTC_THREADS='1')
    run = installed.execute(['/usr/bin/time', '-f', '%M %e', '-o', 'time', *timing.PERF, counts, '--', *command],
                            folder, env, timeout=300)
    if run.returncode:
        raise ValueError(f'{command} exited {run.returncode}: {installed.shown(run.stderr)}')
    costs = counters(counts)
    rss, wall = (folder / 'time').read_text().split()
    hashes = {}
    for name in outputs:
        if not (folder / name).stat().st_size:
            raise ValueError(f'empty output {name} from {command}')
        hashes[name] = timing.sha(folder / name)
    if 'bench' in outputs:
        check = installed.execute(['./bench', 'scan', '400'], folder, env)
        if check.returncode or check.stdout != b'5600\n':
            raise ValueError('bench scan 400 disagrees with the pinned rustc result')
    return dict(**costs, rss_kib=int(rss), seconds=float(wall), outputs=hashes,
                stdout=hashlib.sha256(run.stdout).hexdigest(), stderr=hashlib.sha256(run.stderr).hexdigest())


def assess(rows):
    """The A/A pair checks repeatability. Only the paired blocks enter the ratio."""
    paired = [dict(row, cpu=row['instructions']) for row in rows if row['phase'] == 'AB']
    ratio = timing.summarize(paired)['ratio']
    issues = []
    for label in 'AB':
        counts = [row['instructions'] for row in rows if row['label'] == label]
        if max(counts) / min(counts) > LIMIT:
            issues.append(f'unstable {label}')
    for field in ('outputs', 'stdout', 'stderr'):
        if any(row[field] != rows[0][field] for row in rows):
            issues.append(f'different {field}')
    if ratio > LIMIT:
        issues.append('over budget')
    return ratio, issues


def compare(args, root):
    if not timing.has_counters():
        raise ValueError('perf user counters unavailable, compile budget unverified')
    pinned = inputs(args.suite)
    linker = rust_linker.bundled(installed.pinned_rustc()) if args.suite != 'cpp' else None
    tools = {key: prepare(path.resolve(), root / key, args.suite)
             for key, path in [('A', args.base), ('B', args.candidate)]}
    binaries = {path: timing.sha(path) for side in tools.values() for path in side.values()}
    report = args.output / 'samples.jsonl'
    libraries = {key: frozen.header_closure_digest(installed.installed_files(side['urustc']))
                 for key, side in tools.items() if 'urustc' in side}
    timing.retain(report, dict(host=platform.platform(), cpu=public.cpu_model(), inputs=pinned, sysroots=libraries,
                               linker=linker.identity if linker else None,
                               binaries={str(p.relative_to(root)): h for p, h in binaries.items()}))
    passed = len(set(libraries.values())) <= 1
    if not passed:
        print('Rust sysroots differ. Review the library changes before comparing clients.', flush=True)
    for name, tool, flags, outputs in cases(args.suite, linker.flags if linker else ()):
        def observe(label, phase, block, position):
            row = measure(root / label, [tools[label][tool], *flags], outputs)
            row.update(workload=name, flags=flags, label=label, phase=phase, block=block, position=position)
            timing.retain(report, row)
            return row

        calibration = [observe('A', 'AA', 0, i) for i in range(2)]
        paired = timing.observations(observe, 'A', 'B', 2)
        ratio, issues = assess(calibration + paired)
        print(f'{name:12} {ratio - 1:+.3%}  {", ".join(issues) or "pass"}', flush=True)
        passed &= not issues
    if inputs(args.suite) != pinned or any(timing.sha(path) != h for path, h in binaries.items()):
        raise ValueError('input or compiler changed during measurement')
    return passed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('base', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--suite', choices=('rust', 'cpp', 'both'), default='both')
    parser.add_argument('--output', required=True, type=Path, help='new directory for raw samples')
    args = parser.parse_args()
    args.output.mkdir(parents=True)
    with tempfile.TemporaryDirectory() as temp:
        return 0 if compare(args, Path(temp)) else 1


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError, installed.Failure, frozen.FrozenWorkloadError) as error:
        sys.exit(str(error))
