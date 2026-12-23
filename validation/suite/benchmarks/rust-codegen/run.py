#!/usr/bin/env python3
"""Compare the code and the compile cost of Rust compilers on the programs of this folder.

The first compiler is measured against each of the others, for example a new urustc against
an old one and rustc. Every program must print what the last compiler's prints. The table
gives user-mode instructions and cycles in millions, or bytes of text. A ratio above 1 means
that the first compiler costs more. Its spread compares its own runs.
"""
import argparse
import json
from pathlib import Path
import re
import resource
import statistics
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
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


def measure(command, folder):
    """The instructions, cycles and output of a command that must succeed."""
    counts = folder / 'counts'
    run = subprocess.run(['perf', 'stat', '-x,', '-e', 'instructions:u,cycles:u', '-o', counts, '--', *command],
                         cwd=folder, capture_output=True, text=True, timeout=600, preexec_fn=limits)
    found = {name: int(count) for count, name in
             re.findall(r'^(\d+),,(instructions|cycles)', counts.read_text(), re.M)}
    if run.returncode or len(found) != 2:
        raise SystemExit(f'{" ".join(map(str, command))}\n{run.stderr[-2000:]}')
    return found['instructions'], found['cycles'], run.stdout


def text_size(program):
    lines = subprocess.run(['size', program], capture_output=True, text=True, check=True).stdout
    return int(lines.split('\n')[1].split()[0])


def build(compiler, level, programs, folder, repeat):
    """Compile the library, then the programs. Returns the median cost of each."""
    options = [compiler, '--edition=2024', f'-Copt-level={level}', '-Ccodegen-units=1',
               '-Coverflow-checks=no', '-Cdebug-assertions=no', '-Awarnings']
    (folder / 'rows.rs').write_text(rows(1024))
    commands = {'models': [*options, '--crate-type=lib', HERE / 'models.rs', '-o', 'libmodels.rlib']}
    for name in programs:
        source, flags = SOURCES.get(name, (f'{name}.rs', []))
        (folder / source).write_bytes((HERE / source).read_bytes())
        commands[name] = [*options, *flags, '--extern', 'models=libmodels.rlib', source, '-o', name]
    costs = {}
    for name, command in commands.items():
        runs = [measure(command, folder) for _ in range(repeat)]
        costs[name] = [statistics.median(run[at] for run in runs) for at in (0, 1)]
    return costs


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('compiler', nargs='+', help='urustc or rustc, with its libraries')
    parser.add_argument('--case', action='append', choices=list(CASES), help='default: every case')
    parser.add_argument('--level', default='3')
    parser.add_argument('--repeat', type=int, default=3)
    parser.add_argument('--keep', type=Path, help='keep the programs in this empty folder')
    parser.add_argument('--json', type=Path, help='write the measurements to this file')
    args = parser.parse_args()
    cases = args.case or list(CASES)
    programs = list(dict.fromkeys(CASES[case][0] for case in cases))
    compilers = range(len(args.compiler))
    with tempfile.TemporaryDirectory(prefix='rust-codegen-') as scratch:
        folders = [(args.keep or Path(scratch)).resolve() / str(at) for at in compilers]
        for folder in folders:
            folder.mkdir(parents=True)
        compiled = [build(path, args.level, programs, folder, args.repeat)
                    for path, folder in zip(args.compiler, folders)]
        table = {('compile', name): [compiled[at][name] + [0.0] for at in compilers] for name in compiled[0]}
        table |= {('text', name): [[text_size(folder / name), 0, 0.0] for folder in folders] for name in programs}
        for case in cases:
            program, arguments = CASES[case]
            command = [f'./{program}', *map(str, arguments)]
            runs = [[] for _ in compilers]
            for turn in range(args.repeat):
                for at in list(compilers)[::-1 if turn % 2 else 1]:
                    runs[at].append(measure(command, folders[at]))
            if len({run[2] for each in runs for run in each}) != 1:
                raise SystemExit(f'{case}: the outputs differ: {[each[0][2] for each in runs]}')
            row = []
            for each in runs:
                counts = [run[0] for run in each]
                spread = (max(counts) - min(counts)) / min(counts)
                row.append([statistics.median(counts), statistics.median(run[1] for run in each), spread])
            table['run', case] = row
    if args.json:
        args.json.write_text(json.dumps({
            'level': args.level, 'compilers': args.compiler,
            'rows': [{'kind': kind, 'name': name, 'values': values} for (kind, name), values in table.items()],
        }, indent=1) + '\n')
    print(f'{"":8} {"":18} {"instr":>9} {"cycles":>8} {"spread":>7}',
          *(f'| {Path(path).name[:9]:>9} {"instr":>6} {"cycles":>6}' for path in args.compiler[1:]))
    for (kind, name), values in table.items():
        unit = 1 if kind == 'text' else 1e6
        (count, cycles, spread), others = values[0], values[1:]
        print(f'{kind:8} {name:18} {count / unit:9.1f} {cycles / unit:8.1f} {spread:7.2%}',
              *(f'| {value[0] / unit:9.1f} {count / value[0]:6.2f} {cycles / value[1] if value[1] else 0:6.2f}'
                for value in others))


if __name__ == '__main__':
    main()
