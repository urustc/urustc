# Change review

## Landing a change

1. **Reproduce.** Reduce a failure to the earliest [owning feature](../assignments/feature-map.md).
   Establish the expected outcome independently, then show the old failure and
   new success. Include a nearby case that must keep working or stay rejected.
   For a performance improvement, identify the cost and an input that exposes it.
2. **Fix the owner.** Reuse the existing typed result or extend it for every
   consumer. Remove superseded paths. Keep a cause, its fix and its tests in
   one bisectable commit. Separate unrelated fixes, mechanical moves and
   benchmark changes. Follow the [fixture review](../validation/README.md#adding-a-regression)
   for intentional expectation changes.
3. **Check locally.** Run the affected features and an ordinary control during
   development. Demonstrate a claimed speedup with paired instruction counts
   on the affected input. If the old compiler failed, use a nearby input both
   can compile. For changes to complexity, vary size and fan-out independently
   and together. Use [scaling cases](../validation/suite/benchmarks/frontend_scaling/README.md#rust)
   and upper bounds on work or storage. A faster small case cannot establish
   a better bound.
4. **Integrate.** Update the branch against its intended base. For compiler
   changes, run `make quality`, `make test` and the applicable
   [validation suites](validation.md) on the combined result. Follow the
   [Rust check matrix](rust-integration.md#what-a-change-must-pass)
   for hosted, replay and shared changes. For optimizer or backend work also
   check generated program behavior, speed and size. Recheck affected results
   after integration changes.
5. **Report.** Give the base and candidate commits, cause, coverage, changed
   outputs, costs and outstanding checks in the review. Keep raw logs out of
   Git. Missing or failed reference runs are unverified. Never count them as
   passes.

## Compile instruction budget

Measure once per proposed compiler change, including correctness fixes, against
the base without the change. Also measure a stack as a whole before merging it.
Run the affected language, or both for shared code. Documentation and test-only
changes that leave the compiler unchanged need no compiler performance run.

The Rust workloads exercise a large generic library, a small producer of
crate metadata and a client that consumes it. Keep them separate so the cost
of compiling `core` cannot hide a regression on small crates.

| Suite | Frozen work, one result per row and level |
| --- | --- |
| `cpp` | Compile [semantic_overload.cpp and its 51 headers](../validation/suite/benchmarks/self_compile/stable/FROZEN_HEADERS.md) to an object at O0 and O3. |
| `rust` | Build the pinned Rust 1.98.0 `core` metadata and archive with the hosted abort profile at O3. |
| `rust` | Compile [models.rs](../validation/suite/benchmarks/rust-codegen/models.rs) to an rlib, then compile and link [bench.rs](../validation/suite/benchmarks/rust-codegen/bench.rs) against it. Measure each command separately at O0 and O3. |

Build both revisions with the same toolchain and unmodified release profile
in separate target directories. Run the [local check](../tools/compile_gate.py)
from the repository root on Linux x86-64 with GNU time and `perf` user counters.
Choose `--suite rust`, `--suite cpp` or `--suite both`. Rust needs the pinned
`rust-src` component and the toolchain’s bundled LLD. The Rust client links
with that LLD on both sides. The sample header records its version and hashes. Use a new output directory each time.

```sh
# In each checkout, with a separate CARGO_TARGET_DIR if needed
cargo build --release --locked -p urc-c-api --bin urc --bin urustc
# In the candidate checkout
python3 tools/compile_gate.py ../base/target/release target/release \
  --suite both --output target/compile-review
```

Hold the host, linker, flags and inputs fixed. The check stages the binaries,
builds and compares Rust sysroots outside the counters and measures one
compiler invocation at a time with `URUSTC_THREADS=1`. The client cost
includes the linker. The check compares output hashes and diagnostics, runs
the client checksum outside measurement and records raw observations in
`samples.jsonl`. Review peak RSS and elapsed time as secondary signals.

Calibrate with two base runs. Run ABBA then BAAB with base A and candidate B.
For each block divide the mean candidate instruction count by the mean base
count. **The median block ratio must be at most 1.005 for every workload and
level.** Gains elsewhere cannot offset a regression. Treat missing counters
or a spread (max/min − 1) above 0.5% on either side as inconclusive. Repeat
the complete comparison on a suitable host and retain all attempts.

Investigate changed bytes before interpreting costs. Verify intended changes
against an independent oracle and replay, preserving exact equality elsewhere.
Reduce excess work before landing. An unavoidable overrun needs explicit
maintainer acceptance of the measured cost and rationale. Never refresh a
workload to pass a fix. Review input or toolchain updates separately and
establish a new baseline.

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

The LowIR spelling parsers share a typed table lookup. Each parser specifies the first accepted index and the exclusive upper bound because some tables reserve zero for a default value. The [spelling tests](../crates/lowir/tests/spellings.rs) check length limits, reserved entries, unsuccessful lookups and opcode round trips.

Semantic analysis and lowering share syntax predicates, including the expression inside any parentheses. Constant evaluation reads conversions through the same expression facts. The four constexpr member queries share a cache lookup and insertion with the query guard live throughout. Only default and inheriting constructors check constructor facts before entering the query.

The driver keeps argument storage alive until the selected command returns and drops it before reporting an error. The scaffolds share the command-line batch fallback. Environment probes use one allocation policy and all ten byte-input probes use one decoder.

The following cases account for the 16 groups left in the review.

| Groups | What looks alike | Reason to keep distinct entry points |
| ---: | --- | --- |
| 6 | Discard and monotonic arena family allocation | The two arena types have different storage lifetimes and ownership contracts. Sharing their unsafe implementations would require a joint lifetime and allocation review. |
| 4 | Graph and arena links, tagged fields, tails and split fields | The field selected and the permitted reference lifetime are part of each setter’s safety invariant. |
| 1 | LowIR command entry | Reading and optimization have different commands and error types. Argument lifetimes and error reporting are shared. |
| 1 | Class and variable template comparison | Each extracts facts from a different entity type and delegates to the same partial ordering routine. |
| 1 | Runtime declaration records | Array bounds and repeated evaluations install different tagged payloads. |
| 1 | Native branch classification | The block placement and census predicates differ on indirect and tail jumps. |
| 1 | Assignment tokens and opaque expressions | These matches operate on different enums. |
| 1 | Swapping and inverting comparisons | Reversing operands and negating a predicate have different truth tables. |

## Validation sequence

Run focused tests and the formatting and size checks after each move. Combine independent changes for the full workspace checks. Use Miri and failure injection when ownership, aliasing or cleanup changes. Compare compiler diagnostics, LowIR text, objects, work counters and the other observable outputs before evaluating timings. Preserve allocation order, lazy evaluation and error propagation.

## Compiler build options

The following comparisons apply to changes in how the compiler itself is built. They supplement the compile instruction budget above.

The Rust build can use [independent optimization settings](build-options.md). Keep the C++ executable, reference pin, inputs, target and flags passed to the compilers fixed. Exclude profile-guided optimization. Use a separate build directory for experiments and record the toolchain, host CPU, build and link settings, executable sizes and build times.

Compare against both the previous Rust build and the ledger freeze across 32 link layouts with four rounds per measurement. Check outputs, diagnostics and work counters before interpreting timings. For settings intended for everyday use, measure the actual Cargo binary as well. Its link order can differ from the benchmark build.

The ledger-freeze limit is 2% additional user cycles per workload. Review individual steps above 0.3% together with their uncertainty. Native O0 and O3 CPU times must remain within 5% of the matched C++ compiler. Keep the accepted differences fixed.
