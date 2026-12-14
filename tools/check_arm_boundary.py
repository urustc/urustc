#!/usr/bin/env python3
"""Prove that one PA39 source fixture can cross the proposed LowIR boundary."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from arm_cases import TESTS


def replay(bins, work):
    fixture = TESTS / 'memory/500-baseline-atomics.t'
    expected, = json.loads(fixture.with_suffix('.arm-expect').read_text())['commands']
    shutil.copyfile(fixture, work / 'atomics.cpp')

    def compile_with(tool, *args):
        subprocess.run([bins / tool, '--target=aarch64-linux-gnu', *args], cwd=work, check=True)

    # Capture before optimization. Apply each requested level just once.
    compile_with('cppgm', '-O0', '-S', '-emit-lowir', 'atomics.cpp', '-o', 'atomics.lowir')
    for level in ('-O0', '-O1', '-O2', '-O3'):
        for source, output in [('atomics.cpp', 'direct.o'), ('atomics.lowir', 'replay.o')]:
            compile_with('cppgm', level, '-c', source, '-o', output)
        if (work / 'direct.o').read_bytes() != (work / 'replay.o').read_bytes():
            raise ValueError(f'{level} object changed across the LowIR boundary')
        compile_with('lowir2native', level, 'atomics.lowir', '-o', 'guest')
        run = subprocess.run(['qemu-aarch64', '-cpu', 'cortex-a53', './guest'], cwd=work,
                             stdout=subprocess.PIPE, timeout=30)
        if (run.returncode, run.stdout) != (expected['exit'], expected['stdout'].encode()):
            raise ValueError(f'{level} guest disagrees with {fixture.name}: {run}')
        print(f'{fixture.name} {level} identical objects, guest exit {run.returncode}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bin_dir', type=Path)
    with TemporaryDirectory() as directory:
        replay(parser.parse_args().bin_dir.resolve(), Path(directory))
