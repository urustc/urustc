# Rust code generation workloads

[run.py](run.py) builds one small Rust library and six clients with two or more
compilers, runs the 21 cases below and compares instructions, cycles and the size of
the machine code. The programs come from RustGM. It needs Linux x86-64, GNU `size`,
compilers with their libraries, and hardware counters (`perf`) or Valgrind. The
[benchmark queue](../../../../.github/workflows/benchmark-queue.yml) runs it as the
suite `rust-codegen`.

```sh
python3 run.py bin/urustc rustc
python3 run.py bin/urustc old/bin/urustc rustc --case scan --case control
python3 run.py bin/urustc rustc --level 0 --case lookup
python3 run.py bin/urustc rustc --case journal --keep /tmp/journal
```

Name the compiler under test first. Build its libraries with
`urustc --urustc-build-sysroot` after a change that affects their code, metadata
or ABI, and use release builds to compare the cost of compilation.

## What the cases measure

| Case | Code exercised |
|---|---|
| `minimal` | Import a record and print one field to expose fixed compiler and linking costs |
| `control` | A scalar recurrence with no calls or memory barriers inside the loop |
| `scan` | A separately compiled byte reader returning `Result<Option<u8>, Box<usize>>` |
| `empty`, `rows` | Cloning and consuming vectors of empty or four-word rows |
| `tree` | Cloning, walking and dropping a B-tree of records with strings, vectors and optional keys |
| `lookup` | Indexing through unannotated accessors from another crate |
| `active` | Calling through two queue accessors and reading two fields of each selected entry |
| `snapshot` | Derived clone of large copyable entries, nested queues and a field with a manual clone |
| `hash` | Hashing the fields of the same entries without copying the position |
| `undo` | Saving a boxed record, matching the change and restoring the original value |
| `journal`, `journal-call` | Copying a record before a generic update, saving it on change and rolling back, with the observation barrier in the caller or a separate function |
| `table` | Lowering imported defaults into distinct static initializers with sparse nonempty overrides |

The [lowering program](lowering.rs) from v1opus uses one executable for
seven workloads. The runner compares the case name and the hexadecimal
checksum that each compiler's program prints.

| Case | Work |
| --- | --- |
| `lowering-lookup`, `lowering-insert` | Hash table probes and growth |
| `lowering-contains`, `lowering-words` | Searching formatted lines and scanning identifiers |
| `lowering-tree` | Following indices and evaluating nodes in an arena |
| `lowering-vectors` | Growing and transforming vectors |
| `lowering-library` | Ordered maps, boxed strings and formatting |

Choose cases by the compiler path under investigation. The `minimal`,
`table`, `journal` and `journal-call` cases each have their own executable.
The remaining cases in the first table share `bench`. Selecting one of those
shortens execution and retains the same compiler input. The short execution of
`table` checks the contents of its 1,024 rows.

For a change to cross-crate inlining, run `lookup` and `active` together.
The first isolates the accessor while the second includes a queue traversal.
A win in one can disappear in the other. Pair `snapshot` with `hash` to
distinguish bulk copies from field access. Compare `empty` with `rows`
to separate empty-vector handling from allocation and copying. Keep
`control` in a focused run to catch unrelated changes in scalar code.

Use both journal cases after changes to inlining, cleanup edges or stack
slot sharing. Each compiles the same source and checks the restored state.
`journal-call` adds a non-inlined wrapper around `black_box`. Both observe
the updated record before restoring it. If only `journal` slows down,
inspect the caller for new full-record copies after inlining. The simpler
`undo` case boxes the old value immediately and can miss these copies.

Use `--keep` to inspect the exact linked programs after timing, for example with
`objdump -d`. Each compiler has a numbered folder. Check for surviving calls, checks
and copies inside the hot loop. The compiler may fold a helper into the caller.

## Reading a result

The table counts **millions of user instructions and cycles**, medians of
`--repeat` runs that alternate between the compilers. The spread compares the runs of
the first compiler. For each other compiler, a ratio above 1 means that the first one's
program or compilation costs more. One repeated string instruction can copy many bytes,
so use the cycles to judge a change in copy instructions. Cycles vary with load.

Compilation includes child processes and the link through the host's `cc`.
Both compilers use the LLD bundled with the reference `rustc`. When comparing
only urustc versions, the runner finds that toolchain through `rustc` on PATH.
The library row has no link. All compilers use edition 2024, one codegen unit, unwinding, the
same optimization level (default 3), and disabled debug assertions and overflow
checks. `text` is the bytes of code and read-only data that GNU `size` reports.
A failed command or a different output fails the comparison. `--json` writes the
measurements to a file.

Without hardware counters, as on hosted runners, the table gives CPU milliseconds.
Cachegrind counts the instructions of each program once: its count matches `perf`
and does not vary, except that it counts each iteration of a repeated string
instruction. It does not count compilations, because it misses some of rustc's
processes. Without Valgrind, only CPU time is shown. `--measure` chooses the method.

The hosted suite measures both `-O0` and `-O3` and compares the result with the last
published one. Its speeds are geometric means of CPU time ratios. The compile
mean covers the library and all six executables once each. Only the runtime mean
omits `minimal` and `table`, which end within milliseconds. To run it, install Rust 1.98.0 with
`rust-src` and build urustc:

```sh
python3 tools/rust_benchmarks.py codegen --compiler target/release/urustc --output target/rust-codegen
python3 tools/rust_benchmarks.py report target/rust-codegen
```

Use the individual rows to identify regressions. The hosted means do
not predict an application. The mix of operations, procedural macros, project graph, and
contention between compilation jobs differ across applications. Check
promising changes on the affected real workload at a milestone.
