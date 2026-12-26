"""The texts of the Rust benchmark reports: a section of Markdown lines for each suite."""
import public_benchmarks as public
import rustc_perf

SPEEDS = {'compile-O0': 'Compiling at `-O0`', 'compile-O3': 'Compiling at `-O3`',
          'runtime-O0': 'Generated code at `-O0`', 'runtime': 'Generated code at `-O3`'}
# The cases that end within milliseconds, whose time is that of starting a process.
STARTUP = ('minimal', 'table')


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


def self_build(document):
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


def codegen(document):
    lines = ['Each compiler builds the programs of '
             '[benchmarks/rust-codegen](https://github.com/urustc/urustc/tree/main/validation/suite/benchmarks/'
             'rust-codegen), which must print the same. Times are medians of alternating runs, and speeds are their '
             'geometric means. Compilation includes all seven builds and their links. Only the runtime mean omits '
             f'{" and ".join(f"`{name}`" for name in STARTUP)}, which end within milliseconds. '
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


COUNTS = {'instructions': ('M instr', 1e6, 0), 'cpu': ('CPU s', 1, 2), 'seconds': ('s', 1, 2), 'memory': ('MB', 1e6, 0),
          'code': ('KB', 1e3, 0)}
SOURCES = ('The sources are those of [rustc-perf](https://github.com/rust-lang/rustc-perf/tree/{commit}/collector) at '
           '`{short}`, the benchmarks that the Rust project measures its compiler with. ')


def pinned():
    commit = rustc_perf.manifest()['source']['commit']
    return SOURCES.format(commit=commit, short=commit[:9])


def pair(first, other, cost, titled=False):
    """The cells of urustc's cost, of rustc's and of their ratio, or their titles."""
    title, scale, digits = COUNTS[cost]
    if titled:
        return [f'urustc ({title})', f'rustc ({title})', 'Ratio ↓']
    return [f'{first / scale:,.{digits}f}', f'{other / scale:,.{digits}f}', f'{first / other:.2f}' if other else '-']


def failures(rows, subject):
    """What urustc does not build, or what does not behave like rustc's program, with the reasons."""
    found = {}
    for row in rows:
        if row['status'] != 'ok':
            found.setdefault((row['name'], tuple(row['errors'])), []).append(f'`-O{row["level"]}`')
    if not found:
        return []
    lines = [f'## {subject} that fail', '',
             'The speeds leave them out. They stay in the suite until they work. A compiler stops at its first errors, '
             'so others may follow these.', '']
    for (name, errors), levels in found.items():
        lines += [f'* **{name}** at {" and ".join(levels)}', *(f'  * `{error.replace("`", "")}`' for error in errors)]
    return [*lines, '']


def crates(document):
    measured = ['cpu', *(['instructions'] if document['metadata']['measure'] == 'instructions' else [])]
    rows = document.get('crates', [])
    lines = [pinned() + 'Both compilers build each crate cold, in Cargo’s release profile with one codegen unit and no '
             'debug information. Then they take turns at compiling the crate alone, one process at a time. A speed is '
             'the geometric mean over the crates that both build.', '']
    for level in dict.fromkeys(row['level'] for row in rows):
        table_rows, dependencies = [], []
        for row in rows:
            if row['level'] != level:
                continue
            if row['status'] == 'ok':
                cells = [cell for cost in measured
                         for cell in pair(row[cost]['candidate_cpu'], row[cost]['reference_cpu'], cost)]
                cells += [f'{row["memory"][label] / 1e6:,.0f}' for label in ('urustc', 'rustc')]
                table_rows.append([row['name'], *cells])
            else:
                table_rows.append([row['name'], 'fails', *['-'] * (3 * len(measured) + 1)])
            if row['dependencies']['units']:
                both = [row['dependencies'][label] for label in ('urustc', 'rustc')]
                dependencies.append([row['name'], row['dependencies']['units'],
                                     *(cell for cost in measured for cell in pair(*(each[cost] for each in both), cost)),
                                     *(f'{row["elapsed"][label]:.1f}' for label in ('urustc', 'rustc'))])
        titles = [title for cost in measured for title in pair(0, 0, cost, titled=True)]
        lines += [f'## Crates at `-O{level}`', '', *table(['Crate', *titles, 'urustc (MB)', 'rustc (MB)'], table_rows),
                  f'## Their dependencies at `-O{level}`', '',
                  'The units that both compilers built, one measurement of each in the parallel cold build. The elapsed '
                  'seconds are those of the whole build. Where the crate fails, urustc’s ends early.', '',
                  *table(['Crate', 'Units', *titles, 'urustc (elapsed s)', 'rustc (elapsed s)'], dependencies)]
    return lines[:2] + failures(rows, 'Crates') + lines[2:]


def compilation(rows):
    """What compiling each program costs, for the levels where that was measured."""
    lines = []
    for level in dict.fromkeys(row['level'] for row in rows):
        cells, apart = [], []
        for row in rows:
            if row['level'] != level:
                continue
            if 'units' not in row:
                cells.append([row['name'], 'fails', *['-'] * 5])
                continue
            costs = [row['compile'][label] for label in ('urustc', 'rustc')]
            cells.append([row['name'], row['units'], *pair(*costs, 'cpu'),
                          *(f'{row["elapsed"][label]:.1f}' for label in ('urustc', 'rustc'))])
            apart += [f'`{unit}` of {row["name"]}' for unit in row.get('apart', [])]
        lines += [f'## Compiling at `-O{level}`', '',
                  'One parallel build of each program by each compiler, with all its dependencies and the linker. The CPU '
                  'time is that of the units that both compiled, the elapsed time that of the whole build.', '',
                  *table(['Program', 'Units', *pair(0, 0, 'cpu', titled=True), 'urustc (elapsed s)',
                          'rustc (elapsed s)'], cells)]
        if apart:
            lines += [f'Compiled by one of them only: {", ".join(apart)}.', '']
    return lines


def runtime(document):
    rows = document.get('programs', [])
    ran = [row for row in rows if row.get('benchmarks')]
    counted = all('instructions' in each[label] for row in ran
                  for each in row['benchmarks'].values() for label in ('urustc', 'rustc'))
    verified_total = sum(
        1 for row in ran
        for each in row['benchmarks'].values()
        if each.get('verified', each.get('rustc', {}).get('checksum', '-') != '-')
    )
    unverified_total = sum(
        1 for row in ran
        for each in row['benchmarks'].values()
        if not each.get('verified', each.get('rustc', {}).get('checksum', '-') != '-')
    )
    lines = [pinned() + 'Both compilers build the runtime benchmarks in Cargo’s release profile with one codegen unit, '
             'over a small driver of this repository. Each process prepares its input and then measures the benchmark '
             'alone. The processes of the two compilers alternate, and the costs are medians. Owned text, byte and '
             'numeric results are checksummed safely and must match; opaque or borrowed results are explicitly marked '
             f'unverified ({verified_total} verified, {unverified_total} unverified). A speed is the geometric mean '
             'over the programs, in which each program counts once.', '', *failures(rows, 'Programs')]
    if host := document['metadata'].get('host'):
        lines += [f'The programs are WebAssembly modules, and {host} runs them. A module sees no CPU clock, so the costs '
                  'of running are the time that passes. The time in which the host compiles the module is not in them.', '']
    # Results up to v0.16.2 do not say how many units a build has.
    if any('units' in row for row in rows):
        lines += compilation(rows)
    for level in dict.fromkeys(row['level'] for row in rows):
        found = [row for row in rows if row['level'] == level and row.get('benchmarks')]
        if not found:
            continue
        titles = ['urustc (CPU ms)', 'rustc (CPU ms)', 'Ratio ↓',
                  *(pair(0, 0, 'instructions', titled=True) if counted else []), 'Output check']
        cells = []
        for row in found:
            for name, each in row['benchmarks'].items():
                both = [each[label] for label in ('urustc', 'rustc')]
                times = [value['cpu'] * 1e3 for value in both]
                verified = each.get('verified', each.get('rustc', {}).get('checksum', '-') != '-')
                cells.append([f'{row["name"]}: {name}', *(f'{time:,.2f}' for time in times), f'{times[0] / times[1]:.2f}',
                              *(pair(*(value['instructions'] for value in both), 'instructions') if counted else []),
                              'verified' if verified else 'unverified'])
        lines += [f'## Programs at `-O{level}`', '',
                  *table(['Program', 'Speed ↑', 'Verified', 'Unverified'], [
                      [row['name'], public.speed_text(row['mean']),
                       row.get('verified', sum(1 for e in row['benchmarks'].values()
                                               if e.get('verified', e.get('rustc', {}).get('checksum', '-') != '-'))),
                       row.get('unverified', sum(1 for e in row['benchmarks'].values()
                                                 if not e.get('verified', e.get('rustc', {}).get('checksum', '-') != '-')))]
                      for row in found]),
                  f'## Benchmarks at `-O{level}`', '', *table(['Benchmark', *titles], cells)]
    return lines


def standard_library(document):
    found = document.get('library')
    if not found:
        return []
    costs = ['cpu', 'seconds', *(['instructions'] if document['metadata']['measure'] == 'instructions' else []), 'memory',
             'code']
    rows = [[name, *(cell for cost in costs for cell in pair(each['urustc'][cost], each['rustc'][cost], cost))]
            for name, each in [*found['crates'].items(), ('**All**', found['total'])]]
    apart = [f'`{name}` ({label}, {costs["cpu"]:.2f} CPU s)' for label, each in found['apart'].items()
             for name, costs in each.items()]
    return ['Both compilers build the crates of `std` and `test` from the `rust-src` component, with the same features, '
            'at `-O3`, with one codegen unit and no debug information. rustc does that through Cargo’s `-Z build-std` '
            'and `RUSTC_BOOTSTRAP=1`, urustc as when it installs its library. They take turns at the whole library, one '
            'process at a time, and repeated builds by urustc must be identical. urustc always optimizes the library, '
            'so `-O0` is not measured.', '', '## Crates', '',
            *table(['Crate', *(title for cost in costs for title in pair(0, 0, cost, titled=True))], rows),
            'The last columns are the machine code and read-only data in the compiled library. urustc also compiles the '
            'functions marked `#[inline]` there, which rustc leaves to the programs that call them.', '',
            f'Not compared, because they are not in both libraries or urustc has its own source: {", ".join(apart)}.', '']
