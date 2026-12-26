#!/usr/bin/env python3
"""Compare the code and the compile cost of Rust compilers on the programs of this folder.

The first compiler is measured against each of the others, for example a new urustc against
an old one and rustc. Every program must print what the last compiler's prints. The table
gives user-mode instructions and cycles in millions, or bytes of text. Where `perf` has no
hardware counters, it gives CPU milliseconds, and Cachegrind counts the instructions of the
programs once. A ratio above 1 means that the first compiler costs more. Its spread compares
its own runs.
"""
import argparse
import json
from pathlib import Path
import resource
import shutil
import statistics
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'scripts'))
import benchmark_timing as timing
import rust_linker
import public_benchmarks as public

# How to measure, the two costs that the table then shows, and what a column counts as one.
METHODS = {
    'perf': (('instructions', 'cycles'), ('instr', 'cycles'), (1e6, 1e6)),
    'cachegrind': (('instructions', 'cpu'), ('instr', 'CPU ms'), (1e6, 1e-3)),
    'cpu': (('cpu',), ('CPU ms',), (1e-3,)),
}
# Each case's program and the arguments that make it run about a tenth of a second.
CASES = {
    'minimal': ('minimal', []),
    **{name: ('bench', [name, rounds]) for name, rounds in (
        ('control', 100_000_000), ('scan', 400_000), ('empty', 20_000), ('rows', 2_000),
        ('tree', 10_000), ('lookup', 200_000), ('active', 200_000), ('snapshot', 10_000),
        ('hash', 200), ('undo', 200_000))},
    'journal': ('journal', ['journal', 200_000]),
    'journal-call': ('journal-call', ['journal', 200_000]),
    'table': ('table', []),
    **{f'lowering-{name}': ('lowering', [name]) for name in (
        'lookup', 'insert', 'contains', 'words', 'tree', 'vectors', 'library')},
}
SOURCES = {'journal-call': ('journal.rs', ['--cfg', 'barrier_call'])}


def rows(count):
    """Distinct rows, of which every fourth overrides the empty weights."""
    lines = []
    for row in range(count):
        weights = f'weights: &[{row}, {row * 7 + 1}], ' if row % 4 == 0 else ''
        lines.append(f'    Definition {{ id: {row}, {weights}..Definition::EMPTY }},\n')
    return f'static TABLE: [Definition; {count}] = [\n{"".join(lines)}];\n'


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (24 << 30, 24 << 30))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


def usual_method():
    if timing.has_counters():
        return 'perf'
    return 'cachegrind' if shutil.which('valgrind') else 'cpu'


def measure(command, folder, method):
    """The costs and the output of a command that must succeed."""
    command, log, counts = [str(part) for part in command], folder / 'log', folder / 'counts'
    with (folder / 'output').open('wb') as output:
        if method == 'cachegrind':
            log = folder / 'cachegrind/stderr'
            result = public.counted(command, folder, log.parent, stdout=output)
            costs = {'instructions': result['instructions']}
        else:
            counted = [*timing.PERF, str(counts), '--'] if method == 'perf' else []
            result = public.measure([*counted, *command], folder, 600, log, stdout=output)
            costs = timing.hardware_counts(counts) if counted else {'cpu': result['cpu']}
    if result['code'] or None in costs.values() or method == 'perf' and len(costs) != 3:
        raise SystemExit(f'{" ".join(command)}\n{log.read_text(errors="replace")[-2000:]}')
    return {**costs, 'output': (folder / 'output').read_text()}


def median(runs, counted=()):
    """The median of each cost, with the spread of what the runs repeat."""
    costs = {name: statistics.median(run[name] for run in runs) for name in runs[0] if name != 'output'}
    repeated = [run.get('instructions', run['cpu']) for run in runs]
    spread = (max(repeated) - min(repeated)) / min(repeated) if min(repeated) else 0.0
    return {**costs, **{name: run[name] for run in counted for name in run if name != 'output'}, 'spread': spread}


def text_size(program):
    lines = subprocess.run(['size', program], capture_output=True, text=True, check=True).stdout
    return int(lines.split('\n')[1].split()[0])


def alternate(commands, folders, args):
    """The runs of each compiler's command, taken in turn so that a change of the machine's load meets them all."""
    runs = [[] for _ in folders]
    for turn in range(args.repeat):
        for at in list(range(len(folders)))[::-1 if turn % 2 else 1]:
            runs[at].append(measure(commands[at], folders[at], args.repeated))
    return runs


def compilations(compiler, programs, folder, args):
    """The commands that compile the library, then the programs, by name."""
    options = [compiler, '--edition=2024', f'-Copt-level={args.level}', '-Ccodegen-units=1',
               '-Coverflow-checks=no', '-Cdebug-assertions=no', '-Awarnings']
    (folder / 'rows.rs').write_text(rows(1024))
    commands = {'models': [*options, '--crate-type=lib', HERE / 'models.rs', '-o', 'libmodels.rlib']}
    for name in programs:
        source, flags = SOURCES.get(name, (f'{name}.rs', []))
        (folder / source).write_bytes((HERE / source).read_bytes())
        commands[name] = [*options, *args.linker.flags, *flags, '--extern', 'models=libmodels.rlib', source, '-o', name]
    return commands


def execute(case, folders, args):
    """The costs of a case for each compiler, whose runs alternate."""
    program, arguments = CASES[case]
    command = [f'./{program}', *arguments]
    counted = [[measure(command, folder, 'cachegrind')] if args.once else [] for folder in folders]
    runs = alternate([command] * len(folders), folders, args)
    if len({run['output'] for each in (*runs, *counted) for run in each}) != 1:
        raise SystemExit(f'{case}: the outputs differ: {[each[0]["output"] for each in runs]}')
    return [median(*each) for each in zip(runs, counted)]


def show(table, compilers, method):
    """Prints the costs of the first compiler and its ratios to the others."""
    names, titles, scales = METHODS[method]

    def cost(values, at, width):
        return f'{values[names[at]] / scales[at]:{width}.1f}' if names[at] in values else f'{"-":>{width}}'

    def ratio(values, other, name):
        return f'{values[name] / other[name]:6.2f}' if other.get(name) else f'{"-":>6}'

    print(f'{"":8} {"":18}', *(f'{title:>9}' for title in titles), f'{"spread":>7}', *(
        ' '.join([f'| {Path(path).name[:9]:>9}', *(f'{title:>6}' for title in titles)]) for path in compilers[1:]))
    for (kind, name), (first, *others) in table.items():
        columns = range(len(names))
        if kind == 'text':
            print(f'{kind:8} {name:18} {first["bytes"]:9}', ' ' * (10 * len(names) - 3), *(
                f'| {other["bytes"]:9} {ratio(first, other, "bytes")}{"":{7 * len(names) - 7}}' for other in others))
            continue
        print(f'{kind:8} {name:18}', *(cost(first, at, 9) for at in columns), f'{first["spread"]:7.2%}', *(
            ' '.join(['|', cost(other, 0, 9), *(ratio(first, other, name) for name in names)]) for other in others))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('compiler', nargs='+', help='urustc or rustc, with its libraries')
    parser.add_argument('--case', action='append', choices=list(CASES), help='default: every case')
    parser.add_argument('--level', default='3')
    parser.add_argument('--repeat', type=int, default=3)
    parser.add_argument('--measure', choices=list(METHODS),
                        help='default: perf, or cachegrind where that cannot count, or cpu without valgrind')
    parser.add_argument('--keep', type=Path, help='keep the programs in this empty folder')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    args = parser.parse_args()
    cases = args.case or list(CASES)
    programs = list(dict.fromkeys(CASES[case][0] for case in cases))
    args.measure = args.measure or usual_method()
    args.compiler = [str(Path(path).resolve()) if '/' in path else path for path in args.compiler]
    args.linker = rust_linker.for_compilers(args.compiler)
    # Cachegrind's count of a command never varies, and its CPU time is not the command's.
    args.once = args.measure == 'cachegrind'
    args.repeated = 'cpu' if args.once else args.measure
    limits()
    with tempfile.TemporaryDirectory(prefix='rust-codegen-') as scratch:
        folders = [(args.keep or Path(scratch)).resolve() / str(at) for at in range(len(args.compiler))]
        for folder in folders:
            folder.mkdir(parents=True)
        compiled = [compilations(path, programs, folder, args) for path, folder in zip(args.compiler, folders)]
        # Cachegrind misses some of rustc's processes and takes minutes for the others, so compilations are timed only.
        table = {('compile', name): list(map(median, alternate([each[name] for each in compiled], folders, args)))
                 for name in compiled[0]}
        table |= {('text', name): [{'bytes': text_size(folder / name), 'spread': 0.0} for folder in folders]
                  for name in programs}
        table |= {('run', case): execute(case, folders, args) for case in cases}
    if args.json:
        args.json.write_text(json.dumps({
            'level': args.level, 'measure': args.measure, 'compilers': args.compiler, 'linker': args.linker.identity,
            'rows': [{'kind': kind, 'name': name, 'values': values} for (kind, name), values in table.items()],
        }, indent=1) + '\n')
    show(table, args.compiler, args.measure)


if __name__ == '__main__':
    main()
