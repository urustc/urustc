# Constant evaluation

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-constant-evaluation/tests/) · [534 cases](../../validation/suite/rust-constant-evaluation/tests/manifest.json)

Build on rust-generics's generic bodies, rust-trait-solving's associated items, and
[rust-closures](../rust-closures/README.md) to evaluate the course's const-function subset.
Use Rust 1.98.0, edition 2024, on Linux x86-64 with checked arithmetic and
aborting panics.

## Assignment scope

Implement the typed constant machine exercised by
[the rust-constant-evaluation manifest](../../validation/suite/rust-constant-evaluation/tests/manifest.json). It covers const-function eligibility,
evaluating checked constant bodies, and inspecting the resulting values.

- Check every const body, including unused ones. Reject calls that are invalid
  in const contexts, including when a branch would skip them. Code that
  [control never reaches](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-unreached-calls/main.rs),
  such as a statement after `loop {}`, is not checked for this. Support
  direct const calls, selected inherent calls, eligible constructors and
  recursion with determined arguments. Support ordinary runtime calls to
  const functions through the existing lowering pipeline.
  Evaluate the arguments in caller order before introducing any
  [parameter bindings](../../validation/suite/rust-constant-evaluation/tests/spec/const-machine/native/parameter-patterns.rs).
  Apply each checked irrefutable pattern in the callee, including nested
  fields, ignored values and `ref` bindings. A borrowed field must have
  storage for the duration of that call. Recursive calls need separate
  bindings and storage.
  Moving a whole parameter to the caller transfers its cleanup.
  Moving [one field](../../validation/suite/rust-constant-evaluation/tests/spec/const-machine/destruction/pattern-transfer.rs)
  still leaves a drop check on the parameter, even when that field was
  the only one. Check a generic declaration for every permitted type.
  A [`Copy` bound](../../validation/suite/rust-constant-evaluation/tests/spec/const-machine/destruction/pattern-copy.rs)
  can establish that the field needs no destructor.
  For a generic aggregate, look at what its fields hold: `PhantomData<T>`,
  pointers and `[T; 0]` [need none](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-const-parameters-without-drop/main.rs)
  whatever `T` is, at any depth of nesting, while a field that
  [holds a `U`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-const-parameter-may-drop-reject/main.rs)
  needs one for some instance.
  In a const or static initializer, a call can borrow an array constructed
  by const functions for `'static`. Validate and evaluate the promoted
  array, preserving the entries and backing storage. An ordinary const
  function call in a runtime expression has no such permission
  ([table](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/table.rs),
  [runtime control](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/runtime.rs)).
  Such an array can also hold
  [another static's value](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-static-value-promotion/main.rs),
  but only in a static's initializer.
- Execute typed statements, loops, scalar operations, assignments, array
  construction, and the supported local borrows. Evaluate only the selected
  branches and short-circuit operands. A reached overflow, divide-by-zero
  operation, invalid access, or forbidden escape is an error. Check the
  declaration and referent permissions before using a borrow.
- A named constant in a pattern that constant evaluation tests compares
  with the constant's value field by field through structs, enums, tuples,
  arrays and references, as the runtime match does. Evaluate the constant
  before testing it. Comparing `str` text needs a const `PartialEq`, so such
  a pattern cannot contain a `str` value. Normalize each field's type first:
  the storage of a [`NonZero<T>`](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-nonzero-constant-patterns/main.rs)
  is an associated type of `T`.
- Evaluate closed required initializers and repeat counts. Preserve typed
  identity across selected calls and initializer dependencies. Diagnose
  dependency cycles. Defer undemanded generic and associated initializers
  that need additional arguments.
- Preserve ownership and cleanup obligations. A const function can transfer
  an owned result to its caller. A value that needs runtime destruction
  cannot be discarded during constant evaluation. Check the source rule
  even for a zero-length repeat that evaluates an operand.
  A const call may borrow a [temporary enum variant](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/borrowed-drop.rs)
  whose fields need no destruction, including one nested in a tuple.
  Check the constructed fields and the enum's own destructor. A function
  call returning the enum still has to account for all variants.
  Apply the same rule to the scrutinee of a constant match. Follow
  [named constants](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-call-borrows/match-drop-named.rs)
  as well as direct constructors. The proof that no cleanup runs does
  not extend the temporary's lifetime.
  Constant evaluation stops at a panic. Native unwind edges in const
  functions retain their runtime ownership and loan proofs.
- Preserve exact scalar bits and the active fields of aggregate values,
  including the supported typed const parameters. Keep repeated elements
  as one value and a count. A pointer to an allocation retains its storage
  identity and access provenance.
- Bound evaluation frames, executed steps, and retained storage. Run
  recursion and loops with iterative frame/step bookkeeping. Reject an
  evaluation that exceeds a limit with a diagnostic. Apply the limit on
  expanding repeated elements to each individual array. Count the bytes
  of all retained values toward the storage limit
  ([independent writes](../../validation/suite/rust-constant-evaluation/tests/spec/constant-array-writes/independent.rs)).
  Each constant starts a new count, whatever the crate's earlier ones used.
  A loop such as `while at < cells.len()` borrows the array at each turn
  ([table](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-borrowed-table-fill/main.rs)).
  Do not keep a copy of it for each borrow.

[Comparing an address with null](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-null-checks/main.rs)
runs in a constant through `guaranteed_eq`. An address inside its allocation
or at its end is not null, and neither is one that the allocation's
alignment rules out. The evaluation fails when
[neither answer is certain](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-null-check-undetermined/main.rs).
A [C string's length](../../validation/suite/rust-constant-evaluation/tests/spec/hosted-c-string-lengths/main.rs) can
also be the length of an array type.

The [rust-constant-evaluation manifest](../../validation/suite/rust-constant-evaluation/tests/manifest.json) also covers constant memory, symbolic
allocation graphs, slice and unsized constant values, and const callables
(including closures and method/associated calls). rust-frontend-acceptance
exercises these rules together with editions, macros, unwinding, async, and
cross-crate artifacts.

Separate checking a body from evaluating a particular call. Start with the
[ordinary cast from rust-unsized-types](../../validation/suite/rust-unsized-types/tests/spec/casts/reference-unsizing/const-generic.rs),
then use the [constant caller](../../validation/suite/rust-constant-evaluation/tests/spec/const-casts/array.rs). The
resulting slice must retain its length and valid storage. For an
[inline constant containing a closure](../../validation/suite/rust-constant-evaluation/tests/spec/initializer-owners/inline-closure.rs),
identify which initializer owns the value before following the eventual
function-pointer call.

In the [selected scalar pattern](../../validation/suite/rust-constant-evaluation/tests/spec/projected-initializer-patterns/selected-scalar.rs),
resolve `Tag`'s associated type to `u8` and evaluate the initializer through
`T::V`. The program matches `*x` against the resulting constant and checks
both a match and a mismatch at runtime.

Remove configured-out fields and their initializers before checking
[static](../../validation/suite/rust-constant-evaluation/tests/spec/inline/static-cfg-valid.rs) and
[constant](../../validation/suite/rust-constant-evaluation/tests/spec/inline/const-cfg-valid.rs) expressions. The
[same expression when enabled](../../validation/suite/rust-constant-evaluation/tests/spec/inline/static-cfg-reject.rs)
must satisfy constant-call rules. For destruction in an inline constant,
check the value actually initialized. An [empty variant](../../validation/suite/rust-constant-evaluation/tests/spec/inline/empty-inline.rs)
holds no payload to drop.

## Command-line interface

```text
rustgm --emit-constants [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
rustgm --emit-lowir [--cfg OPTION]... [--edition=2024] [-o OUTPUT] [SOURCE|-]
```

Use rust-procedural-lowering's input and output options. `--emit-constants` checks a crate and
reports its completed value graph. It accepts a source file without `main`.
Use `--emit-lowir` for executable cases. A source error exits 1 with a
diagnostic and empty standard output.

## Constant inspection format

Begin with `constants 1`. Emit declarations, roots, typed value rows, and
allocation rows, then close with the summary.

```text
declaration def=D kind=function type=T const=BOOL status=STATUS
declaration def=D kind=KIND type=T const=true status=STATUS
declaration source=FILE:NODE kind=inline type=T const=true status=STATUS parent=FILE:NODE
root initializer def=D type=T value=vV storage=none|aA
root associated-instance instance=D:ARGS type=T value=vV
root inline source=FILE:NODE type=T value=vV
root promotion owner=OWNER instance=none|T expression=E type=T value=vV
value vV type=T PAYLOAD metadata=METADATA
allocation aA type=T STORAGE
eof declarations=N roots=N values=N allocations=N
```

Order named declarations by definition ID and inline declarations by source
identity. List closed initializers first, then completed associated values,
inline values, and proved promotions. A deferred declaration has no value root
until evaluation completes. Number values and allocations separately from
zero in breadth-first discovery order. Seed the graph with the roots in order,
visit product fields in stored order, and share backing allocations by identity.
Hexadecimal payloads use lowercase digits and the width given by the fixture.

The [entry-free example](../../validation/suite/rust-constant-evaluation/tests/spec/inspection/library.rs) computes a scalar
constant and takes two shared references to the same static. Its
[expected output](../../validation/suite/rust-constant-evaluation/tests/spec/inspection/library.rs.ref) shows four initializer
roots and a single backing allocation. The complete value and allocation
spellings for other forms appear in the corresponding fixture outputs.

## Run the tests

Compare a nonzero inline constant used directly with the same value
read through a promoted reference. Check the bytes in a running program.
If only the second read produces zero, trace the initializer into the
promoted allocation and through emission. Repeat across a provider and
a fresh client in [rust-crate-metadata](../rust-crate-metadata/README.md).

Run the rust-constant-evaluation test target from the repository root.

```sh
make validation FEATURES=rust-constant-evaluation
```

The manifest selects the inspection or LowIR mode for each case. Use the
[rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
for executable cases.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
