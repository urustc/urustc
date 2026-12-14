# Tests and benchmarks

[urustc’s suite](../validation/) owns the compliance cases, expected outputs, benchmark programs, runners and reporting scripts. The [course](../course/) is a separate snapshot of the cppgm student distribution. The [component plan](../assignments/) describes independent Rust exercises.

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
| Ubuntu 24.04 and 26.04, GCC/libstdc++ and Clang/libc++ | Separate Rust release builds configured for each host, strict feature report, debug info, target features and PA35 through PA5 |
| Additional checks | PA36 correctness, PA38 C and interoperability, PA39 Arm, PA40 i386, semantic reuse, student PA1–4 and the static/shared LowIR C API |
| [Historical compatibility](../.github/workflows/compatibility.yml) | Check the PA35 fixed point and compare the 547 WASI objects and linked module with the frozen release |
| Language suites | Pinned GCC and Clang language cases, C tests and Boost replay. Scheduled and manual Tests runs add Csmith, GCC torture, musl and LLVM runtime cases. Full Boost replay is a manual option. |

The count in the README is the strict Ubuntu 26.04 GCC-host report alone. The separate lanes never inflate it. [Tests](../.github/workflows/tests.yml) retains the matching build and report. Pull requests run read-only checks.

## Historical comparisons

A normal clone includes the [original import](../validation/baseline.json) in its Git history. In a shallow checkout, fetch that urustc commit first. The commands below review staged cases, run the original strict suite and check a native bootstrap. The two replays use the historical harness from urustc’s Git objects.

```sh
python3 tools/compatibility.py
python3 tools/validation.py --baseline
python3 tools/validation.py --baseline --stage target/compatibility \
  python3 "$PWD/tools/bootstrap.py" --jobs 4
```

PA35 builds the frozen C++ sources with urc, then with the compiler it produced. The [checker](../tools/bootstrap.py) compares every object and the linked executable. If any bytes change, it uses the second compiler for a fresh third build. The second and third builds must agree. The report in `target/compatibility/bootstrap.json` lists any differences from the first build separately. The historical CI job flags those differences even if the later builds converge. This measures stability of the generated C++ compiler. Building the Rust workspace still requires Rust.

The [WASI comparison](wasm.md) uses the archive hash and source revision recorded in the historical baseline. Ordinary validation and benchmark jobs can run without a cppgm checkout or release. A new urustc version, test or benchmark never requires a cppgm tag.

## Measurement and publication

[Benchmark queue](../.github/workflows/benchmark-queue.yml) finds the strict-tested tool archive for the exact revision, then runs up to two suites at once. A push to main queues a batch after Tests. The `run-benchmarks` label requests a tested PR build. Select a suite manually for a previously tested revision. Only main pushes publish results. A missing matching artifact requires another Tests run.

* The [hosted commands](../tools/benchmark.sh) use the suite’s public programs, internal C++ cohort, index-cpp, Boost, Godot, simdjson, LLVM, Wasm, WASI compiler builds, PA36 and Arm kernels. Several suites download additional archives verified by the suite’s drivers.
* In records and reports, the candidate named `cppgm` is the Rust compatibility executable. The bootstrap workload builds the pinned **C++** compiler. Rust builds the first generation, and that generated compiler rebuilds itself. The [adapter](../tools/bootstrap_benchmark.py) isolates the GCC and Clang reference builds. Paired rebuilds measure generated compiler performance.
* The Rust host currently supports x86-64 Linux and WASI. The native Arm job runs cross-compiled kernels. Native Arm compiler builds, native macOS hosts and dedicated Intel runners are outside the hosted matrix. Cross-target tests use emulation, object readers and linkers.
* Successful suites publish separately. [Publication](../tools/publish.sh) invokes the suite’s result validators, SVG generators, revision freshness checks and retention policy on the [benchmark-badges branch](https://github.com/urustc/urustc/tree/benchmark-badges). The initial tree uses [empty host reports](../tools/init_badges.py). No cppgm performance history is imported. Failed measurements leave prior validated results intact. Open a badge to check the exact host, revision and evidence.
* PA36, LLVM and native Arm kernel results are retained as Actions artifacts. The dashboard excludes them from cross-host comparisons.
