"""Use urustc to build cppgm in the PA35 cold and paired rebuild benchmark."""
import argparse
import hashlib
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from validation import SOURCE, extract

sys.path.insert(0, str(SOURCE / 'scripts'))
import public_benchmarks as upstream


def rust_commands(commands, candidate):
    # GCC and Clang each write dev/cppgm in a separate comparison tree.
    # Only the first PA35 generation should use the external Rust compiler.
    for name, command in commands:
        if name == 'self':
            index = command.index('CXX=../dev/cppgm')
            command[index] = f'CXX={candidate}'
        yield name, command


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--work', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--jobs', type=int, required=True)
    parser.add_argument('--paired-blocks', type=int, default=2)
    args = parser.parse_args()
    candidate = Path('dev/cppgm').resolve(strict=True)
    commands = upstream.selfhost_commands
    args.work.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=args.work) as temporary:
        args.repo_root = Path(temporary).resolve()
        pin = extract(args.repo_root / 'cppgm')
        args.repo_root /= 'cppgm'
        upstream.selfhost_commands = lambda *a: rust_commands(commands(*a), candidate)
        try:
            upstream.selfhost(args)
        finally:
            upstream.selfhost_commands = commands
    results = json.loads(args.output.read_text())
    if results['status'] != 'ok':
        raise SystemExit(results['status'])
    results['metadata'].update(source_revision=pin, seed='urustc',
                               rust_sha256=hashlib.sha256(candidate.read_bytes()).hexdigest())
    args.output.write_text(json.dumps(results, indent=1) + '\n')


if __name__ == '__main__':
    main()
