## CPPGM Programming Assignment 15 (`cppgm --emit-lowir`)

### Overview

PA15 extends PA14’s first-tier templates with the first practical compile-time
metaprogramming layer:

- integral non-type template parameters
- integral non-type template arguments
- type and non-type template parameter packs
- pack expansions in supported declaration, call, and instantiated body shapes
- explicit specialization of supported class templates and function templates
- integral constant-expression evaluation for template arguments
- `static_assert` over the supported integral constant-expression subset

Constructing from a scalar or an unrelated complete class without conversion
functions must not demand unused implicit copy/move facts. A dependent assertion
in an unused conversion-result class remains unevaluated in that case; an actual
copy still checks its participating conversions.

### Prerequisites

You should complete Programming Assignment 14 before starting this assignment.

You will want to reuse:

- the preprocessing and tokenization pipeline from PA1-PA4
- the PA5 AST as the syntax boundary
- the PA6 declarator/type model
- the PA7 call-resolution layer
- the PA10-PA14 LowIR lowering path
- the PA8 LowIR contract
- the PA14 template declaration, lookup, deduction, and instantiation machinery

The intended direction is:

- PA5 provides syntax
- PA6 provides scope/type lookup
- PA7 provides the procedural expression/call core
- PA10-PA14 lower the supported language subsets to LowIR
- PA15 extends the template layer with compile-time value arguments and explicit specialization

### Starter Kit

The starter kit contains:

- a `cppgm.cpp` assignment entry point, linked to the editable compiler source
  in `../dev/cppgm.cpp`
- the standard assignment `Makefile` and harness scripts
- the grammar for this assignment called `pa15.gram`
- an HTML grammar explorer of `pa15.gram` in the sub-directory `grammar/`
- a checked-in local test suite under `tests/`

Extend the `cppgm` implementation you built in earlier assignments; the
initial scaffold is not reinstalled at this milestone.

Use the supplied reference tools to inspect example output. Tests compare
your compiler with the checked-in contract references.

### Input / Command-Line Arguments

The PA15 invocation is the unoptimized LowIR mode:

    $ cppgm --emit-lowir -O0 -o <outfile> <srcfile1> <srcfile2> ... <srcfileN>

Behaviour is undefined unless the command-line arguments match that shape, with
the same source-file ordering and `-o` relaxations as PA14. Preserve the earlier dump modes;
native driver behavior and optimized LowIR output are not required in PA15.

### Output Format

On success, `cppgm` shall write LowIR text to `<outfile>` and exit
`EXIT_SUCCESS`.

The authoritative LowIR definition is `../pa8/lowir.md`. PA15 extends the PA14 LowIR
subset only by making more of the source language lower into the already-defined LowIR
family. PA15 does not introduce a new output format.

LowIR top-level declaration/definition order is a presentation convention, not
a dependency order. Reference outputs and canonical dumps use the order defined
in `../pa8/lowir.md`: `declare global`, `declare function`, `global`, then
`function`, but the relaxed LowIR comparison canonicalizes top-level entries
before comparison. Your output must still be repeatable for the same
inputs; `../pa8/lowir.md` defines the canonical reference presentation and
notes where internal LowIR symbol names are only a presentation tie-breaker.
Your output must also preserve order-sensitive LowIR regions when they are present: instruction order inside
blocks, item order inside structured globals, vtable slot order, and action
order inside generated initialization, finalization, constructor, destructor,
and cleanup bodies.

The test harness checks that the generated LowIR is well formed and matches the
checked-in `.ref` files after canonicalizing presentation details that are not
part of the assignment contract: the names of temporaries, slots, blocks and
parameters, the order of slot declarations and of top-level entries, and the
spelling of literals (`../pa8/lowir.md`, "What The Comparison Absorbs And What
It Enforces", is the one list). Exact textual LowIR matching is not a PA15
grading requirement, but every instruction of a body must match the
reference's after that canonicalization, in its order.

### Error Handling

If an error occurs during preprocessing, tokenization, parsing, semantic analysis, or LowIR
generation, `cppgm` shall `EXIT_FAILURE`.

The output file is not required to be meaningful on failure.
Diagnostics are not part of the grading contract.

### Standard Output / Error

Standard output and standard error are ignored for automated testing of `cppgm`.

You are free to use them for debugging, tracing, or diagnostic messages.

### Testing

Tests compare your output with the checked-in references using the LowIR
comparison described in [the format guide](../lowir/lowir.md).

For each test case `x`:

- `cppgm` is executed to produce `x.my`
- the exit status is recorded in `x.my.exit_status`
- `x.my` is compared against `x.ref`
- `x.my.exit_status` is compared against `x.ref.exit_status`

`make test` runs the checked-in local suite under `tests/`. The suite is split
by test role:

- `tests/spec/` contains N3485/spec-anchored PA15 metaprogramming tests. Each
  provided C++ language test in this directory starts with a leading comment of the
  form `// N3485 focus: 14.x.y [clause.name] ...` so a reviewer can find the
  governing text in `../doc/n3485.txt`.
- `tests/general/` contains broader metaprogramming tests that are useful for
  PA15 but are not one-rule spec probes.

The `make test` target runs both directories through the LowIR validator. For
successful tests, the validator checks the reference LowIR and your generated
LowIR for basic structural correctness, then compares the canonicalized LowIR
against the checked-in reference. For rejected tests, the exit status is the
checked result; exact diagnostic text is not checked.

PA15 is tested against generated LowIR text. That LowIR is intended to become
input for the later PA24 `lowir2native` backend, but that future native path is
not the PA15 grading contract.

Self-checking controls in `tests/controls/` state their expected outcome in
their leading comment (`expect exit N` or `expect reject`) or in an
`x.expect` sidecar. `make test` compiles each with your
`cppgm --emit-lowir -O0`, builds the LowIR with the supplied
`lowir2native-ref -O0` and requires the stated exit status (and the output in
`x.stdout`, when present), or requires your frontend to reject the program.
The LowIR text of a control is not compared. `make test-controls` runs only
the controls; `make check TEST=tests/controls/<name>.t` runs one.

### Optional Student Test Ideas

When adding your own tests, useful PA15 themes include explicit specialization
ordering and visibility, integral non-type argument equivalence, type and
non-type parameter packs, `sizeof...`, pack expansions, dependent non-type
parameter types, and static data member specialization.

### PA15 Syntax Spec

The authoritative source syntax is the shared `cppgm` source grammar, exposed
for this assignment as `pa15.gram`. The grammar defines accepted syntax only;
the PA15 semantic and lowering requirements are defined by the Assignment
Boundary and Out Of Scope sections below.

As in the earlier assignments, that grammar defines accepted input syntax only. The output
format for `cppgm` is specified by this README, PA8 `lowir.md`, and the checked-in
`.ref` files.

PA15 gives the following previously parsed forms semantic/code-generation
meaning:

- integral non-type template parameters such as `template<int N>`
- template parameter packs and pack expansions such as `template<class... Ts>`
  and `f(args...)`
- explicit specialization syntax such as `template<> int f<int>(int)` and
  `template<> struct Box<int> { ... }`

Passing PA14 is necessary but not sufficient for passing PA15: an input may be syntactically
valid for PA5-PA15 and still be outside the supported PA15 metaprogramming slice described
below.

A checked-in HTML grammar explorer for that grammar lives in `grammar/`. Treat
`pa15.gram` as the source of truth.

`pa15.gram` uses the same token vocabulary and the same extended BNF operators as
`../shared/source.gram`.

If this README and `pa15.gram` appear to disagree about source syntax, treat `pa15.gram`
as authoritative. If this README and PA8 `lowir.md` appear to disagree about LowIR syntax,
treat `lowir.md` as authoritative. If they disagree about the PA15 lowering slice, treat the
`Assignment Boundary` and `Out Of Scope` sections below as authoritative.

### Assignment Boundary

PA15 supports the following in addition to the PA14 subset:

- class templates whose parameters may now include type parameter packs,
  integral non-type parameters, and integral non-type parameter packs
- function templates whose parameters may now include type parameter packs,
  integral non-type parameters, and integral non-type parameter packs when the
  arguments are supplied explicitly
- a translation unit may instantiate dozens of distinct argument partitions
  for a function template with multiple parameter packs; every partition keeps
  its own argument-to-pack boundaries when specializations are reused
- an explicitly supplied pack is a prefix that deduction can extend (14.8.1p9).
  When another pack is deduced in lockstep, preserve each fixed prefix element
  at its own position rather than substituting the entire pack as one type.
  A pack already deduced elsewhere must still agree in every element
- pack expansions in supported declarations, direct calls, and instantiated
  body shapes; an empty expanded parenthesized local initializer
  value-initializes its object, including zero initialization of scalars and
  array elements. A written function declaration remains a declaration
- integral constant-expression template arguments over the supported subset:
  - literals, including ordinary character literals
  - keyword literals `true` / `false`
  - id-expressions naming supported constant bindings
  - parenthesized expressions
  - unary `+`, unary `-`, `!`, `~`
  - binary arithmetic, shifts, comparisons, equality, bitwise, and logical operators
  - conditional `?:`
  - `sizeof...(parameter-pack)`
  - `sizeof(type-id)` and `alignof(type-id)`
  - body-local `sizeof(expression)` arguments retain dependence on their
    operand's type until substitution, while fixed invalid operands and
    nonconstant arguments are diagnosed when the template is defined
  - supported cast expressions that fold to integral constant values
- explicit specialization of supported class templates
- explicit specialization of supported function templates; an explicit
  specialization of a function template states `inline_hint=yes` only when it
  is itself declared `inline` or `constexpr`, whatever the template's
  declaration says (14.7.3p12); later declarations or definitions without
  `inline` retain an earlier inline declaration of that same specialization
- an explicit specialization declared after uses of its primary template
  takes effect for the uses that follow it (14.7.3p6), in the supported class
  and function template cases
- constant-valued template bindings over the supported subset, including class-scope
  `static const` / `static constexpr` members and other ordinary metaprogramming helper
  bindings that feed lookup, template arguments, or `static_assert`
- dependent qualified type/value lookups at the practical level needed by the supported
  metaprogramming subset
- in a template argument such as `Choice<bool(T::value)>`, the functional
  cast competes with a function type. The argument can name either a type or
  a value, so treat the dependent value as the operand of the cast. See N4861
  `[temp.res]`.
- `static_assert` declarations whose condition is in the supported integral constant subset,
  including conditions that remain template-dependent until instantiation
- inline virtual members required by a concrete class-template vtable are
  instantiated even without a direct source call; unrelated non-virtual member
  bodies remain demand-driven

Within this milestone, PA15 should produce valid LowIR for ordinary metaprogramming code
over the supported PA14 language subset. That LowIR is intended to be accepted
by the later PA24 `lowir2native` backend for the supported cases.

### Fold expressions

In C++17, expand unary left/right folds and binary folds over the supported
operators. Preserve their specified grouping, evaluation/short-circuit behavior
and result type. Empty unary folds are permitted only for the operators with a
defined identity; a binary fold starts with its initializer. Diagnose missing
packs and incompatible operators. Use library-free reducers here; later alias,
substitution and hosted-trait combinations consume the same rules.
See N4659 `[expr.prim.fold]`.

### Out Of Scope

The following are explicitly out of scope for PA15:

- partial specialization
- pointer, reference, member-pointer, class-type, and other non-integral
  non-type template parameters
- SFINAE and substitution-failure candidate dropping, except that an
  unsatisfied C++20 associated constraint removes the candidate
- full standard-conforming two-phase lookup
- constexpr function evaluation
- function-template deduction of non-type arguments
- full function-template deduction and partial ordering, except ordering by
  constraints between templates whose signatures are equivalent
- alias templates and variable templates
- hosted/vendor-only template traits and intrinsics
- template metaprogramming that depends on unsupported PA10-PA14 language features

Inputs that rely on those features have undefined behaviour for this milestone.

### Stage Handoff

The intended next stages are:

- PA16: complete the language-level constant-evaluation model over the existing LowIR path
- PA17 and PA18: finish the remaining template specialization, deduction, substitution, and
  SFINAE work on top of that constant-evaluation engine
- PA19: check that the individual template features from PA14, PA15, PA17, and
  PA18 compose without breaking their basic behavior
- PA24: retarget the settled LowIR language surface to the real native backend

So PA15 should leave behind:

- a stable template/metaprogramming semantic layer
- ordinary instantiated declarations ready for LowIR lowering
- no PA15-specific output representation beyond LowIR itself

### Design Notes (Non-Normative)

PA15 should extend the existing template machinery, not replace it.

The same monotonic-extension rule applies here:

- PA15 should add metaprogramming behavior only when the source actually uses the supported
  PA15 feature set
- it should not perturb PA14 outputs for programs that remain entirely within the PA14
  subset
- in practice, packs, non-type template arguments, explicit specialization, and
  `static_assert` should stay on-demand rather than eagerly changing the
  behavior of ordinary earlier programs that do not use those features

Useful intermediate representations include:

- template parameters that distinguish type, pack, and integral value slots
- template arguments that carry canonical constant values rather than only source text
- explicit-specialization tables that plug into the existing instantiation machinery
- a specialization lookup step that runs before instantiation so late visible
  specializations replace stale primary-template instantiations in the supported
  cases
- compile-time constant bindings that can be reused by both `static_assert` and template
  argument resolution

### C++20 constexpr virtual declarations

Allow `constexpr` on virtual members and overrides starting in C++20.
Use the ordinary virtual dispatch rules for their runtime calls, including
calls through a base pointer or reference. See N4861 `[dcl.constexpr]` and
`[class.virtual]`.

### C++20 requires-expressions

In C++20 mode, retain requires-expressions as parsed requirements. Simple
requirements check an unevaluated expression, type requirements name a type
without demanding its definition, compound requirements can require `noexcept`,
and nested requirements check boolean constant constraints. Local parameters
use function-parameter adjustment, with no default arguments or terminal
varargs ellipsis. Invalid immediate substitution makes a template requirement
false; an invalid requirement outside a templated declaration is an error.
Check in source order and stop once satisfaction is known. Constraint `&&` and
`||` short-circuit substitution as well as evaluation. Later template and
constant-evaluation assignments apply these rules to their added source forms.

### C++20 named concepts

A concept is a namespace-scope template definition with a boolean constraint;
it is not a variable or an emitted specialization. A concept-id is a bool
prvalue. Reuse template argument matching, defaults, parameter packs and the
constant-evaluation layer introduced by this assignment and its prerequisites.
Cache satisfaction by concept identity and canonical arguments, detect recursive
satisfaction and preserve substitution short-circuiting. A compound requirement
`{ expression } noexcept -> Concept<Args...>;` checks the expression, then its
non-throwing property, then the concept with `decltype((expression))` prepended
to its explicit arguments. Its value category and cv-qualifiers are preserved.

### C++20 associated constraints

A template-head may have a `requires` clause. A type template parameter may
use a named concept in place of `class` or `typename`; a constrained pack
checks every element and accepts an empty pack. Check these constraints
before publishing a specialization or retaining a candidate. Unsatisfied
immediate substitution rejects the candidate without instantiating its body.
Preserve the written order and short-circuit substitution.
Substitution can fail in a type argument of a constraint, including a
parameter type inside a function type. Discard that candidate and consider
the remaining overloads. See N4861 `[temp.deduct]` and `[temp.constr.atomic]`.

A redeclaration of a class template repeats equivalent constraints; a
different requires-clause is an error. An operand of a requires-clause that
does not have type `bool` is an error at the declaration, without a use. A
concept has no associated constraints: a constrained template parameter or a
requires-clause in its template head is an error.

Keep different constrained overloads distinct, even when their function types
agree. Equivalent
redeclarations may rename parameters or qualify the same concept differently.
Requirements may explicitly call an operator by name, including a qualified
operator on a dependent type. Preserve the operator in comparisons of
redeclarations and resolve the call at substitution as usual, including
argument-dependent lookup for an unqualified call. See N4861
`[expr.prim.req]`, `[temp.over.link]` and `[basic.lookup.argdep]`.
Substitute a head clause only as satisfaction reaches its operands, including
when enclosing class-template instantiations bind packs. For ordering, normalize named concepts
to their original atomic expressions with canonical parameter mappings.
Subsumption uses atomic identity, not equal spelling or equal boolean values;
unused concept parameters do not make otherwise identical atoms distinct.
Preserve symbolic pack and non-type argument mappings during normalization.
Constraint metadata and normalization caches must not enlarge ordinary
function, template-head or expression records.

A constrained parameter pack introduces one atomic fold constraint in C++20;
do not apply C++26 fold-expanded ordering. Later assignments apply these rules
to their partial specializations, alias and variable templates, and friends.

The operands of a requires-clause are primary expressions. A name operand
before `{` is an id-expression, and the brace opens the function body. The
type of a non-type template parameter is a type-only context for PA14's
implied `typename`.
