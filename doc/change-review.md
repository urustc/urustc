# Change review

## Local checks

`make quality` checks the Cargo dependency graph, unsafe sites, formatting and code size, then runs Clippy on all targets and features with warnings denied. `make check` checks the entire workspace. The checks cover the Rust files under `crates/`, including examples, build scripts and test support.

| Code being checked | Maximum code lines |
| --- | ---: |
| Implementation | 3,000 |
| Interface | 2,400 |
| Model | 1,800 |
| Function, closure or macro definition | 240 |
| Dispatch containing a match with at least eight arms | 360 |

The checker reads [module roles](../notes/rust-module-roles.json) and counts code after formatting. It rejects obsolete roles, formatting exemptions and translated filename endings `_h.rs`, `_ccp.rs` and `_cpp.rs`. Name a file for what it owns. Keep a split operation’s arguments, error path, temporary lifetimes and mutation order visible.

## Sharing implementations

The scanner compares bodies of at least 15 code lines that span at least 11 physical lines. It compares exact tokens and a second form with identifiers normalized. Review the types, effects and lifetime contracts before sharing a body.

The current compiler shares the LowIR builders across borrowed and owned bodies while retaining their different inlining requirements. Semantic analysis and lowering share syntax predicates. Constant construction and the interpreter use the same scalar zero initialization. The loop passes share instruction emission and block ownership updates. Driver probes reuse one allocation policy, and the algorithm tests reuse the memory tests’ recording allocator and deterministic inputs.

The following cases account for the 20 groups left in the review.

| Groups | What looks alike | Reason to keep distinct entry points |
| ---: | --- | --- |
| 6 | Discard and monotonic arena family allocation | The two arena types have different storage lifetimes and ownership contracts. Sharing their unsafe implementations would require a joint lifetime and allocation review. |
| 4 | Graph and arena links, tagged fields, tails and split fields | The field selected and the permitted reference lifetime are part of each setter’s safety invariant. |
| 1 | LowIR spelling conversion | Each wrapper selects its own typed enum and table. The search is shared. |
| 2 | LowIR scaffold and command entry | The dispatch handlers, error types and input modes differ. The shared driver helpers already own dispatch and final reporting. |
| 2 | Constant-expression member queries | Default, inheriting, copy and assignment queries have separate plans. Preserve the query guards, cache access and failure order. |
| 1 | Class and variable template comparison | Each extracts facts from a different entity type and delegates to the same partial ordering routine. |
| 1 | Runtime declaration records | Array bounds and repeated evaluations install different tagged payloads. |
| 1 | Native branch classification | The block placement and census predicates differ on indirect and tail jumps. |
| 1 | Assignment tokens and opaque expressions | These matches operate on different enums. |
| 1 | Swapping and inverting comparisons | Reversing operands and negating a predicate have different truth tables. |

## Validation sequence

Run focused tests and the formatting and size checks after each move. Combine independent changes for the full workspace checks. Use Miri and failure injection when ownership, aliasing or cleanup changes. Compare compiler diagnostics, LowIR text, objects, work counters and the other observable outputs before evaluating timings. Preserve allocation order, lazy evaluation and error propagation.

## Compiler build options

The Rust build can use [independent optimization settings](build-options.md). Keep the C++ executable, reference pin, inputs, target and flags passed to the compilers fixed. Exclude profile-guided optimization. Use a separate build directory for experiments and record the toolchain, host CPU, build and link settings, executable sizes and build times.

Compare against both the previous Rust build and the ledger freeze across 32 link layouts with four rounds per measurement. Check outputs, diagnostics and work counters before interpreting timings. For settings intended for everyday use, measure the actual Cargo binary as well. Its link order can differ from the benchmark build.

The ledger-freeze limit is 2% additional user cycles per workload. Review individual steps above 0.3% together with their uncertainty. Native O0 and O3 CPU times must remain within 5% of the matched C++ compiler. Keep the accepted differences fixed.
