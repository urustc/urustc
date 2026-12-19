# Folding identical LowIR functions

The optimizer merges duplicate definitions within a compilation unit before the first inlining wave. The driver, standalone optimizer and native LowIR C API enable it at levels 2 and 3, including `-Os` and `-Oz` in the command-line tools. The last explicit `-fmerge-functions` or `-fno-merge-functions` wins regardless of where the level appears. The pass can run at `-O1` by request. `-O0` skips the optimizer.

Use the same input for both measurements. For example, the following commands compare a prebuilt LowIR unit.

```sh
urc -O3 -fno-merge-functions -c program.lowir -o separate.o
urc -O3 -fmerge-functions --stats -c program.lowir -o merged.o
lowiropt -O2 --verify-passes --stats -o out.lowir input.lowir
```

## What can merge

[The pass](../crates/lowir-opt/src/opt/function_merging.rs) runs after object aliases are canonicalized. It compares signatures, ABI facts, sections, local records and linked instructions. Names and source locations can differ. Literal operands compare by their bits. A call to a defined function contributes a placeholder and an ordered call-graph edge. Other symbol uses must match by identity.

A cheap structural key filters out singletons. Full hashes select candidates for exact comparison using two reusable buffers. Each refinement round splits existing groups on the ordered list of their callees’ groups. The loop runs to a fixed point, including for recursive calls. A hash match alone can never cause a merge.

Only discardable internal or weak definitions whose address is unobserved can disappear. Strong definitions can establish equality of their callers while keeping both symbols. Replaceable functions, code labels and this-adjusting thunks always retain their own identity. Alias targets, equivalent entries and jump thunks are protected. The first protected definition in program order survives, or the first definition if all are discardable. Debuggers see the survivor’s name and line table.

`functions_merged` and `instructions_merged` count the definitions and linked instructions removed. `duplicates_observed` and `duplicates_retained_binding` count additional protected copies beyond the survivor. The inliner uses the remaining instruction count for its budgets. `instructions_in` still counts the original input. The LowIR format and C ABI are unchanged.

## Testing the contract

The [student handout](../validation/suite/lowir-optimization/README.md#identical-functions) describes five cases. The Perl runners execute the original and optimized programs and enforce a ceiling on definitions. The examples allow any instruction sequence and either interchangeable local name. The [maintainer tests](../crates/lowir-opt/src/opt/function_merging/tests.rs) also check the deterministic survivor, call rewrites, metadata, counters and stability on a second run.

## Measurements on 15 December 2026

The comparison used the same release binary with explicit flags on and off, on an Intel Xeon E5-2696 v4 running Linux x86-64. It used Rust 1.98.0, one codegen unit, LTO off and no PGO. These are within-build comparisons on a shared machine. The [32-layout build comparison against the ledger freeze](change-review.md#compiler-build-options) is a separate experiment.

### RustGM self-build

The stage-one input was 467,393,942 bytes, SHA-256 `beee2d3fac94db127cf2b6425c07d75e747901a2843e6cdb3077a0a082d1eec2`. The pass removed **201,980 of 340,495 functions** and **3,618,747 of 10,964,244 instructions**. It retained 2,126 extra observed copies and 17,432 extra copies because of binding.

The text prototype removed 202,000. Comparing the two partitions traced the shortfall to explicitly typed calls. Their stored signature IDs can differ even when their printed signatures match. The pass compares the instruction’s immediate exactly. Those distinctions propagate to callers.

| RustGM at `-O3 -c` | Off | On | Change |
| --- | ---: | ---: | ---: |
| Elapsed time | 160.89 s | 145.55 s | −9.5% |
| User time | 158.69 s | 143.71 s | −9.4% |
| User cycles | 440.90 B | 399.22 B | −9.5% |
| Retired user instructions | 519.39 B | 458.90 B | −11.6% |
| Peak RSS | 1,727,028 KiB | 1,727,215 KiB | +0.01% |
| Object bytes | 55,310,072 | 52,855,800 | −4.4% |
| `.text` bytes | 29,707,241 | 27,639,593 | −7.0% |
| Linked compiler, user cycles for self-build | 249.39 B | 248.54 B | −0.34% |

Each row uses the mean of four pairs on two pinned cores, swapping sides twice. Each pair ran concurrently. Compile time includes parsing, grouping, optimization and object emission. Individual wall-time savings ranged from 4.0% to 14.0%. Reading the entire unit before merging accounts for the difference from a prototype that shrank the input file before compilation. The pass showed no measurable peak-memory saving here.

All four objects per setting were identical. With folding disabled the object matched v0.14.4 byte for byte. All eight linked compilers regenerated the original LowIR byte for byte. Their measured cycle changes ranged from −5.8% to +3.5%, with 0.45% more retired instructions on average. The runtime result is inconclusive.

### C and C++

| Workload at `-O3` | Compilation change | Size change |
| --- | ---: | ---: |
| Frozen `semantic_overload.cpp` | −1.79% cycles | −1.86% object |
| Internal C++ cohort, 5,724 units | −0.80% CPU time | −0.26% objects |
| Boost 1.92.0, 1,873 commands | −0.83% cycles | −1.28% objects |
| Godot 4.7.2, 1,663 C++ commands | −0.83% cycles | −0.88% objects |
| zlib `deflate.c` | +0.09% cycles | unchanged |
| zlib `inflate.c` | −0.02% cycles | unchanged |

The internal cohort covers all 5,614 pinned cases. It measures compilation only. Four alternating runs per unit changed nine objects. The two zlib units had no merges. Ten blocks of four alternating builds gave median paired cycle changes of +0.33% and −0.11%, respectively. The small positive result on deflate crosses the 0.3% review threshold by that measure. Block changes ranged from −1.13% to +1.34%, and the mean and retired-instruction deltas were both +0.09%.

For Boost and Godot, each captured command ran once per setting on the same pinned core, alternating which setting ran first. The table uses the summed `perf stat` user cycles. The full Godot builds took 109.84 s off and 111.40 s on under different loads. The matched replay reproduced every corresponding object. The linked engine shrank from 88,627,584 to 88,000,896 bytes.

* The C++ compiler built with folding compiled the frozen workload with −0.13% user cycles at `-O0` and −0.88% at `-O3` across six four-run blocks. Both outputs were byte-identical to those of the compiler built without folding.
* The Godot headless tests matched all checksums. The geometric mean of median paired work-time changes was −0.25% across 12 four-run blocks per workload. Dispatch changed by +0.72%, arrays by −1.76%, strings by +0.05%, geometry by −0.85% and scene by +0.62%. Small changes were within the variation between blocks.
* Both Boost builds passed all 1,818 declarations. Across 1,375 native tests, paired CPU time fell from 10.282 s to 10.180 s (−0.99%). The two mirrored four-run blocks measured −1.51% and −0.48%. Repeating the same build gave a 0.08% difference. On a pinned core, eight more four-run blocks each for `weighted_median`, `deque_test` and `segtor_test` gave median cycle changes of −0.046%, +0.005% and −0.015%.

## Compatibility

The C++ bootstrap changed 93 of 547 objects and the first compiler binary with folding enabled. The next two C++ generations matched exactly. The [historical native comparison](validation.md#historical-comparisons) and [WASI reproduction](wasm.md#compare-with-the-frozen-cppgm-compiler) explicitly disable this pass for the Rust seed to reproduce cppgm v0.13.11, which predates this optimization. The archived sources, expected hashes and equality checks stay fixed.

The [performance benchmarks](validation.md#measurement-and-publication) keep folding enabled. They compare outputs from different builds of the same C++ sources.
