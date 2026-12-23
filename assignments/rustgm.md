# RustGM lessons and compliance tests

**First group imported.** [Rust tokens](rust-tokens/) has an independent lesson and [51 cases](../validation/suite/rust-tokens/tests/). RustGM supplies the course and validation material. The [compiler integration plan](../doc/rust-integration.md) describes the separate v1opus implementation, benchmarks and [mandatory LowIR replay](../doc/rust-integration.md#required-rust-lowir-round-trip). The remaining names are reserved until their suites enter the [active catalog](../validation/features.toml).

Use RustGM `4ded05170a5bf319fd0b878dfb882cb7cedca59a` for this inventory. Its `assignments.json` defines 46 groups for Rust 1.98.0 on Linux x86-64. Recheck the snapshot before the import. A number is meaningful only with its source and revision. The teaching order comes from RustGM regardless of the order in which we implement or merge features.

## Start with lexing

Use [utf8-decode](utf8-decode/) for the operation both frontends need. Give it a byte slice and an available length. Check one scalar, the length consumed and the precise error. Before sharing a case, establish that both callers agree about truncation, malformed continuations and error location. Run the same decoder tests against both adapters. Keep the full source files as language integration tests.

| Boundary | Shared exercise | Language-specific checks |
| --- | --- | --- |
| Bytes to characters | Decode one scalar. Exercise valid, truncated and invalid input. | Rust reports invalid UTF-8 at the original byte offset. Check C++ source diagnostics separately. |
| Source normalization | Reuse span and byte-range utilities where their contracts agree. | Rust handles BOM, CRLF and shebangs. C++ preprocessing handles line splicing and its own translation phases. |
| Tokens and literals | Consider a shared numerical conversion exercise given parsed digits and a target type. | Rust lifetimes, nested comments, raw delimiters and suffixes differ from C++ preprocessing numbers, literals and directives. |
| Lowering | Reuse the typed LowIR model, verifier and writer. | Keep distinct Rust ownership, drop, ABI and panic cases alongside C++ lifetime, exception and layout cases. |

A shared exercise has one stable ID and one reviewed scaffold. Record each originating case, including cases from both languages that reduce to the same example. Deduplicate the exercise only after both adapters pass their original suites. A language-specific lesson can supply the shared operation or explicitly use a prior submission.

## How to import the material

1. **Freeze the inputs.** Index the Git tree by revision, path, mode and blob hash. Record the origin, feature, unit, invocation, expected output files and license for each case. Reconcile every file with a case or a named support role. Include handouts, companion inventories, release batches, configuration, third-party attribution and checksums. Preserve the original bytes of inputs and expected results. Track handout edits and link rewrites separately. Keep receipts with source hashes as provenance without bringing along the referenced implementation.
2. **Give the suites stable names.** Extend [features.py](../tools/features.py) to distinguish source, original number and runner. The key for staging is the pair, for example `(rustgm, 1)` or `(cppgm, 1)`. Both reference paths can end in `pa1`. Use separate temporary roots if a fixture requires its old layout. In the repository keep only named directories. Resolve legacy references in manifests, links and commands through the map, never by substituting numbers inside test programs or expected output.
3. **Implement the runners in urustc.** Keep one feature selector and dispatch to the appropriate harness. Read the RustGM runner contracts and implement their checks locally. Text cases compare stdout, stderr and exit status byte for byte under the recorded edition, flags, environment and path rules. Use dedicated runners for hosted programs, crate graphs, build scripts, macros, Cargo and bootstrap. A group may require several runners. In particular, PA31 has supplemental grading inputs and PA46 has ordinary tests as well as the self-build. Missing tools, missing references and unclaimed fixtures must be visible in the report.
4. **Reconcile before activation.** First replay the unchanged inputs against the recorded contract, then run the integrated compiler. Publish counts by feature and runner with every mismatch identified. Reduce differences to a case and review the language rule, expected diagnostics or optimization bound independently. Keep genuine oracle corrections as explicit changes with original hashes. Never bless a candidate's output on import. Keep the C++ historical reference, counts and bootstrap independent.

Count additional maintainer material separately. Review `tests/reductions` and `tests/backend` for distinct programs and negative controls. Match them against existing urustc regressions before adding cases. RustGM marks `tests/porting` as dormant. Recover observable requirements from its 1,651 entries and the active suite registrations without importing their implementation-bound test modules. Keep private compiler invariants beside their owning urustc passes. Record each disposition as covered, new test, or still open.

## Teaching order and prerequisites

Keep three decisions separate.

* **Course order** follows the current RustGM groups below. Provide a named reading index for every imported handout. When a group splits, list its lessons explicitly in the track. Lesson IDs survive insertions, merges and changes of order.
* **Implementation dependencies** come from the early handouts and the 43 units with 149 direct edges in `assignment-plan.json` for PA25–46. Preserve each unit's owner, inputs and exit checks. Validate missing IDs and cycles. For instance, `declarations` enables `source-declarations`, which `const-callables` needs alongside `const-machine` and `const-memory`. Building everything in numeric order would miss those prerequisites.
* **What the student writes** belongs in [lesson.toml](utf8-decode/lesson.toml). A pattern-matching lesson can supply typed bodies, layout and LowIR builders and ask for the decision tree. A LowIR lesson can supply typed test inputs. A student who understands ownership can start with the supplied interfaces. Only explicitly cumulative tracks should consume an earlier solution.

Run `python3 tools/features.py --course rustgm` for the imported handouts. The default `--course` still selects C++. For the full sequence, check each RustGM stage resolves to exactly one owner. A merged lesson can reference several origins and appear once at its first eligible position.

Use the [track exporter](../tools/export_assignment.py). Keep each handout and its contract under `assignments/<lesson-id>/`, with links to its named validation groups. Extend the [Rust track](tracks/rust.toml) when the next scaffolds are reviewed. For example, the next two groups would give this order.

```toml
title = "Rust source and tokens"
lessons = ["utf8-decode", "rust-tokens", "rust-literals", "rust-token-trees"]
```

The full course track should list every lesson in RustGM order. For an export, use `--track` and check `--preview` first. Only the output gets prefixes such as `01-utf8-decode/` and `02-rust-tokens/`. Verify that an individual export and the corresponding track directory have identical content. Run each outside Git and check the starter fails the intended cases and a completed implementation passes. Copy only declared fixtures and supplied services. A reading index may include future exercises. A requested export must report any missing exercises before writing files.

## Proposed feature directories

Each row names one test owner under `validation/suite/`. A row may support several smaller lessons. The last group owns three units, `frontend-acceptance`, `self-hosting` and `complete-self-hosting`. Keep `rust-self-hosting` as a separately runnable check under that owner. Keep one copy of the shared inputs.

The file column counts tracked entries under each `tests/` tree. The case column counts entries in its top-level `manifest.json`. A dash means the group uses other runners. The total excludes additional executions such as hosted consumers and rebuilds.

| RustGM | Feature ID | Files | Manifest cases | Scope |
| --- | --- | ---: | ---: | --- |
| PA1 | [rust-tokens](../validation/suite/rust-tokens/) | 206 | 51 | Active. Rust source normalization, token spans, identifiers and delimiters. |
| PA2 | `rust-literals` | 571 | 142 | Literal values, escapes and suffixes. Compare numeric conversion contracts. |
| PA3 | `rust-token-trees` | 376 | 93 | Delimited trees and attributes |
| PA4 | `rust-expressions` | 822 | 205 | Expression and statement parsing |
| PA5 | `rust-items-and-patterns` | 986 | 246 | Items, type syntax and pattern parsing |
| PA6 | `rust-name-resolution` | 1,123 | 272 | Modules, imports, namespaces and visibility |
| PA7 | `rust-macro-matching` | 750 | 187 | Declarative macro matchers and captures |
| PA8 | `rust-macro-expansion` | 801 | 191 | Crate expansion and hygiene |
| PA9 | `rust-type-inference` | 833 | 207 | Type constraints and inference |
| PA10 | `rust-typed-bodies` | 388 | 96 | Control flow, places, temporaries and evaluation order |
| PA11 | `rust-procedural-lowering` | 780 | 194 | Procedural Rust to the shared LowIR model |
| PA12 | `rust-aggregate-layout` | 599 | 149 | Structs, enums and ABI layout. Reuse target data where compatible. |
| PA13 | `rust-pattern-matching` | 3,329 | 830 | Pattern semantics and match lowering |
| PA14 | `rust-moves` | 514 | 128 | Move paths and definite initialization |
| PA15 | `rust-lifetimes` | 1,078 | 269 | Regions, elision and outlives contracts |
| PA16 | `rust-borrow-checking` | 1,916 | 477 | Loans, reborrows and conflicts |
| PA17 | `rust-drop` | 916 | 228 | Destruction, drop order and cleanup |
| PA18 | `rust-generics` | 2,375 | 590 | Generic functions and instantiation |
| PA19 | `rust-traits` | 5,492 | 1,370 | Traits, methods and lookup |
| PA20 | `rust-trait-solving` | 8,359 | 2,056 | Obligations and resolution |
| PA21 | `rust-generic-bounds` | 4,527 | 1,127 | Variance, higher-ranked bounds, associated and opaque types |
| PA22 | `rust-unsized-types` | 1,761 | 439 | Slices, metadata and unsizing |
| PA23 | `rust-trait-objects` | 2,330 | 581 | Dynamic dispatch and trait object layout |
| PA24 | `rust-closures` | 6,952 | 1,715 | Captures, calls and closure lowering |
| PA25 | `rust-constant-evaluation` | 2,642 | 534 | Const calls, statics and allocation provenance |
| PA26 | `rust-language-hooks` | 5,720 | 996 | Operators, indexing, iteration, derives and formatting |
| PA27 | `rust-unsafe-semantics` | 2,492 | 445 | Raw pointers, unions, packed access and validity |
| PA28 | `rust-intrinsics-and-atomics` | 3,829 | 633 | Memory operations, numeric intrinsics, atomics and volatile access |
| PA29 | `rust-crate-metadata` | 2,175 | 342 | Crate identity, separate compilation and generic exports |
| PA30 | `rust-ffi` | 988 | 186 | Foreign interfaces and cross-language ABI checks |
| PA31 | `rust-library-bindings` | 11,059 | 78 | Source-declared language items, builtins and runtime services |
| PA32 | `rust-core-bootstrap` | 57 | — | Pinned core and independent consumers |
| PA33 | `rust-alloc-bootstrap` | 56 | — | Allocator interfaces, alloc and containers |
| PA34 | `rust-crate-builds` | 715 | 76 | Crate graphs, features, editions and the reference-hosted build driver |
| PA35 | `rust-std-bootstrap` | 36 | — | Platform interfaces, standard library and native consumers |
| PA36 | `rust-build-scripts` | 16 | — | Compile and execute build scripts with the candidate compiler |
| PA37 | `rust-upstream-crates` | 29 | — | Original upstream crate graphs using core, alloc and std |
| PA38 | `rust-proc-macro-host` | 79 | — | Host tools and procedural macro execution |
| PA39 | `rust-derive-and-attributes` | 42 | — | Derive and attribute macro expansion |
| PA40 | `rust-panic-unwinding` | 63 | 9 | Panic strategies, cleanup and runtime interfaces |
| PA41 | `rust-editions` | 1,908 | 454 | Edition differences and remaining attribute semantics |
| PA42 | `rust-target-features` | 1,020 | 78 | Target configuration, SIMD, assembly and ABI obligations |
| PA43 | `rust-async-lowering` | 248 | 22 | Suspension, liveness and future state machines |
| PA44 | `rust-async-ownership` | 316 | 12 | Pinning, cancellation and borrowing across suspension |
| PA45 | `rust-cargo-builds` | 141 | — | Offline Cargo workspaces with the candidate as RUSTC |
| PA46 | `rust-frontend-acceptance` | 52 | 10 | Cross-feature programs, hosted execution and full self-hosting |
| **Total** | **46 groups** | **81,467** | **15,718** | 38 case manifests and 9 suite descriptors, including both for PA46 |
