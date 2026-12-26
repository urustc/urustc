## CPPGM Programming Assignment 33 (`lowiropt`)

### Overview

PA33 adds the first explicit optimization stage to the compiler. The new tool,
`lowiropt`, reads PA8 LowIR text, applies a deterministic optimization
pipeline selected by `-O0`, `-O1`, `-O2`, or `-O3`, and writes LowIR text.

The same LowIR optimizer is also reached from `cppgm` when source programs
are compiled with `--emit-lowir -O1`, `--emit-lowir -O2`,
`--emit-lowir -O3`, or through the ordinary compile/link driver at an
optimization level.

### How PA33 Is Specified

This README separates three kinds of statement, and the course suite is
built the same way.

- The **contract** is what every implementation must do: the command line,
  the LowIR it reads and writes, the behaviour it must preserve, and the
  object path that must accept its output.  Command Line, Output Format,
  Error Handling and Validation Modes are the contract.
- The **quality bar** is what the output must reach on the course fixtures:
  the outcome and the size envelope each fixture states in its
  `x.ref.expect` sidecar, and the lowering floor.  The Quality Bar section
  is normative.
- The **design notes** discuss algorithms, proofs and tradeoffs. They are
  advice, not additional requirements. A different optimizer that meets the
  bar is correct; a course fixture never compares its output shape with the
  reference implementation's.

Run `make test` from this assignment directory to check the course contract.
See [Testing and references](../TESTING_AND_REFERENCES.md) for selecting tests.

### Prerequisites

You should complete PA32 before starting this assignment.

The kernel quality checks require Python 3, GCC and Valgrind's Cachegrind on
Linux x86-64, in addition to the ordinary course tools.

You will reuse:

- the PA8 LowIR syntax and semantics
- the PA10 through PA32 source-to-LowIR lowering pipeline
- the PA24 native backend, PA25 driver, PA9 ABI naming, and PA26 host-runtime path
- the PA32 hosted compiler driver surface

### Starter Kit

The starter kit supplies:

- `pa33/Makefile`
- `pa33/lowiropt.cpp`, linked to the editable `dev/lowiropt.cpp`
- a student-editable `dev/lowiropt.cpp` starter scaffold
- shared compiler support under `dev/src/`
- test directories under `pa33/tests/`
- harness scripts under `pa33/scripts/`
- checked-in `.ref` and `.ref.exit_status` files for the tests

The expected implementation work is in `dev/lowiropt.cpp` and shared optimizer
or driver support under `dev/src/`, especially the LowIR optimizer and
optimization-level plumbing. Reuse your PA8 LowIR reader/writer and later
driver implementation; the supplied harness does not implement these passes.

Use `lowiropt-ref` to inspect example output.
The harness checks the contract sidecars and quality envelopes.

### Command Line

`lowiropt` accepts exactly one optimization level, one output path, and one or
more LowIR input files:

```sh
lowiropt -O0 -o <outfile> <lowirfile>...
lowiropt -O1 -o <outfile> <lowirfile>...
lowiropt -O2 -o <outfile> <lowirfile>...
lowiropt -O3 -o <outfile> <lowirfile>...
```

`--help` and `-h` print usage information and exit successfully.

Both `lowiropt` and the source driver enable [folding identical
functions](#identical-functions) at `-O2`, `-O3`, `-Os` and `-Oz`. Use
`-fno-merge-functions` to disable it or `-fmerge-functions` to enable it
at `-O1`. The last explicit folding flag wins, even if the level follows it.
`-O0` always skips optimization.

PA33 also requires the source driver to route these options through the same
optimizer:

```sh
cppgm --emit-lowir -g0 -O1 -o <outfile> <srcfile>...
cppgm --emit-lowir -g0 -O2 -o <outfile> <srcfile>...
cppgm --emit-lowir -g0 -O3 -o <outfile> <srcfile>...
cppgm --emit-lowir -gline-tables-only -O1 -o <outfile> <srcfile>...
cppgm --emit-lowir -gline-tables-only -O2 -o <outfile> <srcfile>...
cppgm --emit-lowir -gline-tables-only -O3 -o <outfile> <srcfile>...
```

The ordinary `cppgm -c` and link-driver paths must also accept `-O0`, `-O1`,
`-O2`, and `-O3` and use the same LowIR optimization level before object
generation. As with GCC and Clang, omitting `-O` selects `-O0`; optimization
must be requested explicitly.
Compile mode must also accept serialized LowIR text as an input:

```sh
cppgm -c -O0 -o <objfile> <lowirfile>
cppgm -c -O1 -o <objfile> <lowirfile>
cppgm -c -O2 -o <objfile> <lowirfile>
cppgm -c -O3 -o <objfile> <lowirfile>
```

This LowIR object input mode parses LowIR text, runs the same object-prep and
optimization path used by source object compilation, and writes the same
host-compatible relocatable object format.

### Output Format

`lowiropt` writes LowIR text to `<outfile>`. The output must remain valid LowIR
and must preserve the behavior of every defined input program.

The optimizer works on the same LowIR program representation that the object
path consumes. It may use typed internal data structures, but optimized output
must serialize back to valid LowIR, and object generation at a chosen
optimization level must not require extra semantic facts unavailable from that
optimized LowIR text.

This LowIR/object boundary is required in PA33. A correct compile path
may keep LowIR in memory for speed, but it must not pass private frontend or
semantic side data around the serialized LowIR representation. If object
emission needs a fact after optimization, that fact must either be represented
in LowIR or derived again by the object-lowering layer from LowIR. The direct
`cppgm -c` source object and the object produced by `--emit-lowir -O0`
followed by `cppgm -c -O<level>` on that LowIR file should therefore match
for the same source, flags, and optimization level.

This durability rule includes PA27 global section placement. A token-safe GNU
section attribute is serialized as global `section=<name>` metadata and must
survive `-O0` through `-O3`. The replayed object must keep the global in the
same named ELF section and keep relocations originating in that section aimed
at the same symbols; direct/replayed byte equality alone is not the feature
definition.

PA33 adds one source attribute, GNU `cold` (also `__cold__` and
`[[gnu::cold]]`): the function is unlikely to run. The C++ lowering states
it as `cold=yes` on the function's declarations and definition (see
`../pa8/lowir.md`, "Facts The C++ Lowering States"), and `__has_attribute`
answers 1 for `cold` and `__cold__`. The flag is a hint. A call of a cold
function, and the path that reaches it, are rarely executed; the cold
function itself is optimized for size. `tests/driver/o0` compares the
stated fact, and `tests/driver/o2` bounds what the optimizer does with it.

Your output must be deterministic and follow the [LowIR format](../lowir/lowir.md).
Optimization may change instructions and control flow while preserving their
meaning, including initialization, destruction, volatile accesses and cleanup.
`-O0` preserves semantic content without optimization. At higher levels, the
fixture expectations define the required simplifications and size bounds; the
choice and order of passes are yours.

### Error Handling

The tool must fail with a nonzero exit status when:

- no optimization level is provided
- `-o` is missing or has no following path
- there are no input files
- an input file cannot be read
- the input is not valid LowIR
- the output file cannot be written

For failure cases, diagnostics only need to be useful to a developer; exact
diagnostic text is not part of the grading contract. The contents of the
output file after a failed run are undefined.

### Quality Bar

The levels have this contract.  `-O0` parses the input program, preserves all
semantic content, and writes the canonical LowIR dump without running
optimizing transforms.  `-O1`, `-O2` and `-O3` each write valid LowIR that
preserves the behaviour of every defined input program; each higher level
may do everything the lower one does and more.  What the levels do is
your design.

When moving an address calculation closer to its uses, check both control
flow and the order of the printed blocks. Every ordinary use of a temporary
must follow its definition in the text, even if the definition dominates
the use. Phi inputs refer to incoming edges and may name later definitions.
The [reverse layout case](tests/regression/o3/711-shared-address-in-reverse-layout.t)
reads a byte only when all three guards succeed.

For each LowIR or `--emit-lowir` driver fixture `x.t`, the course checks:

- the tool's exit status agrees with `x.ref.exit_status`;
- a successful output passes the LowIR structural validator;
- the output meets every predicate in its `x.ref.expect`
  (`../scripts/expect_ir.pl`);
- the output lowers through the object path at `-O0`
  (`cppgm -c -O0 x.lowir`) whenever the input does.  `make test` sets
  `CPPGM_LOWER_CHECK_APP` so the harness runs that floor; an optimizer's
  output is not correct until the backend accepts it;
- the optimized program behaves as the input's: both are built through the
  reference backend (`lowir2native-ref -O0`) and run, and the optimized one
  must exit the same way and print the same output (`make test` sets
  `CPPGM_LOWIR_BEHAVIOR_APP`).  An entry without parameters runs as
  written.  Otherwise a generated driver is the entry: it calls a
  parameterized entry with fixed scalar arguments or, when the fixture has
  no entry, every function of external binding whose parameters and result
  are scalars, and returns the sum of their results.  A helper the fixture
  declares and nothing defines gets a generated provider that returns zero,
  and when its declaration allows unwinding both programs also run with a
  provider that throws, so the handlers run too.  An `x.driver.lowir` beside
  a fixture replaces the generated driver and providers: it is appended as
  written, its `@main` is the entry, and the fixture's own `@main` is renamed
  `@__behavior_entry`. Use a driver sidecar to choose terminating inputs and
  check meaningful results when the default arguments are unsuitable.
  The lane's summary line says how many inputs ran,
  how, and why the others did not (a pointer parameter or result, a helper
  no provider can define, a program that does not finish); an input the
  reference backend cannot build fails the lane.

An `x.ref.expect` sidecar has two kinds of line.  Outcome lines state what
the fixture is about in terms of the LowIR it reads and writes:
`none(call @callee) in @caller` for a call that must be inlined,
`count(load) <= 1 in ^body` for a load that must be hoisted,
`none(phi) in ^merge` for a choice that must collapse.

Budget lines set upper limits. Use `functions <= N` for the number of
definitions, `instructions <= N` for the number of instructions or
`blocks <= N` for the number of blocks. A budget can also limit a
particular operation with `count(call)`, `count(load)`, `count(store)` or
`count(phi)`, or apply to one function with `instructions <= N in @function`.
Each sidecar states the required bounds and outcomes. The adjacent `x.ref`
shows one solution. You can choose a different instruction sequence.

A fixture's header comment names the outcome its sidecar asks for. A
function that the header calls a control is checked by execution and by
upper bounds only.

An outcome line without a scope counts the whole file. `none(phi)` there
means that every merge of values in every function is gone: a two-way merge
of pure values became a `select`
(`tests/o1/500-form-select-with-effect-guard.t`), or the merge block was
duplicated into its predecessors.

A line scoped to a block (`in @f ^body`) counts the block of that name in
your output. When a pass duplicates or unrolls a block, give the copies new
names and leave the original name on the block that still runs one pass at a
time.

The adjacent array update fixture exercises reuse between iterations. If
the loop writes either element, use the value the next iteration would
actually load. Check reads and writes through other pointers before reusing
a value, and keep the initial load on the path that enters the loop. Try
the positive, zero-trip and aliasing cases with `make check`.

A scope names a function by its LowIR name. Most driver-lane sidecars name
`extern "C"` functions. The others name a C++ function that is not
overloaded, as the supplied references spell it; `../pa8/lowir.md` does not
fix that spelling, so with a front end that spells the name differently the
bound has no effect.

Some sidecars hold only a loose envelope that the unoptimized input already
meets (`600-uniform-local-fill`, `500-conditional-vector-reductions`,
`500-lane-planning`, `600-packed-loop-invariants`). They check behavior and
guard against growth; no transformation is required.

A source fixture in a driver lane is also run: the emitted LowIR is built
into a program through the object path and compared with the source built
at the lane's level (`CPPGM_BEHAVIOR_CHECK_APP`, set by `make test`); both
must print the same output and exit the same way.  A source that does not
build at that level is skipped.

To evaluate one sidecar by hand:

```sh
$ perl ../scripts/expect_ir.pl tests/o1/x.my tests/o1/x.ref.expect
```

`make test-kernels` adds six dynamic work checks: bounded search, aliased and
disjoint field updates, narrow arithmetic, state crossing a cold call and
conditionally updated floating state, plus adjacent updates with an invariant
factor.
They use one host-built scalar oracle and driver, and compare startup-subtracted
Cachegrind instruction counts against the host GCC run at the level in the
`.quality` file (`-std=c++11 -O<level> -g0 -fno-lto`). Each `.quality` file
publishes its limit; the supplied frontend and unoptimized backend isolate
your LowIR work. A scalar solution meets every limit: no kernel needs vector
instructions. The ordinary course suite includes these checks. See
[improvements.md](improvements.md) for their edge cases and measurement method.

Library-call rewrites must preserve side effects and use an ABI provided by
the target runtime. Keeping independent calls is valid; tests judge behavior
and linkability rather than requiring a combined helper call.

#### Fixture families

The paragraphs below say what groups of course fixtures require. The exact
bounds are in each fixture's sidecar.

The `tests/driver` fixtures use facts that the C++ lowering of earlier
assignments states (`../pa8/lowir.md`, "Facts The C++ Lowering States").
`alias=exclusive_result` on a result parameter (PA12): a store into the
result's first `object_bytes` bytes changes nothing that another name can
read, so loads and `repeatable` calls on other storage stay valid, and field
copies into the result can combine. `repeatable=yes` (PA28): an equal call
may be reused while the memory it reads is unchanged. `return=nonnull` and
`noalias_result=yes` (PA28): a null test of the result is constant, and a
store through the result leaves earlier loads valid. `object_bytes=N` with
`N` greater than zero ("Instruction Facts"): the pointer is not null, and
`copy nonnull` keeps that fact after inlining. If your `tests/driver/o0`
output lacks one of these facts, the fixtures that use it fail for that
reason.

An object of at most 16 bytes whose eightbytes are all INTEGER may cross a
function boundary as one integer value: `i64` up to 8 bytes, `i128` from 9
to 16 bytes (`../pa8/lowir.md`, "Object ABI Conventions").
`400-scalar-aggregate-copies` allows no `copyobj` and
`500-packed-floating-bits` allows no store in `@floats`; this form reaches
both. `600-source-returned-object-copy` accepts this form or one `copyobj`.
Returning a staged object must preserve any stores to it after the copy.
Use both objects' access facts before forwarding the return to the source.

No course fixture requires a particular admission cap or pass order. The
fixtures about inlining state outcomes that a range of policies reach. A
small leaf goes inline on an ordinary path, and a single-use internal
function goes into its caller. A callee is measured after it is simplified:
the inline fixtures with long runs of identical stores are not size tests,
because the stores are removable. A callee that has grown by inlining is
judged at its current size (`500-final-callee-inline-cost` bounds the
caller). A large `binding=weak` helper is shared with other translation
units, and `400-weak-worker-growth` bounds its caller. An upper bound on a
function removed by optimization still holds.

A call of a `cold=yes` function marks its block as rare, like a block that
reaches a `return=noreturn` call; a `likely` or `unlikely` prediction marks
one target of its branch as rare. A call on a rare path may stay a call or
go inline: the bounds of `400-cold-call-sites` and
`500-predicted-cold-call-inlining` leave room for one copy of each callee.
An ordinary caller still inlines a small callee.

A `select` or `switch` whose condition is a join of constants is already
decided on each incoming edge. The tagged-value fixtures
(`500-constant-phi-*`, `500-optional-payload-select`) expect the tag, the
dispatch and the storage the tag guarded to disappear. Volatile reads, an
edge where the tag is not a constant and values computed after the join keep
their place. Take each constant at the tag's width before testing it.

A switch whose arms only return constants, or one base address plus constant
offsets, can read its result from read-only data after one range test (see
"Result tables for switches" in the [design notes](design-notes.md)). A
short chain of selects meets the same bounds of `400-return-switch-tables`.
Add no data read where every case returns one value, and keep a default
path's effects.

The sparse-dispatch fixture (`500-sparse-full-key-dispatch`) bounds the
size of `dispatch`. An ordinary switch, a bounded comparison tree and a
guarded table are all valid. If you use part of the key to index a table,
prove the index is in bounds and confirm the entire key before taking a
case. The test includes misses that have the same low bits as real cases.

The repeated-query fixture (`500-share-query-miss-path`) gives several
calls the same inputs except for the tested key. Test the common key on
entry without a predicate call. A proven miss can skip the entire chain.
On a possible match, keep callbacks and exceptions in their original
order. A short comparison chain and a membership test both fit the
published bounds. Only share reads whose values and effects can be proved.

The O3 bit-recurrence fixtures bound repeated shift/XOR work across several
word widths and constants. `k` steps with one constant are linear over bits
(see "Library math and representation" in the design notes): the result is
`x >> k` combined by XOR with a function of the low `k` bits alone, and that
function fits in read-only data indexed by those bits. The size bounds leave
room for one table or for two smaller ones; a form that still spends four
instructions on each step does not fit. The bounds are static instruction
counts: in `500-source-bit-recurrences` a table read meets them, and so do a
loop left rolled and the four unrolled steps of `update_nibble`; eight
unrolled steps for each byte of `update_word` do not. The behavior drivers
exercise every byte input, wider seeds and cases that invalidate a shortcut.

An object returned by value is a read of its storage, not an escape of its
address. Preserve actual address captures, pointer returns, volatile reads
and physical frame observations when combining field copies.

In `610-read-only-pointer`, two fields are read through a private pointer.
At O3, pass the field values directly and remove the caller's temporary
stores. At O0, preserve the original pointer call. See
`610-private-pointer-controls` for cases involving writes, escaping pointers,
aliases, recursion, indirect calls, volatile loads and conditional reads.
Keep their observable memory behavior. In `conditional`, read each word
only on the branch that needs it.

In `610-aggregate-field-limit`, only the two ends of a 64-word copy are
read. Extract those words without copying the whole object. Keep the
larger control compact. In `610-unrolled-byte-copy`, use one load for
`read_word` and preserve the individual volatile reads in `observe`.

In `620-byte-mask`, each lane of `0 > byte` has the sign bit of the
original signed byte. Use a single vector operation and one load in
`signs`. The same shortcut would mishandle zero in `less_than_one`.
Preserve the volatile load in `observed`. In `both`, the caller reads
the comparison lanes too. The first input byte is 128, so its output
lane must be 255.

In `620-cold-result`, `grow` reads a checked result from a local slot.
At O3, eliminate the call to `pair` and the loads and stores in `grow`.
Keep the two calls to `grow` in `main`. The control marks the helper
`cold_pair` itself cold. Keep that call in `slow`. The executable checks
both ordinary and overflowing inputs.

In `621-byte-chain`, read the four adjacent bytes in `word` with one
load. The pointer can have byte alignment and the high bit of the result
can be set. Keep the volatile access in `observe` and read the original
first byte in `overwrite` before replacing it. In `low_byte` only the low
byte survives a merge. Return it without any conversions.

In `621-short-record`, eliminate the local loads and stores in `layout`.
Both paths initialize exactly six bytes. The last two bytes can arrive
as one halfword or as two separate stores. The control `cross` writes a
halfword at offset three. Its high byte must reach the result.

In `622-tagged-cursor`, remove the repeated tag check in `read`. A bad
byte still advances the cursor. In `packed`, the input path always carries
a byte, but the fallback can carry a byte or a full error code. Eliminate
the pointer phi and keep the fallback test. Keep both functions free of
stores. Each call supplies a null pointer for the path it skips.

In `622-interior-bound`, unroll `scan` through its third byte. Every trip
that continues must have passed the limit check. Eliminate that comparison
and the pointer phi. Preserve the length check before each read and the
number of bytes consumed on each exit. In `skip`, a low byte can bypass
the limit check. The sample skips it on the third byte and reads all five.

In `623-small-snapshots`, `advance` reads the two words of a slice and
`fields` reads a byte and a halfword from a six-byte record. At O3, pass
the fields directly and remove the input stores in `tail` and `small`.
Preserve the empty slice and read only the initialized fields. Keep
the pointer parameter of `public_byte` and the calls to `mixed` with
both local and nonlocal storage. At O0 keep the original calls.

In `624-forwarded-effect`, `relay` forwards a tag to `leaf`, which
ignores it. At O2, remove the tag from both private calls. Preserve
the effects of evaluating the argument. Running `repeat(2)` must call
`tick` three times and return 15.

In `624-private-arguments`, `relay` appears before `leaf`. At O3, keep
both calls to `relay` and its call to `leaf`. Pass only the two live
words at each call. Once the common mode selects the fast arm and the
unused argument of `leaf` is gone, `relay` has no use for its bias.
Remove the branch, the XOR and the temporary records. Preserve the
order of the words in each call and the wrapping subtraction. At O0
keep the original calls.

In `625-tagged-payload`, `decode` tests the high bit, strips it and
adds one. The remaining 31 bits cannot overflow a 32-bit word when
incremented. At O3 use integer operations without branches or selects
in `decode`, `wide` and `forced`. In `forced`, bit 1 guarantees that
the input to the subtraction is at least two. Keep the zero case in
`wrap`, where the larger bias can wrap, and take the tag and payload
from their respective words in `separate`.

In `626-nested-fields`, three paths supply words through two joins.
Only the second byte of the selected word reaches the result. At O3
let `field` read the byte directly on each path. In `observed`, keep
the volatile 32-bit access on the second path at its original width.
Avoid reads on paths that the input did not take.

In `627-word-accumulator`, each iteration copies eight bytes into a
private word and adds it to a running sum. At O3, eliminate the byte
loads and stores in `accumulate` and use packed 64-bit addition for
disjoint ranges. Preserve carries across bit 31 and count the initial
sum once. If the state overlaps the input, later iterations must see
earlier writes. A zero count allows null pointers. In `replace`, return
the word copied before the write and leave the new value in memory.

In `628-result-fields`, the private function `produce` fills the last
two words of a local record. At O3 keep both calls in `record` and pass
the two words that `sum` reads by value. Check whether the writer can
expose the result address. The `exclusive_result` promise alone allows
`publish` to save the pointer. Keep the load in `read_saved` and observe
the update through the saved pointer.

In `629-array-copy`, a loop saves its cursor before copying a byte
and reloads it after the write. Prove that the output cannot change
the cursor or any unread bytes. At O3 use one four-byte store for
`append` and one eight-byte store for `indirect`. Return the offset
just past the last byte, including for unaligned output. In `slide`
each write supplies the next byte to read. In `emit` preserve the
four volatile byte writes in order.

In `630-result-overwrite`, a producer fills a temporary and the caller
writes 9 to the output before copying the temporary over it. At O2 the
output must still contain the value from the producer.

In `630-result-copies`, a private function writes a complete 20-byte
result. At O3 have `wrap` pass its output buffer directly to the
producer, even when the last word travels separately. In `tagged`
keep the tag store and write the payload just past it. In `local`
write the two results into separate fields of one record. Check that
moving a write cannot change the program. In `overlap` and `replace`
the payload must win over a prefix write, including when it starts at
offset zero. In `observed` the volatile read must see the old value.
In `escaped` a later write through the saved address
must leave the output alone. In `partial` one return path leaves the
first word untouched, so its initial value must survive.

In `631-packed-comparisons`, `equal` checks two bytes and the remaining
48 bits of each word. At O3 read each word once and compare the pair
once. In `different`, either half differing leads to the same exit.
Combine the tests without branches in both functions. Do the same for
`gap` and `low40`, taking care to compare only the selected bits.
In `sign`, the tested bit in each arithmetic shift is a copy of the
sign bit. Combine this test with the low byte comparison too.

Check what each path contributes to the result. In `score` the first
mismatch determines the score. In `retained` the same predicate is
false on one incoming edge and true on another. In `guarded` a mismatch
on the first byte must skip the volatile store.

In `632-boolean-ranges`, `name` recognizes digits, letters and underscore.
At O2 and O3 use at most three comparisons and no branches or selects.
Look for two equal-length ranges where setting one bit maps every
element of one range to the corresponding element of the other.
In `cross` only the starts have this property. Check all 256 byte
values to see why the same rewrite would be wrong there.

Use one comparison for the signed interval in `window`, including
when the input is the smallest or largest signed integer. In `wide`
the select tests whether the whole condition is nonzero. Even the
value 2 must produce true.

In `634-copies-of-one-constant`, a slot holds a copy of a read-only table
and is only read. Read the table itself and drop the copy. The table's name
can reach the copy through a temporary. Several copies may fill one slot if
they all copy the same table, which is what each use of a Rust `const` array
in a loop looks like. Keep the copy if the slot can hold anything else: in
`either` a second table, in `stored` a changed word, in `passed` what a
callee writes and in `written` an older value of a global that changes.

In `635-floats-of-one-word`, a structure of floats was passed by value and
inlined, which leaves one integer load, a shift and a conversion per float.
Load each float by itself: that saves the shifts and the moves between
integer and float registers. Do it only when all uses of the word are such
floats and nothing writes to memory before the last. Otherwise the word stays
in a register anyway, and the program would read the same bytes twice.

In `633-result-paths`, the short path through `make` writes two trailing
zeros. At O3 let the native generator see those constant stores together
by avoiding a separate phi for every field. Both branches must still
write the complete result. The incoming edges are listed in different
orders in the phis.

In `read` load at most the tag and the common word before branching.
Only one arm needs the last two words. If you delay those reads, they
must still see the values from the call before the volatile overwrite.
In `again` the second call replaces the result before the branch, so
the first result's fields must be read before that call.

In `634-record-reads`, the index in `pick` is known only at run time.
At O3 read the selected word directly from the argument and keep
the update to that argument. The temporary copies have no other use.
In `tail` wait until both branches select the full record before
reading the last word. The volatile overwrite must follow that read.

In `repeat` each iteration writes the source word that the next
iteration would read. That read must still return the saved value.
Check every path between the copy and its uses, including backedges.

In `635-branch-fields`, the same word is used whole on one arm of
`pick` and as two fields on another. At O3 avoid reading it on entry
and extract the flag and the upper half without shifting a full word.
In `saved` the middle block overwrites the record. The later read
must still see the original upper half. Check the entire path when
moving a load across more than one branch.
In `shared`, both arms use the same byte. The overwrite in the entry
block forces the read to stay before the branch. Read the byte once
and use its value on either arm.

In `636-packed-fields`, consider the result of each comparison for
both possible tags, even when the tag itself is unknown. At O3 only
the input comparison in `choose` is needed. Check the predicate and
width carefully. The two arms of `negative` have different signs.

In `rank` and `flag`, recover the original scalar when the extracted
bits all came from one input. Track the position of those bits across
shifts and extensions. In `overlap`, a second input can set bits in
the same byte. The result must include both inputs.

In `637-tag-edges`, the tag occupies the low byte of a word.
At O3, use the three input decisions in `route` to reach the
correct arm. Each arm can still receive two different payloads.
In `outer`, both the sum and the difference leave the low byte
clear. Avoid packing those results just to test the tag. In
`separate` each arm has its own payload and can return directly.

In `live`, a shift by seven puts a variable bit in the tag. Test
both odd and even inputs. Preserve the volatile store selected by
the branch and the original word used after the paths meet.

In `638-scalar-snapshot`, `decode` returns a flag or an error code.
Its error arm copies one byte and immediately reads it. At O3,
avoid leaving any copies, loads or stores in `decode`. Preserve the
saved value in `snapshot` when the source changes. In `part`, a
one-byte read leaves a second byte for a later volatile load.

In `639-order-comparisons`, subtract two strict integer comparison
results to encode less, equal and greater as −1, 0 and 1. At O3
`missing` can return false directly. Both `edition` and `earlier`
can test the original operands with one comparison. Account for
the width and signedness of the outer test. Preserve the stored
tag in `save`. In `mixed` the signedness differs, and in `other`
the two comparisons use different operands.

In `640-shifted-fields`, consider which bits the final truncation
keeps. At O3, `word` can read its low 32 bits directly and `byte`
needs only the left shift for the volatile store. Keep the sign
fill in `signed`, where the result is wider than the surviving
field. In `second` the two shift counts differ.

In `641-record-iteration`, the row index is only known at run time.
In `visit`, both endpoints use the same row. At O3, remove the loop
and its pointer comparisons while preserving the three conditional
increments in order. In `span`, the endpoints use independent indices.
The example visits seven bytes there. Preserve every volatile read.

In `642-spare-capacity`, a subtraction or XOR used only to test for
zero can compare its operands directly at O3. In `reserve`, the first
branch already proves that the unchanged length and capacity differ.
Test the pair again only after reloading both fields. In `observed`,
the volatile read must still run when the new pair is equal.

In `643-countdown`, the entry guard in `fill` excludes a zero bound.
At O3, carry the value being stored and decrement a separate remaining
count. Both stores see the same value, including when it wraps. Keep
the unsigned test in `always`, which runs once even for a zero bound.

In `644-boolean-byte`, a one-bit store writes a byte containing zero or
one, even for a wider input. A one-bit read sees only the low bit.
In `check`, prove that both incoming values are booleans before removing
the error test at the join. In `decode`, byte 2 can still occur and must
return 99. At O3, eliminate the private memory round trips.

In `645-select-feedback`, the pointer in `count` advances identically
whether or not the count increases. Use a select for the count at O3.
In `walk`, the choice of pointer feeds the next load. Keep that branch.

In `646-leaf-calls`, simplify `isolated` even though it has no calls or
callers. The only use of `bump` takes its address. At O3, fold the known
callback in `main` and keep the indirect call in the public `dispatch`.

In `647-recursive-no-inline`, the promise on `fib` also applies to calls
from `fib` itself. Keep the error path through the cold `report` function.
A tail call may become a loop. Avoid copying the recursive tree at O3.

In `648-impossible-tag`, the missing layout in `recover` can only reach
two unreachable exits. At O3, remove the tests and compute the result
from the successful payloads. In `checked`, a missing layout has a real
return value. Preserve the overflow and size checks there.

In `649-record-stride`, the callback receives a private copy of a
16-byte record. At O3, load and store the two adjacent words together
and carry the byte offset through the loop. Prove that the final
increment fits before scaling the exit bound. In `wrap`, the offsets
repeat after four iterations. Include all six in the sum. The caller of `slide`
passes overlapping ranges. Preserve the order of its reads and writes.

In `650-conditional-copy`, `choose` reads just the tag and a few fields
when it skips the callback. At O3, read those fields directly and make
the private copy only on the call path. The callback may change its
argument. In `observe`, it saves the address on the first iteration.
The final load through that address must see the second record even
though the second iteration skips the call.

In `651-partition`, `search` probes the midpoint of a nonempty sorted
slice. Each iteration chooses a base and removes half the remaining
length. At O3, use a select for the base so the only branch in the
loop tests the remaining length. In `walk`, the next load also depends
on the previous result, but the step stays fixed. Keep that branch so
the processor can speculate through predictable updates.

In `652-order-guards`, `order` encodes the results of two strict
comparisons. At O3, remove the redundant equality test and the branches
that guard the greater-than result. If the arguments are equal or in
ascending order, the greater-than result is already false. Check both
outcomes of `mixed`. A signed and an unsigned test on the same bits can
both be true.

In `653-load-schedule`, `gap` has an independent load between a
read and the addition that consumes it. The O3 reference schedules
the addition next to its input. In `observe`, keep both volatile
accesses in order and compute the answer from the original value.
A straight-line function with no value that can move earlier can
skip building the integer scheduling tables entirely.

In `654-vector-payload`, a tag determines whether the caller needs
a pair of fields. At O3, read the vector only on the copy arm of
`forward`. Read it before the volatile overwrite so both original
words reach the output. In `snapshot` the overwrite comes before
the branch, so keep the load before the overwrite.

In `655-return-store`, both arms of `classify` write a volatile byte
and return. At O3 select the byte and return value using the same
comparison and issue the write once. In `separate`, only the chosen
address may be written.

In `656-slot-cost`, the caller fills a local record and passes its
address to a hash function. At O3, compute the hash in `local` using
the original inputs without writing and reloading the record. In
`borrowed`, the record belongs to the caller of that function.

In `657-inline-tags`, the tag in `small` can be either 2 or 5. Both
choose the same arm of `dispatch`. At O3 remove the call and branch
while writing the actual tag once. In `mixed`, tag 6 takes the other arm.

In `658-cold-caller`, inline the ordinary helper inside `cold_caller`
at O3. Keep the calls to `step` in order. The call from `ordinary`
to the explicitly cold `rare` should stay out of line.

In `659-single-use`, the expanded `round` is large, but private.
At O3, move its work into `run`, its only caller. Preserve every
step in the sequence.

In `660-narrow-load`, forward narrower integer loads from wider known
loads, stored literals and private slots without emitting duplicate
offset-zero loads. In `escaped_high`, keep the upper load while the
passed slot must stay in memory.

In `661-ptr-copy-null`, retype pointer-width integer equality compares
through pointer copies to pointer compares at O3 so null selects and
in-bounds address offsets fold directly. Keep `non_zero` intact.

In `662-packed-phi`, split packed integer phis whose uses only extract
bit slices, including cascading byte-packed joins in `byte_stages`, so
constant tags and packing shifts disappear at O3. Keep `escape_packed`
intact when the whole packed word escapes.

In `663-branch-chains`, collapse unordered contiguous branch chains in
`unordered_range` to one range test and sparse three-way chains in
`sparse_mask` (including a pure fallthrough step block) to a range
guard plus bitmask test at O3. Keep `distinct_phis` separate when the
shared target has differing phi values.

In `664-sink-diamond-loads`, sink local-slot vector loads in
`sink_past_diamond` out of the entry block into the single-predecessor
error arm even when the error arm contains a cleanup diamond before its
final use. Keep the load in `keep_multi_pred` before the multi-pred join.

In `665-slice-index-step`, place constant-offset pointer index steps
after local reads through pointer copies in `sink_slice_step` while
leaving `keep_live_base` unchanged when the base pointer stays live out.

In `666-pair-compare-threading`, thread duplicate variable-to-variable
comparisons in `thread_vec_push`, fold dominating pair comparisons in
`dom_pair_fold`, merge redundant same-pair `or` comparisons in
`merge_or_cmp`, and cancel byte-index pointer-copy differences in
`sub_index_diff`. Keep `cross_sign_guard` intact across signed and
unsigned domains.

In `667-bit-bounds-and-ctz`, fold masked-index bounds checks, `ctz`
range bounds and nonzero `ctz` sentinel `or` masks in `hash_ctz_bounds`,
and non-wrapping zero-extended `u32` addition overflow tests in
`u32_add_no_wrap`. Keep the sentinel `or` in `zero_ctz_guard` when the
input may be zero.

In `668-cross-block-vector-load`, forward cross-block `v128` loads through
a vector `phi` in `forward_vec` and partially forward across the clobbered
arm in `clobbered_vec` while keeping the volatile load in `volatile_vec`.

In `669-overwritten-bulk-stores`, remove `zeroinit` fully covered by
subsequent stores in `overwrite_zero`, drop scalar stores overwritten by
non-aliasing `copyobj` in `overwrite_by_copy`, and fold init-less unrolled
byte copies in `initless_byte_copy`. Keep the store in `copy_reads_first`
when the following `copyobj` reads from that address.

In `670-udiv-bounds-and-ptr-diff`, fold unsigned division bounds on `ctz`
in `ctz_udiv_bounds`, remainder-times-constant bounds in `umod_mul_bounds`,
and byte-index pointer-copy differences in `ptr_index_diff`. Keep the
unbounded signed division guard in `signed_div_guard`.

In `671-wide-epilogue-and-licm`, avoid re-vectorizing or unrolling the
scalar epilogue of a wide loop in `epilogue_no_revect` and keep cheap
extracts inside non-latch-dominating rare loop blocks in `rare_extract_licm`
while still hoisting latch-dominating extracts in `hot_extract_licm`.

In `672-constant-and-versioned-fills`, collapse repeated-byte constant
wide-fill loops together with their scalar tail into a guarded `memset`
in `const_fill_collapse` and `const_fill_cloned_literals`, version runtime
wide-fill loops through simplified entry guards without vectorizing their
`< 16`-byte scalar tail in `runtime_fill_versioned`, and keep
non-repeated-byte constants in `non_repeated_const_fill` and volatile
stores in `volatile_fill_kept` out of `memset`.

In `673-copy-loop-dst-bound`, recognize destination-bounded pointer copy
loops for both integer (`copy_dst_bound_u32`) and floating-point
(`copy_dst_bound_f64`) elements with an overlap guard while keeping
volatile copies intact in `volatile_copy_dst_bound`.

In `674-wide-aggregate-slots-and-inline`, split 8-byte aligned `i128`
accesses on private aggregate slots so wide register-pair slice helpers
(`slice_pair_inline`, `select_wide_inline`) promote and inline cleanly,
fold split-and-repacked `i128` round trips in `repack_passthrough`, and
keep volatile `i128` slot accesses intact in `volatile_wide_kept`.

In `675-slot-sharing-cold-traps-and-wide-literals`, propagate `cold=yes`
across wrappers of cold callees (`cold_wrapper`) without marking warm
callers (`warm_caller`), merge duplicate cold `abort()` tail blocks
(`merge_abort_tails`), share non-escaping stack slots across unkept and
builtin `memset` calls (`share_nonescaping_slots`) while keeping
overlapping (`keep_overlapping_slots`) and escaped (`keep_escaped_slots`)
slots distinct, hoist repeated 64-bit x86-64 loop literals
(`wide_loop_literals`), and combine adjacent 32-bit loads compared against
halves of a 64-bit word (`join_load_word_compare`).

In `708-a-large-slot-copied-out-whole-with-one-field-updated-stays-one-copy`,
`pick` chooses between two 256-byte objects and updates one word. Copy the
chosen object into the result once per path and update the word there.
Avoid splitting every word at the join. The control, `tally`, reads three
words and updates a fourth.

In `709-eh-moves-share-one-slot`, extend non-escaping slot sharing and move
joining across exception-handling regions (`eh_chain`, `eh_dead_after_throw`):
track active handler stacks so slots dead on both normal and unwind paths
collapse into one slot and drop their move copies, while keeping slots live in
a cleanup handler or overwritten only after a potentially throwing call apart
(`eh_handler_reads_source`, `eh_overwritten_after_throw`).

In `710-exclusive-result-named-across-calls-and-cleanup`, name a returned local
slot directly as the caller's exclusive indirect result even when unkept helper
calls operate on it or unrelated cleanups run between the move into the result
and `return` (`chain_and_deferred_drop`), while preserving copies when the slot
may escape to an unknown call (`captured_before_drop`), when a return path
leaves the result unwritten (`partial_return`), or when a post-copy
cleanup handler can still observe the slot (`post_copy_handler_read`).

In `711-equal-constants-at-a-join`, `pick` chooses one of three texts and
its length. Two of the lengths are equal but each arm spells its own 3. At
O2, compare the constants by value and choose between those two texts with
one select for the address. Only the test for the shorter text may branch.

In `712-paired-running-sums`, the wide loop adds two registers of input
on each round. At O3 on x86-64, give each addition its own running sum so
that neither waits for the other. Seed only one of them and add the two
once after the loop. Signed overflow wraps in both functions. Check the
lengths that leave a few passes to the scalar loop.

In `713-a-value-made-before-a-merged-test`, `first_byte` tests a length for
zero and then for one. At O3, test it once. The block of the second test
also makes a pointer that the next block loads through, so keep that value
when you skip the block.

In `714-a-field-of-a-packed-field`, a record of small fields travels in one
integer, with a smaller record inside it. At O3, read a field of the inner
record with one shift of the whole, so that in `spaces` the byte is compared
as it was loaded. In `unknown`, the bits above the inner record can be set,
so they still have to go.

In `715-tests-of-a-product`, `size` tests that `count * 24` fits in 64 bits,
through the high half of the product, and then that it is at most 2^63 - 8.
At O3, test the count instead: each limit divided by 24. The second test
then covers the first, and both leave for the same place with the same
answer, so keep only the second. In `which` the answers differ, and in
`wrapped` the product can wrap, so these tests stay as they are.

In `716-a-scaling-that-fits`, `length` finds the length of an array from its
two ends. At O3, return the count itself: `count * 24 / 24` is `count` where
the product does not wrap. `words` divides by 8 and becomes one product by 3,
and `is_empty` tests the count. In `wraps` the product carries no such fact,
and in `pairs` the shift does not divide 24, so both keep their product.

In `717-two-counters`, `at` counts up from zero in `filled` while `left`
counts down from `count`, and the loop goes on while `left` is not zero. The
two always add up to `count`, so at O3 `at < count` needs no test in the
body. In `below` the loop's test is the other way around. Keep the test in
the other functions. In `by_two` the counters move by different steps, in
`tested_late` the first round runs before any test, and in `goes_on` the
loop continues after `left` was zero.

In `718-a-cleanup-on-the-way-out-of-a-short-loop`, `total` throws from a loop
of four passes. At O3, write out the four passes. The block that throws opens
a cleanup whose handler reads a value from that block. If you copy a block
for each pass, every value that a handler reads must still be defined on each
way to it. One block that takes the values of the failing pass through phis
is enough.

In `719-a-path-that-writes-nothing`, a slot holds a tag and a number, and
the path of the empty option writes only the tag. A slot that was not written
may hold anything. At O3, use the number of the other paths there too, if
they all write the same one and it exists on the path that writes none. The
number then needs no choice in `one_value` and `twice_the_same`. In
`two_values` the paths write different numbers, in `made_on_the_path` the
number comes from a call on one path only, and in `written_on_both` nothing
is missing.

In `720-a-word-of-two-halves`, two 32-bit numbers are passed and returned in
one 64-bit word. Keep them in two values where a loop uses them one by one:
`fold` then counts with one addition instead of taking the word apart and
joining it again in every round. `checked_steps` makes an option in each
round, and `option` returns one whose number is the same on both paths. Leave
the word whole where every round hands it on (`moved_whole`), and where a
part is smaller than a half (`smaller_piece`).

In `721-zero-behind-an-address`, the comparison `0 > byte` of `620-byte-mask`
finds its zero through the address of a constant. Recognize it there too, in
`signs` and in the loop of `count_signs`. The constant that `further_on`
loads lies behind the zeros, and `main` writes the global of `below_limit`.

In `722-a-large-object-on-its-way`, an object is copied into a slot, a test
follows, and the slot is copied to its last place. Where the program declares
`memmove`, one call of it does the work of both copies, for the two places
may overlap. The slot can be named by its address, or be two slots in a row.
Keep the slot where the source changes in between or where it is read again.
A small object stays with the two copies in place.

In `723-walks-of-one-loop`, several values move by a constant in every round:
one counts up from zero, one counts down to zero, and a pointer walks to an
end. Two that need the same number of rounds are at their ends in the same
round. Where the loop's test found that one is not at its end, the other is
not either, so at O3 `copied` tests only `left`, and `by_end` only the
pointer. Keep the other test where the steps need fewer rounds
(`two_at_a_time`), where the product that gives the end can wrap
(`product_wraps`), and where the limit is not the same in every round
(`limit_moves`).

In `724-range-test-before-a-switch`, a range test in front of a switch takes
the distance of the word from a constant, as an unsigned number: `word - L`
is below `N`. The words that pass are the `N` from `L` on, and they can go on
at the least value behind the greatest one (`around_the_end`). The switch
tells the same words apart, so its default can answer the range test. In
`one_more` one word passes the range test and has no case. It needs a case of
its own, since the default now stands for the words outside.

In `725-steps-of-a-known-counter`, each loop has a counter that starts at a
constant and changes by constant arithmetic other than an addition: the bits
of an exponent are shifted out, a number is divided by ten, a byte doubles
until it wraps to zero. Follow the counter from round to round, in its own
width, to find the number of rounds. Where it is small, write the rounds out
at O3 as in a counted loop, also when the loop has a second way out
(`until_zero`). Give up after a fixed number of rounds: the counter of
`around` returns to its start.

In `726-a-length-beside-a-cleanup`, each round of a loop loads the length of a
list, stores a number at that place and stores the length plus one. The round
has an exception region with a cleanup around it. The marks where a region
begins and ends write no memory, so from the second round on the length is the
value stored by the round before, and a phi can carry it (`filled`). The store
stays, since the cleanup reads the length. In `filled_with_odd` a call in the
region writes the length, and each round must load it.

In `727-a-long-chain-of-tests`, 40 comparisons one after the other ask about
the same word. One switch, or one look into a table, answers all of them
(`length_of`). A limit on the length of such a chain is sound only to bound the
work of the pass. It has to lie well above the number of variants that real
programs match, or a long match becomes several switches in a row. In
`length_or_next` a test in the middle asks about another word and stays.

In `728-vector-of-stored-scalars`, functions store the lanes of a private
array one by one and then load the whole array as a vector. A processor does
not combine several waiting stores for one load, so the load takes long.
Where memory forwarding knows a scalar of four or eight bytes for each part
of the vector, join the scalars with `vector` operations (`fromi64` and
`punpcklqdq` in `pair`) and drop the load; the stores then have no reader.
Known lanes make a constant (`reversed`). Keep the load when a later store
changed a part of a lane, or when another function can write the array.

In `729-a-total-lent-after-the-loop`, a loop adds to a local total, and only
after the loop another function gets its address. Until then no one else sees
the total. Keep it in a register and store it once before the address is taken
(`total`), also if forwarding has already removed the load in the loop and
only the store is left. A cleanup of the loop can take the value of the last
round from a phi (`total_or_note`). In `total_shown` each round lends the
total, so each round has to store it.

In `730-lanes-stored-before-the-loop`, the lanes of `shifted` are stored
before the loop that loads them as a vector. In the loop those stores are long
done and the load costs no more than any operand, so do not join the lanes
there. In `mixed` one lane is stored in the round that loads it: join.

In `731-arrays-in-registers`, a loop over four elements inside `orbits`
becomes straight vector code. After that, each round of the outer loop loads
what the round before stored in the arrays. Look at the memory of a loop again
once its inner loops are gone: keep the vectors in registers and store them
after the last round. In `shown` a function reads the array in each round, so
it stays in memory.

Count the registers before you do this. The inner loop of
`500-interchange-rows` updates a row of 16 vectors, and x86-64 has 16 vector
registers in all. With every one of them kept, the loop saves and restores
registers on the stack instead. Leave half of the registers to the values
within a round: keep 8 of the vectors, and the other 8 in memory.

In `732-fields-of-a-packed-record`, a record of a tag and four bytes is passed
in one integer. The word that packs it holds the tag and three of the bytes,
so no field has a load of its own, and memory forwarding and slot splitting
both stop. Follow each field from where it is cut out of the integer, through
the shifts, extensions and `or`s, to the bytes it was loaded from, and load
just those. A phi with a literal on one way in gets a phi per field
(`number`). Keep the word where a call takes it whole (`kept`).

In `733-values-in-their-own-type`, a value takes a way through another type
and comes back. The low half of a shift of a zero-extended word is the shift
of the word when no higher bit can reach it, so `turn` needs no conversion.
In `weight` the only use of a loaded integer needs its bits as a float: load
a float. In `both` the integer is needed as well, so the load stays as it is.

In `734-steps-on-a-packed-state`, `step` does one of eight kinds of steps on
two words that it takes and returns packed in one integer. As a whole it is
too large to go inline. Where a call names the kind, count only the case that
is left, and count the packing around the call as gone when both sides are in
one body (`mix`). In `any` the kind is not known and the calls stay.

In `737-wide-staging`, two halves of 32 bytes pass through one aligned slot
that is only copied. Splitting the slot into 8-byte fields costs twice as many
loads and stores as its bytes need. Where no access gives a field a type of its
own, keep each full 16-byte piece in a vector, and use narrower fields for a
tail only. Read both inputs before the overlapping write.

In `738-packed-counts`, `digest` takes the address and the count of some words
packed in one 128-bit integer. It is too large to go inline, but its calls
state just two counts. Give each count a body that knows it, and let the calls
that agree share that body. Do this only where every call of a private function
states the upper word, and bound how many bodies you add. In `scan` the count
is not known before the program runs, so it is still cut out there.

In `740-address-in-each-thread` (`tests/host/o2`), a switch chooses one of
several thread-local variables, and a global is set to the address of another.
Each thread has its own copy of the variables, so none of these addresses is
the same in the whole program. Do not put them in a table or in the initial
value of a global: compute them in the thread that uses them.

The guarded-publication fixture (`600-guarded-record-publication`) asks
`publish` to write the result without a whole-object staging copy. One
approach writes the final fields directly on the fast arm and initializes
the local record on the arm that passes its address. Preserve the final
writer of every byte, updates made by the call, and the result read after
the branch. The partially overwritten record is a control. Preserve its
unwritten bytes even if you leave its copy in place.

The private-snapshot fixture (`600-private-snapshot-unwind`) asks
`inspect` to avoid an extra whole-object copy. Reading the needed fields
from a proven private snapshot or passing the saved fields to a closed
internal callee both fit the bounds. The saved values must survive writes
through an alias to the original object and remain available during
unwinding. Keep every observable cleanup and any externally visible
calling convention. The repeated-query and private-snapshot outcome checks
run in the Linux x86-64 course lane.

The object-transfer fixtures use equivalent value-copy and whole-object
memory forms. Preserve when each snapshot is taken while meeting their size
bounds. Boolean-storage fixtures also read through byte types: preserve
arbitrary byte writes, escaped storage and volatile accesses. Counter fixtures
include nonnegative loops, negative starts and wrapping counters; any arithmetic
simplification must preserve all of them.

Coupled loop values can also bound each other. Meet the bounded-search and
averaging fixtures' arithmetic bounds while preserving signed rounding,
overflow, every entry seed and computations observed before a guard.

When a short loop has a second bound, check whether it has room for every
iteration before choosing a fully unrolled path. Use a comparison that also
works near the signed limit. Check the empty range, the short tail and the
values and stores that reach the exit from each path.

When every packed use of an induction value truncates it, consider keeping
the packed counter at the narrower width. Check wraps at that width and keep
the full-width value wherever addresses, exit conditions or scalar iterations
observe it.

Boolean conditions may pass through selected zero/one values and integer
retypes. Meet their quality bounds while preserving actual narrowing of
arbitrary integers; a nonzero value can become zero when narrowed.

Meet the conditional-store fixtures' branch and store bounds while preserving
the selected values, cursor updates and empty-input behavior. Keep alias reads,
callbacks, volatile accesses and potentially trapping work correctly ordered
and conditional.

Large-object fixtures combine indexed payloads, recurrent scalar fields and
whole-object snapshots. Meet their bounds while preserving every copied byte
and the time each snapshot is taken. Keep volatile accesses and overlapping
field views observable.

Private-allocation fixtures include pointers loaded from older objects,
published addresses and opaque callees. Remove repeated reads only when their
memory cannot change; an allocation's freshness alone does not establish that
its address stays private.

Recursive-dispatch fixtures bound redundant call layers around loop work.
Preserve recursive exits, argument effects, unwinding and the stated code-size
bounds; the tests do not prescribe a particular call-graph algorithm.

Private fields accessed through signed and unsigned views of one width should
remain eligible for scalar replacement. Preserve bit patterns, each reader's
interpretation, Boolean conversions, true overlaps and observable accesses.

Whole-vector values stored in private aggregates can remain whole through
copies and zero initialization. Use typed access and escape facts to avoid
scalar memory round trips; preserve observable writes and volatile accesses.
If a loop transformation exposes fixed vector fields, check the aggregate
again. A pointer stored into its own aggregate can become dead after its
last reader disappears. Preserve self-references that can still be observed.
Unrolling a short outer loop can expose constant indices in an inner loop.
Check the cost of the resulting code and the values it keeps live across
the remaining loops.
Packed shifts whose count becomes constant may use immediate operations,
with oversized logical counts producing zero and arithmetic counts retaining
sign fill. Equivalent implementations satisfy the same behavior and bounds.

#### Identical functions

Sometimes two local functions do the same work under different names.
**Folding** lets both sets of callers use one definition. Preserve the
results, side effects, calling convention and all observable identities.
Honour `no_inline=yes` even when a call can use a different definition.

In [600-local-calls](tests/o2/600-local-calls.t), `@root` calls two internal
helpers in succession. Each adds one. Calling `@root(40)` must still give
42. The [budget](tests/o2/600-local-calls.ref.expect) allows at most two
function definitions in the entire output, including `@root`. Either
helper can survive. Declarations do not count. Choose your own algorithm,
instruction sequence and pass order.

The other `-O2` cases test where sharing is safe.

* [600-recursive-copies](tests/o2/600-recursive-copies.t) has two copies of
  a mutually recursive pair. Fit the caller and one pair into three
  definitions. The two base cases give different results.
* [600-different-leaves](tests/o2/600-different-leaves.t) has two call
  chains that differ only at the bottom. The caller must still see the
  difference after two layers of calls.
* [600-observed](tests/o2/600-observed.t) stores a helper's address in a
  global. Keep that helper callable through the pointer. The direct call
  can use it too, leaving at most two definitions including the caller.
* [600-distinct-addresses](tests/o2/600-distinct-addresses.t) stores both
  addresses. The functions return the same value, but the two pointers
  must still compare unequal.

Before removing a definition, check its binding and every use of its
symbol. A direct call can be redirected. A reference in data, an alias
or assembly can expose the function's identity. Preserve required
external definitions, entry points, code labels and adjustment thunks.
A replaceable function may have a different body when linked.

Run one case from the assignment directory with
`make check TEST=tests/o2/600-local-calls.t`. The Perl runners check the
definition limit, validate and lower the output, and compare executions.
The test driver is added after optimization, so its functions do not
count towards the limit.

### Design Notes (Non-Normative)

The fixtures are small; the optimizer's real input is PA35's self-build of
the whole compiler, where functions are large, calls sit inside loops and
most bodies have cleanups. A few principles matter there more than any one
pass:

- Run the passes over each function repeatedly, to a fixed point or a
  budget, rather than once over the program. Inlining exposes constants that
  folding removes, which exposes branches that simplification removes, which
  shrinks callers below the inlining threshold.
- Count what every admission rule excludes. A rule that skips a function
  for its size, its exception handling or a call in a loop costs nothing on
  the fixtures and may exclude most of a real program; know the fraction.
- Keep facts that cost nothing to keep. `typed`, `nowrap`, `exact` and `inbounds` come
  from the lowering (`../pa8/lowir.md`, "Instruction Facts"); an optimizer
  that preserves them through copies and drops them where it speculates can
  use `typed` to keep a value in a register across a store of another type.
  An inbounds element address compares equal to null exactly when its base
  does; plain wrapping addresses require their original comparison. Preserve
  this distinction through address merging and conditional speculation.
  Functions with persistent code addresses can still forward private storage
  across ordinary internal joins. Addressed entries retain their memory state
  and cannot acquire phi inputs from indirect edges.
  Equal loop-carried values may depend on each other through several joins.
  Prove equality by matching their incoming edges and external values.
  Equal literal values may use different spellings. Preserve distinct seeds,
  updates and predecessor choices. Bound the proof work.
  When a packed integer load supplies only one byte-aligned floating field,
  reading that field directly can avoid unpacking work. Preserve snapshot
  boundaries, volatile and atomic access widths, and the exact bits of floating
  fields. A reinterpreted field does not inherit the wider load's alias type.
- When an optimization makes the output slower because the backend lowers
  the result badly, fix the backend. Withholding the optimization leaves both
  problems in place, and the rule that withholds it has to be found and
  undone once the backend improves.
- Know what blocks inlining in real code. A callee that contains exception
  instructions is the common case (any destructible local and a call), and
  LowIR's handler edges are implicit (see PA21's handout). An
  optimizer must track the handler stack or prove the copied regions no
  longer needed. Every normal and exceptional path must leave balanced state.
  An `eh_try` landing that pops its own record with `eh_end` needs a
  targetless `eh_cleanup` to retain that record on entry, as specified in
  [LowIR's exception-handling contract](../lowir/lowir.md#exception-instructions).
- An ellipsis alone does not require a separate call frame. A small function
  that never inspects its unnamed arguments can be substituted like a fixed
  argument function, preserving every argument's evaluation and cleanup.
  `va_start` and `va_arg` require a separate proof about the argument area.
- A block that calls a `cold=yes` function is rare, like a block that reaches
  a `return=noreturn` call. A cold callee larger than its call is usually
  better left a call, and a cold function gains little from copies of its
  callees. A small cold callee may go inline; keep its path rare afterwards,
  for example with an `unlikely` prediction on the branch into the block.
- A function that only forwards a call and returns its result may not need a
  separate call at each use. Preserve argument order, conversions, object
  materialization and cleanup when composing such boundaries.
- For library math rewrites, use the effective call boundary. A direct
  call with an explicit boundary can have effects beyond the result and
  `errno`, including reads and writes of floating-point state. Preserve
  reads of `errno` after a call, including direct symbol references and
  reads of its object representation through a pointer.
  When merging trigonometric calls, preserve the error each call can
  set if a store or another call may change the error number between
  them. Check every path through a control-flow join.
  For a fixed-exponent `pow` or `powf`, prove that the replacement arithmetic
  preserves the required error behavior, or leave a library call for inputs
  that can raise a range or pole error. Evaluate the arithmetic only on a
  path where it is safe.
- A write fully replaced through the same address before any possible read
  need not reach memory. Address identity can prove this even when an array
  index is dynamic. Preserve alias reads, volatile and atomic accesses,
  callbacks, exceptional paths and bytes a partial write does not replace.
- A complete constant-byte fill can determine later integer reads through
  varying indices. Preserve other writes and observations; the object-content
  fixtures include pointer merges, partial fills and escapes. No particular
  propagation pass is required.
- A conditional choice between fields can sometimes use one indexed address
  and one read. Prove the bit test and byte offsets, preserve which address
  is accessed, and keep volatile reads and memory dependencies observable.
  Account for element scale, negative offsets and unaligned fields without
  adding redundant address work.
- Cases sharing one destination may describe an interval. Preserve widths,
  signed boundaries, holes, default behavior and guarded effects when exposing
  that choice to simplification or predication.
- Combining independent operations can expose new loop-invariant work.
  Recheck affected loops without moving reads or trapping work onto paths
  where they did not execute, or changing floating-point evaluation order.
- Keep the optimizer's own work bounded. PA35 compiles the whole compiler
  at `-O3` with this optimizer; [the design notes](design-notes.md) describe
  how to avoid repeating work.

The sidecars state observable outcomes and output-size limits. Consult the
[design notes](design-notes.md) for the reasoning behind possible approaches.

### Further improvements

Once the course checks pass, investigate work that repeats on hot paths. The
design notes cover newer examples: keeping table lookups and object fields in
registers, simplifying library math, specializing calls, unrolling bounded
searches, and computing independent values in vector lanes. These are useful
directions for experiments; they add no named-pass requirement to this
assignment. Vectorization and interchange remain optional.

Independent scalar values carried around the same loop can also share
vector lanes. Look for matching updates and account for packing at entry,
extraction at exit, and any extra shuffles inside the loop. Keep the
operation order within each lane and compare the cost with the scalar
version for the selected target.

Packed integers may contain fields a later reader never uses. Track the
possible bits through masks, conversions and shifts before simplifying a
slice. Preserve clipping at the original width, shared readers and effects
whose result bits are discarded; avoid duplicating shared computations.

For each experiment, first write a small behavior test with runtime inputs.
Include the cases that invalidate the proposed shortcut: aliasing and overlap,
zero iterations and short tails, an early exit, calls and exception paths,
negative values, NaNs and signed zero where relevant. Run optimized LowIR
through the reference backend at `-O0` to check the optimizer independently,
then check the source and serialized-LowIR object paths together. A good
optimizer can retain a guarded scalar path when a proof fails.

Judge the benefit by work removed or by a generous size bound, and measure
larger workloads as described in PA34's design notes. A shorter dump alone may
increase register pressure or delay a division. Keep compile cost and code
growth in the comparison. See [the improvement exercises](improvements.md)
for supplied inputs, scalar oracles and optional measurement commands.

### Validation Modes

Successful outputs must pass the LowIR structural validator, the fixture’s
`.ref.expect` predicates, the object-lowering check and, for inputs with
an entry function, the execution check through the reference backend.
Source-driver cases also compare execution before and after LowIR
serialization. Failed cases are checked by exit status. See Quality Bar
for the sidecar syntax.

### Testing

From this assignment directory, run:

```sh
make test
```

Before moving on, run `make test-report-through-pa33` from the repository root.

`make test` runs:

- `tests/o0`
- `tests/o1`
- `tests/o2`
- `tests/o3`
- `tests/driver/o0`
- `tests/driver/o1`
- `tests/driver/o2`
- `tests/driver/o3`
- `tests/host/o1`
- `tests/host/o2`
- `tests/object-roundtrip`


These directories are organized by tool mode and validation mode, not by N3485
source-language clauses.

- `tests/o0` runs `lowiropt -O0` on handwritten LowIR.
- `tests/o1` runs `lowiropt -O1` on handwritten LowIR.
- `tests/o2` runs `lowiropt -O2` on handwritten LowIR.
- `tests/o3` runs `lowiropt -O3` on handwritten LowIR.
- `tests/driver/o0` runs `cppgm --emit-lowir -g0 -O0` on source programs
  whose boundary facts come from attributes that PA27-PA30 introduce (GNU
  `noinline`, `pure` and `const`, `[[noreturn]]`) and from PA33's GNU `cold`:
  the C++ lowering's own output, compared as PA10-PA23 compare theirs, facts
  included.
- `tests/driver/o1` runs `cppgm --emit-lowir -g0 -O1` on source programs.
- `tests/driver/o2` runs `cppgm --emit-lowir -g0 -O2` on source programs.
- `tests/driver/o3` runs `cppgm --emit-lowir -g0 -O3` on source programs.
- `tests/host/o1` and `tests/host/o2` build host-compatible objects at their level,
  link them with the host compiler and check program output and exit status.
  They cover nested catches and shared normal/handler continuations after
  optimization; PA26 retains the
  corresponding unoptimized EH coverage. These `.t` anchors use `.t.N`
  companion sources (`.t.N.lowir` for handwritten LowIR) and the ordinary
  host-link result sidecars.
  Equivalent ABI entries can share retained code after inlining without losing
  their names or cross-unit availability. The footprint check permits either
  entry to hold the body, aliases or forwarding entries; it does not prescribe
  instructions. Keep the equivalence proof independent of inline profitability
  and preserve it through LowIR serialization.
  An adjacent `.flags` file may select additional driver options, including
  the disabled-strict-aliasing case's `-O2 -fno-strict-aliasing`.
- `tests/kernels` supplies the six required dynamic quality checks described
  above. `make test-kernels` runs these independently.
- `tests/improvements` supplies optional vector, memory traversal and scheduling
  experiments. `make test-improvements` checks their behavior and reports work
  without a speed threshold; see [improvements.md](improvements.md).
- `tests/object-roundtrip` compares direct `cppgm -c` output against an
  object produced by `cppgm --emit-lowir -O0`, then `lowiropt -O0`, then
  `cppgm -c` on the rewritten LowIR file. This checks that object emission
  can be reconstructed from serialized LowIR instead of from hidden frontend
  side data, and that `lowiropt` reads and writes every fact a host object's
  LowIR states. These tests may be standalone `.cpp` files or symlinks to existing
  `.t` harness cases; a selected `.t` test expands to its numbered `.t.1`,
  `.t.2`, ... source files when those sidecars exist. The harness checks
  no-debug objects at `-O0`, `-O1`, `-O2`, and `-O3`. A
  GNU-section reducer additionally checks the global-section and relocation
  relationships in both objects rather than relying only on byte equality. A
  `default-no-optimization` case also checks that omitting `-O` matches
  explicit `-O0`. A parameter-object-extent case additionally makes O3 object
  shape depend on a source-produced member-object boundary, so byte equality
  checks compiler-object and textual LowIR transport of that fact.
  Equivalent function entries mixed with global definitions must also remain
  stable across the two paths.

Run the debug metadata preservation lanes with:

```sh
make test-debuginfo
```

This also runs `tests/object-roundtrip` in debuginfo mode, comparing direct
`cppgm -c` output against LowIR-input `cppgm -c` output with
`-gline-tables-only` at `-O0`, `-O1`, `-O2`, and `-O3`.

`make test-debuginfo` runs:

- `tests/debuginfo/o1`
- `tests/debuginfo/o2`
- `tests/debuginfo/o3`
- `tests/debuginfo/driver/o1`
- `tests/debuginfo/driver/o2`
- `tests/debuginfo/driver/o3`

The direct debug-info tests run `lowiropt -O*` over LowIR containing
`!dbg(...)` metadata. The driver debug-info tests run
`cppgm --emit-lowir -gline-tables-only -O*` and check that source locations
survive the source-to-LowIR optimizer path: the locations of
`../pa8/lowir.md` "Debug Locations", which each surviving, moved or copied
instruction keeps.

For each LowIR `.t` test, the harness records the tool exit status and compares the
generated output against the oracle for that test directory. Failed reference
cases are judged by exit status; successful reference cases are judged by the
directory's LowIR validation mode. Outside `tests/driver/o0`, the comparison
validates the facts of `../pa8/lowir.md` "Facts The C++ Lowering States" but
does not compare them: an optimizer may add a fact it proves, such as
`unwind=no` on a function whose body cannot throw, or drop one.

### Out Of Scope

PA33 does not require:

- input programs to arrive in SSA form
- PRE that requires critical-edge splitting, speculative trapping operations,
  or an unbounded insertion/fixed-point schedule
- alias-driven aggressive dead-store elimination
- partial unrolling, peeling, vectorization, or loop transformations beyond
  the bounded transformations needed by the fixture expectations; optional
  experiments are described in [improvements.md](improvements.md)
- machine-IR scheduling or register-allocation optimization
- unbounded interprocedural cloning, externally observable ABI changes,
  semantic body merging, or indirect-call specialization
- size-specific `-Os` or `-Oz` behavior

### After PA33

Later optimization tests build on this assignment by optimizing after LowIR has
already been lowered to machine IR. PA33 focuses on the LowIR optimization
pipeline and the `lowiropt` contract and quality checks.

### Assembly preservation

PA29's user assembly remains opaque through optimization. Preserve declared
memory/state effects, evaluated operands, ties, early writes, live values and
all outgoing/addressed control-flow edges. Do not reinterpret instruction
strings as arithmetic or infer undeclared effects. Module assembly and
assembly functions may write the globals that are their operands, and those
kept for text that names them. No function body shows these writes: see
`632-assembly-writes-globals`. PA34's normal
`test-assembly` lane reuses the PA29 native/roundtrip controls at O3 after both
optimizer milestones, with independent result files for parallel reports.

### Optional typed library lane

`make test-lowir-library` runs the O1–O3 optimized library checks outside
the normal report. See [the library contract](../host-objects/lowir-library.md).
