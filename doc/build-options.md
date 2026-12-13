# Building the compiler for Broadwell

The default release build uses Rust 1.98.0 and Cargo’s normal CPU target. The [experimental configuration](../tools/broadwell.toml) is for running the compiler on x86-64 GNU/Linux hosts with Broadwell instructions. The compiler still generates code for the target and optimization level you request.

**Use the ordered benchmark build for performance comparisons.** Its largest mean slowdown relative to the ledger freeze was 0.93%. The ordinary Cargo variant beats the default release on this host, but several layout measurements exceeded the 2% budget. Both variants remain opt-in.

## Reproduce the ordered benchmark

The separate benchmark artifact `ordered-61b15b4c0.tar.gz` contains a deterministic symbol list, build script and checksums for these sources. It needs Rust 1.99.1, GCC 15 and the static system libraries used for the measurements. Extract the archive beside the repository, then run from the workspace root.

```sh
../ordered-61b15b4c0/build.sh
target/tuned/cppgm --version
```

The script uses the Cargo config with a static runtime and a fixed linker order. It checks the result against the timed executable. The symbol order depends on this revision and toolchain. Keep the relative paths to the linker inputs fixed. Changing them can affect the names of extracted functions. Regenerate the list and repeat the measurements when code generation changes.

## Try the ordinary Cargo build

Use a clean shell without `RUSTFLAGS` or `CARGO_ENCODED_RUSTFLAGS`. Run from the workspace root with the pinned Rust 1.98.0 toolchain.

```sh
cargo --config tools/broadwell.toml build --locked --profile tuned -p urc-c-api --bin urc
target/tuned/urc --version
```

If you set `CARGO_TARGET_DIR`, look for `tuned/urc` there. The config applies its Rust flags to that Cargo invocation. Keep it out of the global Cargo configuration. Use the normal release build for redistribution, older CPUs or hosts that require position-independent executables. Both variants use fixed executable addresses. The Cargo variant links to dynamic system libraries. The LLVM options are toolchain-specific.

The tuned profile inherits release optimization level 3, one code generation unit per crate and abort on panic. The config adds ThinLTO, selects Broadwell, raises LLVM’s inlining threshold to 1,250 and specifies register allocation, scheduling and block placement options. Neither build uses profile data.

## CPU time on native workloads

On a Xeon E5-2696 v4, most of the gain over release came from settings the previous Rust benchmark already used. The additional benefit of ThinLTO and the higher inlining threshold was small.

We used compiler source `61b15b4c0` with the v0.13.9 inputs. O0 and O3 are options passed to the compiler being timed. Negative percentages mean less CPU time.

- **Release** is the default Cargo build with Rust 1.98.0.
- **Previous Rust** uses Rust 1.99.1, a static runtime, the benchmark’s symbol order and the same Broadwell and LLVM settings except for threshold 925 and LTO off.
- **Tuned Cargo** uses the command above. **Tuned benchmark** keeps the previous Rust toolchain and link procedure with the new optimization settings. The Cargo command does not recreate that link order.
- **C++** is the matched cppgm v0.13.9 executable.

| Build | Workload | CPU vs release | CPU vs previous Rust | CPU vs C++ |
| --- | --- | ---: | ---: | ---: |
| Tuned Cargo | syntax | -4.72% ±2.06 | +0.39% ±2.21 | +0.81% ±1.95 |
| Tuned Cargo | O0 | -3.85% ±1.61 | +1.13% ±2.17 | +1.40% ±1.25 |
| Tuned Cargo | O3 | -3.58% ±0.67 | -0.59% ±0.84 | -2.13% ±1.02 |
| Tuned benchmark | syntax | -4.83% ±1.12 | +0.28% ±1.67 | +0.70% ±1.23 |
| Tuned benchmark | O0 | -5.29% ±1.55 | -0.39% ±1.67 | -0.12% ±0.92 |
| Tuned benchmark | O3 | -3.86% ±0.70 | -0.88% ±0.79 | -2.41% ±0.84 |

Each comparison uses 32 runs per compiler and workload. We ran both execution orders on 16 cores, normalized CPU time to an interleaved control and compared the resulting ratios. The spreads are twice the standard error of the per-core ratios, in percentage points. The default release itself was 5.46% slower than C++ at O0 in these runs. Both tuned builds were inside the 5% O0 and O3 limit.

The tuned Cargo executable occupies 17.43 MiB, compared with 14.01 MiB for release. The tuned benchmark executable occupies 18.55 MiB. Initial four-job builds took 5m21s for tuned Cargo and 4m30s for the tuned benchmark while sharing the host with other jobs. Separate builds reproduced each timed executable byte for byte.

## How we chose the settings

We screened 14 combinations with eight link layouts and two rounds each. Dropping the LLVM overrides cost 2.75% on syntax and 3.72% at O0 against previous Rust. Lower thresholds sometimes helped Wasm. Adjusting the thresholds in just the optimizer or the backend produced mixed results. Full LTO took 6m22s at threshold 925 compared with 4m09s for ThinLTO and showed no clear additional benefit. The combination of ThinLTO and threshold 1,250 improved all six screening workloads. With the default Cargo target and compiler flags, ThinLTO alone changed CPU time by −0.32% on syntax, −0.28% at O0 and +0.63% at O3, all within the noise.

## Link layout and the freeze

We measured user cycles on 32 seeded link layouts per build, with four rounds per layout. The comparison uses the mean of each layout’s minimum. For Cargo we used the symbol order from the built executable’s addresses. The linker may move local symbols when inserting padding. The CPU table above measures the actual unpadded executables.

The tuned benchmark improved all 15 mean cycle counts compared with previous Rust. Syntax, O0 and O3 changed by −0.56%, −1.07% and −0.77% respectively. The corresponding differences from the ledger freeze were +0.61%, +0.93% and −0.54%. The syntax change was within the ±0.76 point spread. The largest cost relative to the freeze was +0.93%, below the per-workload 2% limit.

The pinned Cargo build exceeded the freeze budget on seven workloads on the first run. We repeated every case above the limit or flagged for a step regression twice. Three means remained above 2%. O0 averaged +2.38% (range +2.20% to +2.50%), Intel index +2.11% and Arm index +2.16%. Syntax averaged +1.88%. These results rule out using this build as the performance baseline.

With ordinary Cargo linking, Rust 1.99.1 produced smaller CPU gains on syntax and O0 than the pinned toolchain. Its SIMD LowIR workload reached +2.17% against the freeze in the first layout run. The two repeats measured +0.65% and +1.60%. All four non-pack8 Wasm workloads showed higher mean cycles than previous Rust across the three runs.

## Validation

Both the tuned benchmark and the pinned Cargo binary matched the previous Rust compiler over 12,533 inputs in four modes. All 50,132 comparisons per build passed with no timeouts. These check exit status, diagnostics with timing and resource fields normalized, AST, semantics, O0 LowIR and object bytes. Each build also matched C++ on all 41 regression cases, the 15 performance workloads and 437 work counters. No frontend, optimizer, target code, tests or reference outputs changed.
