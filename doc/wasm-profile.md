# Where the browser compiler spends time

Measured on 2026-12-14 on a Xeon E5-2696 v4 with Chromium 153.0.8010.12.
The [three original builds](wasm.md#browser-measurements-on-2026-12-14)
use cppgm v0.13.9 and Rust at `ea5daccb`. The native comparison uses the
previously measured `61b15b4c0` Broadwell binary (Rust 1.99.1) and matched
Clang 22.1.2 build. The Wasm comparison uses Rust 1.98, including the
32-bit layout and pointer-width changes for WASI, and Clang 23.1.0.
These are comparisons of the actual builds. Compiler versions, target
layouts and build flags all differ across hosts. All trials ran locally
without PGO. The shipped compiler and the default Rust build are unchanged.

The fastest local Rust configuration finished the full 547-file rebuild
**3.3% faster than Clang-built cppgm** by median paired wall time. It
won all three comparisons, by 1.8–4.8%. It used instance reuse, disabled
telemetry, compiler O3, ThinLTO, one code generation unit per crate and
an inline threshold of 1,250. Its analyzer alone remained 5.2% slower
on a separate O3 sample.

## Native and Wasm semantic analysis

The [native O3 advantage of 2.41%](build-options.md#cpu-time-on-native-workloads)
measured entire compilations on a different workload. The same native study
put syntax-only compilation within 1% of C++. Neither measurement isolates
the analyzer.

For a direct comparison, both hosts compiled the same 17 translation units
from the published Wasm self-build, using the same headers, flags and
`wasm32-wasip1` output target. Take command indices 9, 41, 73 and so on
at stride 32, ending at 521. The O3 objects matched the manifest hashes.
These files include the parser, semantic analyzer, LowIR and backends.

On Linux, I timed entry and return of `Analyzer::analyze` on the existing
optimized binaries with GDB and Linux thread runtime from `/proc`. Hardware
counters covered user mode in that interval. These are medians of six
17-file totals, alternating the two builds between the same two cores.

| Native compiler, O3 inputs | CPU before entry | Analyzer CPU | Instructions | Branches | Branch misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Matched Clang-built cppgm | 2.024 s | 2.362 s | 5.050 B | 982 M | 32.0 M |
| Ordered, tuned Rust | 1.868 s | 2.386 s | 5.039 B | 1,021 M | 35.0 M |

Rust reached the analyzer 156 ms earlier. The analyzer itself took about 1%
longer, within the variation of the runs. The two builds retired almost the
same number of instructions. Rust executed about 4% more branches.

In Chromium, I timed that same function by wrapping it in each local module.
The wrapper forwards the original arguments and return value and samples
the browser clock at entry and return. CPU profiles independently showed
the same concentration in semantic analysis. The table sums per-file
medians of three O0 or four O3 measurements after warm-up. Compiler order
rotated within each file. Ratios compare analyzer time against Clang in the
same run. O0 and O3 in the column headings apply to the input sources.

| Wasm compiler | Analyzer O0 | vs Clang | Analyzer O3 | vs Clang | Whole commands O3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Clang-built cppgm | 2.597 s | — | 2.481 s | — | 8.030 s |
| Self-built cppgm | 2.697 s | +3.8% | 2.697 s | +8.7% | 8.436 s |
| Default Rust, fresh instances | 3.392 s | +30.6% | 3.189 s | +28.6% | 9.129 s |
| Rust, reuse | 2.886 s | +11.1% | 2.799 s | +12.8% | 8.597 s |
| Rust, reuse, telemetry off, compiler O2 | 2.832 s | +9.0% | 2.878 s | +16.0% | 8.571 s |
| Rust, reuse, telemetry off, compiler O3 | 2.838 s | +9.3% | 2.757 s | +11.2% | 8.389 s |

Reuse removed 390 ms of the 708 ms O3 analyzer gap. With reuse and compiler
O3, the analyzer still took longer than Clang on all 17 files. It was 60 ms
behind self-built cppgm in aggregate. The earlier part of the Rust compile
recovered some of that time. The O3 analyzer difference against Clang was
276 ms out of a 359 ms difference across the whole commands. Treat these
as estimates because the phase medians are independent.

## Why instance reuse helps

All three compilers use a precompiled module and mounted files. The C++
commands also export their stack pointer and a restore helper. The
incpption worker snapshots initialized memory once, restores it and the
stack pointer between commands, and retains the physical memory capacity.
Rust already exports its logical heap break. For local trials I linked
the release bundle's `wasi_stack.S` and exported the two stack helpers.
Rust retained its 16 MiB stack. C++ uses 8 MiB.

To isolate reuse from code layout, I also forced the same instrumented
Rust binary down each execution path on `parser_expressions.cpp`. Across
12 interleaved rounds the O0 median fell from 393 to 369 ms and renderer
minor faults fell from 10,890 to 1,114 per invocation. In the same test
Clang fell from 364 to 339 ms and from 10,154 to 1,100 faults. O3 Rust
fell from 654 to 643 ms and from 10,604 to 921 faults.

On the full build the explicit snapshot reset took more time than fresh
instantiation. The savings occurred while executing the command. These
measurements are consistent with avoiding first touches of fresh memory
during allocation and initialization. Fault counts cover the renderer
process and cannot assign every saved millisecond to a page fault.
A small command following a very large one can lose time clearing memory.

## Generated Wasm inside the analyzer

A separate build counted basic-block executions in a second Wasm memory.
I zeroed counters at analyzer entry and read them on return. The counts
exclude the instrumentation, block delimiters and loop headers. They cover
all 17 O3 inputs with matching object hashes. These modules supplied no
timing results. Local operations include get, set and tee. Conditional
branches count `if` and `br_if`. A call followed by a branch allows an
intervening `local.tee` or `i32.eqz`. This pattern can test a regular result,
an optional value or an error.

| Compiler | Total ops | Locals | Conditional branches | Calls followed by branch | Scalar stores | Direct calls |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Clang-built cppgm | 8.678 B | 3.468 B | 719 M | 13.2 M | 362 M | 97 M |
| Self-built cppgm | 12.438 B | 5.769 B | 842 M | 1.3 M | 391 M | 93 M |
| Rust O2 | 9.561 B | 3.918 B | 820 M | 31.6 M | 437 M | 86 M |
| Rust O3, telemetry off | 9.467 B | 3.869 B | 815 M | 31.6 M | 424 M | 86 M |
| Rust O3, telemetry off, ThinLTO experiment | 8.848 B | 3.600 B | 788 M | 24.4 M | 388 M | 52 M |

Two differences are worth following up.

- **Scope initialization.** In `Analyzer::new_scope`, Clang used 3.68 M
  stores plus 21.65 MB of bulk fills. Rust used 7.93 M stores and no bulk
  fills there. Compare `crates/frontend-cpp/src/sema/analyzer/declarations.rs`
  and `dev/src/sema/analyzer.cpp`. Across the whole analyzer, scalar stores
  and fills together wrote about 2.08 GB for both Rust O2 and Clang.
  The difference is how the writes are expressed. Bulk copies were
  55.4 MB for Rust and 34.6 MB for Clang.
- **Function declarations.** The Rust `Analyzer::declare_function` body
  executed 36.0 M conditional branches, including 3.17 M immediately after
  calls, against 16.9 M and 0.26 M in Clang. The Rust declaration code
  propagates fallible operations explicitly and C++ uses Wasm exception
  handling. Inlining and different helper boundaries also move instructions
  between bodies. The figures identify a place to investigate, without
  attributing every branch to error propagation.

Raw Wasm operation counts do not predict elapsed time directly. V8 can
remove locals, combine operations or spend very different amounts of time
on a single bulk instruction. The self-built C++ column illustrates this.

## Optimization experiments and the full rebuild

Each row below reports three local Chromium rebuilds with 547 O3 inputs
and a final link. Four compilers ran together using six workers each,
with launch order varied. The site checked every object and the final
linked compiler against the v0.13.9 release. Timing starts after module
and worker preparation. Each percentage is the median of three wall-time
ratios to the Clang-built cppgm in that group. Host load varied. Compare
within a group.

| Group | Compiler | Run 1 | Run 2 | Run 3 | vs Clang |
| --- | --- | ---: | ---: | ---: | ---: |
| Reuse | Self-built cppgm | 57.66 s | 61.26 s | 68.59 s | +3.7% |
| Reuse | Clang-built cppgm | 56.84 s | 57.69 s | 66.16 s | — |
| Reuse | Default Rust | 63.47 s | 66.05 s | 71.46 s | +11.7% |
| Reuse | Rust with reuse | 59.29 s | 60.11 s | 68.82 s | +4.2% |
| Flags | Clang-built cppgm | 63.22 s | 57.91 s | 58.33 s | — |
| Flags | Rust with reuse | 65.09 s | 60.79 s | 61.47 s | +5.0% |
| Flags | Reuse, telemetry off, O2 | 65.73 s | 59.46 s | 60.40 s | +3.6% |
| Flags | Reuse, telemetry off, O3 | 63.65 s | 58.77 s | 60.77 s | +1.5% |
| Inlining | Clang-built cppgm | 57.66 s | 63.06 s | 57.35 s | — |
| Inlining | Rust with reuse | 60.14 s | 62.92 s | 59.57 s | +3.9% |
| Inlining | Reuse, telemetry off, O3 | 60.84 s | 63.21 s | 59.24 s | +3.3% |
| Inlining | Reuse, telemetry off, O3, ThinLTO experiment | 56.62 s | 60.01 s | 55.44 s | -3.3% |

The first group puts the default Rust build 7.8% behind self-built cppgm.
Reuse cut Rust wall time by 3.7–9.0% and brought the median gap with
self-built cppgm to 0.3%. In the flags group, holding reuse and
`telemetry-off` constant, switching Rust from optimization level 2 to 3
saved a median 1.2%. One of the three runs regressed by 0.6%.

The ThinLTO experiment retained reuse, `telemetry-off` and compiler O3.
It selected one code generation unit per crate instead of eight, enabled
ThinLTO and set LLVM's inline threshold to 1,250 as in the tuned native
build. These settings were tested together. It saved a median 6.4% of full rebuild time compared with the same
O3 configuration without the tuning options. The change cut direct calls
by 39% and total Wasm operations by 6.5% inside semantic analysis against
the comparable Rust O3 build.

I repeated the 17-file timing separately for this configuration. With
`-fsyntax-only` the analyzer took 2.702 s against Clang's 2.656 s (+1.7%).
With O3 inputs the analyzer took 2.824 s against 2.684 s (+5.2%) and
the complete commands took 8.427 s against 8.502 s (−0.9%). The first
O3 round was especially variable. The corresponding Rust O3 build without
these tuning options took 2.905 s in the analyzer and 8.895 s overall.

| Local Rust module | Raw bytes | Gzip bytes at level 6 |
| --- | ---: | ---: |
| Default | 13,279,841 | 4,214,272 |
| With reuse | 13,279,998 | 4,214,345 |
| Reuse, telemetry off, compiler O3 | 13,400,188 | 4,251,043 |
| ThinLTO experiment | 17,067,302 | 5,466,740 |

Reuse is the first candidate for browser use because it costs only 73
compressed bytes. Before enabling it, test commands after failures, traps,
large-to-small transitions and repeated invocations in every supported
browser. The ThinLTO experiment is attractive for sustained rebuilds.
Its additional 1.22 MB compressed over compiler O3 matters for a cold
inspector load. The measurements exclude that download and initial
module preparation. No browser default or release artifact changed.
