"""Use urustc to build cppgm in the PA35 cold and paired rebuild benchmark."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory

from bootstrap import check_generations
from validation import BASELINE, SOURCE, extract

sys.path.insert(0, str(SOURCE / 'scripts'))
import public_benchmarks as upstream


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--work', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--jobs', type=int, required=True)
    parser.add_argument('--paired-blocks', type=int, default=2)
    args = parser.parse_args()
    candidate = Path('dev/cppgm').resolve(strict=True)
    args.work.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=args.work) as temporary:
        args.repo_root = Path(temporary).resolve()
        # An absolute path next to dev/cppgm.cpp lets make's implicit C++
        # rule replace the tested executable when the checkout is newer.
        seed = args.repo_root / 'urc'
        shutil.copyfile(candidate, seed)
        seed.chmod(0o555)
        extract(args.repo_root / 'cppgm')
        args.repo_root /= 'cppgm'
        upstream.selfhost(args, rust_seed=seed, check_generations=check_generations)
    results = json.loads(args.output.read_text())
    if results['status'] != 'ok':
        raise SystemExit(results['status'])
    results['metadata'].update(source_revision=BASELINE['revision'], seed='urustc',
                               rust_sha256=hashlib.sha256(candidate.read_bytes()).hexdigest())
    args.output.write_text(json.dumps(results, indent=1) + '\n')


if __name__ == '__main__':
    main()
