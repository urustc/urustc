# Tests and benchmarks

[urustc’s suite](../validation/) owns the compliance cases, expected outputs, benchmark programs, runners and reporting scripts. The [component plan](../assignments/) describes independent Rust exercises.

## Reproduce the suite

Install the Rust toolchain from the workspace and the host dependencies described in [Tests](../.github/workflows/tests.yml). Install Valgrind for the LowIR and machine optimization instruction-count checks. Use a disk-backed temporary directory for the compiler builds, tool downloads and test outputs.

```sh
perl validation/suite/scripts/install_wasm_tools.pl --prefix "$PWD/target/wasm-tools"
export PATH="$PWD/target/wasm-tools/bin:$PATH"
make validation
```

This builds the nine Rust tools and runs the strict report across the 35 features originally covered by PA1–34 and PA37. The runner copies the working suite, including local edits and new cases, to an isolated directory. The staged `dev/GNUmakefile` stops accidental C++ seed rebuilds. SHA-256 checks cover the staged tools. Use `BIN_DIR` to reuse an existing release build.

List [feature names](../assignments/feature-map.md) and select one or more to run in a single copy. The compiler performance selector runs the correctness workloads. The bootstrap selector runs the native fixed-point comparison.

```sh
python3 tools/features.py
make validation FEATURES="template-deduction lowir"
python3 tools/validation.py --bin-dir target/release --feature c-frontend --feature compiler-performance
```

Name a Rust lesson to run it with the Rust frontend, for example `make validation FEATURES=rust-tokens`. The default strict report covers C++. The [Rust course guide](../assignments/rustgm.md#running-tests) has the commands for all manifest cases, the hosted programs and the self-hosting check. The [Rust LowIR round trip](rust-integration.md#rust-lowir-round-trip) is a separate maintainer check, as are the [language rules and random programs](../validation/suite/rust-course/maintainer/README.md).

For a persistent tree, choose an unused destination. Only this private copy uses the original cppgm harness names. Running under the ignored `target/` directory allows benchmarks to record the Rust commit and check for uncommitted changes.

```sh
python3 tools/validation.py --stage target/validation --libraries
cd target/validation
export CPPGM_SKIP_DEV_REBUILD=1 CPPGM_LOWIR_DIRECT_TEXT_COMPARE=1
make test-lowir-library-nobuild
make -C pa38 test
perl pa36/scripts/check.pl --group correctness --seed dev/cppgm
sha256sum -c rust.sha256
```

| CI coverage | Evidence |
| --- | --- |
| Rust | Formatting, Clippy, size, dependency and safety audits, Python tests, debug and release tests, standalone starter check |
| Rust course and self-hosting | Every lesson with the release build, over the original libraries and pinned crates. The compiler then builds itself twice, and every lesson runs again with the result |
| Ubuntu 24.04 and 26.04, GCC/libstdc++ and Clang/libc++ | Separate Rust release builds configured for each host, strict feature report, debug info, target features and PA35 through PA5 |
| Additional checks | PA36 correctness, PA38 C and interoperability, PA39 Arm, PA40 i386, semantic reuse, individual preprocessing commands and the static/shared LowIR C API |
| [Historical compatibility](../.github/workflows/compatibility.yml) | Check the PA35 fixed point, replay the original groups covered by the clean-room rewrite and compare the 547 WASI objects and linked module with the frozen release |
| Language suites | Pinned GCC and Clang language cases, C tests and Boost replay. Scheduled and manual Tests runs add Csmith, GCC torture, musl and LLVM runtime cases. Full Boost replay is a manual option. |

The count in the README is the strict Ubuntu 26.04 GCC-host report alone. The separate lanes never inflate it. [Tests](../.github/workflows/tests.yml) retains the matching build and report. Pull requests run read-only checks.

## Original student assignments

The [cppgm v0.13.11 student export](https://github.com/vishvananda/cppgm-assignments/tree/a897a8c3a7d34b006b2f93066173e4d03b663820) supplies the original C++ scaffolds and handouts. To check compatibility, run either command from the repository root.

```sh
make course-test
make course-test PA="1 2 3 4 16 38" BIN_DIR="$PWD/target/release"
```

The runner fetches the exact cppgm-assignments commit in [baseline.json](../validation/baseline.json) into a temporary directory, verifies its source revision and runs the selected tests with the Rust tools. This needs network access. The default covers PA1–4 with batching disabled. Use the separate bootstrap and performance checks for PA35 and PA36. Regular CI runs the same four command-line tools against local feature tests, including newer regressions.

## Historical comparisons

A normal clone includes the [original import](../validation/baseline.json) in its Git history. In a shallow checkout, fetch that urustc commit first. The commands below review staged cases, run the original strict suite and check a native bootstrap. The two replays use the historical harness and original cases from urustc’s Git objects. The active suite uses the [clean-room replacements](../validation/README.md#clean-room-tests).

```sh
python3 tools/compatibility.py
python3 tools/validation.py --baseline
python3 tools/validation.py --baseline --stage target/compatibility \
  python3 "$PWD/tools/bootstrap.py" --historical --jobs 4
```

PA35 builds the frozen C++ sources with urc using the current optimization defaults. The resulting compiler rebuilds those sources. The [checker](../tools/bootstrap.py) records first-build differences in `historical_differences`. If the bytes change, the second compiler produces a fresh third build. The last two generations must match for every object and the executable.

With `--historical`, the host C++ compiler independently builds the frozen compiler. It compiles the same sources using the same output paths. All 547 objects and the executable must match the converged build. The report in `target/compatibility/bootstrap.json` lists these comparisons under `reference_differences` and `convergence_differences`. CI requires both lists to be empty. This checks the behavior of generated code while allowing urc to change how it optimizes the first compiler.

The [WASI comparison](wasm.md#compare-with-the-frozen-cppgm-compiler) uses the archive hash and source revision in the historical baseline. The generated compiler must reproduce the archived objects and module. Ordinary validation and benchmark jobs can run without a cppgm checkout or release. A new urustc version, test or benchmark never requires a cppgm tag.

## Measurement and publication

[Benchmark queue](../.github/workflows/benchmark-queue.yml) finds the strict-tested tool archive for the exact revision, then runs up to eight suites at once, each on a machine of its own. A push to main queues a batch after Tests. The `run-benchmarks` label requests a tested PR build. Select a suite manually for a previously tested revision. Only main pushes publish results. A missing matching artifact requires another Tests run.

* The [hosted commands](../tools/benchmark.sh) use the suite’s public programs, internal C++ cohort, index-cpp, Boost, Godot, simdjson, LLVM, Wasm, WASI compiler builds, PA36, Arm kernels and seven Rust workloads. Several suites download additional archives verified by the suite’s drivers.
* In records and reports, the candidate named `cppgm` is the Rust compatibility executable. The bootstrap workload builds the pinned **C++** compiler. Rust builds the first generation, and that generated compiler rebuilds itself. The [adapter](../tools/bootstrap_benchmark.py) isolates the GCC and Clang reference builds. Paired rebuilds measure generated compiler performance.
* The benchmarks run the compiler on x86-64 Linux and as a WASI module. The native Arm jobs run cross-compiled C++ kernels and Rust programs. Native Arm compiler builds, native macOS hosts and dedicated Intel runners are outside the hosted matrix. Cross-target tests use emulation, object readers and linkers.
* Successful suites publish separately. [Publication](../tools/publish.sh) invokes the suite’s result validators, SVG generators, revision freshness checks and retention policy on the [benchmark-badges branch](https://github.com/urustc/urustc/tree/benchmark-badges). The initial tree uses [empty host reports](../tools/init_badges.py). No cppgm performance history is imported. Failed measurements leave prior validated results intact. Open a badge to check the exact host, revision and evidence.
* `compiler-performance` tests correctness, compile speed, memory, scaling and generated kernels with the tested Rust executable. For code generation, GCC and urc each build the same C++ compiler. These two binaries must produce byte-identical workload objects at `-O0` and `-O3`. Instruction counts, cycle estimates and text size use the GCC-built binary as the reference. Older runs compared the Rust and C++ implementations directly, so their ratios have a different denominator.
* `wasm-selfbuild` times urc and Clang building those C++ sources for WASI, then times the resulting compilers rebuilding themselves. A native build of the same C++ sources made by urc supplies the expected 547 objects and final module for every rebuild. Its preparation and output generation are outside the measured pairs. The historical checks above verify the generated compiler against the frozen release.
* `rust-self-build` measures urustc as a Rust compiler on this workspace. rustc 1.98.0 and the tested urustc make clean `-O0` and `-O3` builds, reported in CPU and elapsed seconds and per unit. Then urustc built by rustc and urustc built by itself rebuild the workspace in paired blocks. Their outputs must be identical. See [the method and local commands](../validation/suite/benchmarks/rust-cargo/README.md#building-urustc-itself). With 4 CPUs, expect up to two hours.
* `rust-codegen` runs the [21 code generation cases](../validation/suite/benchmarks/rust-codegen/README.md) against rustc at `-O0` and `-O3`, by CPU time and Cachegrind instruction counts, in about 15 minutes.
* `rust-std` builds [Rust’s standard library](../validation/suite/benchmarks/rust-std/README.md) (`core`, `alloc`, `std`, `proc_macro`, `test` and their dependencies) from the pinned `rust-src` component at `-O3` against rustc’s `-Z build-std`, recording CPU time, elapsed time, instructions, peak memory and code size.
* `rust-crates` compiles the [20 well-known rustc-perf crates](../validation/suite/benchmarks/rust-crates/README.md) at `-O0` and `-O3` against rustc, comparing cold dependency builds and alternating compilations of each crate alone.
* `rust-runtime` builds and runs the [12 rustc-perf runtime programs](../validation/suite/benchmarks/rust-runtime/README.md) at `-O3` against rustc over a local harness, checking equal outputs and comparing median CPU time and instructions. It also records what compiling them costs at `-O0` and `-O3`.
* `rust-wasm` does the same with modules for WASI, which [Wasmtime runs](../validation/suite/benchmarks/rust-runtime/README.md#on-wasi).
* `rust-arm` builds those 12 programs for Linux Arm64 with both compilers on x86-64 and [runs the same files on a native Arm runner](../validation/suite/benchmarks/rust-runtime/README.md#on-arm64).
* All seven Rust suites use the tested `urustc` from the archive and build its standard library in the measuring job from the pinned `rust-src` component. Both compilers link with the LLD bundled with the reference rustc. The [linker selection](../validation/suite/scripts/rust_linker.py) passes the same `-B` directory and `-fuse-ld=lld` to the C driver for direct builds and through Cargo, also for Arm64. For WASI rustc starts its own LLD, and urustc links the module itself. A missing linker stops the comparison. Reports record the linker version and the hashes of the driver and binary. Historical speed changes require the same recorded linker. All but `rust-arm` end with the change since the last published result. That comparison is advisory. The [driver](../tools/rust_benchmarks.py) also validates and publishes the results.
* PA36, LLVM and native Arm kernel results are retained as Actions artifacts. The dashboard excludes them from cross-host comparisons.
