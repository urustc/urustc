#!/usr/bin/env python3
"""Check small Rust programs that state one language rule each.

usage: run.py URUSTC|--oracle [NAME...]

URUSTC is installed with its own libraries first unless they are beside it. `--oracle` checks the inputs with rustc 1.98.0
instead, for which the text of messages is not compared. NAME selects tables and programs by their file name.

`rules/NAME.txt` has one library crate a line: `ok CRATE` is accepted and `no CRATE` refused with a message that holds the
text of the last line `= TEXT` before it. Lines `use ...` and `#![...]` stand before each crate that follows them.

`places/NAME.txt` has one library crate a line after the `LINE:COLUMN` of its warnings, joined by commas (`-` for none), or
the `LINE:COLUMN!` of its first error. A line that starts with a space continues the crate. Lines `| TEXT` before the
crates they concern stand after each of them, and `|` alone ends them. Other `#` lines of both tables are comments.

`programs/NAME.rs` is cut at its marker lines:

    //# lib NAME [ARG...]        a crate, given those before it and ARGs; also `proc-macro`, `bin` and `test`
    //# file NAME                a file that a crate includes
    //# output                   what the last crate prints, built at -O0 and -O3
    //# error [TEXT]             or: the last crate is refused with a message that holds TEXT
    //# at FILE:LINE:COLUMN      and the first error is there"""

import concurrent.futures
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from installed import with_libraries  # noqa: E402

ENVIRONMENT = os.environ | {"RUSTC_BOOTSTRAP": "1"}


class Failed(Exception):
    pass


def compile_crate(compiler, folder, *arguments):
    command = [compiler, *arguments]
    if not any(argument.startswith("--edition") for argument in arguments):
        command.append("--edition=2024")
    done = subprocess.run(command, cwd=folder, capture_output=True, text=True, timeout=300, env=ENVIRONMENT)
    if done.returncode not in (0, 1) or " panicked at crates/" in done.stderr:
        raise Failed(f"compiler exit {done.returncode}: {done.stderr.strip()[-600:]}")
    return done


def check_library(compiler, text, *arguments):
    with tempfile.TemporaryDirectory() as folder:
        pathlib.Path(folder, "crate.rs").write_text(text + "\n")
        return compile_crate(compiler, folder, "--crate-type=lib", "--emit=metadata", *arguments, "crate.rs")


# Tables.


def rules(table):
    before, message = [], ""
    for number, line in enumerate(table.read_text().splitlines(), 1):
        word, _, rest = line.partition(" ")
        if word == "use" or line.startswith("#!["):
            before.append(line)
        elif word == "=":
            message = rest
        elif word in ("ok", "no"):
            yield f"{table.stem}:{number}", (word == "ok", message, "\n".join([*before, rest]))
        elif line and word != "#":
            raise SystemExit(f"{table}:{number}: {line}")


def check_rule(compiler, oracle, rule):
    accepted, message, text = rule
    done = check_library(compiler, text, "-Awarnings")
    if (done.returncode == 0) != accepted:
        raise Failed(f"wanted it {'accepted' if accepted else 'refused'}: {done.stderr.strip()[:400] or 'accepted'}")
    if not accepted and not oracle and message not in done.stderr:
        raise Failed(f"wanted {message!r}: {done.stderr.strip()[:400]}")


def places(table):
    after, name, crate = [], "", None
    for number, line in enumerate([*table.read_text().splitlines(), "# end"], 1):
        if line.startswith(" "):
            crate[1].append(line)
            continue
        if crate:
            yield name, (crate[0], "\n".join([*crate[1], *after]))
            crate = None
        if line.startswith("|"):
            after = [*after, line[2:]] if line != "|" else []
        elif line and not line.startswith("# "):
            wanted, _, text = line.partition(" ")
            name, crate = f"{table.stem}:{number}", (wanted, [text])


def check_place(compiler, _oracle, place):
    wanted, text = place
    done = check_library(compiler, text, "-Aunused")
    found = re.findall(r"^(error|warning)[^\n]*\n\s*--> \S+?:(\d+:\d+)", done.stderr, re.M)
    errors = [at + "!" for level, at in found if level == "error"]
    warnings = sorted({at for _, at in found}, key=lambda at: [int(number) for number in at.split(":")])
    at = ",".join(errors[:1] or warnings) or "-"
    if at != wanted or (done.returncode != 0) != wanted.endswith("!"):
        raise Failed(f"wanted {wanted}, not {at}: {text.splitlines()[0][:200]}")


# Programs of several crates.


def program(path):
    parts = []
    for line in path.read_text().splitlines(keepends=True):
        if line.startswith("//# "):
            parts.append((line[4:].split(), []))
        elif parts:
            parts[-1][1].append(line)
    yield path.stem, [(head, "".join(lines)) for head, lines in parts]


def check_program(compiler, oracle, parts):
    crates = [(head, text) for head, text in parts if head[0] in ("lib", "proc-macro", "bin", "test")]
    stated = {head[0]: (" ".join(head[1:]), text) for head, text in parts if head[0] in ("output", "error", "at")}
    for level in (0, 3) if "output" in stated else (0,):
        with tempfile.TemporaryDirectory() as folder:
            for head, text in parts:
                if head[0] == "file":
                    pathlib.Path(folder, head[1]).write_text(text)
            build_program(compiler, oracle, folder, level, crates, stated)


def build_program(compiler, oracle, folder, level, crates, stated):
    externs = []
    for at, ((kind, name, *arguments), text) in enumerate(crates):
        pathlib.Path(folder, f"{name}.rs").write_text(text)
        output = {"lib": f"lib{name}.rlib", "proc-macro": f"lib{name}.so"}.get(kind, name)
        shape = "--test" if kind == "test" else f"--crate-type={kind}"
        base = [f"{name}.rs", "--crate-name", name, shape, "-o", output, "-L", "dependency=.", f"-Copt-level={level}", "--cap-lints=allow"]
        done = compile_crate(compiler, folder, *base, *arguments, *externs)
        externs += ["--extern", f"{name}={output}"]
        if at + 1 == len(crates) and "output" not in stated:
            refused(done, oracle, stated)
        elif done.returncode:
            raise Failed(f"-O{level}: {name}: {done.stderr.strip()[:900]}")
    if "output" in stated:
        done = subprocess.run([pathlib.Path(folder, output)], cwd=folder, capture_output=True, text=True, timeout=60)
        printed = re.sub(r"; finished in .*", "", done.stdout) if kind == "test" else done.stdout
        if done.returncode or printed != stated["output"][1]:
            raise Failed(f"-O{level}: exit {done.returncode}, printed {printed}{done.stderr[-500:]}")


def refused(done, oracle, stated):
    message, place = stated.get("error", ("", ""))[0], stated.get("at", ("", ""))[0]
    if not done.returncode:
        raise Failed("accepted")
    if not oracle and message not in done.stderr:
        raise Failed(f"wanted {message!r}: {done.stderr.strip()[:900]}")
    first = re.search(r"--> (\S+)", done.stderr)
    if place and (not first or first[1] != place):
        raise Failed(f"wanted {place}: {done.stderr.strip()[:900]}")


def main():
    if len(sys.argv) < 2 or sys.argv[1] in ("-h", "--help"):
        raise SystemExit(__doc__)
    oracle, names = sys.argv[1] == "--oracle", sys.argv[2:]
    compiler = "rustc" if oracle else str(with_libraries(pathlib.Path(sys.argv[1])))
    kinds = [("rules/*.txt", rules, check_rule), ("places/*.txt", places, check_place), ("programs/*.rs", program, check_program)]
    failed = 0
    with concurrent.futures.ThreadPoolExecutor(min(os.cpu_count() or 4, 32)) as pool:
        for pattern, read, check in kinds:
            paths = [path for path in sorted(HERE.glob(pattern)) if not names or path.stem in names]
            jobs = [(name, pool.submit(check, compiler, oracle, case)) for path in paths for name, case in read(path)]
            wrong = [(name, job.exception()) for name, job in jobs if job.exception()]
            for name, error in wrong:
                print(f"{name}: {error}")
            print(f"{pattern}: {len(jobs) - len(wrong)}/{len(jobs)}")
            failed += len(wrong)
    return failed != 0


if __name__ == "__main__":
    sys.exit(main())
