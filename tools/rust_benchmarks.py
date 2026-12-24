"""Measure urustc's Rust compiler for the benchmark queue.

self-build  Build this workspace with rustc and with urustc, then with the two compilers they made.
codegen     Compile and run the programs of benchmarks/rust-codegen.
report      Write a result's report, with the change since the last published result.
publish     Put a result on the badge branch.
"""
import argparse
import datetime
import importlib.util
import json
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

from validation import ROOT, SOURCE

sys.path[1:1] = [str(SOURCE / 'scripts'), str(SOURCE / 'rust-course')]
import benchmark_hosts as hosts
import benchmark_timing as timing
from cargo_suite import Pinned
from godot_results import git_history
from installed import clean_environment, install
import library_benchmark_badges as badges
import public_benchmarks as public


def load(name, path):
    """A script whose file name another module has."""
    spec = importlib.util.spec_from_file_location(name, SOURCE / path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


course = load('rust_course_bootstrap', 'rust-course/bootstrap.py')
costs = load('rust_cargo_costs', 'benchmarks/rust-cargo/run.py')
programs = load('rust_codegen_programs', 'benchmarks/rust-codegen/run.py')

LEVELS = ('0', '3')
# The package whose executables are the compiler and its stage tools.
PACKAGE = ('-p', 'urc-c-api', '--bins')
BUILD_TIMEOUT = 3600
# The units that a report lists.
LARGEST, FURTHEST = 12, 8
# The cases that end within milliseconds, whose time is that of starting a process.
STARTUP = ('minimal', 'table')
# A change of a cost below this is not listed.
NOTABLE = 0.02


def cargo_build(cargo, compiler, level, target, jobs):
    """The command of a clean build of this workspace in its release profile."""
    env = clean_environment(RUSTC=str(compiler), CARGO_INCREMENTAL='0', CARGO_PROFILE_RELEASE_OPT_LEVEL=level)
    return ['env', '-i', *(f'{name}={value}' for name, value in env.items()), str(cargo), 'build', '--release',
            '--offline', '--locked', *PACKAGE, '--jobs', str(jobs), '--target-dir', str(target)]


class CargoRebuild(timing.Rebuild):
    """Rebuild this workspace at -O3 with two executables of urustc over the same libraries."""

    def __init__(self, directory, jobs, seed, self_built, cargo, libraries):
        self.cargo, self.libraries = cargo, libraries
        super().__init__(ROOT, directory, jobs, seed, self_built, public.measure)
        self.build = self.directory / 'target'

    def install(self, label, source):
        (self.directory / label / 'bin').mkdir(parents=True)
        (self.directory / label / 'lib').symlink_to(self.libraries, target_is_directory=True)
        return super().install(f'{label}/bin/urustc', source)

    def intermediate(self):
        return self.build

    def command(self, compiler):
        return cargo_build(self.cargo, compiler, '3', self.build, self.jobs)

    def outputs(self):
        produced = course.outputs(self.build)
        return produced['urustc'], produced


def clean_builds(directory, compilers, level, args, cargo):
    """Time clean builds by rustc and urustc in turn, and keep the compiler that urustc makes."""
    made, target = [], directory / 'target'

    def run(label, phase, block, position):
        shutil.rmtree(target, ignore_errors=True)
        log = args.output / 'logs' / f'O{level}-{block}{position}-{label}.log'
        command = cargo_build(cargo, compilers[label], level, target, args.jobs)
        started = time.monotonic()
        with log.open('wb') as output:
            row = public.measure(command, ROOT, BUILD_TIMEOUT, log.with_suffix('.stderr'), stdout=output)
        row.update(elapsed=time.monotonic() - started, label=label, level=level, block=block, position=position)
        timing.retain(args.output / 'observations.jsonl', dict(row, command=command))
        print(f'-O{level} by {label}: {row["cpu"]:.1f} CPU s, {row["elapsed"]:.1f} s elapsed', flush=True)
        if row['code'] or row['timed_out']:
            raise RuntimeError(f'the -O{level} build by {label} failed: '
                               + public.first_error(log.with_suffix('.stderr')))
        if label == 'urustc':
            shutil.copy2(target / 'release/urustc', directory / f'urustc-O{level}')
            made.append(course.outputs(target))
            if different := course.differing(made[0], made[-1]):
                raise RuntimeError(f'two clean -O{level} builds by urustc differ: {", ".join(different)}')
        return row

    rows = timing.observations(run, 'rustc', 'urustc', args.blocks)
    shutil.rmtree(target)
    elapsed = {label: statistics.mean(row['elapsed'] for row in rows if row['label'] == label) for label in compilers}
    return dict(timing.summarize(rows), elapsed=elapsed, samples=rows)


def unit_costs(directory, compilers, level, args):
    """What each compiler costs on every unit of the same build."""
    options = argparse.Namespace(workspace=ROOT, level=level, check=False, cargo=PACKAGE, jobs=args.jobs,
                                 measure=args.measure, top=LARGEST, worst=FURTHEST)
    builds = []
    for at, compiler in enumerate(compilers):
        with TemporaryDirectory(dir=directory) as folder:
            builds.append(costs.build(str(compiler), options, Path(folder)))
    if missing := costs.unfinished(list(map(str, compilers)), builds):
        raise RuntimeError('; '.join(missing))
    return costs.compare(builds, options)


def metadata(compiler, pinned, **extra):
    return dict(hosts.source_metadata(ROOT), cpu=public.cpu_model(),
                rustc=public.tool_version([str(pinned.rustc), '--version']), urustc_sha256=timing.sha(compiler),
                measured_at=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'), **extra)


def installed(args, directory):
    """The compiler with a standard library that it builds, and what that costs."""
    if not args.compiler.is_file():
        raise SystemExit(f'{args.compiler} is missing. The archive of tested tools has to contain urustc.')
    before, started = public.children_cpu(), time.monotonic()
    driver = install(args.compiler.resolve(), folder=directory / 'toolchains')
    cost = dict(cpu=public.children_cpu() - before, elapsed=time.monotonic() - started)
    print(f'standard library: {cost["cpu"]:.1f} CPU s, {cost["elapsed"]:.1f} s elapsed', flush=True)
    return driver, cost


def unit_measure():
    return 'instructions' if timing.has_counters() else 'cpu'


def measured(args):
    """Run a suite in a scratch folder and write its results, also when it fails."""
    run, _, usual = SUITES[args.suite]
    args.output, args.measure = args.output.resolve(), usual()
    (args.output / 'logs').mkdir(parents=True)
    pinned = Pinned()
    document = dict(schema=1, suite=args.suite, status='complete',
                    metadata=metadata(args.compiler, pinned, measure=args.measure, jobs=args.jobs))
    print(f'measuring with {args.measure}', flush=True)
    try:
        with TemporaryDirectory(prefix='work-', dir=args.output) as directory:
            run(args, document, Path(directory), pinned)
    except (RuntimeError, ValueError, OSError, SystemExit) as error:
        document['status'] = str(error)
    (args.output / 'results.json').write_text(json.dumps(document, indent=1) + '\n')
    if document['status'] != 'complete':
        raise SystemExit(document['status'])


def self_build(args, document, directory, pinned):
    sources = course.frozen(pinned.cargo, ROOT)
    driver, document['sysroot'] = installed(args, directory)
    compilers = dict(rustc=pinned.rustc, urustc=driver)
    document['builds'], document['units'], document['speeds'] = {}, {}, {}
    for level in LEVELS:
        built = document['builds'][level] = clean_builds(directory, compilers, level, args, pinned.cargo)
        document['speeds'][f'compile-O{level}'] = 1 / built['ratio']
        document['units'][level] = unit_costs(directory, [driver, pinned.rustc], level, args)
    paired = directory / 'paired'
    paired.mkdir()
    try:
        rebuild = CargoRebuild(paired, args.jobs, driver, directory / 'urustc-O3', pinned.cargo,
                               driver.parents[1] / 'lib')
        document['paired'] = public.compare_rebuilds(rebuild, args.paired_blocks, 'rustc-built urustc')
        document['speeds']['runtime'] = 1 / document['paired']['comparison']['ratio']
        for row in document['paired']['samples']:
            del row['command'], row['object_sha256']
        if args.measure == 'instructions':
            document['paired']['instructions'] = unit_costs(directory, list(rebuild.binaries.values()), '3', args)
    finally:
        for path in [*paired.glob('*.jsonl'), *paired.glob('*.log'), *paired.glob('*.stderr')]:
            shutil.copy2(path, args.output / 'logs' / f'paired-{path.name}')
    if course.frozen(pinned.cargo, ROOT) != sources:
        raise RuntimeError('the workspace changed during the measurement')


def codegen(args, document, directory, pinned):
    driver, document['sysroot'] = installed(args, directory)
    document['levels'], document['speeds'] = {}, {}
    for level in LEVELS:
        rows = directory / f'O{level}.json'
        command = [sys.executable, SOURCE / 'benchmarks/rust-codegen/run.py', driver, pinned.rustc, '--level', level,
                   '--repeat', str(args.repeat), '--json', rows, '--measure', args.measure]
        with (args.output / 'logs' / f'O{level}.txt').open('w') as table:
            result = subprocess.run(command, stdout=table, stderr=subprocess.PIPE, text=True)
        if result.returncode:
            raise RuntimeError(f'-O{level}: {result.stderr[-2000:]}')
        document['levels'][level] = json.loads(rows.read_text())['rows']
        for kind, name in (('compile', f'compile-O{level}'), ('run', f'runtime-O{level}')):
            document['speeds'][name] = 1 / public.geomean(cpu_ratios(document['levels'][level], kind))
    document['speeds']['runtime'] = document['speeds'].pop('runtime-O3')


def cpu_ratios(rows, kind):
    """The CPU ratios of urustc to rustc that a mean covers."""
    return [row['values'][0]['cpu'] / row['values'][1]['cpu'] for row in rows
            if row['kind'] == kind and (kind == 'compile' or row['name'] not in STARTUP)]


# What runs a suite, its title, and what chooses how it counts.
SUITES = {'rust-self-build': (self_build, 'Building urustc with rustc and with urustc', unit_measure),
          'rust-codegen': (codegen, 'Rust code generation against rustc', programs.usual_method)}
SPEEDS = {'compile-O0': 'Compiling at `-O0`', 'compile-O3': 'Compiling at `-O3`',
          'runtime-O0': 'Generated code at `-O0`', 'runtime': 'Generated code at `-O3`'}


def table(titles, rows):
    """A Markdown table of numbers with a first column of names."""
    lines = [titles, ['---', *['---:'] * (len(titles) - 1)], *rows]
    return ['| ' + ' | '.join(str(cell).replace('|', r'\|') for cell in line) + ' |' for line in lines] + ['']


def unit_table(rows, measure):
    title, scale = {'instructions': ('M instructions', 1e6), 'cpu': ('CPU s', 1)}[measure]
    digits = 0 if scale > 1 else 2
    return table(['Unit', f'urustc ({title})', f'rustc ({title})', 'urustc / rustc ↓', 'urustc (MB)', 'rustc (MB)'],
                 [[row['unit'], *(f'{cost / scale:,.{digits}f}' for cost in row['costs']),
                   f'{row["costs"][0] / row["costs"][1]:.2f}' if row['costs'][1] else '-',
                   *(f'{size / 1e6:,.0f}' for size in row['memory'])] for row in rows])


def self_build_details(document):
    measure = document['metadata']['measure']
    lines = ['The workload is the clean release build of this repository’s compiler and stage tools '
             '(`cargo build --release -p urc-c-api --bins`): no dependencies from outside the workspace, one codegen '
             'unit, no LTO. `-O0` changes the optimization level alone.', '', '## Clean builds', '']
    rows = []
    for level, built in document.get('builds', {}).items():
        elapsed = built['elapsed']
        rows.append([f'`-O{level}`', f'{built["reference_cpu"]:.1f}', f'{built["candidate_cpu"]:.1f}',
                     public.speed_text(built['ratio']), f'{elapsed["rustc"]:.1f}', f'{elapsed["urustc"]:.1f}',
                     public.speed_text(elapsed['urustc'] / elapsed['rustc'])])
    lines += table(['Build', 'rustc (CPU s)', 'urustc (CPU s)', 'CPU speed ↑', 'rustc (elapsed s)',
                    'urustc (elapsed s)', 'Elapsed speed ↑'], rows)
    lines += ['CPU seconds are those of Cargo and every process that it starts, the linker included. The compilers '
              'alternate in ABBA/BAAB blocks, and repeated builds by urustc must be identical.', '']
    if 'sysroot' in document:
        lines += ['urustc also builds its standard library once per installation: '
                  f'{document["sysroot"]["cpu"]:.1f} CPU s, {document["sysroot"]["elapsed"]:.1f} s elapsed. '
                  'The table does not include that. rustc’s arrives compiled.', '']
    if paired := document.get('paired'):
        lines += ['## The generated compiler', '',
                  'urustc built by rustc and urustc built by urustc, both at `-O3`, each rebuild the workspace at '
                  '`-O3`. All executables and libraries of every rebuild must be identical.', '',
                  *public.paired_details(paired, 'rustc', 'urustc'), '']
        if counted := paired.get('instructions'):
            seed, own = counted['total']['costs']
            lines += [f'User instructions of all units: {seed / 1e9:,.1f} G for the rustc-built compiler, '
                      f'{own / 1e9:,.1f} G for the self-built one (×{own / seed:.3f}).', '']
    for level, units in document.get('units', {}).items():
        lines += [f'## Units at `-O{level}`', '',
                  'One more build, in which each compiler process is measured with the linker that it starts, by '
                  + ('user instructions.' if measure == 'instructions' else 'CPU time.'), '',
                  *unit_table([*units['largest'], units['total']], measure), 'Furthest from rustc:', '',
                  *unit_table(units['highest'], measure)]
    return lines


def codegen_details(document):
    lines = ['Each compiler builds the programs of '
             '[benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/'
             'rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their '
             f'geometric means, without {" and ".join(f"`{name}`" for name in STARTUP)}, which end within '
             'milliseconds. '
             + {'perf': 'Hardware counters', 'cachegrind': 'Cachegrind', 'cpu': 'Nothing'}[
                 document['metadata']['measure']] + ' counted the instructions.', '']

    def pair(values, cost, scale):
        first, other = (each.get(cost) for each in values)
        if not first or not other:
            return ['-'] * 3
        return [f'{first / scale:,.1f}', f'{other / scale:,.1f}', f'{first / other:.2f}']

    for level, rows in document.get('levels', {}).items():
        sizes = {row['name']: row['values'] for row in rows if row['kind'] == 'text'}
        lines += [f'## Programs at `-O{level}`', '', *table(
            ['Case', 'urustc (CPU ms)', 'rustc (CPU ms)', 'Ratio ↓', 'urustc (M instr)', 'rustc (M instr)', 'Ratio ↓'],
            [[row['name'], *pair(row['values'], 'cpu', 1e-3), *pair(row['values'], 'instructions', 1e6)]
             for row in rows if row['kind'] == 'run']), f'## Compilation at `-O{level}`', '', *table(
            ['Source', 'urustc (CPU ms)', 'rustc (CPU ms)', 'Ratio ↓', 'urustc (KB of text)', 'rustc (KB of text)',
             'Ratio ↓'],
            [[row['name'], *pair(row['values'], 'cpu', 1e-3), *pair(sizes.get(row['name'], ({}, {})), 'bytes', 1e3)]
             for row in rows if row['kind'] == 'compile'])]
    return lines


def absolute_costs(document):
    """Costs of urustc itself by name, and whether they depend on the processor."""
    found = {}
    if 'sysroot' in document:
        found['Standard library, CPU s'] = document['sysroot']['cpu'], True
    for level, built in document.get('builds', {}).items():
        found[f'Build at `-O{level}`, CPU s'] = built['candidate_cpu'], True
    for level, rows in document.get('levels', {}).items():
        for row in rows:
            for name, title, scale in (('instructions', 'M instr', 1e6), ('bytes', 'bytes', 1)):
                if row['values'][0].get(name):
                    found[f'`-O{level}` {row["kind"]} {row["name"]}, {title}'] = row['values'][0][name] / scale, False
    return found


def changes(document, earlier):
    """What moved since the last published result, preferably of the same processor."""
    now = document['metadata']
    past = next((each for each in earlier if each['metadata']['cpu'] == now['cpu']), earlier[0] if earlier else None)
    if past is None:
        return None
    before = past['metadata']
    rows = [[SPEEDS[name], f'{past["speeds"][name]:.3f}×', f'{speed:.3f}×', f'{speed / past["speeds"][name] - 1:+.1%}']
            for name, speed in document['speeds'].items() if past['speeds'].get(name)]
    old, steady = absolute_costs(past), 0
    for name, (value, local) in absolute_costs(document).items():
        if name not in old or (local and before['cpu'] != now['cpu']) or (
                not local and before['measure'] != now['measure']):
            continue
        change = value / old[name][0] - 1
        if local or abs(change) >= NOTABLE:
            rows.append([name, f'{old[name][0]:,.1f}', f'{value:,.1f}', f'{change:+.1%}'])
        else:
            steady += 1
    return dict(revision=before['revision'], cpu=before['cpu'], rows=rows, steady=steady)


def markdown(document):
    data = document['metadata']
    lines = [f'# {SUITES[document["suite"]][1]}', '',
             f'Measured compiler: urustc at `{data["revision"][:9]}`{" with local changes" if data["dirty"] else ""}. '
             f'Reference: {data["rustc"]}. CPU: {data["cpu"]}. Jobs: {data["jobs"]}.', '']
    if document['status'] != 'complete':
        lines += [f'**The measurement failed:** {document["status"]}', '']
    lines += table(['Speed against rustc ↑', 'CPU time'],
                   [[SPEEDS[name], public.speed_text(1 / speed)] for name, speed in document.get('speeds', {}).items()])
    lines += ['Speed is rustc’s CPU time divided by urustc’s; higher is better.', '']
    if past := document.get('changes'):
        lines += ['## Change since the last published result', '',
                  f'Against `{past["revision"][:9]}` on {past["cpu"]}. Advisory: hosted CPU times vary by several '
                  'percent between runs.', '', *table(['Figure', 'Then', 'Now', 'Change'], past['rows'])]
        if past['steady']:
            lines += [f'{past["steady"]} other instruction counts and sizes changed by less than {NOTABLE:.0%}.', '']
    details = self_build_details if document['suite'] == 'rust-self-build' else codegen_details
    return '\n'.join(lines + details(document)) + '\n'


def report(args):
    path = args.artifact / 'results.json'
    document = json.loads(path.read_text())
    if args.history_ref and document['status'] == 'complete':
        try:
            document['changes'] = changes(document, [each for _, each in git_history(
                ROOT, args.history_ref, document['suite'])])
        except Exception as error:  # The comparison is advisory: nothing published may fail a measurement.
            print(f'No comparison with the published result: {error!r}', file=sys.stderr)
        path.write_text(json.dumps(document, indent=1) + '\n')
    text = markdown(document)
    (args.artifact / 'report.md').write_text(text)
    if args.summary:
        with args.summary.open('a') as summary:
            summary.write(text)


def publish(args):
    document = json.loads((args.artifact / 'results.json').read_text())
    data = document['metadata']
    if document['suite'] != args.suite or document['status'] != 'complete':
        raise ValueError('publication requires a complete result of the suite')
    if not re.fullmatch('[0-9a-f]{40}', args.revision) or data['revision'] != args.revision or data['dirty']:
        raise ValueError('results do not describe the clean measured revision')
    text = markdown(document) + f'\n[CI run and complete artifacts]({args.run_url}) · [Results](results.json)\n'
    platform, directory = hosts.hosted_platform(data['cpu']), args.target / args.suite
    for folder in (directory / platform, directory / 'history' / args.revision / platform):
        folder.mkdir(parents=True, exist_ok=True)
        (folder / 'results.json').write_text(json.dumps(document) + '\n')
        (folder / 'metadata.json').write_text(json.dumps(data) + '\n')
        (folder / 'report.md').write_text(text)
    badges.rust_badges(args.target)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest='command', required=True)
    for name in SUITES:
        command = commands.add_parser(name.removeprefix('rust-'))
        command.add_argument('--compiler', type=Path, required=True, help='the tested urustc')
        command.add_argument('--output', type=Path, required=True, help='a new folder for results and logs')
        command.set_defaults(suite=name)
        if name == 'rust-self-build':
            command.add_argument('--jobs', type=int, required=True)
            command.add_argument('--blocks', type=int, default=1, help='blocks of four clean builds per level')
            command.add_argument('--paired-blocks', type=int, default=2, help='blocks of four rebuilds')
        else:
            command.add_argument('--repeat', type=int, default=10, help='timed runs of each command')
            command.set_defaults(jobs=1)
    command = commands.add_parser('report')
    command.add_argument('artifact', type=Path)
    command.add_argument('--summary', type=Path, help='a file to append the report to')
    command.add_argument('--history-ref', help='Git ref of the badge branch, such as origin/benchmark-badges')
    command = commands.add_parser('publish')
    command.add_argument('artifact', type=Path)
    command.add_argument('target', type=Path)
    command.add_argument('--suite', choices=list(SUITES), required=True)
    command.add_argument('--revision', required=True)
    command.add_argument('--run-url', required=True)
    args = parser.parse_args()
    if args.command == 'report':
        report(args)
    elif args.command == 'publish':
        publish(args)
    else:
        measured(args)


if __name__ == '__main__':
    main()
