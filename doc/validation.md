# Tests and benchmarks

The student course, full compliance suite and component assignments serve different purposes. The [course](../course/) is the cumulative cppgm student distribution. The [component plan](../assignments/) describes independent Rust exercises. The [validation submodule](../validation/cppgm) pins all upstream tests, expected outputs, benchmark manifests, drivers and reporting scripts to cppgm v0.13.10. The C++ source there is also input to the compiler bootstrap workloads.

## Reproduce the suite

Install the Rust toolchain from the workspace and the host dependencies described in [Tests](../.github/workflows/tests.yml). Install Valgrind for the PA33 and PA34 instruction-count checks. Use a disk-backed temporary directory for the compiler builds, tool downloads and test outputs.

```sh
git submodule update --init --depth 1 validation/cppgm
perl validation/cppgm/scripts/install_wasm_tools.pl --prefix "$PWD/target/wasm-tools"
export PATH="$PWD/target/wasm-tools/bin:$PATH"
make validation
```

This builds the nine Rust tools and runs the strict PA1–34 and PA37 report. A clean archive of the pinned Git tree is used, even if the local checkout has edits. The staged `dev/GNUmakefile` stops accidental C++ seed rebuilds. SHA-256 checks cover the staged tools. Use `BIN_DIR` to reuse an existing release build.

For a persistent tree, choose an unused destination. Running under the ignored `target/` directory allows upstream benchmarks to record the Rust commit and check for uncommitted changes.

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
| Ubuntu 24.04 and 26.04, GCC/libstdc++ and Clang/libc++ | Separate Rust release builds configured for each host, strict assignment report, debug info, target features and PA35 through PA5 |
| Additional checks | PA36 correctness, PA38 C and interoperability, PA39 Arm, PA40 i386, semantic reuse, student PA1–4 and the static/shared LowIR C API |
| Compiler running on WASI | Compile all 547 release sources with the Rust WASI command and verify object and link hashes |
| Language suites | Pinned GCC and Clang language cases, C tests and Boost replay. Scheduled and manual Tests runs add Csmith, GCC torture, musl and LLVM runtime cases. Full Boost replay is a manual option. |

The count in the README is the strict Ubuntu 26.04 GCC-host report alone. The separate lanes never inflate it. [Tests](../.github/workflows/tests.yml) retains the matching build and report. Pull requests run read-only checks.

## Measurement and publication

[Benchmark queue](../.github/workflows/benchmark-queue.yml) finds the strict-tested tool archive for the exact revision, then runs up to two suites at once. A push to main queues a batch after Tests. The `run-benchmarks` label requests a tested PR build. Select a suite manually for a previously tested revision. Only main pushes publish results. A missing matching artifact requires another Tests run.

* The [hosted commands](../tools/benchmark.sh) use cppgm's pinned public programs, internal C++ cohort, index-cpp, Boost, Godot, simdjson, LLVM, Wasm, WASI compiler builds, PA36 and Arm kernels. Several suites download additional archives verified by upstream drivers.
* In records and reports, the candidate named `cppgm` is the Rust compatibility executable. The bootstrap workload builds the pinned **C++** compiler. Rust builds the first generation, and that generated compiler rebuilds itself. The [adapter](../tools/bootstrap_benchmark.py) isolates the GCC and Clang reference builds. Paired rebuilds measure generated compiler performance.
* The Rust host currently supports x86-64 Linux and WASI. The native Arm job runs cross-compiled kernels. Native Arm compiler builds, native macOS hosts and dedicated Intel runners are outside the hosted matrix. Cross-target tests use emulation, object readers and linkers.
* Successful suites publish separately. [Publication](../tools/publish.sh) invokes cppgm's result validators, SVG generators, revision freshness checks and retention policy on the [benchmark-badges branch](https://github.com/urustc/urustc/tree/benchmark-badges). The initial tree uses [empty host reports](../tools/init_badges.py). No cppgm performance history is imported. Failed measurements leave prior validated results intact. Open a badge to check the exact host, revision and evidence.
* PA36, LLVM and native Arm kernel results are retained as Actions artifacts. The dashboard excludes them from cross-host comparisons.

On an upstream update, review the submodule revision together with course changes, the release archive digest, workflow and script differences, and the assignment fixture inventory. Recheck the no-rebuild guard, byte comparisons and badge paths before publishing.
