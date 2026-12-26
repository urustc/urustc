# Rust compiler course

46 of the [49 handouts](#course-order) and their fixtures come from RustGM `4ded05170a5bf319fd0b878dfb882cb7cedca59a` for Rust 1.98.0 on Linux x86-64. `rust-incremental-builds`, `rust-aarch64` and `rust-wasi` are urustc's own. The compiler that passes them is urustc's own [Rust frontend](../doc/rust-integration.md). The import contains no RustGM compiler, starter solution, grading scripts or backend distribution.

## Export the handouts and tests

~~~sh
python3 tools/features.py --course rustgm
python3 tools/export_assignment.py --course rustgm --preview
python3 tools/export_assignment.py --course rustgm target/rust-course
~~~

The export uses `01-rust-tokens` through `49-rust-frontend-acceptance`. It includes the handouts, exercises, expected results, shared runner, offline Rust Reference and license notices. Links resolve inside the export. The student supplies a compiler implementing the documented command line. The export uses the original lesson order independently of the order in which v1opus developed its features.

The [starter track](tracks/rust.toml) is a separate option for students implementing isolated components. It supplies working adapters for the UTF-8 decoder and Rust lexer. Its two exercises remain independent. Add a standalone starter as each component boundary is reviewed.

## Running tests

Set `RUST_COMPILER` to the absolute path of a candidate. A release build has urustc's own as `target/release/urustc`. Set `BIN_DIR` to the absolute directory containing the urustc `lowir`, `lowir2native` and `urc` tools for execution tests, `target/release` as well. Native tests also need a host C and C++ toolchain. Run the following from the repository root.

~~~sh
python3 tools/rust_course.py
make validation FEATURES="rust-literals rust-token-trees"
make -C validation/suite/rust-crate-metadata test
make -C validation/suite/rust-frontend-acceptance test-manifest
make -C validation/suite/rust-unsafe-semantics test-hosted JOBS=16
perl validation/suite/rust-course/test.pl "$RUST_COMPILER" --bin-dir "$BIN_DIR" --all-manifests
~~~

In the ordered export, use `make -C 02-rust-literals test` and `perl rust-course/test.pl "$RUST_COMPILER" --bin-dir "$BIN_DIR" --all-manifests`. To select one manifest case, pass its relative path with `CASE=tests/…`. The runner supplies the original input paths in temporary directories for tests that observe file names. RustGM numbers inside fixtures, manifest keys and diagnostic oracles are part of the original data.

* **38 case manifests** contain 15,718 cases at import. The runner checks status and diagnostics exactly. It compares text, including LowIR for procedural lowering, aggregate layout, drop and generics. Pattern coverage counters must add up and stay within the stated bound. For other executable LowIR cases, the runner compiles the candidate's output and checks native behavior. It builds provider crates with the candidate and links any supplied host inputs. Maintainers may add `--exact` to compare all LowIR text. The [direct backend replay](../doc/rust-integration.md#rust-lowir-round-trip) remains an independent requirement.
* **Eleven suite descriptors** cover core, alloc, std, build scripts, upstream crates, procedural macros, derive and attribute expansion, Cargo, incremental builds, Arm64, and self-hosting. Frontend acceptance has both a descriptor and ordinary cases. The crate driver, unwind, edition, target, async and final acceptance groups also have supplemental checks. These use an installed compiler over the [original sources](#original-sources). The [self-hosting check](rust-frontend-acceptance/README.md#reproducible-builds) of the last lesson builds the compiler with itself twice and runs all other checks with the result. `test-manifest` and `--all-manifests` select the case manifests alone.
* **More than 1,100 hosted programs** in `tests/hosted-*.json` run over the original standard library. From `rust-std-bootstrap` on, a lesson runs its own. The Cargo lesson runs those of the earlier lessons, which its [list](../validation/suite/rust-cargo-builds/hosted/regressions.json) names. `test-hosted` runs a lesson's programs alone.
* **Maintainer material** includes [120 reduction records and backend probes](../validation/suite/rust-course/maintainer/), as well as [code generation workloads](../validation/suite/benchmarks/rust-codegen/). Those inputs stay outside the student export. The old compiler's dormant internal modules under `tests/porting` depend on its private representations. Review their observable contracts as the matching v1opus passes arrive.

## Original sources

The lessons from `rust-core-bootstrap` on compile the library sources of Rust 1.98.0, and `rust-upstream-crates` and `rust-cargo-builds` locked crates from crates.io. Get both once.

~~~sh
rustup toolchain install 1.98.0 --profile minimal --component rust-src
python3 validation/suite/rust-course/graphs.py --fetch
~~~

The runner finds the sources in the installed toolchain and the crates in Cargo's cache or its own folder. Set `RUST_SRC` to use another folder that has `library`, and `RUST_CRATES` for a folder of `.crate` archives. The runner checks each archive against its [lock](../validation/suite/rust-course/sources.json) and downloads nothing during a test.

Your compiler builds its own sysroot. The runner copies it to `bin/urustc` of a new folder, links the sources at `lib/rustlib/src/rust/library` and runs `bin/urustc --urustc-build-sysroot`. This writes the metadata and archives of the libraries to `lib/rustlib/x86_64-unknown-linux-gnu/lib/abort` and `unwind`. With `--urustc-last-library=NAME` it stops after that library, so the core and alloc lessons need no std. Afterwards the runner uses rustc's command line, `bin/urustc --edition=2024 -Cpanic=abort main.rs -o main`. The folder is kept while the compiler is the same. `RUST_WORK` names another place than `target/rust-suites` for such folders, and for what the pinned rustc did in the Cargo comparisons.

## Reviewing changes

All 81,467 test files, including the three module alias symlinks, matched their original Git trees at import. Six additional files supply hosted build settings. Git preserves the import and subsequent edits. [The compatibility check](../tools/compatibility.py) uses the same review process for Rust and C++ and keeps their baselines independent. See [maintaining the suite](../validation/README.md#adding-a-regression) for the review format. The historical per-build receipt files and compiler source inventories stay in RustGM.

The [catalog](../validation/suite/rust-course/catalog.json) records origin, scope, case families, test trees and 45 implementation units with 151 prerequisite edges. Each unit names its owning feature, requirement IDs, manifest and exit check. The audit rejects missing dependencies, cycles, inconsistent unit membership and missing inputs. For example, `const-callables` needs `source-declarations`, `const-machine` and `const-memory`. A student exercise can supply already implemented dependencies. The course order alone does not establish those dependencies.

## Start with lexing

Use [utf8-decode](utf8-decode/) for the operation both frontends need. Give it a byte slice and an available length. Check one scalar, the length consumed and the precise error. Before sharing a case, establish that both callers agree about truncation, malformed continuations and error location. Run the same decoder tests against both adapters. Keep the full source files as language integration tests.

| Boundary | Shared exercise | Language-specific checks |
| --- | --- | --- |
| Bytes to characters | Decode one scalar. Exercise valid, truncated and invalid input. | Rust reports invalid UTF-8 at the original byte offset. Check C++ source diagnostics separately. |
| Source normalization | Reuse span and byte-range utilities where their contracts agree. | Rust handles BOM, CRLF and shebangs. C++ preprocessing handles line splicing and its own translation phases. |
| Tokens and literals | Consider a shared numerical conversion exercise given parsed digits and a target type. | Rust lifetimes, nested comments, raw delimiters and suffixes differ from C++ preprocessing numbers, literals and directives. |
| Lowering | Reuse the typed LowIR model, verifier and writer. | Keep distinct Rust ownership, drop, ABI and panic cases alongside C++ lifetime, exception and layout cases. |

A shared exercise has one stable ID and one reviewed scaffold. Record each originating case, including cases from both languages that reduce to the same example. Deduplicate the exercise only after both adapters pass their original suites. A language-specific lesson can supply the shared operation or explicitly use a prior submission.

## Course order

Each row names one test owner under `validation/suite/`. A row may support several smaller lessons. The last group owns three units, `frontend-acceptance`, `self-hosting` and `complete-self-hosting`. Keep `rust-self-hosting` as a separately runnable check under that owner. Keep one copy of the shared inputs.

The rows marked "own" were added later. At import, the file column counts tracked entries under each `tests/` tree. The case column counts entries in its top-level `manifest.json`. A dash means the group uses other runners. The total excludes additional executions such as hosted consumers and rebuilds.

| RustGM | Feature ID | Files | Manifest cases | Scope |
| --- | --- | ---: | ---: | --- |
| PA1 | [rust-tokens](rust-tokens/course.md) | 206 | 51 | Rust source normalization, token spans, identifiers and delimiters. |
| PA2 | [rust-literals](rust-literals/README.md) | 571 | 142 | Literal values, escapes and suffixes. Compare numeric conversion contracts. |
| PA3 | [rust-token-trees](rust-token-trees/README.md) | 376 | 93 | Delimited trees and attributes |
| PA4 | [rust-expressions](rust-expressions/README.md) | 822 | 205 | Expression and statement parsing |
| PA5 | [rust-items-and-patterns](rust-items-and-patterns/README.md) | 986 | 246 | Items, type syntax and pattern parsing |
| PA6 | [rust-name-resolution](rust-name-resolution/README.md) | 1,123 | 272 | Modules, imports, namespaces and visibility |
| PA7 | [rust-macro-matching](rust-macro-matching/README.md) | 750 | 187 | Declarative macro matchers and captures |
| PA8 | [rust-macro-expansion](rust-macro-expansion/README.md) | 801 | 191 | Crate expansion and hygiene |
| PA9 | [rust-type-inference](rust-type-inference/README.md) | 833 | 207 | Type constraints and inference |
| PA10 | [rust-typed-bodies](rust-typed-bodies/README.md) | 388 | 96 | Control flow, places, temporaries and evaluation order |
| PA11 | [rust-procedural-lowering](rust-procedural-lowering/README.md) | 780 | 194 | Procedural Rust to the shared LowIR model |
| PA12 | [rust-aggregate-layout](rust-aggregate-layout/README.md) | 599 | 149 | Structs, enums and ABI layout. Reuse target data where compatible. |
| PA13 | [rust-pattern-matching](rust-pattern-matching/README.md) | 3,329 | 830 | Pattern semantics and match lowering |
| PA14 | [rust-moves](rust-moves/README.md) | 514 | 128 | Move paths and definite initialization |
| PA15 | [rust-lifetimes](rust-lifetimes/README.md) | 1,078 | 269 | Regions, elision and outlives contracts |
| PA16 | [rust-borrow-checking](rust-borrow-checking/README.md) | 1,916 | 477 | Loans, reborrows and conflicts |
| PA17 | [rust-drop](rust-drop/README.md) | 916 | 228 | Destruction, drop order and cleanup |
| PA18 | [rust-generics](rust-generics/README.md) | 2,375 | 590 | Generic functions and instantiation |
| PA19 | [rust-traits](rust-traits/README.md) | 5,492 | 1,370 | Traits, methods and lookup |
| PA20 | [rust-trait-solving](rust-trait-solving/README.md) | 8,359 | 2,056 | Obligations and resolution |
| PA21 | [rust-generic-bounds](rust-generic-bounds/README.md) | 4,527 | 1,127 | Variance, higher-ranked bounds, associated and opaque types |
| PA22 | [rust-unsized-types](rust-unsized-types/README.md) | 1,761 | 439 | Slices, metadata and unsizing |
| PA23 | [rust-trait-objects](rust-trait-objects/README.md) | 2,330 | 581 | Dynamic dispatch and trait object layout |
| PA24 | [rust-closures](rust-closures/README.md) | 6,952 | 1,715 | Captures, calls and closure lowering |
| PA25 | [rust-constant-evaluation](rust-constant-evaluation/README.md) | 2,642 | 534 | Const calls, statics and allocation provenance |
| PA26 | [rust-language-hooks](rust-language-hooks/README.md) | 5,720 | 996 | Operators, indexing, iteration, derives and formatting |
| PA27 | [rust-unsafe-semantics](rust-unsafe-semantics/README.md) | 2,492 | 445 | Raw pointers, unions, packed access and validity |
| PA28 | [rust-intrinsics-and-atomics](rust-intrinsics-and-atomics/README.md) | 3,829 | 633 | Memory operations, numeric intrinsics, atomics and volatile access |
| PA29 | [rust-crate-metadata](rust-crate-metadata/README.md) | 2,175 | 342 | Crate identity, separate compilation and generic exports |
| PA30 | [rust-ffi](rust-ffi/README.md) | 988 | 186 | Foreign interfaces and cross-language ABI checks |
| PA31 | [rust-library-bindings](rust-library-bindings/README.md) | 11,059 | 78 | Source-declared language items, builtins and runtime services |
| PA32 | [rust-core-bootstrap](rust-core-bootstrap/README.md) | 57 | — | Pinned core and independent consumers |
| PA33 | [rust-alloc-bootstrap](rust-alloc-bootstrap/README.md) | 56 | — | Allocator interfaces, alloc and containers |
| PA34 | [rust-crate-builds](rust-crate-builds/README.md) | 715 | 76 | Crate graphs, features, editions and the reference-hosted build driver |
| PA35 | [rust-std-bootstrap](rust-std-bootstrap/README.md) | 36 | — | Platform interfaces, standard library and native consumers |
| PA36 | [rust-build-scripts](rust-build-scripts/README.md) | 16 | — | Compile and execute build scripts with the candidate compiler |
| PA37 | [rust-upstream-crates](rust-upstream-crates/README.md) | 29 | — | Original upstream crate graphs using core, alloc and std |
| PA38 | [rust-proc-macro-host](rust-proc-macro-host/README.md) | 79 | — | Host tools and procedural macro execution |
| PA39 | [rust-derive-and-attributes](rust-derive-and-attributes/README.md) | 42 | — | Derive and attribute macro expansion |
| PA40 | [rust-panic-unwinding](rust-panic-unwinding/README.md) | 63 | 9 | Panic strategies, cleanup and runtime interfaces |
| PA41 | [rust-editions](rust-editions/README.md) | 1,908 | 454 | Edition differences and remaining attribute semantics |
| PA42 | [rust-target-features](rust-target-features/README.md) | 1,020 | 78 | Target configuration, SIMD, assembly and ABI obligations |
| PA43 | [rust-async-lowering](rust-async-lowering/README.md) | 248 | 22 | Suspension, liveness and future state machines |
| PA44 | [rust-async-ownership](rust-async-ownership/README.md) | 316 | 12 | Pinning, cancellation and borrowing across suspension |
| PA45 | [rust-cargo-builds](rust-cargo-builds/README.md) | 141 | — | Offline Cargo workspaces with the candidate as RUSTC |
| own | [rust-incremental-builds](rust-incremental-builds/README.md) | 20 | — | Units that an edit leaves as they were |
| own | [rust-aarch64](rust-aarch64/README.md) | 50 | — | A second target: calls, NEON, assembly and Cargo builds for Arm64 Linux |
| own | [rust-wasi](rust-wasi/README.md) | 31 | — | A target with 32-bit words and no operating system: calls, imports, vectors and Cargo builds for WASI |
| PA46 | [rust-frontend-acceptance](rust-frontend-acceptance/README.md) | 52 | 10 | Cross-feature programs, hosted execution and full self-hosting |
| **Total** | **49 groups** | **81,568** | **15,718** | 38 case manifests and 12 suite descriptors, including both for PA46 |
