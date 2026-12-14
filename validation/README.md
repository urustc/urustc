# Maintaining the compiler suite

Use [suite/](suite/) for all new compiler fixes, expected outputs and benchmarks. The initial import copied 50,683 files from cppgm v0.13.10. The [baseline](baseline.json) identifies the source revision, the immutable import in urustc history and the archived WASI release. The optional `cppgm` submodule is available for inspecting the original source. Normal builds, tests and benchmarks use the files in this repository.

Browse the [feature map](../assignments/feature-map.md) or run `python3 tools/features.py`. Run focused checks from the repository root with `make validation FEATURES="tokens-and-literals template-deduction"`. [Staging](../tools/validation.py) translates feature names, relative links and handout links to the original paths in an isolated copy for the inherited scripts. The working tree holds one copy of each case.

## Registering a feature

Add a stable, descriptive key and coverage to [features.toml](features.toml) and a same-named directory under `suite/` with a `Makefile` test target. Run `python3 tools/features.py --write-index` and stage the catalog and generated table together. Omit `cppgm` for new groups. The existing numbers identify the frozen import and link to the archived course. Use a dedicated test job for suites with separate toolchains or inputs. Record which CI command runs each new group. See [the RustGM plan](../assignments/rustgm.md) for the upcoming Rust suites.

## Adding a regression

1. Add the smallest failing case in the appropriate `suite/<feature>/tests/` directory. Include the expected bytes and exit status required by that feature. [The extended precision case](suite/tokens-and-literals/tests/310-extended-range.t) has a [reference](suite/tokens-and-literals/tests/310-extended-range.ref) and [exit status](suite/tokens-and-literals/tests/310-extended-range.ref.exit_status).
2. Verify the failure with the old compiler, then run the corrected compiler against the same expectations. Run [the validation commands](../doc/validation.md) from the repository root. Staging protects the source tree from build outputs and guards against rebuilding the seed in C++.
3. Stage the changes and run `python3 tools/compatibility.py`. New cases require no exception. Existing fixtures retain exact bytes, including LowIR, diagnostics and exit codes.

When behavior intentionally differs from cppgm, add one entry per affected reference in [differences.json](differences.json). Set `path` and `test` relative to `suite/`. Name the focused `.t` case in `test`. For an inherited fixture use the exact old and new Git blob IDs printed by the checker for `before` and `after`. A newly demonstrated difference uses `null` for `before` and the result of `git hash-object` on the new `.ref` for `after`. Explain the corrected behavior in `reason`. A review only covers those bytes. The checker rejects missing files, mode changes, stale reviews and missing regression cases. The active suite still compares the result with the corrected reference.

## Maintaining workloads and versions

The drivers, manifests and reporting scripts under `suite/` evolve with urustc. Keep `suite/dev/` byte-identical to the historical C++ compiler input used by the bootstrap and performance workloads. Its header also supplies the existing C ABI tests. The [student distribution](../course/) is independently versioned. Changes to the compiler suite never regenerate that distribution.

Set the compiler release in [Cargo.toml](../Cargo.toml) under `workspace.package.version` and update the workspace lockfile. All three CLI names and the C library report this version. The LowIR ABI has its own [version constant](../crates/lowir/src/lowir_interface.rs). Neither a compiler release nor an ABI revision updates the historical comparison.
