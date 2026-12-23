# Maintaining the compiler suite

Use [suite/](suite/) for all new compiler fixes, expected outputs and benchmarks. The historical import contains 50,686 files from cppgm v0.13.11. The [baseline](baseline.json) identifies the source revision, the immutable import in urustc history and the archived WASI release. The optional `cppgm` submodule is available for inspecting the original source. Normal builds, tests and benchmarks use the files in this repository.

Browse the [feature map](../assignments/feature-map.md) or run `python3 tools/features.py`. Run focused checks from the repository root with `make validation FEATURES="tokens-and-literals template-deduction"`. [Staging](../tools/validation.py) translates feature names, relative links and handout links to the original paths in an isolated copy for the inherited scripts. The working tree holds one copy of each case.

The default report runs the C++ suite. Select Rust explicitly with `make validation FEATURES=rust-tokens RUST_COMPILER=/path/to/rustgm` using the [isolated v1opus build](../doc/rust-integration.md#token-pilot). Combine both selectors with `FEATURES="rust-tokens preprocessing-tokens"`. The Rust tests retain their feature name during staging. CI checks the [complete course export](../assignments/rustgm.md) and starter inventory without the private driver. C++ jobs omit the Rust fixtures unless explicitly selected.

## Registering a feature

Add a stable, descriptive key and coverage to [features.toml](features.toml) and a same-named directory under `suite/` with a `Makefile` test target. Run `python3 tools/features.py --write-index` and stage the catalog and generated table together. Reserve `cppgm` for the frozen import. Use `rustgm` for the [RustGM group number](../assignments/rustgm.md) and its independent runner. Use a dedicated test job for suites with separate toolchains or inputs. Record which CI command runs each new group.

## Clean-room tests

The v0.13.11 import preserves cppgm’s original inputs for historical replay. Its direct child replaces the 175 GCC-derived cases with independently written Apache-2.0 tests and their expected results from [the former student tree](https://github.com/urustc/urustc/tree/v0.14.2/course). The 13 affected groups cover syntax, semantics and lowering. The two imports share identical bootstrap sources.

[baseline.json](baseline.json) records both commits and tree IDs. The fixture audit compares the active suite to the clean-room tree, checks the retired input hashes even under new names and requires a review for subsequent changes. Use the active cases for new student exports. Use `python3 tools/validation.py --baseline` to replay cppgm’s tests, or [run the original student harness](../doc/validation.md#original-student-assignments).

## Adding a regression

1. Add the smallest failing case in the appropriate `suite/<feature>/tests/` directory. Include the expected bytes and exit status required by that feature. [The extended precision case](suite/tokens-and-literals/tests/310-extended-range.t) has a [reference](suite/tokens-and-literals/tests/310-extended-range.ref) and [exit status](suite/tokens-and-literals/tests/310-extended-range.ref.exit_status).
2. Verify the failure with the old compiler, then run the corrected compiler against the same expectations. Run [the validation commands](../doc/validation.md) from the repository root. Staging protects the source tree from build outputs and guards against rebuilding the seed in C++.
3. Stage the changes and run `python3 tools/compatibility.py`. New cases require no exception. Existing fixtures retain exact bytes, including LowIR, diagnostics and exit codes.

### How to review changed expectations

[The compatibility check](../tools/compatibility.py) compares the Git index with the original clean-room C++ files and the [Rust course import](baseline.json). The original Rust test trees remain in urustc history. That import also covers the six hosted configuration files. Replaying the comparison needs a full clone of urustc. A RustGM checkout, matching frontend binary and per-build receipts are unnecessary.

For an intentional change to an inherited file, add an entry to [differences.json](differences.json). Use paths relative to `suite/`. Put the changed file in `path`, a focused C++ `.t` or Rust `.rs` input in `test` and a specific explanation in `reason`. Set `before` and `after` to the exact Git blob IDs printed by the checker. For example, for a Rust input `rust-literals/tests/spec/example.rs` the output path ends in `example.rs.ref`. A review covers that one file only. A changed diagnostic, status or manifest needs its own review.

New tests need no exception. To document a newly demonstrated difference from a predecessor, use `null` for `before` and the new output's Git blob ID for `after`. The check rejects deletions, mode changes, stale reviews and missing regression cases. Every test still runs against its checked-in expected result. Candidate failures belong in the [integration report](../doc/rust-integration.md#first-course-replay) until independently resolved.

## Maintaining workloads and versions

The drivers, manifests and reporting scripts under `suite/` evolve with urustc. Keep `suite/dev/` byte-identical to the historical C++ compiler input used by the bootstrap and performance workloads. The [public C header](../crates/c-api/include/lowir_interface.h) extends the frozen ABI 5 declarations. Staging copies the public headers into `include/` for active library tests and leaves `dev/src/` untouched.

Set the compiler release in [Cargo.toml](../Cargo.toml) under `workspace.package.version` and update the workspace lockfile. All three CLI names and the C library report this version. The LowIR ABI has its own [version constant](../crates/lowir/src/lowir_interface.rs). Neither a compiler release nor an ABI revision updates the historical comparison.
