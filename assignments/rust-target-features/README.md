# Target features and assembly

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-target-features/tests/) · [78 cases](../../validation/suite/rust-target-features/tests/manifest.json)

> This lesson also runs programs over the original standard library. [Set up its sources](../rustgm.md#original-sources) first.

The [graded suite](../../validation/suite/rust-target-features/tests/manifest.json) contains 78 course cases. Run
`make validation FEATURES=rust-target-features` from the repository root.

Implement the typed target-feature, vector layout, and assembly rules
for the course's Linux x86-64 target. Use the pinned CPPGM backend and
its verified capabilities. Extend [rust-core-bootstrap’s target support for
core](../rust-core-bootstrap/README.md#required-target-support-for-core) to the remaining
feature, operand, and calling-convention cases.

## Target features and function pointers

When two functions meet at a function pointer, check the features
available in the body that forms it. A safe function requiring AVX
can join an ordinary safe function as a safe pointer [inside an AVX2
body](../../validation/suite/rust-target-features/tests/spec/target-features/join-enabled.rs). Calling the inferred
pointer [without those features](../../validation/suite/rust-target-features/tests/spec/target-features/join-disabled.rs)
requires an unsafe context.

## Broader target closure

Complete the target configurations, operand and modifier forms, explicit
register aliases, ABI clobbers, labels, symbols, global and naked assembly,
and unwind restrictions required by the selected profile. Check active
features and target-specific declarations against real target facts.
Architecture-specific feature requests and backend capability queries
do not change the configured target.

For [128-bit vector operations](../../validation/suite/rust-target-features/tests/spec/hosted-vector-operations/main.rs),
keep vector arguments and results in vector registers where the Rust
calling convention permits. Broadcast a lane with word operations and
an unpack. Resolve constant shuffle indices during lowering, combine
adjacent lanes into runs, and keep masks in packed form through
comparisons and bitwise operations. Check results on both constant and
runtime inputs. For a [target intrinsic](../../validation/suite/rust-target-features/tests/spec/hosted-sse41/main.rs),
use the instruction's register class and respect each assembly operand's
storage flags. A 128-bit vector returned directly still uses XMM0.

For [vectors of `f16`](../../validation/suite/rust-target-features/tests/spec/hosted-half-lanes/main.rs),
move lanes as their bits and convert each lane as the scalar cast does.
In a function that enables `f16c`, use its instruction for four or eight
lanes to or from `f32`. [Compute each lane](../../validation/suite/rust-target-features/tests/spec/hosted-half-arithmetic/main.rs)
as a single `f16`, and round each step of an ordered sum or product.

## Jumps out of assembly

The template of `asm!` can jump to a `label` operand, whose block is code of the
function:

```rust
unsafe {
    asm!("test {:e}, {:e}", "jz {}", in(reg) value, in(reg) value, label { return None; });
}
```

Control leaves the assembly at its end or at one of the labels. Compile it as a
`match` on the number of the exit, and moves, borrows, drops and loops follow
from what you have:

```rust
match exit_of_asm { 1 => { return None; } _ => () }
```

In LowIR a label operand is an `i32` constant with a label alternative. The
block has one more output, which receives the constant of the label that was
taken, or 0 at the end. Write `asm goto` in C++ and look at `cppgm --emit-lowir`.

Mind these points. [Each `cfg`](../../validation/suite/rust-target-features/tests/spec/hosted-label-refusals/main.rs)
of `hosted-label-refusals` breaks one:

- The block is a safe context, although it stands within `unsafe`.
- Its value is `()`. The assembly has the type `!` only with `noreturn` and if each
  block ends in a *statement* that diverges. `label { return 5 }` has a tail, of type
  `()`.
- With `noreturn` there is no way to the end, but the labels are still taken.
- Outputs have their values at every exit. rustc wants the feature
  `asm_goto_with_outputs` for outputs beside labels.

[`hosted-assembly-labels`](../../validation/suite/rust-target-features/tests/spec/hosted-assembly-labels/main.rs)
runs all of this, with a generic function from another crate.

## Tool surface

Compile through the typed LowIR pipeline and link against the pinned
backend. Report an unavailable backend operation separately from an invalid
Rust assembly invocation.

The selected LLVM declaration inventory is an analysis-only report. Write it for
`--emit-lowir --export-census FILE --target-intrinsics`, one line for each `llvm.x86` declaration
of the crate, and exit with status 1. The
[capability profile](../../validation/suite/rust-target-features/tests/target-capabilities.json) lists
the operations of the original `core` that the backend lacks. A recognized entry has a typed
operation selector. It does not by itself prove that a call was reached or
qualified for execution.

## Check your implementation

In the [SIMD arithmetic tests](../../validation/suite/rust-target-features/tests/spec/simd-arithmetic/arithmetic.rs),
check unequal lanes for both `simd_minimum_number_nsz` and
`simd_maximum_number_nsz`. If the operands are `-0.0` and `+0.0`, either
sign is valid for these two intrinsics. Compare the numeric result on
that tie. Keep bitwise checks for instructions that specify which operand
wins, such as x86 `MINPS`.

Check the [unavailable RTM intrinsic](../../validation/suite/rust-target-features/tests/hosted-unavailable-rtm.json)
at compile time. The pinned rustc accepts the source. The course compiler
must diagnose the unsupported intrinsic before linking. This case does
not require a CPU with transactional memory.

To isolate the text or hosted checks, replace `test` in
`make -C validation/suite/rust-target-features test` by `test-manifest` or `test-hosted`. Pass
`CASE=tests/target-capabilities.json` for the target profile. The full `test`
target requires all three.

Your compiler must accept or reject every fixture as specified, even when
your CPU lacks an instruction. The hosted check compiles and links every
positive fixture. It runs each program
when all required CPU flags are available. For example, an AVX2-only machine
can check AVX-512 code generation. A second machine with the required flags
also checks its behavior. The runner counts the programs that it only compiled. A failed
build or a mismatch on a supported case fails the check.

The [timestamp intrinsic](../../validation/suite/rust-target-features/tests/spec/hosted-timestamp-pair/main.rs)
produces a 64-bit counter and a separate 32-bit auxiliary value.
Preserve both outputs when the wrapper is called through a function
pointer. Each register writes its own field before the pair is passed
back to the caller.

The [AVX-512 intersection cases](../../validation/suite/rust-target-features/tests/spec/hosted-avx512-intersection/main.rs)
produce two masks. Check the pair of 8-bit masks and the pair of 16-bit
masks. If the pair travels in a single return register, write the masks
at their field offsets and pack the result. Only an indirect return adds
an output pointer before the vector arguments. Compile all six forms even
when the host CPU cannot execute them.

A [packed multiply-add](../../validation/suite/rust-target-features/tests/spec/hosted-avx-packed-fma/main.rs)
uses three explicit YMM registers. Read the old destination before the
write. Compute the product with the second operand and add the third
operand in each of the eight lanes.

In the [wide SIMD memory operations](../../validation/suite/rust-target-features/tests/spec/simd-arithmetic/arithmetic.rs),
temporaries of the same layout can share a stack slot when their live
ranges are disjoint. Keep all vector lanes, masked memory effects and
control flow unchanged. A reference into a slot keeps the slot live.

Exercise side effects, aliased outputs, uninitialized inputs, divergence,
feature restrictions, constants, symbols, and ordinary code without
assembly. Observe executable results and instruction selection. Use an
independently compiled caller when checking the C ABI.

The [target-closure suite](../../validation/suite/rust-target-features/tests/units/target-closure.json) includes
independent C observers for explicit register aliases, tied operands of
different types, C ABI clobbers, global and naked assembly, and special clobber
classes. It also checks SIMD arithmetic and rejects invalid operands.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
