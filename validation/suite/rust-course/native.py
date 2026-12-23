"""Link the LowIR that a compiler wrote with host objects, and run it."""
from pathlib import Path
import signal
import subprocess


def run(command, cwd, env, data=b'', allow=(0,), timeout=30):
    result = subprocess.run(command, input=data, capture_output=True, timeout=timeout,
                            cwd=cwd, env=env)
    if result.returncode not in allow:
        raise ValueError(f'{Path(command[0]).name} exited {result.returncode}: '
                         f'{result.stderr[:220]!r}')
    return result


def tool(tools, name):
    return tools / name if tools else name


def link(tools, units, host, folder, env):
    """The program of LowIR files and of host sources in C or C++."""
    objects = []
    for i, unit in enumerate(units):
        objects.append(folder / f'module{i}.o')
        run([tool(tools, 'urc'), '-O0', '-c', unit, '-o', objects[-1]], folder, env, timeout=60)
    for i, path in enumerate(host):
        objects.append(folder / f'host{i}.o')
        standard = '-std=c++17' if path.suffix == '.cc' else '-std=c11'
        run(['cc', standard, '-O0', '-c', path, '-o', objects[-1]], folder, env)
    libs = ['-lstdc++'] if any(path.suffix == '.cc' for path in host) else []
    run(['cc', *objects, *libs, '-lm', '-o', folder / 'run'], folder, env)
    return folder / 'run'


def expect(program, args, status, stdout, folder, env):
    result = run([program, *args], folder, env, allow=(status,), timeout=10)
    if result.stderr or result.stdout != stdout.encode():
        raise ValueError(f'native output differs: {result.stdout[:100]!r}, {result.stderr[:100]!r}')


def observe(tools, group, native, program, units, folder, env):
    """Runs the LowIR `program` of a case, with the crates and host sources it uses."""
    source = folder / 'main.lowir'
    source.write_bytes(program)
    host = [native['driver']] if 'driver' in native else native.get('providers', [])
    linked = bool(units or host)
    if linked:
        exe = link(tools, [*units, source], [group / path for path in host], folder, env)
    else:
        exe = folder / 'run'
        run([tool(tools, 'lowir'), '-o', 'checked.lowir', source], folder, env, timeout=60)
        run([tool(tools, 'lowir2native'), '-O0', '-o', exe, 'checked.lowir'], folder, env, timeout=60)
    status = {'pass': 0, 'panic': -signal.SIGABRT if linked else 134}[native['outcome']]
    expect(exe, [], status, native.get('stdout', ''), folder, env)


def unwind(tools, group, case, program, folder, env):
    """Runs each scenario of a case whose C++ observer sees the order of cleanup."""
    source = folder / 'main.lowir'
    source.write_bytes(program)
    host = [group / path for path in case['auxiliary'] if path.endswith('.cc')]
    exe = link(tools, [source], host, folder, env)
    for scenario in case['unwind_execution']:
        status = -signal.Signals[scenario['signal']] if 'signal' in scenario else scenario['status']
        expect(exe, [scenario['case']], status, scenario['trace'], folder, env)
