# Frontend scaling inputs

Generate each input once outside the checkout, then use the identical bytes
and immutable compiler binaries for paired comparisons. These inputs supplement
the frozen self-compile workload; they do not replace or modify its epoch.

```sh
python3 benchmarks/frontend_scaling/generate.py parameter-bases 32768 > /tmp/bases.cpp
dev/cppgm -std=c++11 -fsyntax-only /tmp/bases.cpp
```

`parameter-bases` declares independent class templates inheriting their type
parameter. Registering one template's bases must not scan other templates.
Compare sizes 8192, 16384 and 32768 against `plain-templates` at matching sizes
to separate base bookkeeping from the ordinary cost of reading declarations.
Instruction counts should grow approximately linearly; use calibrated paired
blocks for wall-time claims. Retain every observation and check output equality
when comparing compile or AST output.

`independent-defaults` declares a class template with `size` default type
arguments, all `int`, and demands its complete specialization with no explicit
arguments. `chained-defaults` instead makes each default name the previous
parameter. Compare sizes 256, 512 and 1024: forming the defaults must not copy
every earlier argument's binding for each omitted parameter. Check both
instruction counts and peak memory.

`nested-chained-defaults` demands that specialization inside another template
definition. It also checks that dependence of the preceding argument prefix
is accumulated once, rather than scanning the prefix for every default.

`macro-replacements` exercises nested function macros, ordinary replacement
tokens, argument prescan, concatenation and empty replacements. Each generated
conditional checks its expansion's value. The final C++ declaration is tiny,
so a full compile measures the macro workload without a large parser, semantic
or backend workload obscuring it. Use sizes 8000, 16000 and 32000; compare GCC
on exactly the same generated input as well as comparing compiler snapshots.

## C

`c-continued-comment` grows the run of question marks before a
line-comment splice. The following physical line contains a directive
that must stay inside the comment. Double from 16,384 to 262,144 bytes
and measure retired instructions in C17 preprocessing mode.
`c-spaced-line-splices` grows the number of CRLF splices in one macro.
Double from 1,024 to 32,768. Compare output with warnings on and off
using `-Wno-backslash-newline-escape`. The default run should report
one warning per splice. Both workloads should scale with bytes read
and, when enabled, the diagnostics emitted.

`c-nested-tgmath-macros` and `c-nested-tgmath-direct` produce the same
type-generic calls in 48 functions. The first input uses a single-use
macro parameter at each nesting level. The second spells the resulting
builtin calls directly. Use depths 8, 16, 32, 64, and 128 in GNU17.
Compare the typed `-E` output after removing the input filename record,
then compare retired instructions in preprocess-only mode. Compare
object output at `-O2` and use the staged `preproc --stats` separately to
count macro-produced tokens across intermediate replacements. The number
of functions stays fixed as the nesting depth grows.

`c-macro-binding-stack` nests saves of one macro and interleaves them with
saves of fresh names. The preprocessor checks that each pop restores the
previous value or the undefined binding. `c-redeclarations` alternates
compatible complete and incomplete array declarations for one entity. The
final program checks the completed array and its initializer.

Generate each at 4096, 8192 and 16384 units. Measure C17 syntax-only and
source-to-object compilation. Check the program exit through the same C link
driver for each measured input. Use the retired instruction deltas between
successive sizes to compare incremental work.

`c-generic-arrays` and `c-generic-prototypes` generate one list of distinct
pointer types and check selection with a static assertion. Compare 512,
1024, 2048, and 4096 associations in C17 syntax-only mode.
`c-generic-short-lists` repeats a small type-generic macro in different
static assertions. Compare it using calibrated runs at 4096, 8192, and
16384 uses to isolate the cost of ordinary short lists.

`c-ice-atoms` repeats a static assertion with a single integer literal.
`c-ice-chain` grows the number of additions in one static assertion. Measure
both in C17 syntax-only mode by successive doublings. The atomic input
isolates fixed overhead per query. The arithmetic chain checks work growth
when each operand needs classification and evaluation.

`c-static-atoms` and `c-static-expressions` write the same static array from
integer literals or additions. Measure C17 `-fsyntax-only` and `-O0 -c` at
512 through 4096 values by successive doublings. The syntax-only run measures
validation and the object run includes reuse during emission. Compare objects
with the parent build and run the generated program to check the data.

`c-alignment-prefix` and `c-alignment-interleaved` declare the same
over-aligned object. They place a growing number of alignment specifiers
before or between repeated qualifiers, respectively. Double the count in
C17 syntax-only mode, then check that both orders emit identical objects.

`c-alignment-redeclarations` grows the number of requests for a single
linked object. `c-alignment-definitions` grows the number of independently
aligned definitions. Measure both in C11 syntax-only mode with
`-pedantic-errors` by successive doublings. Compare `-O0` objects with the
parent build.

`c-for-declarators` grows the number of automatic objects in one `for`
initializer. Measure C99 syntax-only compilation with `-pedantic-errors`
and compare `-O0` objects from the same source.

`c-prototype-tag-references` repeats prototypes whose parameter type
references an existing record tag. Compile in C99 syntax-only mode to
measure the cost of prototype scope for declarations that can introduce tags.

`c-identifier-list-parameters` grows the parameter count of one C99
identifier-list definition. Declarations appear in reverse identifier-list
order. Use syntax-only mode with `-pedantic-errors` to measure matching the
declarations back to the identifiers. Compare the emitted `-O0` objects.

`c-restrict-parameters` generates independent C99 functions with a restrict
qualifier on a variably modified array parameter and on an ordinary pointer
parameter. Measure syntax-only cost by successive doublings and compare the
emitted `-O0` objects.

`c-vla-prototype-type-names` and `c-fixed-prototype-type-names` use
`_Alignof` with an unspecified or fixed array bound in each prototype.
`c-vla-atomic-type` and `c-vla-atomic-qualifier` express the same atomic
pointer parameter through the C11 type specifier or pointer qualifier.
Measure both pairs with C11 syntax-only mode and compare the `-O0` objects
for the corresponding forms.

`c-vla-type-queries` and `c-fixed-array-type-queries` apply
`__builtin_types_compatible_p` to array type names with runtime or
fixed bounds. Measure C11 syntax-only cost by successive doublings and
compare the emitted `-O0` objects.

`c-environment-calls` grows the number of C definitions calling the same
external function. Compile each size with `-fhosted` and
`-ffreestanding` at `-O0 -c`. The objects should match. This
measures the cost of carrying the environment through ordinary calls.

`c-inferred-object-declarations` and `c-explicit-object-declarations`
use GNU `__auto_type` or `int` for the same local initializers. Measure
C11 syntax-only cost over successive doublings and compare the
`-O0` objects to verify that both forms produce the same code.

`c-member-alignment-queries` grows one record and queries each member once.
Measure in C11 syntax-only mode. The first query can require the record's
layout. Later queries read the computed alignment of their members.

`c-vla-declarators` generates independent declarations that share an element
type and each have their own runtime bound. Compare it against
`c-fixed-array-declarators` at 1024, 2048, 4096, and 8192 functions in C17
syntax-only mode to isolate runtime array type interning.

`c-vla-dimensions` grows one typedef with alternating runtime and fixed
dimensions. `c-vla-extent-uses` holds the rank fixed and grows the number
of references to a captured extent. Compare syntax-only and `-O0 -c`
costs separately. Each generated program checks the resulting size.

`c-typeof-shared-bounds` varies the number of typedef declarators sharing a
GNU `typeof` specifier. The program checks that the cast bound is captured
once, the other effects run for each declarator, and all aliases use the
captured extent. Compare 128, 256, 512, and 1024 declarators in GNU17 mode.
Measure syntax-only and `-O0 -c` separately, then link and run the objects.

`c-designated-overwrites` repeatedly designates one nested member and checks
the final value. Measure 128 through 2048 entries by successive doublings.
`c-designated-sparse` uses one designator and varies the inferred array
length from 16,384 through 131,072. Measure C17 syntax-only for both inputs
to isolate the cost of analyzing the written initializers.

`c23-enum-members` grows an enum whose values fit `int`.
`c23-enum-wide-members` starts the values above the `int` range.
Measure from 128 to 8,192 members in C23 mode with `-O0 -c`.
For a baseline that supports wide enums only as a GNU extension, compile
the same wide input in GNU23 and compare the objects byte for byte.

`c23-constexpr-snapshots` and `c23-constexpr-snapshots-reverse` demand the
addresses of every version in a chain of copied records, in declaration
order and in reverse. Each update alternates overlapping range writes and
a point write. `c23-constexpr-last-snapshot` uses only the final address.
Use 16, 32, 64 and 128 update pairs. Measure driver LowIR with
`-std=gnu23 -O0 -S -emit-lowir` and compare each output byte for byte with
its baseline. Measure `-c` separately to include writing the complete
object images. The 128-pair address table needs about 257 MB of object data
on x86-64 Linux.

`c23-constexpr-masked-snapshots` starts with a shared history of disjoint
range writes and emits sibling copies that each clear the same field over
the whole history. Measure driver LowIR at sizes 31, 63, 127 and 255 to
check how compile work scales when the number of emitted objects doubles
and every image is zero-filled.

`c-composite-redeclarations` grows a chain of compatible declarations
with a bound supplied through a pointer. `c-tentative-arrays` grows the
number of distinct file-scope arrays that are still incomplete at the end
of the translation unit. `c-linked-redeclarations` grows the number of
blocks that refine the declaration of an object with external linkage.
`c-block-first-redeclarations` introduces the same object in a block first
and declares it at file scope after the blocks.
Measure C17 syntax-only from 256 through 4096 by successive doublings.
`c-block-function-redeclarations` introduces one function across a growing
number of sibling scopes before its first file-scope declaration.
`c-block-function-names` uses a distinct function per block. Use the same
size series for both and compare the incremental cost per declaration.
`c-conditional-composites` checks the result bound of repeated conditional
expressions. `c-inline-late-linkage` defines functions whose later
file-scope declarations supply external definitions, exercising the deferred
inline constraints. Use the same syntax-only size series for both.

## C++14, C++17 and C++20

The edition inputs cover the feature families in [LANGUAGE_PROFILE.md](../../LANGUAGE_PROFILE.md).
Each generated unit has fixed setup and a requested number of declarations,
evaluations, or suspensions. The hosted cases include the selected standard
library headers. Use the same host standard library for native compiler
comparisons. [The scaling report](../../docs/performance/cxx-edition-scaling.md)
lists the edition and workload for each measurement.

Generate inputs at 32, 64, 128 and 256 units and keep each input's hash.
Use 512, 1024, 2048 and 4096 for distinct overload signatures and the
two member-template hiding stress cases. Use 128, 256, 512 and 1024 for
`constraint-head-overloads` and `constraint-trailing-overloads`, which hold
the type signature fixed. Use 8, 12, 16 and 18 for `shared-constraint`.
There each unit adds one disjunction to the shared concept used by two
overloads. The legacy implementation may take substantially longer at
larger sizes. For `constexpr-heap-loop`, use 512, 1024, 2048 and 4096
allocations inside one evaluation. The other constexpr inputs use independent
evaluations.

```sh
work=$(mktemp -d)
for size in 32 64 128 256; do
  input="$work/constraints-$size.cpp"
  python3 benchmarks/frontend_scaling/generate.py constraints-cxx20 "$size" > "$input"
  sha256sum "$input"
  perf stat -x, -e instructions:u,cycles:u,branch-misses:u \
    /path/to/cppgm-candidate -std=c++20 -fsyntax-only "$input"
  perf stat -x, -e instructions:u,cycles:u,branch-misses:u \
    /path/to/cppgm-candidate -std=c++20 -O0 -c "$input" -o "$work/candidate.o"
done
/path/to/cppgm-candidate --stats -std=c++20 -O0 -c "$input" -o "$work/candidate.o"
```

For a candidate comparison, capture A/A and interleave A/B in ABBA and BAAB
order with immutable binaries. Keep raw observations. Use the existing
[compile A/B runner](../../scripts/run_ab_compile_benchmark.py) for elapsed
and CPU time, peak RSS and byte equality. It compares objects exactly by
default. For GCC or Clang comparisons, use the same source, edition, standard
library and output kind. Compiler-specific object bytes can differ. The
inputs use compile-time assertions for their semantics, and
`coroutine-suspensions` also checks execution when linked and run.

Subtract counts at consecutive sizes and divide by the added units to see
whether marginal work grows. For example, the instruction increment from 128
to 256 should be about twice the increment from 64 to 128 for linear work.
Use the syntax-only counts to distinguish semantic growth from object
generation, and collect `--stats` in a separate invocation. A useful
older-language control is to compile `overload-declarations` as both C++17
and C++20, since its source is identical and neither needs a constraint.

## Rust

The inputs of [rust.py](rust.py) are libraries that repeat one kind of
declaration, expression or place. Generate one with a `rust-` prefix, such
as `rust-live-destructors`, or measure them all:

```sh
python3 benchmarks/frontend_scaling/rust_growth.py /path/to/toolchain/bin/urustc rustc
```

The command compiles each input at three successive doublings. For every
compiler it prints the retired instructions and peak memory at the largest
size, and how much the added cost grew from one doubling to the next. Give
`urustc` with its libraries built. The two compilers must accept every
input. Use `--case` and `--level 3` to look at one input or at optimized
code, and compare growth before cost: a growth above 2.5 is worth a profile
unless rustc shows it as well.
