# Bringing the RustGM suites into urustc

**Planned import.** Keep one catalog of compiler features. A source identifier such as `rustgm:1` or `cppgm:1` records where a case came from. Those two groups can contribute cases to one lesson and still have different test drivers. This plan reserves names for all 45 RustGM groups. The active catalog only lists suites available in this repository.

## Start with lexing

Use [utf8-decode](utf8-decode/) for the operation both frontends need. Give it a byte slice and an available length. Check one scalar, the length consumed and the precise error. Before sharing a case, establish that both callers agree about truncation, malformed continuations and error location. Run the same decoder tests against both adapters. Keep the full source files as language integration tests.

| Boundary | Shared exercise | Language-specific checks |
| --- | --- | --- |
| Bytes to characters | Decode one scalar. Exercise valid, truncated and invalid input. | Rust reports invalid UTF-8 at the original byte offset. Check C++ source diagnostics separately. |
| Source normalization | Reuse span and byte-range utilities where their contracts agree. | Rust handles BOM, CRLF and shebangs. C++ preprocessing handles line splicing and its own translation phases. |
| Tokens and literals | Consider a shared numerical conversion exercise given parsed digits and a target type. | Rust lifetimes, nested comments, raw delimiters and suffixes differ from C++ preprocessing numbers, literals and directives. |
| Lowering | Reuse the typed LowIR model, verifier and writer. | Keep distinct Rust ownership, drop, ABI and panic cases alongside C++ lifetime, exception and layout cases. |

A shared exercise has one stable ID and one reviewed scaffold. Record each originating case, including cases from both languages that reduce to the same example. Deduplicate the exercise only after both adapters pass their original suites. A language-specific lesson can supply the shared operation or explicitly use a prior submission.

## Import order and evidence

The planning snapshot is RustGM `b1cb99cca92c84de749c6feabff303016dbbfb26`. Its `assignments.json` describes 45 stages for Rust 1.98.0, including 19 marked `implemented-draft`. The 69,448 Git entries under the 45 test directories include support and expected files. Each test can contribute several files.

1. **Inventory the chosen revision.** Reconcile the table below against `assignments.json`, `assignment-plan.json`, the per-stage and per-unit manifests, handouts and runner registrations. Check all paths using NUL-delimited Git output. Preserve attribution, third-party checksums, expected bytes, flags, toolchain profiles and failure statuses. Keep generated outputs and host configuration outside the import.
2. **Bring up the Rust runner separately.** Start with tokens and literals. Preserve each group's reference format and exact invocation. Stage RustGM's old aliases in an isolated Rust working directory so its `pa1` can never shadow the C++ harness. Record the source revision and fixture tree separately. Import each group only when its input inventory and test count reconcile. Keep the existing C++ strict and historical results reproducible.
3. **Follow actual dependencies.** Use the original stage requirements for PA1–24. Preserve the 42 component IDs and 138 direct edges across PA25–45 from the upstream unit plan. For example, PA29 declarations precede PA31 source declarations, which feed PA25 constant callables. The graph orders implementation work. Resolve each lesson's [student work and supplied services](feature-map.md#lesson-dependencies) separately, and let tracks choose their own teaching order.
4. **Integrate and measure.** Compare focused cases and end-to-end output against the imported expectations before sharing a lesson or implementation. Put Rust validation, host tools, platform dependencies, library builds and bootstrap in explicit CI jobs. Report frontend coverage and performance separately. Retain the frozen C++ bootstrap and its checksums.

## Candidate directories

The first move preserves source ownership. Split or combine lessons as the contracts become clear. The file counts are from the planning snapshot and should be recomputed at import.

| RustGM | Proposed directory | Files under tests | Scope and possible reuse |
| --- | --- | ---: | --- |
| PA1 | `rust-tokens` | 206 | Rust source normalization, token spans, identifiers and delimiters. Share UTF-8 decoding first. |
| PA2 | `rust-literals` | 571 | Literal values, escapes and suffixes. Compare numeric conversion contracts. |
| PA3 | `rust-token-trees` | 376 | Delimited trees and attributes |
| PA4 | `rust-expressions` | 814 | Expression and statement parsing |
| PA5 | `rust-items-and-patterns` | 946 | Items, type syntax and pattern parsing |
| PA6 | `rust-name-resolution` | 1,075 | Modules, imports, namespaces and visibility |
| PA7 | `rust-macro-matching` | 734 | Declarative macro matchers and captures |
| PA8 | `rust-macro-expansion` | 581 | Crate expansion and hygiene |
| PA9 | `rust-type-inference` | 817 | Type constraints and inference |
| PA10 | `rust-typed-bodies` | 328 | Control flow, places, temporaries and evaluation order |
| PA11 | `rust-procedural-lowering` | 772 | Procedural Rust to the shared LowIR model |
| PA12 | `rust-aggregate-layout` | 503 | Structs, enums and ABI layout. Reuse target data where compatible. |
| PA13 | `rust-pattern-matching` | 3,249 | Pattern semantics and match lowering |
| PA14 | `rust-moves` | 498 | Move paths and definite initialization |
| PA15 | `rust-lifetimes` | 826 | Regions, elision and outlives contracts |
| PA16 | `rust-borrow-checking` | 1,420 | Loans, reborrows and conflicts |
| PA17 | `rust-drop` | 834 | Destruction, drop order and cleanup |
| PA18 | `rust-generics` | 2,096 | Generic functions and instantiation |
| PA19 | `rust-traits` | 5,067 | Traits, methods and lookup |
| PA20 | `rust-trait-solving` | 6,795 | Obligations and resolution |
| PA21 | `rust-generic-bounds` | 3,595 | Variance, higher-ranked bounds, associated and opaque types |
| PA22 | `rust-unsized-types` | 1,576 | Slices, metadata and unsizing |
| PA23 | `rust-trait-objects` | 1,722 | Dynamic dispatch and trait object layout |
| PA24 | `rust-closures` | 3,299 | Captures, calls and closure lowering |
| PA25 | `rust-constant-evaluation` | 2,458 | Const calls, statics and allocation provenance |
| PA26 | `rust-language-hooks` | 4,127 | Operators, indexing, iteration, derives and formatting |
| PA27 | `rust-unsafe-semantics` | 2,324 | Raw pointers, unions, packed access and validity |
| PA28 | `rust-intrinsics-and-atomics` | 3,817 | Memory operations, numeric intrinsics, atomics and volatile access |
| PA29 | `rust-crate-metadata` | 1,860 | Crate identity, separate compilation and generic exports |
| PA30 | `rust-ffi` | 945 | Foreign interfaces and cross-language ABI checks |
| PA31 | `rust-library-bindings` | 10,956 | Source-declared language items, builtins and runtime services |
| PA32 | `rust-core-bootstrap` | 41 | Pinned core and independent consumers |
| PA33 | `rust-alloc-bootstrap` | 33 | Allocator interfaces, alloc and containers |
| PA34 | `rust-crate-builds` | 627 | Editions, crate graphs, features, configuration and build scripts |
| PA35 | `rust-upstream-crates` | 29 | Original upstream crate acceptance across library profiles |
| PA36 | `rust-std-bootstrap` | 34 | Platform and standard library bootstrap |
| PA37 | `rust-self-hosting` | 2 | Reproducible compiler generations and oracle replay |
| PA38 | `rust-proc-macro-host` | 77 | Host tools and procedural macro execution |
| PA39 | `rust-derive-and-attributes` | 27 | Derive and attribute macro expansion |
| PA40 | `rust-panic-unwinding` | 37 | Panic strategies, cleanup and runtime interfaces |
| PA41 | `rust-editions` | 1,778 | Edition differences and remaining attribute semantics |
| PA42 | `rust-target-features` | 1,003 | Target configuration, SIMD, assembly and ABI obligations |
| PA43 | `rust-async-lowering` | 235 | Suspension, liveness and future state machines |
| PA44 | `rust-async-ownership` | 286 | Pinning, cancellation and borrowing across suspension |
| PA45 | `rust-frontend-acceptance` | 52 | Full self-hosting, upstream acceptance, debug locations and scaling |
