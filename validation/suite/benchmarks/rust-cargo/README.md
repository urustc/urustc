# Cost of compiling a Cargo workspace

[run.py](run.py) builds a Cargo workspace cold with two or more compilers and
compares what each compilation cost, with the linker it starts: its user-mode
instructions, or its CPU time where `perf` has no hardware counters, and its peak
memory. It needs Linux x86-64 and Cargo. This is a maintainer tool.

```sh
python3 run.py WORKSPACE bin/urustc rustc
python3 run.py WORKSPACE bin/urustc old/bin/urustc rustc --level 0
python3 run.py WORKSPACE bin/urustc rustc --check --worst 20
python3 run.py WORKSPACE bin/urustc rustc --cargo=-p --cargo=NAME --keep /tmp/builds
```

Name the compiler under test first, with its libraries installed
(`urustc --urustc-build-sysroot`). Fetch the workspace's dependencies before a
run, because the builds are offline. The workspace itself is not changed, and
the builds go to a temporary folder unless `--keep` names one.

Both the packages and the build scripts use one codegen unit and no debug
information. `--level` sets the packages' optimization level. Build scripts and
procedural macros are built at `-O0`, as Cargo's release profile does.

## Reading a result

The first table lists the largest units and the total over the units that every
compiler finished. The second lists the units with the highest ratios to the last
compiler. Its small units show fixed costs, such as reading metadata, starting the
linker and instantiating library code. A ratio above 1 means that the first
compiler costs more. The headings name the measure: `M instr` for millions of
instructions, `CPU s` for CPU seconds. `--measure` chooses one.

A unit that one compiler cannot build is listed below the tables, with the units
that needed it. A build script may try a compilation and expect it to fail, so a
unit that fails with every compiler is not listed.

Instructions vary little between runs, even on a busy machine. CPU times vary by
several percent and rise with the load, so the second table leaves out units below
50 ms. Compare elapsed time only on an idle machine: the printed seconds are those
of the whole build with `--jobs` compilations at once. Use `--json` to keep every
unit's instructions, cycles, seconds and memory.
