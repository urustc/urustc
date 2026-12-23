# Frontend acceptance and self-hosting

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-frontend-acceptance/tests/) · [10 cases](../../validation/suite/rust-frontend-acceptance/tests/manifest.json) · [Self-hosting contract](../../validation/suite/rust-frontend-acceptance/tests/suite.json)

> This lesson also runs programs over the original standard library. [Set up its sources](../rustgm.md#original-sources) first.

Qualify the complete configured Rust 1.98.0 frontend for Linux x86-64.
Exercise combinations of language features through checked LowIR, native
execution, hosted `std` runs (`panic=abort` and `panic=unwind`), cross-crate
artifacts, and full self-hosting. All previously carried rust-constant-evaluation–rust-upstream-crates requirements
are released in their owning assignments and exercised together here alongside
editions, macros, ownership, unwinding, async, and complete self-hosting.

## Cross-feature integration

| Earlier assignment | Features exercised together here |
| --- | --- |
| rust-constant-evaluation | Named, generic, and associated initializers, const calls and closures, constant patterns and lengths, symbolic storage and provenance, and slice and unsized constant values |
| rust-language-hooks | Source-bound operators and iteration, question-mark and residual control flow, built-in derives, formatting, and panic hooks |
| rust-unsafe-semantics | Constant raw accesses, typed validity over byte-backed values, interior mutation, and raw slices and reconstructed wide values |
| rust-intrinsics-and-atomics | The remaining intrinsic, atomic, volatile, and numeric operations, symbolic fragment transport, and actual source layout and transmute calls |
| rust-crate-metadata | Complete interface and value artifacts, generic and provided bodies, source attribute policies, and proof-aware executable transport |
| rust-ffi | Foreign signatures, storage, arrays, and variadic metadata, opaque foreign types, and the supported representation and ABI rules |

Check combinations of these features with editions, macros, ownership,
unwinding, and async behavior from the other assignments. Include
deterministic source and debug locations and compare both information
retained in artifacts and behavior after importing them.

## Tool surface

Run the full selected crate-build and LowIR pipeline. Build original
`core`, `alloc`, `std`, and the required upstream crate graphs.
Compile each selected target Rust unit with RustGM and link it through
the pinned CPPGM backend.

## Full self-hosting

Use one frozen graph for both compiler generations. Your compiler
compiles every Rust crate of a graded build: target crates, the standard
library from its original sources, build scripts, and procedural-macro crates
with their dependencies. The pinned rustc builds only the stage-0 seed, serves
as a reference oracle, and supplies recorded hosted configuration. The host
links objects and supplies the C runtime, as CPPGM's host does.

- Build every stage with your compiler's declared Cargo profile and CPPGM
  `-O3`, with zero bring-up records. Plan the standard library's features and
  recorded build-script outputs as the pinned toolchain does.
- Build every Rust package of your compiler with stage 1, including any
  in-process backend bridge with its build script and C interface.
- Run every ordinary assignment check with stage 1. Include the standard
  library and upstream graphs, the build driver, the build scripts, macro
  hosts, hosted runtime checks, [Cargo builds](../rust-cargo-builds/README.md) and
  this assignment's own ordinary suite. Never start another self-hosting
  run inside this ladder.
- Stage 2 must match stage 1 byte for byte. The negative controls, a perturbed
  stage 2 executable and a nonzero bring-up record, must be rejected.

## Check your implementation

[Set up the original sources](../rustgm.md#original-sources), then run the
whole lesson from the repository root:

```sh
make validation FEATURES=rust-frontend-acceptance
```

This runs the 10 cases of the
[manifest](../../validation/suite/rust-frontend-acceptance/tests/manifest.json),
the programs over the original `std` with `panic=abort` and `panic=unwind`, and
the self-hosting check. The manifest covers const memory and callables, derives
and operators, unsafe unions and raw slices, C ABI interoperation, generics,
traits and GATs, closures and trait objects, macros and editions, pinning, async
and drop, and diagnostics across these features.

For quick feedback, run one part from the lesson's folder. Set
`RUST_COMPILER` and `BIN_DIR` as in the
[course guide](../rustgm.md#running-tests).

```sh
make -C validation/suite/rust-frontend-acceptance test-manifest
make -C validation/suite/rust-frontend-acceptance test-hosted
make -C validation/suite/rust-frontend-acceptance test CASE=stage1
```

Try the [token checks](../rust-proc-macro-host/README.md#check-token-origins)
of the macro host with your stage 1 before a full run. A checked arithmetic
error in expansion can abort the host before it returns a diagnostic.

## Reproducible builds

Your compiler, built by the pinned Rust 1.98.0 toolchain, is the seed. The
[runner](../../validation/suite/rust-course/bootstrap.py) gives it to Cargo as
`RUSTC` and builds your compiler's own workspace, offline and with the
`release` profile. These are its checks, by their names for `CASE`:

| Check | Requirement |
| --- | --- |
| `stage1` | The seed builds every package of the workspace, with its build scripts and macro crates. No other compiler runs, and no unit leaves a bring-up record. |
| `stage1/libraries` | Stage 1 builds the same standard library as the seed, byte for byte. |
| `stage1/ordinary-checks` | Stage 1 passes every other check of the course, with the tools it built. |
| `stage2` | Stage 1 builds the same sources again. All executables, libraries and macro crates match stage 1's. The comparison rejects a stage 2 executable with one changed bit and a log with a bring-up record. |

A bring-up record is a line of diagnostics that starts with `bringup-` and
stands for an obligation your compiler waived or a function it gave a trapping
stub. Print one wherever it does so during development. A finished compiler has
none.

The workspace is the repository. Outside of it, as in the exported course, set
`RUST_COMPILER_SOURCE` to the folder with the `Cargo.toml` and `Cargo.lock` of
your compiler. It must build an executable with the name of `RUST_COMPILER`.
Fetch its locked dependencies first with `cargo fetch --locked`. Keep the
sources unchanged during the check.

The runner keeps stage 1 in `target/rust-suites/stages/*/stage1/release` and
reuses it until your compiler or its sources change. Run any lesson with
`RUST_COMPILER` set to the compiler in that folder.

## Find a difference

Each build takes several minutes. Reduce a failure before you repeat one:

- When stage 1 does not build, build the failing package alone with
  `RUSTC=… cargo build -vv --release -p NAME`. Reduce its source to one function
  that rustc accepts and your compiler does not.
- When stage 1 builds but fails an ordinary check, replay that check's
  input with the seed. Compare the two programs' LowIR to find the function
  that your compiler miscompiled, then compile it at `-O0`. A difference that
  goes away belongs to the optimizer.
- When only stage 2 differs, compare the LowIR of one crate from the seed and
  from stage 1. Look for an order that depends on addresses or on a
  hash table's seed.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
