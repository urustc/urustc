## CPPGM Programming Assignment 34 (`lowir2native -O*`)

### Overview

Improve the native code produced from LowIR while preserving program behavior,
the ABI, unwinding and debug information. PA33 optimizes LowIR; PA34 optimizes
its translation to machine instructions. Reuse this backend in both
`lowir2native` and the `cppgm` object and executable paths.

Complete PA24 and PA33 first. Continue working in `dev/lowir2native.cpp` and
your shared backend under `dev/src/`. The assignment wrapper points there.
The supplied `mir_model.h` and register definitions are the MIR vocabulary:
they provide the shared spellings; the MIR's containers are yours.
[Design notes](design-notes.md) suggest a starting approach.

### Required behavior

Support these forms at each of `-O1`, `-O2` and `-O3`:

```sh
lowir2native -O1 -o <program> <lowirfile>...
lowir2native -O1 --dump-machine-ir <mirfile> <lowirfile>...
lowir2native -O1 --dump-machine-ir <mirfile> -o <program> <lowirfile>...
```

`-O0` remains the PA24 baseline. `--help` and `-h` exit successfully;
`--target <target>` retains its PA24 meaning. Reuse the PA8 LowIR language,
including entry-role and other explicit metadata.

- **O1:** meet the bounds for local cleanup (redundant copies, argument
  setup, address calculations, unnecessary jumps) and for instruction
  selection. The O1 fixtures leave no instruction for these, so they are
  required: a load with one reader folded into that reader (`test`, `cmp`,
  `imul` or an ALU instruction with a memory operand); a load, one operation
  and a store of the same location as one memory-destination instruction,
  written `add.i8 [rdi], 1` (one instruction, one memory operand); a mask
  that keeps one byte, word or doubleword of a load as a narrower load or
  test; a returned value computed in the result register, a sum by an
  address calculation; a zero or sign test that reuses the flags of the
  arithmetic before it; adjacent zero stores combined; an `i128` that is
  only assembled from or split into 64-bit words kept in two registers;
  identical switch arms emitted once.
- **O2:** also meet the bounds for values live across blocks and calls,
  loop register use and frame size, in functions with and without
  exception regions.
- **O3:** handle PA33's O3 output through the optimized native backend.
  A separate O3 machine pass is not required if your O2 backend meets the bar.

Pass order, register allocation and instruction selection are your choices.
If your existing backend already meets a bound, no extra pass is needed for
that case. Completion depends on the output, not on adding named optimizations.
Higher optimization levels must preserve the correctness established by
previous assignments. In `cppgm`, apply PA33's LowIR optimization before
native lowering at the requested level.

Preserve both inputs of a floating-point select until it computes the
chosen value, including when a dying input shares the result register or
the result is spilled.

Loop fixtures combine invariant inputs, changing phi values and paths that
finish an iteration early. Meet their frame-access and size bounds while
preserving every path, including partial and empty iterations. Keep explicit
branch predictions effective when choosing registers and arranging blocks.
A direct call of a function stated `cold=yes` (PA33's GNU `cold`) is such a
prediction: its block is as rare as one that reaches a `return=noreturn`
call. A cold function itself is optimized for size, and an optimized ELF
object may place it in `.text.unlikely`, as GCC and Clang do.

An `unreachable` continuation can justify removing switch arms or range checks
that serve only impossible inputs. Preserve defined defaults and their effects,
including a non-returning call before an unreachable terminator.

In `501-sign-tests` at O3, `classify` checks for zero and then tests
the high bit of the same word. A single comparison can supply both
decisions. Verify which flags reach the branch on every incoming edge.
In `byte` the high bit of the low byte can differ from the sign bit of
the full word. In `changed` the second decision uses a call result.
Check those cases even if you choose a different instruction sequence.

In `502-scaled-return` at O3, compute the sum in `scaled` and the
in-range arm of `checked` without a separate multiply. A scaled
address calculation can include the addition. Check what remains
live at the return, even if several paths share that return. In
`save`, the volatile store must still receive the scaled value.
The driver also checks a sum that wraps at 32 bits.

In `503-loop-arithmetic` at O3, shorten the chain of dependent
operations in `hash`. Express the product by 31 using a shift and
subtraction, preserving 32-bit wrapping. In `step`, extract a byte
and rotate the updated value without copying the accumulator back
and forth inside the loop. In `save`, extract the low halfword in
one instruction while keeping the original input for the store.
The unrotated sum in `both` must still be available after the rotate.

In `504-next-field`, a sequence of field tests updates one counter.
At O3, let a successful update continue directly to a test of the next
field. A short test can appear on both paths. Keep the load after the
update on the hit path. The driver passes a counter that aliases the
second field and checks that it sees the newly written value.

In `505-masked-select`, combine the mask and zero comparison into a
flag test for the conditional move. At O3, `if_clear` can test memory
directly even with an independent add between the mask and compare.
In `if_set` keep the unmasked input available. In `before` the two
pointers can be equal, so use the value read before the store.

In `506-live-comparison`, a comparison feeds both a branch and a
store. At O3, keep the byte for the store and branch on the original
flags. In `wide`, keep the whole register equal to zero or one. In
`different`, the two comparisons can disagree. Preserve the first
decision and write only the low bit of the raw input byte.

In `507-boolean-values`, reuse the comparison byte in `classify` to
compute the return value with one scaled address calculation. In
`mark`, clearing the destination before the comparison avoids a
dependency on its previous contents. In `tested` the comparison
still needs the result of `inc`, so keep that register intact.

In `508-constant-zero-runs`, coalesce indexed constant zero stores in
`indexed_zeros` and wide (>64-byte) zero store runs in `wide_zeros`
into a single `zero_bytes` operation at O3. Keep the volatile stores in
`volatile_zeros` separate.

In `509-bitmask-zext-and-imm64`, omit redundant zero-extensions after
`bsf` (`ctz_zext`), `pmovmskb` (`pmovmskb_zext`), and masked 32-bit
shifts (`masked_u32_shl`) at O3, and reuse identical 64-bit scratch
immediates within a basic block (`swar_imm64`).

In `510-home-and-lea-folding`, preserve home-reload facts across
non-volatile vector/bit operations (`home_across_xmm`) and fuse scaled
`lea` + `add` (`lea_add_fold`) at O3, while keeping volatile vector
accesses (`volatile_fmov_keeps_reload`) and live `lea` results
(`live_lea_kept`) intact.

In `511-cold-call-shrink-wrap`, keep hot floating returns
(`fast_ret_cold_call`) and direct tail calls (`fast_tail_cold_call`)
frameless in host objects when only cold calls require stack alignment,
while keeping an unconditional entry call (`hot_entry_call`) framed.

In `512-occupancy-spill-priority`, weight live-range spill priority by
register occupancy at O3 so tight loop state stays in registers over
long-span outer reads (`tight_loop_over_outer_reads`).

In `513-cross-block-lea-and-subfield-frame-sharing`, fold indexed `lea`
operands whose result is dead at block exit (`cross_block_lea_store`) and
share non-overlapping frame objects accessed through sub-field and ALU
memory operands (`subfield_frame_share`) at O3, while preserving live addresses
(`live_cross_block_lea`), overlapping partial-write lifetimes
(`overlapping_subfield_kept`), and shifted `copyobj` source/destination
objects (`copybytes_subfield_offset_kept`).

In `514-hold-wide-int-literals`, keep non-imm32 64-bit integer literals
materialized via `copy` in registers at O3 (`hold_wide_pair`) instead of
aliasing them back into repeated ALU immediates, while still folding small
32-bit-encodable literals (`small_imm_still_folded`).

In `517-sum-as-second-operand` at O3, the running value of a loop is the
second operand of the addition. Give the sum that operand's register, for
numbers and for vectors, so that nothing is moved for the next round. This
holds only for operations whose operands can be swapped (`turns`), and only
if the old value is not needed after the operation (`trace`).

In `518-test-for-the-least-value` at O3, 64-bit integers are compared for
equality with -2^63. Only this value overflows when 1 is subtracted: compare
with 1 and use the overflow flag, for a jump, a kept answer and a conditional
move, and also where the value is in memory. The constant then needs neither
a register nor its ten bytes of code. An order still needs it (`order`).

In `519-several-counters-one-test` at O3, a loop steps three values and tests
whether one of them is zero. The step of that value sets the flags the test
needs, but the steps behind it set them too. Put it last: then `copied` needs
no comparison. In `shown` the new value is used in the middle, so the step
stays where it is, and in `ordered` the flags of the step and the sign of the
result differ when the step overflows.

In `520-fused-multiply-add` at O3, each fused multiply-add is one instruction
of the forms `vfmadd213` and `vfmadd231`. One writes its result over a factor
and the other over the addend. Take the one whose operand is no longer needed,
so that neither `sum_of_products` nor `polynomial` copies a register. The
processor may lack these instructions, so `where_available` must compute its
unchanging product behind the branch that says it has them.

In `521-far-switch-table` and `522-far-switch-bit-test` at O3, the case values
of a switch lie close together but far from zero, as the tags of an enum do
that are stored in the unused values of a length. No comparison has room for
such a value. Subtract the first one from the selector: the difference wraps,
and the values outside are above the last distance as unsigned numbers. A
jump table or a bit test then works as it does for values near zero, with one
range test. In `ends` the two values are the least and the greatest one and
have no small distance.

In `523-register-assembly` at O3, all operands of the assembly blocks are in
registers. Put each input into the register that its constraint names, as one
parallel move, and store each result from its register straight to its place.
Neither function then uses its frame. A block with a memory operand, or with
a result whose address lies in a register that the block writes, may still
copy its operands to the frame.

In `524-assembly-result-slots` at O3, the results go to local variables. The
address of a frame slot that a block writes to needs no register, as at a
store, so it cannot be in one of the block's own. `turned` then has no slot
left, and the loop of `fold` stores and reads at most one.

When combining scaled arithmetic with an address calculation, preserve the
operation width, wrapped bits, live intermediate values and any observed flags.
Include both the base and index when considering reuse at a scalar load;
values still needed after that load must remain available.

Ordinary integer memory updates can use different signed views of the same
width. Preserve the stored low bits, separately used old values, Boolean
normalization and every volatile or intervening memory observation.

An extension can be redundant when the next calculation reads only the narrow
bits and writes the full result. Preserve extensions needed by wider readers,
address operands or operations that can leave the destination unchanged.

The MIR dump uses PA24's text format and describes the same instructions and
ABI/frame facts that produce the executable. When both outputs are requested,
they must come from the same optimized program. Keep call argument uses,
stack arguments, variadic and no-return annotations, exception boundaries,
callee-saved register information and indexed-address operands accurate after
rewriting instructions.

Fail with a nonzero status for missing inputs or output options, missing option
arguments, unreadable or invalid LowIR, an unsupported target, an unwritable
output, or failed code generation/linking. Exact diagnostic wording and output
files left after failure are not prescribed.

### How output is checked

Every native fixture checks compilation status and the generated program's
stdout and exit status. Correct output is required regardless of optimization
level or allocation strategy.
Blocks that emit no instructions can share an address. Alignment and branch-size
changes must preserve all their control-flow targets; no particular padding or
branch encoding is required.

A one-past pointer can still reach its array through valid backward arithmetic.
Preserve the array's contents and lifetime when such a pointer crosses a call
or a block boundary; storage optimizations must account for those uses too.

A call that a function returns from can be a jump that gives the frame back
first. Keep the call when its callee may still reach a local, whatever register
the local's address is formed from. An over-aligned local often has a base
register of its own, but it lies in the same frame.

Where `x.ref.expect` exists, the MIR must satisfy its predicates. They bound
quantities such as instruction count, blocks, calls, memory operands and frame
size, and state focused requirements for effects such as volatile accesses
and exception operations. The numbers in the sidecar are the actual limits;
you do not need to reproduce the reference registers, offsets, instruction
order or block layout. A missing expectation means execution alone is checked.
The predicates count mnemonics as the PA24 dump spells them (`load.*` and
`store.*` for memory accesses, `eh_push` and `eh_pop` for regions, an
implicit prologue; see PA24's machine-IR text).
Bounds count MIR lines. Three lines stand for more than one machine
instruction and count as one: `jump_table` (the table load and the indirect
jump), `zero_bytes` and `copy_bytes` (their moves or string operation), and
`ret` of a register other than the result register (a copy, then the
return). A sidecar that needs an integer or pointer result already in `rax`
says `none(/^ret\s+(?!rax\b)\S/)`. `mem` counts every bracketed operand: the
address of a `lea`, a call's `[args=...]` facts and a `jump_table` list as
well as memory accesses.
The `.ref.mir` and `.ref.cmir` files are examples, not optimized-output oracles.

These bounds are a deterministic, lightweight code-quality bar; fewer static
instructions do not always mean faster code. `make test-kernels` adds a
dynamic bar: the four kernels built from `../pa36/kernels/`
(`accessor-distinct` and `accessor-alias` at `-O2`, `lookup` and
`exceptions` at `-O3`), compiled by `cppgm` and by the host GCC at the
kernel's level (`-std=c++11 -O<level> -g0`) and linked against one GCC-built
driver, each execute at most 1.50 times GCC's instructions, counted with
Cachegrind (which this check requires). They exercise an accessor chain around a call
in a loop, a hash lookup, and loop state carried across calls and a `try`
region, so the optimizer's inlining and the allocator's register use,
inside exception regions included, are measured here rather than deferred.
PA35 builds the compiler with itself, so this code becomes the compiler's
own speed; PA36 tightens the same kernels to 1.30.

The same target also runs PA33's six original kernel families from
`../pa33/tests/kernels/`: bounded search, aliased/disjoint field updates,
narrow arithmetic, state crossing a cold call, conditionally updated
floating state and adjacent updates with an invariant factor. They pass through
the complete optimized compiler and use the same host-built driver and scalar
oracle. Their `.quality` files publish the native instruction-ratio limits.
A scalar solution meets each limit; no kernel needs vector instructions.
The driver checks unspecified upper bits on a narrow incoming argument too.
These checks require Python 3, GCC and Cachegrind on Linux x86-64. On another
host both commands record a skip and exit successfully, and the dynamic bar
is not checked.

`make test-improvements` runs optional vector, memory traversal, floating
reduction and scheduling experiments, checking results and reporting work
without a speed threshold. See [the exercise guide](../lowir-optimization/improvements.md)
for inputs, correctness boundaries and reproducible timing commands.

For a failed expectation, inspect the reported predicate or run:

```sh
perl ../scripts/expect_ir.pl tests/o1/<name>.my.mir tests/o1/<name>.ref.expect
```

Debug fixtures carry `!dbg(file, line, column)` annotations. Their predicates
check source locations on surviving calls and returns without comparing the
whole instruction sequence. Removed computations may lose their locations;
combined computations may use a contributing location. Preserve meaningful
locations on surviving operations and do not invent locations from another
function or source statement.

### Full-width XMM frame accesses

A whole-register floating move uses sixteen bytes for an SSE/SSEUP value.
Frame-byte liveness must account for the upper eight bytes as well as the
lower ones, including incoming vector and binary128 argument spills. An access
to only the upper half keeps the full incoming store; ordinary integer register
widths remain unchanged.

### Testing

From this directory:

```sh
make test
make test-debuginfo
make check TEST='tests/o1/100-return-copy-coalesce.t'
```

`make test` runs the O1, O2 and O3 MIR and behavior buckets, the
self-checking C++ programs under `tests/driver/` and `make test-kernels`.
The driver programs must exit zero and write no stdout at all three levels,
when built directly, through PA25 compiler objects (`.obj`), and through PA26
native objects (`.o`) linked with `CPPGM_HOST_CXX`, and through the compiler's
LowIR output passed to the student's `lowir2native`. This also checks that
the two tools agree on the LowIR boundary. The programs check language and
lifetime behavior; they do not require diagnostic counters or a particular
backend design.

`make test-debuginfo` runs `tests/debuginfo/o1`, `o2` and `o3`. Both targets
must pass. Finish with `make test-report-through-pa34` from the repository root
before continuing to PA35's self-host ladder. See
[Testing and references](../TESTING_AND_REFERENCES.md) for test selection.

The numbered buckets group backend features. `tests/o1`, `o2` and `o3` check
code-quality bounds as well as execution; `tests/behavior/` adds correctness
cases and applies bounds only where an expectation is supplied.

### Further improvements

On x86-64 Linux, try `make test-leaf-placement` to check the O3 host object
for `600-short-leaves`. A 24-byte leaf starting at offset 16 crosses a
32-byte instruction window. The same code at offset 32 fits in one window.
Compare the placement of `layout` with its much shorter neighbors. Check
the cost in padding before increasing alignment. This check is optional.

On the same host, `make test-buffer-reset` checks the O3 disassembly of
`reset` in `600-buffer-reset` for repeated vector clears. Four buffer headers
have the same two zero fields, separated by stores of a nonzero value.
Can you reuse a single zero across the integer stores? Compare with
`split`, where a call on one incoming path can overwrite the register.
The disassembly check is optional. The driver test checks both paths.

After meeting the supplied bounds, compare repeated work in your optimized
MIR with measured native execution. Useful investigations include keeping
narrow values unextended until a reader needs the upper bits, sharing a
dying operand's register, avoiding reloads around rare calls, selecting a
high product or a constant divide economically, and placing dependent
floating operations so independent ones can start. PA33's vector output
uses the existing PA30 LowIR vocabulary; accepting and correctly lowering
that output is separate from choosing to vectorize scalar input yourself.

Under register pressure, compare frequently used loop state with values
retained for later readers. Use counts alone can favor a long live range
that displaces several shorter ones. Include register occupancy in that
tradeoff, and measure scalar and vector spill costs separately.

When combining scaled arithmetic with an address calculation, preserve the
operation width, wrapped bits, live intermediate values and any observed flags.
A scalar field may already be contained in an incoming object register.
Compare extracting its bytes with materializing and reloading the object.
Prove byte coverage, signedness and carrier lifetime; preserve observable
memory accesses and flags, and keep a fallback for unsupported boundaries.
Count the work added as well as the memory work removed: an extraction can
cost more than a load when the object and its frame still need storage.

Check results at the ABI boundary as well as inside a function: incoming
upper bits, caller clobbers, phi transfers, exceptional exits and frame
alignment all matter. Measure instruction counts for redundant work and
time for latency and layout changes. Preserve a behavior test for each
counterexample. Neither the course reference dump nor a speed comparison
requires a particular instruction, register allocation or block order.

One incoming value can feed several phi results on the same edge. Those
results can later be live together. Use the copies as register preferences
and still check interference between the results.

Include data-dependent loops with several back edges in layout experiments.
Check that padding and branch shortening preserve behavior after linking;
compare runtime across changes to preceding code as well as instruction counts.

### Scope

PA34 does not require a new LowIR optimizer, source-language changes,
interprocedural machine optimization, instruction scheduling or vectorization.
What it requires is meeting the supplied predicates and kernel limits while
preserving earlier contracts. They reward keeping values in registers over
their whole live ranges, across calls (in callee-saved registers), around
loops and through exception regions, more than local rewrites of a
conservative frame form; a liveness-based allocator over the PA24 machine IR
is the direct way to meet them, and the one later work keeps improving.

### Assembly preservation

PA29's user assembly remains opaque through optimization. Preserve declared
memory/state effects, evaluated operands, ties, early writes, live values and
all outgoing/addressed control-flow edges. Do not reinterpret instruction
strings as arithmetic or infer undeclared effects. PA34's normal
`test-assembly` lane reuses the PA29 native/roundtrip controls at O3 after both
optimizer milestones, with independent result files for parallel reports.
