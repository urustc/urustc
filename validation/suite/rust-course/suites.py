"""Run the checks of whole libraries, programs, build scripts and macros."""
from collections import namedtuple
import json
import os
from pathlib import Path
import re
import tempfile

from bootstrap import self_hosting
from cargo_suite import cargo
from cross import cross
from graphs import UPSTREAM, Graph, lesson_folder
from installed import (Failure, clean_environment, compile_program, execute, hosted, install,
                       installed_files, pinned_rustc, run_program, rust_library, shown,
                       work_folder)
from native import expect, link, run
from reuse_suite import incremental

# The compiler, the urustc stage tools or None, the lesson's folder, a scratch folder, and how
# many checks run at once.
Lesson = namedtuple('Lesson', 'compiler tools group root jobs')

# The last library that each strategy of a consumer suite needs.
LAST = {'standalone-core': 'compiler_builtins', 'whole-graph-alloc': 'alloc'}
CLIENT = ('--edition=2024', '--cap-lints=allow')


def consumer(graph, group, case, folder):
    """Compiles one program against the libraries, and runs it three times."""
    command = [graph.driver, *CLIENT, *graph.options({'dependencies': list(graph.libraries)}),
               group / case['path'], '-o', folder / 'main']
    if rejected := case.get('compile_rejection'):
        compile_program(command, folder, status=1, message=rejected)
        return
    compile_program(command, folder)
    run_program(folder / 'main', case, (group / case['stdout']).read_bytes(), repeats=3)


def reproduced(driver, last):
    """Builds the libraries again, and requires the same bytes."""
    with tempfile.TemporaryDirectory(dir=work_folder()) as temp:
        again = installed_files(install(driver, last, Path(temp)))
    first = installed_files(driver)
    different = sorted(name for name in first.keys() | again.keys()
                       if first.get(name) != again.get(name))
    if different:
        raise Failure(f"a second build differs in {', '.join(different)}")


def lint_case(driver, group, manifest, case):
    """A standalone provider under `--emit-types`."""
    options = ['--cfg', case['cfg']] if 'cfg' in case else []
    compile_program(
        [driver, '--emit-types', '--edition=2024', *options, '--source-core', 'lint_case@lintcase',
         '--crate-name', 'lint_case', '--crate-disambiguator', 'lintcase',
         group / Path(manifest).parent / case['path']],
        group, status=case['status'], message=case.get('diagnostic'))


def consumers(lesson):
    """The checks of original libraries and the programs that use them."""
    compiler, _, group, root, _ = lesson
    suite = json.loads((group / 'tests/suite.json').read_bytes())
    for part in suite.get('groups', [suite]):
        last = LAST.get(part['strategy'])
        driver = install(compiler, last)
        declared = {'libraries': UPSTREAM.get(part.get('unit'), {})}
        folder = Path(tempfile.mkdtemp(dir=root))
        graph = Graph(driver, group, declared, folder)
        for case in json.loads((group / part['outcomes']).read_bytes())['cases']:
            yield case['path'], lambda work, graph=graph, case=case: consumer(graph, group, case, work)
        if 'reproducibility_case' in part and not declared['libraries']:
            yield 'reproducibility', lambda work, driver=driver, last=last: reproduced(driver, last)
    if manifest := suite.get('lint_manifest'):
        for case in json.loads((group / manifest).read_bytes())['cases']:
            name = f"{Path(manifest).parent / case['path']} {case.get('cfg', '')}".strip()
            yield name, lambda work, case=case: lint_case(compiler, group, manifest, case)


def check_script(graph, group, script):
    """Compares a build script's run with the one the pinned rustc built."""
    found = graph.run_script(script['name'])
    if script['status'] == 'failure':
        if not found['status']:
            raise Failure('the script succeeded')
    elif found['status'] != script['status']:
        raise Failure(f"the script exited {found['status']}: {found['stderr'][:300]}")
    for text in script.get('stderr_contains', ()):
        if text not in found['stderr']:
            raise Failure(f"standard error lacks {text!r}: {found['stderr'][:300]}")
    expected = json.loads((group / 'tests/oracles/scripts' / f"{script['name']}.json").read_bytes())
    if found['stdout'] != expected['stdout']:
        raise Failure(f"the directives differ: {found['stdout']!r}")
    if found['files'] != expected['files']:
        raise Failure(f"the generated files differ: {sorted(found['files'])}")
    probes = [[probe['arguments'], probe['status']] for probe in expected['probes']]
    asked = [[[word.replace(found['out_dir'], '$OUT_DIR') for word in words], status]
             for words, _, status in found['probes']]
    if asked != probes:
        raise Failure(f'the compiler probes differ: {asked}, expected {probes}')


ESCAPES = {'n': '\n', 'r': '\r', 't': '\t', '0': '\0', '\\': '\\', '"': '"', "'": "'"}
CONSTANT = re.compile(r'^item \d+ "([^"]+)" .* const \d+ (\d+)$', re.M)
STRING = re.compile(r'value (\d+) string \d+ \d+ \d+ "((?:[^"\\]|\\.)*)"')


def constants(view):
    """The string constants of an expansion view, by name."""
    unescaped = re.compile(r'\\(?:u\{([0-9a-f]+)\}|x([0-9a-f]{2})|(.))')
    nodes, strings, found = {}, {}, {}
    for line in view.split('\nend-file ')[0].splitlines():
        if match := re.match(r'node (\d+) \d+ \d+ literal (\d+)$', line):
            nodes[match[1]] = match[2]
        elif match := STRING.match(line):
            strings[match[1]] = unescaped.sub(
                lambda e: ESCAPES[e[3]] if e[3] else chr(int(e[1] or e[2], 16)), match[2])
        elif match := CONSTANT.match(line):
            found[match[1]] = match[2]
    return {name: strings.get(nodes.get(node)) for name, node in found.items()}


def expansion(graph, group, case, folder):
    """Reads the constants that a crate's macros made, or their failure."""
    options = []
    for name in case['macros']:
        library = graph.macro(name)
        options += ['--proc-macro-extern', f'{name}={library}']
        if replaced := case.get('host', {}).get(name):
            host = folder / 'missing' if replaced == 'missing' else graph.macro(replaced)
            options += ['--proc-macro-host', f'{name}={host}']
    if 'timeout' in case:
        options += ['--proc-macro-timeout', str(case['timeout'])]
    # The path is what a macro sees of its input's file.
    result = execute([graph.driver, case.get('mode', '--emit-expanded-crate'), '--edition=2024',
                      *options, f"tests/expansion/{case['name']}.rs"],
                     group, clean_environment(**case.get('env', {})))
    if result.returncode != case['status']:
        raise Failure(f"exited {result.returncode}, expected {case['status']}: {shown(result.stderr)}")
    for text in case.get('stderr_contains', ()):
        if text.encode() not in result.stderr:
            raise Failure(f'the diagnostics lack {text!r}: {shown(result.stderr)}')
    if case['status'] == 0:
        found = constants(result.stdout.decode())
        names = case.get('constants', ['OUT'])
        text = ''.join(f'{found.get(name)}\n' for name in names) if 'constants' in case else found.get('OUT')
        expected = (group / 'tests/oracles/expansion' / f"{case['name']}.out").read_text()
        if text != expected:
            raise Failure(f'the expansion is {text!r}, expected {expected!r}')


def native(graph, group, case, folder):
    """Runs a program that uses the graph's libraries and macros."""
    command = [graph.driver, *CLIENT, *graph.options(case),
               group / 'tests/native' / f"{case['name']}.rs", '-o', folder / 'main']
    if message := case.get('compile_stderr'):
        compile_program(command, folder, status=1, message=message)
        return
    compile_program(command, folder)
    expected = (group / 'tests/oracles/native' / f"{case['name']}.stdout").read_bytes()
    run_program(folder / 'main', case, expected)


def identity(graph, name, folder):
    """The same inputs make the same host, and other options another one."""
    root = graph.group / graph.macros[name]['package'] / 'src/lib.rs'
    build = [graph.driver, '--crate-name', name, '--crate-type=proc-macro', '--edition=2021', root,
             '-o']
    env, hosts = clean_environment(RUSTC_BOOTSTRAP='1'), []
    for file, options in (('a.so', []), ('b.so', []), ('c.so', ['-Cmetadata=other'])):
        compile_program([*build, folder / file, *options], folder, env)
        hosts.append((folder / file).read_bytes())
    if hosts[0] != hosts[1]:
        raise Failure('the same inputs made different hosts')
    if hosts[0] == hosts[2]:
        raise Failure('other options made the same host')


def user_time(command):
    """The processor seconds of a command and the processes it waited for."""
    child = os.posix_spawn(command[0], [os.fspath(word) for word in command], clean_environment(),
                           file_actions=[(os.POSIX_SPAWN_OPEN, 1, '/dev/null', os.O_WRONLY, 0)])
    _, status, usage = os.wait4(child, 0)
    if status:
        raise Failure(f'the compiler exited {os.waitstatus_to_exitcode(status)}')
    return usage.ru_utime


def scaling(graph, rule, folder):
    """The cost of a macro's input grows with its length."""
    library, costs = graph.macro(rule['macro']), []
    for count in (0, *rule['tokens']):
        path = folder / f'{count}.rs'
        path.write_text(f"const OUT: &str = {rule['macro']}::echo!({'1 + ' * (count // 2)}1);\n")
        command = [graph.driver, '--emit-expanded-crate', '--edition=2024',
                   '--proc-macro-extern', f"{rule['macro']}={library}", path]
        costs.append(min(user_time(command) for _ in range(5)))
    empty, *_, middle, last = costs
    ratio = (last - empty) / max(middle - empty, 0.001) * rule['tokens'][-2] / rule['tokens'][-1]
    if ratio > rule['max_ratio']:
        raise Failure(f'a token costs {ratio:.1f} times as much in the largest input')


def host_tools(lesson):
    """The checks of build scripts, macro crates, expansions and programs."""
    compiler, _, group, root, _ = lesson
    suite = json.loads((group / 'tests/suite.json').read_bytes())
    declared = json.loads((group / suite['outcomes']).read_bytes())
    driver = install(compiler)
    folder = Path(tempfile.mkdtemp(dir=root))
    graph = Graph(driver, group, declared, folder)
    for script in declared['scripts']:
        yield f"scripts/{script['name']}", lambda work, script=script: check_script(graph, group, script)
    for macro in declared['macros']:
        yield f"macros/{macro['name']}", lambda work, macro=macro: graph.macro(macro['name'])
    for case in declared['expansions']:
        yield (f"tests/expansion/{case['name']}.rs",
               lambda work, case=case: expansion(graph, group, case, work))
    for case in declared['programs']:
        yield (f"tests/native/{case['name']}.rs",
               lambda work, case=case: native(graph, group, case, work))
    if rule := declared.get('scaling'):
        yield 'identity', lambda work: identity(graph, rule['macro'], work)
        yield 'scaling', lambda work: scaling(graph, rule, work)


def programs(lesson):
    """The programs over the original standard library."""
    paths = sorted(lesson.group.glob('tests/hosted-*.json'))
    driver = install(lesson.compiler) if paths else None
    for path in paths:
        yield str(path.relative_to(lesson.group)), lambda work, path=path: hosted(driver, path, work)


def regressions(lesson):
    """The programs over std that earlier lessons declare."""
    driver = install(lesson.compiler)
    listed = json.loads((lesson.group / 'hosted/regressions.json').read_bytes())['fixtures']
    for name in listed:
        origin, _, rest = name.partition('/')
        path = lesson_folder(lesson.group, origin) / rest
        yield (str(path.relative_to(lesson.group.parent)),
               lambda work, path=path: hosted(driver, path, work))


def generated_crate(lesson, folder):
    """Builds a library from a build script's output and its consumer, both as LowIR."""
    source = lesson.group / 'tests/build-driver'
    script, out = folder / 'build', folder / 'out'
    out.mkdir()
    # A compiler has no std of its own to run a script with yet.
    run([pinned_rustc(), '--edition=2024', source / 'gen_lib/build.rs', '-o', script], folder,
        clean_environment(), timeout=60)
    ran = run([script], source / 'gen_lib', {'OUT_DIR': str(out)})
    directives = [line.removeprefix('cargo::') for line in ran.stdout.decode().splitlines()]
    cfg = [line.partition('=')[2] for line in directives if line.startswith('rustc-cfg=')]
    env = dict(line.split('=', 2)[1:] for line in directives if line.startswith('rustc-env='))
    units = [folder / 'gen_lib.lowir', folder / 'consumer.lowir']
    metadata = folder / 'gen_lib.meta'
    run([lesson.compiler, '--emit-lowir', '--edition=2021', '--crate-type=lib', '--crate-name',
         'gen_lib', '--crate-disambiguator', 'gen_lib', *(word for c in cfg for word in ('--cfg', c)),
         '--metadata-output', metadata, '-o', units[0], source / 'gen_lib/src/lib.rs'], folder,
        clean_environment(OUT_DIR=str(out), **env))
    run([lesson.compiler, '--emit-lowir', '--edition=2024', '--extern', f'renamed_gen={metadata}',
         '-o', units[1], source / 'consumer/src/main.rs'], folder, clean_environment())
    expect(link(lesson.tools, units, [], folder, os.environ), [], 0, '', folder, {})
    return [path.read_bytes() for path in (metadata, *units)]


def crate_driver(lesson):
    """A library that a build script generates a part of, for a consumer of another edition."""
    def check(folder):
        # The library's text holds the name of its generated source.
        built = []
        for _ in range(2):
            place = folder / 'run'
            place.mkdir()
            built.append(generated_crate(lesson, place))
            place.rename(folder / f'run-{len(built)}')
        if built[0] != built[1]:
            raise Failure('a second build differs')
    yield 'tests/build-driver', check


def unwinding(lesson):
    """The panics that the original runtime raises, and the program or macro catches."""
    tests = lesson.group / 'tests/spec/native-unwind'
    suite = json.loads((tests / 'stdlib-unwind.json').read_bytes())
    driver = install(lesson.compiler)
    shared = [driver, '--edition=2024', '-Cpanic=unwind', '-Coverflow-checks=on']
    env = clean_environment(RUSTC_BOOTSTRAP='1')

    def scenarios(program, cases):
        for case in cases:
            status = 'abort' if case.get('signal') == 'SIGABRT' else case['status']
            run_program(program, case | {'args': [case['case']], 'status': status},
                        case['stdout'].encode())

    def workload(folder):
        compile_program([*shared, tests / suite['path'], '-o', folder / 'main'], folder, env)
        scenarios(folder / 'main', suite['cases'])

    def dependency(folder):
        library, program = (suite['dependency'][name] for name in ('library', 'program'))
        output = folder / f"lib{library['name']}.rlib"
        compile_program([*shared, '--crate-type=lib', '--crate-name', library['name'],
                         tests / library['path'], '-o', output], folder, env)
        compile_program([*shared, '--extern', f"{library['name']}={output}",
                         tests / program['path'], '-o', folder / 'main'], folder, env)
        scenarios(folder / 'main', suite['dependency']['cases'])

    def macro(folder):
        name, output = 'pa40_macro', folder / 'libpa40_macro.so'
        compile_program([driver, '--edition=2024', '--crate-type=proc-macro', '--crate-name', name,
                         tests / suite['macro']['source'], '-o', output], folder, env)
        result = compile_program([driver, '--emit-expanded-crate', '--edition=2024',
                                  '--proc-macro-extern', f'{name}={output}',
                                  tests / suite['macro']['consumer']], folder)
        found = constants(result.stdout.decode()).get('OUT')
        if found != suite['macro']['output']:
            raise Failure(f"the expansion is {found!r}, expected {suite['macro']['output']!r}")

    base = 'tests/spec/native-unwind'
    yield f"{base}/{suite['path']}", workload
    yield f"{base}/{suite['dependency']['program']['path']}", dependency
    yield f"{base}/{suite['macro']['consumer']}", macro


def capabilities(lesson):
    """The x86 operations that the compiler lacks are the ones its target profile lists."""
    tests = lesson.group / 'tests'

    def inventory(folder, name, source):
        # A report alone is no compilation: the compiler says so with its status.
        output = folder / 'inventory'
        compile_program(
            [lesson.compiler, '--emit-lowir', '--edition=2024', '--cap-lints=allow', '--crate-type=lib',
             '--crate-name', name, '--crate-disambiguator', 'inventory', '--source-core',
             f'{name}@inventory', '--source-profile', 'module-body-operations-v14',
             '--export-census', output, '--target-intrinsics', source],
            folder, clean_environment(RUSTC_BOOTSTRAP='1'), status=1)
        _, *rows, summary = output.read_text().splitlines()
        found = dict(row.split('\t')[::-1] for row in rows)
        missing = list(found.values()).count('unsupported')
        if summary != f'summary\tchecked\t{len(rows)}\tunsupported\t{missing}':
            raise Failure(f'the summary does not agree with the rows: {summary}')
        return found

    def selected(folder):
        case = json.loads((tests / 'target-intrinsic-census.json').read_bytes())
        found = inventory(folder, 'base', tests / case['source'])
        if found != case['expected']:
            raise Failure(f"the operations are {found}, expected {case['expected']}")

    def profile(folder):
        listed = json.loads((tests / 'target-capabilities.json').read_bytes())['unavailable']
        listed = {name for names in listed.values() for name in names}
        found = inventory(folder, 'core', rust_library() / 'core/src/lib.rs')
        missing = {name for name, status in found.items() if status == 'unsupported'}
        if missing != listed:
            raise Failure(f'not listed: {sorted(missing - listed)}; not missing: '
                          f'{sorted(listed - missing)}')

    yield 'tests/target-intrinsic-census.json', selected
    yield 'tests/target-capabilities.json', profile


# What a compiler without the original library declares of it, up to these items.
ASYNC_ROLES = (('source-enum-role-transport', b'#[lang="tuple_trait"]'),
               ('source-async-drop-transport', b'#[lang = "async_drop"]'))


def transport(lesson):
    """A client resumes and cancels a future whose body another crate has."""
    tests = lesson.group / 'tests/spec/source-borrowed-transport'
    bindings = lesson_folder(lesson.group, 'pa31') / 'tests/spec'

    def check(folder):
        outcome = json.loads((tests / 'outcomes.json').read_bytes())
        declared = [(bindings / name / 'provider.rs').read_bytes().partition(end)[0]
                    for name, end in ASYNC_ROLES]
        provider = folder / 'provider.rs'
        provider.write_bytes(b'#![feature(auto_traits,fundamental)]\n' + b''.join(declared)
                             + (tests / outcome['provider']).read_bytes())
        metadata, units = folder / 'base.meta', [folder / 'base.lowir', folder / 'client.lowir']
        shared = [lesson.compiler, '--emit-lowir', '--edition=2024', '--cap-lints=allow',
                  '--crate-type=lib', '--panic=abort']
        run([*shared, '--crate-name', 'base', '--crate-disambiguator', 'provider', '--source-core',
             'base@provider', '--source-profile', 'module-generated-bodies-v16', '--metadata-output',
             metadata, '-o', units[0], provider], folder, clean_environment())
        run([*shared, '--crate-name', 'client', '--crate-disambiguator', 'client', '--source-client',
             'base@provider', '--extern', f'base={metadata}', '-o', units[1],
             tests / outcome['consumer']], folder, clean_environment())
        program = link(lesson.tools, units, [tests / outcome['observer']], folder, os.environ)
        expect(program, [], 0, outcome['stdout'], folder, {})
    yield 'tests/spec/source-borrowed-transport', check


# The catalog's names of what a lesson has beside its manifest.
CHECKS = {
    'consumers': consumers,
    'host-tools': host_tools,
    'cargo': cargo,
    'incremental': incremental,
    'cross': cross,
    'regressions': regressions,
    'crate build driver': crate_driver,
    'native unwind': unwinding,
    'hosted editions': programs,
    'hosted execution': programs,
    'target capabilities': capabilities,
    'source transport': transport,
    'self-hosting': self_hosting,
}


def missing(name):
    """Fails for a check that this runner does not have."""
    def check(_):
        raise Failure('this runner does not have the check')
    return lambda lesson: [(name, check)]


def selected(row, rows):
    """The checks that `row`'s lesson runs. The programs over std need its lesson first."""
    names = [row['suite'], *(row.get('additional_checks') or ())]
    features = [r['feature'] for r in rows]
    # The lesson about another target runs its own programs for that target.
    if (features.index(row['feature']) >= features.index('rust-std-bootstrap')
            and row['suite'] != 'cross'):
        names.append('hosted execution')
    if row['suite'] == 'cargo':
        names.append('regressions')
    return [name for name in names if name]


def checks(lesson, names):
    """The checks of a lesson: the name of each and a function of a folder."""
    for run_checks in dict.fromkeys(CHECKS.get(name, missing(name)) for name in names):
        yield from run_checks(lesson)
