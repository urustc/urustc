# Integrating Rust into urustc

The [complete course](../assignments/rustgm.md) is imported. The pilot measures the complete v1opus compiler in an isolated workspace before the implementation moves. The first target is Rust 1.98.0 on Linux x86-64. Broader target support needs independent evidence.

## What comes from each project

| Source at planning time | Bring into urustc | Keep out |
| --- | --- | --- |
| RustGM `4ded05170a5bf319fd0b878dfb882cb7cedca59a` | [Named course map](../assignments/rustgm.md), handouts, dependency records, fixtures, expected results, benchmark inputs, attribution and source locks | Maintainer and starter implementations, grader or build scripts, backend bundles, compiler binaries, history and generated work directories |
| v1opus `urustc-integration` at `139c392447f51699a8327a559ed3c80bc54bca72` | Reviewed Rust implementation from `src/`, its unit tests and selected regression inputs | Course layout, compatibility backend, generated workspace, toolchain pins and work directories |
| urustc v0.15.9 | Existing crates, LowIR, optimizer, code generators, CLI, validation, lesson exporter, packaging and benchmark infrastructure | A second compiler distribution or a separately pinned copy of urustc |

Use these revisions to reproduce the initial comparison. Review any subsequent changes at implementation import. Bring in selected files from each source, with separate commits for material and implementation. Keep test programs, including build scripts that are themselves test inputs, in the fixture tree. Write the runner and orchestration in urustc.

RustGM defines the course order. V1opus can stay on its own curriculum. Its bootstrap helper reads an old `obj/pa37` receipt. Replace that assumption with a manifest of the frozen source graph. In today's course PA37 covers upstream crate consumers and the complete self-build belongs to PA46.

## First course replay

The frozen RustGM control passed 15,718 of 15,718 ordinary cases in both the checkout and the ordered export. The new runner compared 10,825 text results and 4,893 native executions. These numbers exclude all supplemental and whole-graph checks. The [runner guide](../assignments/rustgm.md#running-tests) lists the remaining contracts.

The isolated v1opus build passed 15,659 cases. Investigate the remaining 59 at implementation import. Eight programs expected to fail were accepted, five expected to pass were rejected, 26 diagnostics differed and 20 outputs differed. No expected results were updated and none of these differences are waived.

| Feature | Differences |
| --- | ---: |
| [rust-borrow-checking](../validation/suite/rust-borrow-checking/tests/) | 6 |
| [rust-closures](../validation/suite/rust-closures/tests/) | 20 |
| [rust-constant-evaluation](../validation/suite/rust-constant-evaluation/tests/) | 1 |
| [rust-drop](../validation/suite/rust-drop/tests/) | 7 |
| [rust-editions](../validation/suite/rust-editions/tests/) | 3 |
| [rust-generic-bounds](../validation/suite/rust-generic-bounds/tests/) | 4 |
| [rust-generics](../validation/suite/rust-generics/tests/) | 7 |
| [rust-library-bindings](../validation/suite/rust-library-bindings/tests/) | 2 |
| [rust-panic-unwinding](../validation/suite/rust-panic-unwinding/tests/) | 1 |
| [rust-trait-objects](../validation/suite/rust-trait-objects/tests/) | 2 |
| [rust-trait-solving](../validation/suite/rust-trait-solving/tests/) | 6 |

Rerun the manifests against the selected v1opus revision before classifying any failure. Preserve the independent contract while deciding whether a compiler fix or a reviewed reference change is appropriate. Two input digests recorded in the RustGM generic-bounds manifest are already stale for the two `family-receiver-bound.rs` cases. Their imported files match the original Git tree. Leave both manifest entries intact pending review.

## Token pilot

The [Rust token lesson](../assignments/rust-tokens/README.md) and [named suite](../validation/suite/rust-tokens/) use one copy of RustGM's 51 cases. The 206 files under `tests/` preserve the Git tree recorded in [provenance.json](../validation/suite/rust-tokens/provenance.json), including the 18 upstream inputs. The driver scaffold and Perl runner were written here. The public build still lacks a Rust compiler. CI checks the inventory, malformed fixtures, starter failures and offline exports independently of the private implementation.

For a local run, set `V1OPUS` to a clean checkout of the implementation revision above. From this repository build into a separate workspace. The pilot used urustc v0.15.9 (`e0587e98bfd0134f26d4345c32466593186ebf33`) with rustc 1.98.0. The explicit override selects these crates in place of the helper's v0.15.8 pin. Keep both source trees unchanged during the run.

~~~sh
python3 "$V1OPUS/student.tests/urustc-build.py" --release --any-revision \
  --urustc "$PWD" --work "$PWD/target/rust-integration"
make validation FEATURES=rust-tokens
make validation FEATURES="rust-tokens preprocessing-tokens"
~~~

Use `RUST_COMPILER=/absolute/path/to/rustgm` to select an existing integrated build. A missing compiler is an error. The two original PA1 groups ran together with 51/51 Rust and 67/67 C++ passes. The isolated driver also passed 55/55 v1opus probes. The Rust-only graph with eight urustc crates rebuilt at `-O3 --overflow-checks=no`. Stage 1 and stage 2 had identical objects, native link manifests and linked compiler bytes. Both passed all 51 token cases. The shipping graph remains a separate milestone.

### First core measurements

Three alternating pairs on an Intel Xeon E5-2696 v4, Linux x86-64, compiled the same Rust 1.98.0 core sources with edition 2024, `core@core_1_98_88d9` and source profile `module-body-operations-v14`. Compare the same source built by rustc and by the integrated compiler. Each row uses medians of user instructions and elapsed seconds. The host was shared and wall times varied. For each mode the output, crate metadata and link manifest matched across all runs.

| Core workload | rustc-built | Self-built | Extra instructions |
| --- | --- | --- | --- |
| Course LowIR emission | 14.331 billion, 5.44 s | 15.803 billion, 5.42 s | 10.27% |
| Direct object at `-O3` | 25.424 billion, 12.34 s | 27.273 billion, 13.83 s | 7.27% |

The second row is the stage-2 core code generation comparison. These values establish the initial gap between compiler builds. Measure the cost of integration separately against this same isolated build.

## Required Rust LowIR round trip

Add a maintainer check alongside the direct v1opus backend as soon as it lands. Follow the [C++ library check](../validation/suite/scripts/test_lowir_library.py) with exact objects enabled. Every optimization must be reproducible from public LowIR. Writing and reading text can take longer. It must never cost optimization opportunities or require private Rust compiler state.

1. Lower once and capture the **verified, pre-optimization** program at the direct backend boundary. Compile it in memory. Write that same input through the public LowIR writer. Also invoke the student-visible LowIR emission path with identical object bindings. Check an ordinary direct invocation with dumping disabled to ensure the check itself changes nothing.
2. In a fresh process and empty directory read only the emitted `.lowir` file. Parse, verify, optimize and generate code with the same urustc build. Pass identical explicit target, CPU features, ABI, panic and unwind policy, PIC, section settings and optimization level. Repeat for both writers. No AST, crate metadata, caches, pointer identity, private attributes, hidden flags or side files may carry optimization facts. Provide native link inputs separately only at link time.
3. Require identical object bytes at **every level from `-O0` through `-O3`**, including relocations, bindings and unwind tables. Link both with the same inputs, compare reproducible binaries and run both against the independent expected status, output and diagnostics. Fail on a missing path, invalid LowIR or any difference, even if both executables run successfully. Retain the input, flags and first difference for diagnosis. As a negative control, alter a used constant and check that the comparison fails.
4. Keep the ordinary course `--emit-lowir` tests and their exact text oracles. V1opus can omit object bindings in that view. For code generation parity use its public `--emit-lowir --object-view` and independently replay the actual program written by `RUSTGM_LOWIR_LIBRARY_VIEW` during `--emit-object`. Preserve a documented, standalone object-equivalent text path in urc. Any fact needed by the backend must be expressible in the language-neutral format or derived identically from it.
5. Run small cases on pull requests, including repeated literals, inlining and alias facts, generics, cross-crate calls, drops, unwinding and section GC. Expand to core, alloc, hosted programs and each bootstrap unit on scheduled and release runs. Require parity before accepting the direct backend and every subsequent optimization. Measure direct compilation and the combined write, parse and compile path separately on matching outputs. Keep timing thresholds out of lesson grading.

### First failing case

The v1opus pilot passed a small C-callable arithmetic example at all four levels. For core, both text routes matched the direct object at `-O0` and differed at `-O1`, `-O2` and `-O3`.

At `-O0` three alternating pairs on the same host measured 15.976 billion user instructions for the direct core build and 17.069 billion for public object-view emission plus standalone compilation, **6.84% more**. Median elapsed times were 5.33 s and 6.05 s. The object, crate metadata and native link manifest matched in every pair. Remeasure optimized builds once they pass the equality check.

Both the rustc-built and self-built drivers reproduce the mismatch with the following input on Linux x86-64. Save it as `repeated.rs`. Changing one byte of the used string in the emitted LowIR also made the comparison fail at `-O0`, confirming that the check catches changed data.

~~~rust
#[unsafe(no_mangle)]
pub fn pick(x: u8, use_it: fn(&str)) {
    let s = match x { 0 => "a", 1 => "red", _ => "sky" };
    use_it(s)
}
~~~

With the isolated driver in `RUST_COMPILER` and matching `urc` on PATH, run this Bash probe in a scratch directory. It reports all mismatches before failing.

~~~bash
set -eu
args=(--edition=2024 --crate-type=lib --crate-name repeated --crate-disambiguator test repeated.rs)
"$RUST_COMPILER" --emit-lowir --object-view "${args[@]}" -o public.lowir
failed=0
for level in 0 1 2 3; do
    RUSTGM_LOWIR_LIBRARY_VIEW="$PWD/input.lowir" "$RUST_COMPILER" --emit-object \
        --object-opt-level="$level" "${args[@]}" -o direct.o
    for view in public input; do
        mkdir -p "$view-$level"
        cp "$view.lowir" "$view-$level/unit.lowir"
        (cd "$view-$level" && urc -O"$level" -c unit.lowir -o replay.o)
        cmp direct.o "$view-$level/replay.o" || failed=1
    done
done
exit "$failed"
~~~

Both final arms use length three. At `-O1` the direct path selects a pointer with a conditional move and emits the length once. Text replay keeps the branch and emits the length twice. V1opus's `src/backend/body.rs` reuses integer literals 0 through 63 within each function. The text reader creates separate entries. In an isolated experiment, redirecting only the repeated integer operands to their first entry after parsing made both text routes match the direct core object at all four levels. This remains an open production issue. Check equality by value or canonicalize literals in shared LowIR, then run the reduction, core, C++ regression and performance checks. Keep the fast direct path independent of serialization.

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
| Semantic analysis and lowering | Names through closures, followed by the unit graph for constants, hooks, unsafe language, intrinsics, crate metadata, FFI and library bindings | Positive and negative diagnostics, [exact LowIR round trips](#required-rust-lowir-round-trip), cross-crate behavior and runtime oracles at the required levels |
| Libraries and real builds | Core, alloc, editions, crate graphs, std, build scripts, upstream crates and macros | Frozen source inputs, per-consumer outcomes, reproducible metadata and object linking, independent host protocol tests |
| Full language and Cargo | Unwinding, edition and target cases, async, offline workspaces and cross-feature acceptance | Candidate-built dependencies, scripts and macros, hosted success and failure cases, no compiler fallback |
| Rebuild and release | Rust-only bootstrap followed by the actual shipping compiler graph | Stage convergence, all ordinary suites replayed, performance comparisons and offline package tests |

Run the focused feature and its consumers on each move. Batch complete suite runs at the boundaries in this table. Keep renames separate from changes in behavior so a regression can be bisected. Use the unit graph for ordering within and across rows. Report missing capabilities before activating a suite. Use the [first course replay](#first-course-replay) for the current RustGM inventory. The earlier PA37 notes cover a different export. Retain targeted coverage for boolean byte copies, disjoint field tests and unwind cleanup values.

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
