# Building Rust's standard library

[run.py](run.py) compiles the crates of the standard library with urustc and with
rustc 1.98.0, and compares what each crate cost: CPU time, elapsed time, user-mode
instructions where `perf` has hardware counters, peak memory, and the size of the
machine code. The crates are `core`, `alloc`, `std`, `proc_macro`, `test` and the ones
they need. The [benchmark queue](../../../../.github/workflows/benchmark-queue.yml) runs
it as the suite `rust-std`.

```sh
rustup component add rust-src
cargo build --release --locked --workspace --bins
python3 tools/rust_benchmarks.py std --compiler target/release/urustc --output target/rust-std
python3 tools/rust_benchmarks.py report target/rust-std
```

The first command of the tool also builds the libraries that urustc needs. With a
compiler that has its libraries, `python3 run.py bin/urustc RUSTC` prints a table. Name
the rustc of the toolchain itself, as `rustup which rustc` gives it.

## What is the same, and what is not

Both compilers read the same files of the `rust-src` component, with the features that
Cargo plans for `std` and `test`, at `-O3`, with one codegen unit, no debug information
and overflow checks off. One process runs at a time. The compilers take turns at the
whole library (ABBA), and a figure is the mean of two builds. Every build by urustc must
give the same files.

These differences remain:

* **How they are called.** Cargo's `-Z build-std` calls rustc, with `RUSTC_BOOTSTRAP=1`
  because the library uses unstable features. urustc does not take `-Z` options. It
  compiles each crate with the command that `urustc --urustc-build-sysroot` starts.
  Only the compiler processes are measured, not Cargo.
* **Where inline functions are compiled.** urustc also compiles the functions marked
  `#[inline]` into the library, about 13,000 functions of `core` in place of 600. rustc leaves
  them to the programs that call them. So urustc does more work here, and the columns
  for the machine code show how much.
* **Position independence.** rustc's code can be loaded at any address, urustc's
  library is for executables.
* **`compiler_builtins`** and the default allocator's crate are not compared. urustc has
  its own sources for them. The report lists what they cost.
* **Threads.** Both compilers use the threads that they use by default. rustc has one
  codegen unit and so one thread that generates code. urustc generates the code of a
  unit on several. Compare the CPU time for the work done, and the elapsed time for the
  wait.

There is no result for `-O0`. urustc always optimizes its library, and does not
compile `core` from an ordinary command line.

## Reading a result

The speed is rustc's CPU time divided by urustc's, both summed over the compared crates.
In the table, a ratio above 1 means that urustc costs more. `core` is two fifths of the
total. The crates that need less than a tenth of a second show the cost of starting a
compiler and reading metadata. `--json` keeps every single measurement.
