## CPPGM Programming Assignment 29 (integrated assembly)

### Overview

Extend `cppgm`, `lowir` and the native backend with a shared assembly boundary.
C++ source describes operands and effects; another language frontend can supply
that same contract directly as LowIR. Generate native instructions and object
fixups with your own encoder.

This required milestone covers operands, local control flow, raw functions
and module assembly before hosted compatibility. All source assembly uses this
shared path. The broader extensions at the end remain outside the required profile.

### Prerequisites and starter kit

Complete the native and host ABI work through PA28. Optimizers are later
lessons and are not prerequisites. Reuse your existing implementation in
`dev/` and `dev/src/`; add reusable sources to `dev/frontend_source_sets.mk`.

The starter kit supplies:

- [the assembly boundary](assembly.md), extending PA8's LowIR format;
- [`asm_model.h`](../dev/src/asm_model.h): frontend-neutral operand, constraint, register-view
  and effect vocabulary;
- [`x86_asm_model.h`](../dev/src/x86_asm_model.h): initial x86 instruction-form vocabulary and
  encoding facts;
- `pa29/Makefile`, fixtures under `tests/spec/`, `tests/source/` and `tests/reject/`, and
  `scripts/check_inline_assembly.pl` with host-built native observers.

These headers provide a starting vocabulary. Your containers, parsing,
allocation policy and encoding implementation are your choice. Implement the
compiler in `dev/`; preserve the supplied fixtures and observers.

### Command-line contract

```sh
lowir -o canonical.lowir program.lowir
cppgm -O0 -c source.cpp -o source.o
cppgm -O0 -c program.lowir -o program.o
```

Source and direct LowIR use the same required path, producing host-linkable
x86-64 objects at `-O0`. Later optimizer lessons repeat the preservation
checks at `-O3`. The initial execution
hosts are Linux and Intel macOS; qualify their object formats separately.

### Assignment boundary

The current subset covers GNU basic/extended statements with register, memory
and integer-immediate or symbol operands, GPR and vector register domains, alternative columns,
matching constraints, early writes, read/write operands, flag outputs and
declared register clobbers. Support `m`/`o` memory constraints, `i`/`n`
constants, `g` mixed locations and the integer ranges in `x86_asm_model.h`.
Letters within a constraint alternative describe a union; select one alternative
column jointly across every operand. A commutative pair may exchange its captured
inputs to satisfy the joint constraints, preserving each value and storage
identity. Overlapping pairs are invalid. GNU immediate constraints see the
operand's machine-mode bits, including sign extension of narrow constants.
GNU `i` accepts link-time symbol addresses; `n` requires a numeric constant.
When a pointer operand in a register [names a symbol](tests/spec/200-symbol-register-input.t),
load the symbol's address into that register.
Transport symbol identities and byte addends through LowIR. Support
RIP-relative addresses with numeric or symbol displacements, GOT-relative addresses and direct symbol
calls. Preserve declared stack effects and ABI alignment at assembly calls;
the producer must declare all registers and machine state its call can change.
Output places include scalar/vector lvalues and bit-fields. Capture each
selected place once, then assign register results in operand order, preserving
neighboring bits and volatile accesses. Constraints requiring a bit-field's
memory address are impossible and must fail. GNU `x` lists the initial 16 vector registers; `v` includes vector registers
0..31. Register classes select the physical bank: scalar floating values can travel through GPRs, and scalar
integer values through XMM registers, preserving their bits.
Preserve named operands, supported width modifiers, volatility and memory/state
effects through the [documented LowIR records](assembly.md).
Evaluate each memory address once. A register alternative may load from that
captured address; a memory alternative names its storage directly. Do not add an
unrequested read of an output-only memory operand.
With the x86-64 kernel code model, spell a memory operand for a fixed static
address as a RIP-relative reference to its symbol with the byte addend. This
keeps the instruction width stable for code that records it in assembly.
An x86-64 local `register` declaration with an `asm` register name binds
that variable's extended-assembly operand to the named general or vector register.
Select a compatible constraint column and preserve matching operands.
Normal code may allocate the variable's value in any storage.

The C++ adapter accepts GNU `vector_size` payload types and `target` annotations
needed by the supplied assembly operands, plus `naked` and its incompatible
annotation diagnostics. These provide type/entry contracts here; general
vendor vector arithmetic, intrinsic headers and forced-inline profitability
remain PA30 consumers. Object visibility follows PA27's symbol contract.
Other frontends can supply the same operand widths directly through LowIR.

Support the initial integer/SSE forms described by the supplied encoding facts,
in Intel and AT&T syntax, including their register widths and addressing forms.
Include returns, push/pop, local/symbol/indirect calls and jumps,
unary arithmetic, shifts/rotates, `test`, multiply forms and
`xadd`/`cmpxchg`. Include conditional moves and byte condition results, bit
scans/counts, byte reversal, bit tests/updates, double shifts and wide
compare/exchange. Sign/zero-extension moves have distinct source and destination
widths, including their AT&T names; reject invalid high-byte/REX combinations.
Feature-dependent native observations must check the host CPU before execution.
Preserve scalar SSE move bits and memory widths, including NaN payloads.
Support legacy scalar arithmetic with an XMM destination and an XMM or
scalar memory source, and packed square root with a full-width source.
Distinguish scalar-double `movsd` from its 32-bit string form. In both
dialects, MOVS and STOS may spell out their implicit operands. Check
the matching SI and DI address views for MOVS and the accumulator and
DI address for STOS. Immediate moves preserve flags;
explicit `movabs` accepts numeric and typed symbol addresses, including addends.
Relocatable symbol operands use the encoding's field width. Preserve the
distinction between sign-extended 32-bit immediates and displacements and
32-bit fields that are used without sign extension.
Nonreturning packets have no outputs and use an explicit `unreachable`
continuation in LowIR. Validate `lock` against a lockable memory destination and
repeat prefixes against string instructions. Implicit register operands and
their clobbers remain the producer's responsibility.
Use the width of the address registers to select 32-bit or 64-bit addressing.
Support explicit control, debug and segment register transfers, descriptor-table
operations, port I/O, state save/restore and non-temporal memory forms. Inspect privileged
instructions in the object; execute only the user-mode paths in test drivers.
Load the x87 control word with `fldcw` and store control and status words
with `fnstcw` and `fnstsw`. The status form also accepts `%ax`. The
`fstcw` and `fstsw` forms wait before storing. Support the supplied x87
stack, arithmetic and floating memory-transfer forms in both dialects.
Non-temporal forms include the scalar SSE4a stores and VEX or EVEX
`vmovntdqa` loads. These loads require memory and have no write mask.
The VEX form tables in `x86_asm_model.h` add XMM/YMM moves, packed and scalar
arithmetic, comparisons, shuffles, variable/immediate shifts, lane
insertion/extraction, broadcasts, mask extraction and fused arithmetic.
Support the immediate forms of `vpermilps` and `vpermilpd` within each
128-bit lane. For `vcvtdq2ps`, the source and destination have equal width.
For `vcvtph2ps`, read four or eight half-precision values from an XMM
register or from 64 or 128 bits of memory, according to the destination.
Preserve scalar memory widths and merged upper lanes. Explicit XMM/YMM views must agree
with the form; reject mixed widths, oversized control bytes and legacy prefixes
before VEX. Support `vzeroupper` and `vzeroall`. Native observers check CPU support
before executing feature-dependent forms. Use `obj<32xalign>` or `obj<64xalign>` storage for 256/512-bit operand payloads
and YMM/ZMM register alternatives in registers 0..31. Capture every input byte before setting assembly registers and
every output byte before assigning output places. Preserve XMM/YMM aliases,
ties, early writes, volatile places and over-aligned local storage. This adds
assembly transfers, not a general wide-vector call ABI.

The scalar FMA4 forms `vfmaddss` and `vfmaddsd` take a destination and
three sources. The second multiplier or the addend may be in memory.
Encode the other source in the high nibble of the trailing byte and select
the VEX.W value that preserves the source order.

Within a packet, support absolute integer expressions in immediate operands,
AT&T displacements, and numeric `.byte`/`.short`/`.word`/`.long`/`.quad` data,
`.zero`/`.space`/`.skip` fills and `.p2align`/`.balign`/`.align`, including fill and
maximum-padding arguments. Preserve alignment in objects and standalone output.
Local RIP-relative addresses can refer to embedded data.

Support named and numeric local labels, forward/backward numeric references,
GNU `%=` labels, and direct `jmp`/condition-code branches within one template.
Keep label identities distinct when optimization clones or inlines a template.
Support GNU `asm goto`, named/numeric outgoing label references, outputs on
outgoing edges and normal C++ scope-exit cleanup. Numeric label references
count a `+` output twice. Represent destinations as real LowIR control flow;
the shared boundary's exit-tag output can feed an ordinary `switch`.
Preserve over-aligned local storage across declared register clobbers.
Support GNU `__attribute__((naked))` functions in the required assembly profile. Their bodies
contain only basic asm, nested braces and empty statements; reject extended
operands and ordinary C++ statements. Combine their user source fragments so
labels can span basic statements. The assembly owns all ABI inputs, results,
stack changes and preserved registers. Emit no automatic frame or return.
Use the shared `assembly_function` contract for this and other frontends' raw
functions; callers retain ordinary typed declarations. Keep raw bodies opaque
to inlining and return/argument inference. Request initial unwind state for GNU naked functions; describe subsequent
stack and saved-register changes explicitly with the directives below.

EVEX supplements add the supplied XMM/YMM/ZMM forms and register views through
31. Preserve write masks, merge/zero behavior, supported memory broadcasts and
compressed displacement scaling. Several families have no mask encoding;
reject unsupported decorations rather than ignoring them. `kmovb/w/d/q`
transports mask values between mask registers, matching memory and GPR views.
The EVEX scalar half-precision `vmovsh` supports merging and zeroing loads
from 16-bit memory. Support packed half-precision `vaddph`, `vmulph`, `vminph`
and `vmaxph`, including broadcasts from 16-bit memory. `vextractf64x4`
extracts a 256-bit half from a ZMM register into a YMM register or memory.
`vpbroadcastw` can also broadcast the low word of a 32-bit general register.
Use EVEX for `vpdpbusd` at all three vector widths. Accumulate each group
of four unsigned bytes times signed bytes into a 32-bit lane. The last
source can be a vector, full-width memory or a broadcast of four bytes
from memory. Support merging and zeroing masks on the destination.
For `vcmpps`, a vector result selects VEX and a mask result selects EVEX.
The mask form takes its width from the first vector source and accepts a
write mask without zeroing. Static rounding, suppression modifiers and other
mask-valued comparisons remain further goals.

Honor declared upper-vector and opmask clobbers, preserving any live values
your allocator places there. These banks are caller-saved in the supported ABI.
Typed integer operands use GNU `k` (k0..k7) or `Yk` (k1..k7) constraints.
Preserve 8-, 16-, 32- and 64-bit payloads, ties, early writes and mask clobbers;
mask registers are separate from ordinary integer and vector registers.

LowIR selects the initial dialect; the GNU source adapter starts in AT&T.
Honor `.intel_syntax` and `.att_syntax` with `prefix`/`noprefix` register modes.
Syntax changes preserve the block's named and numeric labels. Choose one
alternative column jointly across operands. Respect register aliases
and lifetimes, preserve the host ABI, and capture outputs before assigning
possibly aliased output places in the producer's order.

Keep ordinary compiler code in typed LowIR and MIR. Parse supplied assembly once
after binding its placeholders, then emit bytes and fixups directly. Production
compilation must not invoke an external assembler or depend on an encoding
library. A compiler memory barrier must not introduce a hardware fence.

In ELF module assembly, an unadorned name can refer to a matching file-local
C-linkage function. Bind the reference to its existing local symbol and
keep the definition private to the object. A local definition referred to
solely by untyped assembly text needs `__attribute__((used))`.

### Addressed control flow

Support GNU label addresses (`&&label`) and computed goto
(`goto *pointer;`). Label values have type `void*`, denote real code in the
current function, and can initialize static dispatch tables. Preserve table
identity across calls and keep different template specializations distinct.
A computed goto skips destructors on the scopes it leaves, as GNU C++ specifies;
ordinary goto and `asm goto` retain their cleanup rules. Reject missing labels
and non-pointer destinations. Jumping into a different function is undefined.

Expose the same capability to other frontends through `code_label` and
`indirect_jump` in the [LowIR boundary](assembly.md). Keep addressed blocks alive
and preserve their entry state and code identity through optimization. Tests
observe dispatch and lifetime behavior; they do not prescribe register choices
or instruction sequences.

Dataflow optimizations must include every declared indirect destination.

For non-PIC x86-64 ELF output, `-mcmodel=kernel` allows signed 32-bit
absolute displacements for directly addressed static data. Use the section
symbol and byte addend for such references to a local dispatch table so an
object reader can identify the table and follow its label targets. Keep the
default model's RIP-relative references for position-independent output.
A value available on one incoming path need not be available at an addressed
entry reached from another path.
Addressed entries need not prevent ordinary value and storage optimizations.
When simplifying aggregate temporaries, preserve field overlap, escaping
addresses and values carried across indirect edges. Branch hints remain
advisory; incorrect hints must not change results.
Use all incoming paths when deciding whether a shared block is cold.

### Module assembly

Namespace asm uses the shared `assembly_global` boundary.
Its operands, those of an `assembly_function`, and a variable that the text may
name because the source declares it `used` can be written at any call. A pass
that looks for writers in function bodies alone would take their first values for
constants. See `300-statics-written-by-assembly`.
For a standalone native `.S` file, run the preprocessor before passing the
source to the same integrated module assembler. The driver also accepts
`-x assembler-with-cpp` to select that input language explicitly. An AT&T
immediate prefix is separate from the macro name that follows it.
Use `-` as that input to read from standard input. `-fintegrated-as`
explicitly selects the integrated assembler, and `-Wa,--version`
reports its version.
Keep module invocations ordered and preserve their symbol/section state. Emit
code, scalar data, pointer relocations, BSS, strings and alignment directly.
Support `.text`, `.data`, `.bss`, `.rodata`, `.section`, the section stack and
`.previous`; `.byte`/`.short`/`.word`/`.long`/`.quad`, `.zero`/`.space`/`.skip`,
`.ascii`/`.asciz`/`.string`, and `.p2align`/`.balign`/`.align`/`.align`. Respect target
alignment and section spelling differences. Accept `.2byte`, `.4byte` and
`.8byte` as explicit-width scalar data directives. `.octa` accepts 128-bit integer literals.
Adjacent quoted pieces in one string operand concatenate before an optional
string terminator is emitted. For ELF symbol types, also accept `STT_FUNC`,
`STT_OBJECT`, and `STT_NOTYPE`, including the space-separated
`.type symbol STT_FUNC` form. An assembly label without `.type` has ELF type
`STT_NOTYPE`. Preserve ELF merge flags `M` and `MS`
and their entry sizes, with or without allocation. `.incbin` reads
bytes from a named file, with optional byte offset and count.
`.fill repeat, size, value` emits a repeated little-endian pattern. A
byte-sized pattern can use the same deferred repeat count as `.space`.
Each element is at most eight bytes and only its low four bytes come from
`value`.
On ELF, `@note` selects a note section. Instructions can supply byte
sequences in a file-backed data section while preserving its section flags.
When an ELF `.section` omits flags, keep an existing section's attributes.
New `.text.*`, `.data.*`, `.rodata.*` and `.bss.*` sections take the matching
standard section attributes. Other names without standard attributes start
as nonloaded data.
ELF data fields can hold a symbol address or a symbol difference. Fold a
difference within one section and use a place-relative relocation when
the subtracted address is in the data field's section.
AT&T absolute instruction immediates and base-index displacements on ELF
can also use symbol differences. Resolve them after section layout, using
the instruction address for `.` and preserving full ELF relocation addends.
These expressions can use absolute symbols defined by assembly assignments,
and accept C integer suffixes retained after preprocessing.
Numbered labels can be reused. Suffix `b` selects the preceding definition
of that number and `f` the next one, even across section changes. ELF symbol
immediates can refer to a local label in the same assembly block.
`.set`, `.equ` and `symbol = expression` accept an absolute expression or
a symbol address with an addend. A register name or an existing register
alias on the right of an assignment creates a register alias usable in an
operand or addressing tuple. A difference of defined labels in one
section is absolute and can serve as a symbol's `.size`. Scalar data
expressions can group symbol terms in parentheses. `.org` fills up to a
fixed or already defined same-section position. A space count may use
arithmetic on label differences, including forward differences in another
section. Determine the padding before finalizing symbol values, relocations,
alignment, and unwind information. Reject circular dependencies between
variable-size directives.
In an ELF x86-64 object, `.code16`, `.code16gcc`, `.code32` and `.code64`
select the encoding mode of subsequent instructions. Use the current mode's
register and address widths, including indirect control transfers and far
pointers in mixed-mode code. `.code16gcc` uses 32-bit defaults for calls,
returns and stack operations. PA40 uses the same directives in ELF32 objects.

In inline assembly, `.ascii` emits the bytes of its string operands.
`.asciz` and `.string` append a zero byte to each operand. Adjacent
quoted fragments form one operand. They can contain GNU operand
substitutions, escapes, and embedded zero bytes.

A function designator, static array or string literal can supply a symbol address to an
immediate constraint. Check constraints against the operands that will be
encoded, after any substitution or propagation.
The GNU `%a` modifier uses a register or constant as a memory address.
An x86 memory operand can carry a segment override. An instruction can also
use a GNU segment prefix such as `ds wrmsr`.
Accept whitespace between the AT&T register prefix and name, including
`% rip` after macro expansion. A symbol displacement and its constant
addend can be grouped in parentheses before the addressing tuple.
C records with a size of one, two, four, or eight bytes can use an
integer register constraint. Preserve their complete representation.

On x86-64 ELF, inline assembly can put data in other sections using the
same section directives as module assembly. References to code labels
within the template follow the final placement of the function. Preserve
the section's data, alignment, and relocations, including symbol operands
supplied by the C or C++ source. Outgoing `asm goto` operands can be used
in branches and section metadata. This form uses host object output.
For x86-64 ELF object output, a literal external name in an inline
instruction can also name a linker symbol, including a direct
`call symbol@PLT` or a RIP-relative memory operand. Resolve local labels
within the template before creating any external reference.

Preserve global/weak/local binding, hidden visibility, `.type`, `.size` and
symbol aliases with `.set`/`.equ`. Support symbol addresses and constant addends,
direct/conditional symbol branches, PLT references and calls to other objects.
A weak definition must be replaceable even for a nearby call in its assembly
buffer. Typed symbol pieces may define or reference linker symbols without
reconstructing frontend names. Reject duplicate definitions, invalid section
state, cyclic aliases and unbounded storage requests.

The same module records work in host-linkable objects and standalone
`lowir2native` executables. Ordinary function MIR dumps do not represent module
items; reject that unsupported combination. Support `.macro`/`.endm` and `.purgem`, positional or named arguments, defaults,
`:req` and final `:vararg` parameters. Preserve quoted argument grouping and raw
variadic source, including typed symbol pieces. Macro names are case insensitive;
parameter names are case sensitive. Include nested definitions, `\@` unique
expansion numbers and `\()` parameter separators.

Support `.rept`, `.irp` and `.irpc` blocks ending in `.endr`, and `.exitm` from
the current macro or repetition. Include `.if`/`.ifne`, `.ifeq`, signed
`.ifge`/`.ifgt`/`.ifle`/`.iflt`, blank `.ifb`/`.ifnb` and string
`.ifc`/`.ifnc`/`.ifeqs`/`.ifnes` conditions, with `.elseif`, `.else` and `.endif`.
Numeric conditions and repetition counts accept absolute integer expressions,
using GNU assembler precedence and truth values. Numeric conditions also accept
register equality and inequality, comparing the full register views.
Character constants can supply integer operands or macro arguments, including
whitespace and punctuation. Honor `/* */` and `//` comments outside strings.
For port instructions accept GNU AT&T's parenthesized DX spelling alongside
the plain register operand. Encode `loop`, `loope` and `loopne` with a signed
byte displacement to their local target. A location-counter assignment such
as `. = label + 16` advances the current section and zero-fills the gap.
In a section laid out by these assignments, choose the short encoding for a
local `jmp` when its signed byte displacement fits the final layout. Recompute
affected branch offsets and relocations when their instruction widths change.
Expansion must have bounded
nesting, work and output size; malformed blocks and runaway recursion fail.

Namespace macro definitions are available to later inline and naked assembly.
An absolute symbol assignment can supply a macro conditional or repetition
count. A keyword argument can contain an unquoted arithmetic expression.
Capture the source environment at each statement: subsequent redefinition or
purging must not change earlier code, including deferred members, template
instances and inlined copies. Preserve typed operands and outgoing labels
through expansion. Definitions inside one inline packet remain local to it.
Symbol-dependent expressions remain an extension goal.

### Unwind descriptions

Module assembly supports `.cfi_startproc` (including `simple`) and
`.cfi_endproc`. Raw functions may instead request the shared boundary's
`initial` mode: it supplies the entry/exit unwind records, with the initial
x86-64 CFA at `rsp + 8` and the return address at `CFA - 8`. GNU naked functions
use that mode. It adds no frame instructions. The producer describes its own
stack changes and saved registers; omit explicit start/end directives in an
`initial` body.

Support CFA definition/register/offset/adjustment, saved-register offset,
relative offset and value offset, register transfers, restore/undefined/same
value, remember/restore state, return column and signal-frame directives.
CFI does not interrupt assembly-local label scope. `.cfi_escape` emits the
supplied bytes without changing the assembler's logical CFA bookkeeping, as
in GNU assembly. It permits explicit DWARF expressions and vendor extensions.

Preserve `.cfi_personality` and `.cfi_lsda` symbol identities and pointer
encodings, including omission (255), absolute or PC-relative 32/64-bit fields
and personality indirection. Respect the target's relocation rules; on Darwin
an indirect PC-relative personality uses its GOT slot. Native Darwin unwind tests
use personality encoding `0x9b`; direct absolute and 64-bit PC-relative
personality tests require Linux because Darwin linkers do not support them.
`.cfi_sections .eh_frame` selects the runtime-unwind section. On ELF,
`.cfi_sections .debug_frame` selects the DWARF call-frame section for debugging,
and `.cfi_sections .eh_frame, .debug_frame` emits both. Use absolute code-address
relocations and section-relative CIE references in `.debug_frame`.
Reject malformed procedure/state
nesting, impossible offsets and unsupported encodings or sections clearly.
Native tests unwind host exceptions through both module and raw frames and
observe personality and exception-data addresses.

These directives currently describe module and raw-function assembly. Combining
user CFI with an ordinary compiler-owned inline frame remains an extension goal.

### Suggested implementation order

1. Represent, validate and roundtrip templates and typed invocations.
2. Bind a pointer and a full 128-bit input for the streaming-store fixture.
3. Add outputs, ties, alternatives, early writes, flags and clobbers, checking
   aliasing and live values around the effect.
4. Extend instruction forms and addressing through the same parser and encoder.
5. Validate hand-written LowIR independently of C++ source. An external
   frontend can construct those same records.

### Testing and error handling

From the repository root:

```sh
make -C pa29 test
make -C pa29 check TEST='tests/source/200-cpuid.t'
```

These targets use the shared Perl parallel runner and comparer. Set
`CPPGM_TEST_JOBS` to limit workers. Use `test-nobuild` after building the tools
when iterating. Set both `CXX` and
`CPPGM_HOST_CXX` when selecting a host toolchain. The observer needs `objdump`
on Linux or `otool` on Intel macOS.
A `lowir-native-reject` profile first validates transport, then requires a
normal native rejection, such as an impossible clobber/operand assignment.
A `.assembly-instructions` sidecar lists requested mnemonics to inspect even
when the observer skips native execution on a CPU without the required ISA.
A fixture using absolute text addresses declares `no-pie` in its
`.assembly-link-mode` sidecar; other fixtures use the host's default link mode.

Tests check native behavior, complete value bits, guard bytes, ABI preservation,
output ordering and LowIR roundtrips. Portable source cases also run with the host
compiler. A `gnu-native` profile uses the supplied observer directly when host
compiler behavior does not provide an independent oracle; it still checks
source compilation and LowIR roundtrips at every optimization level.
On Linux, the `gnu-text` profile also reassembles `cppgm -S` output with
GNU `as` and checks that string directives survive. Allocation choices and surrounding instructions are unconstrained;
assembly instructions explicitly requested by the source must be emitted.
Reject malformed syntax, inconsistent constraints and type errors with failure.
Report unsupported native capabilities clearly. Exact diagnostic text is not
part of the contract.

Finish this milestone with `make test-report-through-pa29` before hosted compatibility; it is part of normal reports.
Later optimizer preservation checks do not add an O3 prerequisite here.

### Further extensions

Broader directives/expressions, further relocations, inline-frame unwind state and broader
x86/VEX/EVEX coverage remain extension goals. Original Rust assembly is a useful
cross-frontend consumer. These goals require additional contracts and tests;
the current suite does not establish their completion. Header vocabulary for
additional register banks or extension records does not itself add a native
requirement to the current subset.
