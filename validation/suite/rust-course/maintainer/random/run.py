#!/usr/bin/env python3
"""Compare the Rust frontend with rustc 1.98.0 on generated programs.

usage: run.py URUSTC [KIND...] [--first N] [--count N] [--jobs N] [--keep DIR]

Each KIND is a module beside this file whose `program(seed)` returns one crate:

    values      aggregates of every representation, passed, copied, matched and hashed
    drops       moves of fields and locals on some paths, with a panic at every call in turn
    ownership   moves, initialization and assignment through paths and branches
    loans       borrows of fields and elements, their uses, and changes between them
    regions     lifetimes of references, function pointers and structs in signatures and bodies

The programs of `values` and `drops` are built at -O0 and -O3 and must print what rustc's program prints. For the others
the two compilers must agree whether the crate is accepted and where its first error is, if all its errors are of the kinds
the generator puts in one order (`PLACED`). A program that rustc refuses for a reason outside the kind's subject counts as
`skipped`. URUSTC is installed with its own libraries first unless they are beside it. `--keep` stores the differing
programs; the seed names each one.
"""

import argparse
import collections
import concurrent.futures
import importlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2]))
from installed import with_libraries  # noqa: E402

KINDS = ["values", "drops", "ownership", "loans", "regions"]
EXECUTED = {"values", "drops"}


def compile_program(compiler, arguments, source):
    command = [compiler, "--edition=2024", "-Awarnings", "--error-format=json", *arguments, source.name]
    return subprocess.run(command, cwd=source.parent, capture_output=True, text=True, timeout=120)


def errors(done):
    """The codes of a compilation's errors and the smallest offset their primary spans start at."""
    codes, offsets = [], []
    for line in done.stderr.splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if message.get("level") == "error" and message.get("spans"):
            codes.append((message.get("code") or {}).get("code") or message["message"])
            offsets += [span["byte_start"] for span in message["spans"] if span["is_primary"]]
    return codes, min(offsets, default=None)


def executed(compiler, level, source, name):
    options = [f"-Copt-level={level}", "-Coverflow-checks=on", "-Aarithmetic_overflow", "-Aunconditional_panic"]
    built = compile_program(compiler, [*options, "-o", name], source)
    if built.returncode:
        return "refused", errors(built)[0][:1] or built.stderr[-300:]
    program = source.parent / name
    done = subprocess.run([program], capture_output=True, text=True, timeout=60)
    program.unlink()
    return done.returncode, done.stdout


def compare_execution(urustc, source, _generator):
    wanted = executed("rustc", 0, source, "expected")
    if wanted[0] == "refused":
        return "skipped", ""
    for level in (0, 3):
        found = executed(urustc, level, source, "actual")
        if found == wanted:
            continue
        lines = zip(str(wanted[1]).splitlines(), str(found[1]).splitlines())
        first = next((f"{a!r}, ours {b!r}" for a, b in lines if a != b), f"{wanted[0]}, ours {found[0]} {found[1][:200]}")
        return "different", f"-O{level}: rustc {first}"
    return "same", ""


def compare_verdict(urustc, source, generator):
    arguments = ["--crate-type=lib", "--emit=metadata", "--out-dir"]
    reference = compile_program("rustc", [*arguments, "expected"], source)
    codes, offset = errors(reference)
    if reference.returncode and not generator.SUBJECT.intersection(codes):
        return "skipped", ""
    ours = compile_program(urustc, [*arguments, "actual"], source)
    found, place = errors(ours)
    if ours.returncode not in (0, 1) or bool(reference.returncode) != bool(ours.returncode):
        return "different", f"rustc {codes[:2] or 'accepts'}, ours {found[:2] or ours.returncode}"
    if generator.PLACED.issuperset(codes) and offset != place:
        return "different", f"rustc's first error is at byte {offset} {codes[:2]}, ours at {place} {found[:2]}"
    return "same", "refused" if ours.returncode else "accepted"


def check(urustc, kind, generator, seed, keep):
    text = generator.program(seed)
    with tempfile.TemporaryDirectory() as folder:
        source = pathlib.Path(folder, "program.rs")
        source.write_text(text)
        compare = compare_execution if kind in EXECUTED else compare_verdict
        state, detail = compare(urustc, source, generator)
    if state == "different" and keep:
        pathlib.Path(keep, f"{kind}-{seed}.rs").write_text(text)
    return kind, seed, state, detail


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("urustc", type=pathlib.Path)
    parser.add_argument("kinds", nargs="*", metavar="KIND", help=", ".join(KINDS))
    parser.add_argument("--first", type=int, default=0)
    parser.add_argument("--count", type=int, default=200)
    parser.add_argument("--jobs", type=int, default=min(os.cpu_count() or 4, 32))
    parser.add_argument("--keep", type=pathlib.Path)
    options = parser.parse_args()
    if unknown := set(options.kinds) - set(KINDS):
        parser.error(f"no such kind: {', '.join(sorted(unknown))}")
    urustc = with_libraries(options.urustc)
    if options.keep:
        options.keep.mkdir(parents=True, exist_ok=True)
    tally = collections.defaultdict(collections.Counter)
    with concurrent.futures.ThreadPoolExecutor(options.jobs) as pool:
        work = []
        for kind in options.kinds or KINDS:
            generator = importlib.import_module(kind)
            for seed in range(options.first, options.first + options.count):
                work.append(pool.submit(check, urustc, kind, generator, seed, options.keep))
        for job in work:
            kind, seed, state, detail = job.result()
            tally[kind][f"{state} ({detail})" if state == "same" and detail else state] += 1
            if state == "different":
                print(f"{kind} {seed}: {detail}")
    for kind, counts in tally.items():
        print(f"{kind}: {', '.join(f'{count} {state}' for state, count in sorted(counts.items()))}")
    return any(counts["different"] for counts in tally.values())


if __name__ == "__main__":
    sys.exit(main())
