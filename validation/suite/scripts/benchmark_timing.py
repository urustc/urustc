"""Paired timing and immutable compiler rebuilds for public benchmarks."""
import hashlib
import json
import math
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import tempfile

# What precedes the counts file and the command that `perf` counts.
PERF = ('perf', 'stat', '-x,', '-e', 'instructions:u,cycles:u,task-clock', '-o')


def sha(path):
    digest = hashlib.sha256()
    with Path(path).open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def hardware_counts(path):
    """The user-mode instructions and cycles, and the CPU seconds without those of `perf`, in a file that it wrote."""
    text = Path(path).read_text()
    counts = {name: int(count) for count, name in re.findall(r'^(\d+),,(instructions|cycles)', text, re.M)}
    return counts | {'cpu': float(clock) / 1000 for clock in re.findall(r'^([\d.]+),msec,task-clock', text, re.M)}


def has_counters():
    """Whether `perf` counts here. Virtual machines often have no hardware counters."""
    with tempfile.NamedTemporaryFile() as counts:
        try:
            run = subprocess.run([*PERF, counts.name, '--', 'true'], capture_output=True)
        except OSError:
            return False
        return run.returncode == 0 and len(hardware_counts(counts.name)) == 3


def observations(run, reference, candidate, blocks, phase='AB', orders=('ABBA', 'BAAB')):
    rows = []
    for block in range(blocks):
        order = orders[block % 2]
        for position, side in enumerate(order):
            label = reference if side == 'A' else candidate
            row = run(label, phase, block, position)
            if not math.isfinite(row['cpu']) or row['cpu'] < 0:
                raise ValueError('invalid CPU time')
            rows.append(dict(row, label=label, side=side, phase=phase,
                             block=block, position=position))
    return rows


def summarize(rows):
    """Use neighboring block means, never a ratio of independent minima."""
    pairs = []
    for block in sorted({row['block'] for row in rows}):
        group = [row for row in rows if row['block'] == block]
        reference = statistics.mean(row['cpu'] for row in group if row['side'] == 'A')
        candidate = statistics.mean(row['cpu'] for row in group if row['side'] == 'B')
        pairs.append(dict(reference_cpu=reference, candidate_cpu=candidate,
                          ratio=candidate / reference if reference > 0 else None))
    if not pairs:
        raise ValueError('no paired observations')
    ratios = [pair['ratio'] for pair in pairs]
    return dict(ratio=statistics.median(ratios) if all(r is not None for r in ratios) else None,
                reference_cpu=statistics.median(p['reference_cpu'] for p in pairs),
                candidate_cpu=statistics.median(p['candidate_cpu'] for p in pairs),
                blocks=pairs)


def retain(path, row):
    """Keep each observation even if a later check or measurement fails."""
    with Path(path).open('a') as stream:
        stream.write(json.dumps(row, sort_keys=True) + '\n')


class Rebuild:
    """Recompile identical PA35 inputs with two fixed compiler binaries."""
    def __init__(self, root, directory, jobs, seed, self_built, measure, host='g++'):
        self.host = host
        self.root, self.directory = Path(root), Path(directory)
        self.jobs, self.measure = jobs, measure
        self.binaries = {label: self.install(label, source)
                         for label, source in [('seed', seed), ('self', self_built)]}
        self.hashes = {label: sha(path) for label, path in self.binaries.items()}
        self.build = self.directory / 'pa35'
        self.expected = None
        self.objects = None
        self.samples = []

    def install(self, label, source):
        """Copy a compiler to where it stays unchanged for every rebuild."""
        target = self.directory / label
        shutil.copy2(source, target)
        target.chmod(0o555)
        return target

    def intermediate(self):
        """The folder that a rebuild starts without."""
        return self.build / 'selfhost'

    def command(self, compiler):
        return ['make', '-C', 'pa35', f'-j{self.jobs}', 'cppgm-self',
                f'CXX={compiler}', f'CPPGM_HOST_CXX={self.host}',
                f'INCEPTION_OBJ_ROOT_BASE={self.build}',
                'INCEPTION_COMPILER_FLAVOR=selfhost',
                f'INCEPTION_BUILD_JOBS={self.jobs}',
                f'INCEPTION_OBJECT_BUILD_JOBS={self.jobs}',
                'INCEPTION_BUILD_MISSING_FIRST=0', 'INCEPTION_COMPARE_OBJECTS=0']

    def outputs(self):
        """The digests of the compiler that a rebuild made and of its objects."""
        objects = self.intermediate()
        return (sha(self.build / 'bin/selfhost/cppgm-self'),
                {str(p.relative_to(objects)): sha(p) for p in objects.rglob('*.o')})

    def run(self, label, phase, block, position):
        # This is a private, newly created measurement directory. Preserve its
        # generated host config and use identical paths/flags on every side.
        objects = self.intermediate()
        if objects.exists():
            shutil.rmtree(objects)
        command = self.command(self.binaries[label])
        log = self.directory / f'{len(self.samples):03}-{phase}-{label}.log'
        with log.open('wb') as output:
            result = self.measure(command, self.root, 900, log.with_suffix('.stderr'),
                                  stdout=output)
        row = dict(result, command=command, label=label, phase=phase,
                   block=block, position=position)
        self.samples.append(row)
        retain(self.directory / 'observations.jsonl', row)
        if result['timed_out'] or result['code']:
            raise RuntimeError(f'paired rebuild failed: {log}')
        digest, produced = self.outputs()
        row.update(output_sha256=digest, object_sha256=produced)
        retain(self.directory / 'outputs.jsonl', row)
        if not produced:
            raise RuntimeError('paired rebuild produced no compiler objects')
        if self.expected is not None and (digest != self.expected or produced != self.objects):
            raise RuntimeError('paired rebuild changed compiler output')
        self.expected, self.objects = digest, produced
        if self.hashes != {label: sha(path) for label, path in self.binaries.items()}:
            raise RuntimeError('a measured compiler binary changed')
        # Retain hashes and receipts, without archiving repeated object trees.
        shutil.rmtree(objects)
        return row
