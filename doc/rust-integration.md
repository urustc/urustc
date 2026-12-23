# Integrating Rust into urustc

Start with `rust-tokens` and the complete v1opus compiler in an isolated workspace. Measure the existing in-process LowIR path before changing it. The first target is Rust 1.98.0 on Linux x86-64. Broader target support needs independent evidence.

## What comes from each project

| Source at planning time | Bring into urustc | Keep out |
| --- | --- | --- |
| RustGM `4ded05170a5bf319fd0b878dfb882cb7cedca59a` | [Named course map](../assignments/rustgm.md), handouts, dependency records, fixtures, expected results, benchmark inputs, attribution and source locks | Maintainer and starter implementations, grader or build scripts, backend bundles, compiler binaries, history and generated work directories |
| v1opus `urustc-integration` at `139c392447f51699a8327a559ed3c80bc54bca72` | Reviewed Rust implementation from `src/`, its unit tests and selected regression inputs | Course layout, compatibility backend, generated workspace, toolchain pins and work directories |
| urustc v0.15.9 | Existing crates, LowIR, optimizer, code generators, CLI, validation, lesson exporter, packaging and benchmark infrastructure | A second compiler distribution or a separately pinned copy of urustc |

Use these revisions to reproduce the initial comparison. At import, record the selected commits, licenses and file inventories and review any changes since this snapshot. Bring in selected files from each source, with separate commits for material and implementation. Keep test programs, including build scripts that are themselves test inputs, in the fixture tree. Write the runner and orchestration in urustc.

RustGM alone defines the course order. V1opus can stay on its own curriculum. Its bootstrap helper reads an old `obj/pa37` receipt. Replace that assumption with a manifest of the frozen source graph. In today's course PA37 covers upstream crate consumers and the complete self-build belongs to PA46.

## First change to land

1. **Establish controls.** Build the unchanged v1opus integrated target against the same urustc revision as the candidate. Its helper checks a v0.15.8 pin. Use an isolated workspace and explicitly record the v0.15.9 override. Keep the old build as a diagnostic control for the two optimizer regressions. Freeze invocations, source hashes, stack and panic settings, compiler version, sysroot inputs and outputs. Run the 55 small integration probes as a separate compatibility inventory.
2. **Exercise the full import path with tokens.** Map RustGM's 206 tracked test files to `rust-tokens`, reconcile its 51 cases and run `--emit-tokens` through the proposed selector. Include malformed input, spans and upstream attribution. Exercise a standalone lesson export, its ordered track equivalent and a missing-service failure. Query C++ and Rust token suites together to test source isolation.
3. **Get an executable comparison early.** In a private integration workspace assemble the complete v1opus Rust path with the existing crates. Start with the Rust-only entry point. Test a small Rust program through typed LowIR, emit text for inspection, link and run it. Compare the same program with the control and run the core workload. Keep the frontend out of normal builds until the crate boundaries and audits pass.

The first review should be small enough to inspect the path of one case. For example, `pa1/tests/spec/100-bom.rs` becomes `validation/suite/rust-tokens/tests/spec/100-bom.rs` with its three expected files. The proposed command `make validation FEATURES="rust-tokens"` should run all 51 cases from a clean checkout. The same feature name should select the packaged suite. The course can then migrate in batches while the complete implementation is tested as a unit.

## Where the code goes

The [dependency checker](../tools/boundaries.py) already permits `frontend-rust` to depend on `common` and `lowir`. The driver may depend on both frontends and code generation. Add its missing frontend dependency behind an explicit build selection and forward the telemetry setting. Keep the C-facing process entry points in `crates/c-api/bin/` thin. Keep those edges. Preserve the minimal Rust-only dependency graph for bootstrapping even when the production `urc` command also handles C and C++.

| V1opus responsibility | Proposed owner | First change |
| --- | --- | --- |
| Source, lexer, literals, token trees, attributes, parser, expansion and names | `crates/frontend-rust/src/` | Retain spans, interning and hygiene. Group token operations by purpose and use `diagnostics` for `diag`. |
| Types, bodies, constants, ownership, regions, loans, drops, monomorphization and metadata | `frontend-rust` | Preserve each pass's state. Review `mono` → `monomorphization` and `cfg` → `configuration` after the mechanical move. Keep Rust-specific library bindings here. |
| `lower/`, private `lowir/`, `backend/{body,values,records,asm,typed}.rs` | `frontend-rust/src/lower/` and `crates/lowir` | Name the Rust lowering representation and its conversion explicitly. Preserve fact propagation and the textual reference output while moving construction onto shared builders. |
| `src/urustc.rs`, argument parsing, files, processes, archives, Cargo invocation, sysroot installation and linking | `crates/driver/src/` and the existing host services | Split CLI effects from the Rust session. Keep language options and ownership of a compilation in the frontend. Route finished programs through the driver. |
| `arena.rs`, compiler thread setup and stack policy | `memory`, `host` and driver startup | Isolate allocator mechanics and OS interfaces behind audited safe entry points. Preserve the large compiler stack and fallback behavior. Measure before changing the allocator. |
| Host procedural macros and runtime support | Rust expansion logic in the frontend, host execution in the driver, target support in `runtime` | Specify the wire contract, supply an independent server and test the process boundary before enabling hosted macros. |

### Decisions that affect correctness and speed

* **Keep the typed path.** V1opus already builds a library from `src/main.rs`. Its binary installs a callback to `compile_object_with_sections`. Preserve optimization level, PIC, function and data sections, symbol order, unwind behavior and the lifetime of the program. Move the callback into the compilation session so multiple invocations can coexist. Omit `backend/abi.rs`, `backend/locate.rs` and the external pin search. No ABI bump is needed to consume a Rust API within one workspace.
* **Consolidate one representation at a time.** V1opus still constructs a private typed program and repacks records for urustc. Measure allocation, conversion and verification costs separately. Replace duplicate symbol, type, signature and assembly conversions in small steps. Compare the verifier, text, native object, diagnostics and self-build after each. Keep the text route available for course checks. Preserve Rust-specific metadata, panic personalities and drop behavior.
* **Keep global effects out of the library.** V1opus sets a global allocator in its crate root and reserves a 256 MiB thread stack. Test a Rust-only executable first. Keep allocator selection for C++, WASI and C API users independent of linking a frontend. Review actual unsafe operations separately from unsafe Rust text inside fixtures. Retain the existing three unsafe exceptions and the review ledger.
* **Check provenance even inside v1opus.** Of 596 tracked files under `src/`, one exactly matches a RustGM implementation blob in the inspected `dev/`, `student/` and `shared/` trees. Omit `src/expand/procedural/protocol.rs` and define the protocol independently from its contract. The original export also supplies a server from `dev/proc-macro-server`. Its sources stay out. Check generated Unicode tables, embedded sources and near duplicates before inclusion.
* **Deduplicate by behavior.** Start with UTF-8, target definitions, byte conversion, diagnostics plumbing and file utilities. Keep normalization, literal rules, edition handling and borrow semantics language-specific. Compare identifier tables and hashing on empty input, core and a real crate graph before choosing shared containers. Run the workspace formatter, size checks, Clippy, duplicate scan and safety audit on each group of moves.

### First cleanup candidates

The [quality checker](../tools/quality.py) found no size violations across the 596 files using the implementation limit. Its normalized function comparison found five groups for review within v1opus or across the workspace. Recheck after formatting and after each move.

| Finding | Action and test |
| --- | --- |
| `literal::IntTy::from_suffix` and `types::repr::int_named` map the same twelve strings to the same type | Use one integer-name table. Cover all names and invalid spellings through both literals and representation attributes. |
| Capture analysis and discard lints recognize all assignments. The helper in `lower/returned.rs` only recognizes compound assignments. | Put distinct assignment and compound-assignment predicates on the syntax operator. Test plain assignment, compound assignment and a non-assignment through each caller. |
| Two generated Unicode tables request formatting exemptions. A third scanner hit is a token sequence in the source string of an expansion test. | Regenerate the XID and NFC tables in accepted format with version, generator and license recorded. Keep the exact expansion case as a fixture. |
| `driver/hosted/allocator.rs` is embedded target code. `arena.rs` allocates memory for the compiler itself. | Package the target support with its own ABI tests. Audit the compiler allocator separately and compare its cost on core. |

The normalized duplicate scan also pairs unrelated matches over different enums. Use it to locate code for review. Sharing a textual pattern alone would couple unrelated passes.

## Import batches and acceptance

| Batch | Scope | What must pass before expanding coverage |
| --- | --- | --- |
| Named fixtures and Rust command | Tokens, literals, token trees and syntax through item parsing | Per-case byte comparison, independent course export, source-only build and existing C++ command tests |
| Semantic analysis and lowering | Names through closures, followed by the unit graph for constants, hooks, unsafe language, intrinsics, crate metadata, FFI and library bindings | Positive and negative diagnostics, checked LowIR, cross-crate behavior and runtime oracles at the required levels |
| Libraries and real builds | Core, alloc, editions, crate graphs, std, build scripts, upstream crates and macros | Frozen source inputs, per-consumer outcomes, reproducible metadata and object linking, independent host protocol tests |
| Full language and Cargo | Unwinding, edition and target cases, async, offline workspaces and cross-feature acceptance | Candidate-built dependencies, scripts and macros, hosted success and failure cases, no compiler fallback |
| Rebuild and release | Rust-only bootstrap followed by the actual shipping compiler graph | Stage convergence, all ordinary suites replayed, performance comparisons and offline package tests |

Run the focused feature and its consumers on each move. Batch complete suite runs at the boundaries in this table. Keep renames separate from changes in behavior so a regression can be bisected. Use the unit graph for ordering within and across rows. Report missing capabilities before activating a suite. V1opus records 29 differences against an older export in its PA37 notes. Reproduce them against the new RustGM cases before classifying them. They confer no waivers. Retain targeted coverage for boolean byte copies, disjoint field tests and unwind cleanup values.

### Command and bootstrap

First route an explicit Rust invocation through a minimal driver built with the Rust frontend alone. Preserve the process entry's original executable name when dispatching in `urc-driver`. Then add `.rs` and `-x rust` selection to `urc`, and use the existing `urustc` alias for Cargo's `RUSTC` entry point. Preserve `cppgm`, C and C++ defaults and the existing stage tools. Test probes such as version and target queries, mixed input errors, archive and dependency output, and an offline Cargo workspace. Keep Rust-only host dependencies out of the WASI build until validated.

V1opus's integration helper starts with eight urustc crates, its frontend and a small application. Capture that graph as a fast check. Generate the next graph from the workspace and selected features. Include all crates and generated inputs required by the actual distributed compiler, including non-Rust language support when linked. Run the following checks on Linux x86-64.

1. Build stage 0 with pinned rustc. Freeze sources, configuration, paths, environment, library inputs and link recipe. Build stage 1 with stage 0 and stage 2 with stage 1 on identical inputs at `-O3`. Permit the declared host linker and C runtime. Verify that rustc supplies no compiled Rust code to the graded rebuilds.
2. Compare per-unit LowIR, link inputs, objects and the linked compiler. Require exact convergence and zero bring-up records. Prove the check rejects a deliberately perturbed executable and a nonzero record.
3. Run every ordinary suite with stage 1, including hosted graphs, build scripts, Cargo and macro crates. Exclude only the recursive rebuild itself. Exercise C++ workloads with the rebuilt compiler and preserve the independent C++ and WASI bootstrap checks.

A successful standalone frontend rebuild is useful evidence. Public launch waits for the full frontend and the shipping compiler to pass the final graph.

## Rust benchmarks

Register named workloads beside the existing [benchmark catalog](../validation/suite/benchmarks/). Use the same queue, per-host reports and badge publication. Run new workloads in reporting mode until the baseline is repeatable. Start with a separate Rust table and retain a revision link and coverage count for every result.

| Question | Frozen inputs | Comparison |
| --- | --- | --- |
| What does compilation cost? | Empty and tiny crates, tokenizer and parser inputs, macro expansion, trait solving, borrow checking, generic instantiation and a diagnostic-heavy failure | Separate startup, frontend-only, LowIR emission, object generation and linking. Compare v1opus and the integrated compiler under equivalent settings. |
| Does it scale? | Original core, alloc, std, the frontend itself, and pinned RustGM upstream graphs with itoa, memchr, serde_core, serde_json and Unicode crates | Measure cold graph builds and individual crates with fixed dependencies separately. Record peak RSS and output sizes. Check the exact features and dependency graph. |
| What happens in real applications? | Start with RustGM's mixed-edition and Serde Cargo workspaces. Add a JSON round trip, a text search over a fixed corpus and a Unicode normalization run. Evaluate a pinned ripgrep release as a larger command-line build once its dependencies work. | Run unmodified upstream sources and fixed inputs offline. Record revisions, licenses, features and checksums. Compare application output, build cost, runtime and executable size with rustc. |
| How good is the generated code? | RustGM's six `tests/codegen/*.rs` inputs with all 21 cases, including scan, tree, snapshot, journal, table and seven lowering workloads | Compare runtime, instructions and text size with pinned rustc at matched target, panic strategy and optimization level. Validate outputs and checksums before timing. |
| Does self-compilation make a fast compiler? | One frozen core input compiled by the rustc-built and self-built versions of the **same compiler source** | Report the stage-2 core build ratio and the two raw measurements. Also replay a frozen LowIR input separately to isolate backend compile cost. |
| Did shared work hurt C++? | Existing syntax, `-O0` and optimized compilation, public programs, simdjson scalar and compiler rebuilds | Retain existing baselines and execution checks. Keep C++ and Rust results separate. |

Use a small pull-request selection covering tokens, a generic program, an error, one cross-crate client and the current regression cases. Run the full matrix on scheduled and release builds. For code generation start with `-O0` and `-O3`, and include intermediate levels for optimizer-sensitive cases. Save toolchain versions, CPU model, input and output digests, flags, optimization profiles, elapsed time, user cycles, retired instructions and peak memory. Alternate paired runs on comparable cores and repeat noisy results. Keep Intel and AMD reports separate. An unsupported case is a visible gap. A failed compile or incorrect answer cannot contribute a speedup. Compare a fixed case set and report omissions so a smaller suite cannot improve the aggregate by dropping slow programs.

Keep student tests focused on observable behavior and documented optimization limits. Put detailed instruction and timing comparisons in maintainer reports. For a mechanical move, investigate any change in generated output. For intentional optimizations, compare execution against independent expectations and require exact same-revision bootstrap convergence.

## Packaging

Keep the source archive buildable offline. Include the named fixture suites, lesson exports, benchmark inputs and their required support in source-with-tests. Verify both from unpacked directories without Git, a RustGM checkout or a preinstalled v1opus compiler. Document any separately provisioned pinned library sources and licensed upstream inputs. Keep the existing C++ downloads and ABI usable throughout. Advertise Rust support only for combinations exercised by CI.
