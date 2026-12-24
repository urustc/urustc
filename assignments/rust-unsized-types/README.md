# Unsized types

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-unsized-types/tests/) · [439 cases](../../validation/suite/rust-unsized-types/tests/manifest.json)

Build on [rust-generic-bounds](../rust-generic-bounds/README.md) to support dynamically sized storage
tails and their pointer metadata. Use Rust 1.98.0, edition 2024, on
Linux x86-64. rust-crate-builds adds edition 2021 and rust-editions covers the remaining editions.

## Required implementation

Extend the existing slice and `str` representation to general storage tails.
Earlier assignments already provide array-to-slice reference coercions,
slice indexing, slice patterns, and slice/`str` references passed through
calls, returns, and aggregates. Preserve those modes and behaviors.

Support the following storage tails and conversions.

- Permit a struct's last field to be unsized, including a `?Sized` parameter,
  an associated type and nested structs with unsized tails. Earlier fields,
  enum fields and array elements must remain sized. A tuple may have an
  unsized last element, but stable Rust does not permit tuple unsizing
  coercions.
  Resolve the enclosing type's equalities before checking a projected
  field. The first field of `Pair(T::Item, u8)` is valid for
  [`Item = u8`](../../validation/suite/rust-unsized-types/tests/spec/projections/field-size/determined.rs) and invalid
  for [`Item = [u8]`](../../validation/suite/rust-unsized-types/tests/spec/projections/field-size/slice.rs). The latter
  equality also lets an impl return a [shared reference to a slice](../../validation/suite/rust-unsized-types/tests/spec/projections/field-size/static-slice.rs).
- Infer sizedness from the instantiated storage tail. A nominal type cannot
  remain unconditionally `Sized` merely because its identity was reserved
  before its fields were completed. Keep declaration requirements, caller
  assumptions, normalized field types and physical storage facts distinct.
  A type argument such as `[T::Out; N]`, where `Out: ?Sized`, is well-formed
  only where the signature, field or body that writes it bounds
  `T::Out: Sized`; prove it there, not at the generic nominal's own field.
  A bound on the member, a supertrait or an equality
  [can give its size](../../validation/suite/rust-unsized-types/tests/spec/hosted-members-sized-by-bounds/main.rs) as well.
  When an impl decides [a projected last field](../../validation/suite/rust-unsized-types/tests/spec/hosted-tails-decided-by-impls/main.rs),
  the struct has the size, the metadata and the casts of the selected type.
- Apply rust-trait-solving's projection lifetime rule to borrowed unsized results as well.
  A constructor storing `&'a T::Source` can take a slice through that
  projection when the borrow lasts for `'a`
  (`tests/spec/projections/constructor-lifetimes/`).
- Carry slice element counts and `str` byte counts through wide references
  and raw pointers, including nested tail projections and reborrows. An empty
  or zero-sized-element slice still has its original element count.
- Support built-in array-to-slice and struct-tail unsizing at coercion sites.
  For a generic struct, changed type or const parameters may occur only in its
  final field, whose instantiated type must support the unsizing. Multiple
  parameters may change, including marker types used by associated-type
  projections; those marker types need not themselves unsize. Preserve the
  other arguments and prove element types, mutability and lifetimes independently.
- Permit explicit array-reference to slice-reference and same-owner nominal
  struct-tail reference `as` casts through the same coercion and reborrow rules.
  Consume the selected terminal conversion, evaluate the operand once and preserve
  its element count, including empty and zero-sized tails. Independently prove
  prefix/element compatibility, mutability and lifetimes. Nested reference casts
  and the reverse slice-to-array conversion remain invalid.
- A [cast between references to the same struct](../../validation/suite/rust-unsized-types/tests/spec/casts/borrowed-structs/short.rs)
  can shorten a lifetime inside the struct when the corresponding
  reborrow is valid. A [mutable reference](../../validation/suite/rust-unsized-types/tests/spec/casts/borrowed-structs/mutable-reject.rs)
  still requires the same lifetime in its referent.
- In an inferred [array of slices](../../validation/suite/rust-unsized-types/tests/spec/integration/slice-array/),
  each element may reborrow its input for the common storage lifetime.
  Preserve both the pointer and the element count, including for the
  first element or a singleton. A later `&local as &[u8]` can replace
  an element when its borrow covers all uses of that element. Reject an
  escaping replacement or one that violates a written `'static` bound.
- Cover shared/mutable references and const/mutable raw pointers. Creating or
  coercing a raw pointer is safe; dereferencing it still needs the unsafe
  semantics owned by rust-unsafe-semantics. Do not infer nested coercions through arbitrary
  reference or pointer layers. A method that adds `T: Sized` to its
  trait's `T: ?Sized` can cast to a thin `*const T` or a pointer to a
  struct ending in `T`. The bound applies only within that method
  (`tests/spec/casts/scoped-sizedness/`). A type written in the method's body
  may then hold `T` [where only a sized type may stand](../../validation/suite/rust-unsized-types/tests/spec/hosted-sized-self-in-bodies/main.rs),
  as in `<[Self]>::len(all)` under `where Self: Sized`.
- Validate representation constraints and prefix/tail alignment, including
  `repr(C)`, transparent wrappers and packed storage. Packed tails require
  separate drop-related validation; `T: ?Sized` alone does not establish that
  a packed tail is permitted.

Trait-object metadata and dispatch belong to rust-trait-objects. Standard-library items
such as `Box`, `size_of_val` and slice/`str` inherent methods belong to rust-language-hooks;
their absence must not conceal a language or metadata failure in rust-unsized-types.
Custom implementations of unstable unsizing traits are outside the stable
source profile. Tests can observe slice lengths through pattern selection
and bounds behavior without requiring library methods.

The pinned language rules are in
[dynamically sized types](../../validation/suite/rust-course/reference/src/dynamically-sized-types.md)
and [type coercions](../../validation/suite/rust-course/reference/src/type-coercions.md).

## Implementation sequence

1. Build a bounded metadata query over completed storage tails. Its result
   describes pointer representation. Check well-formedness and sizedness
   separately.
2. Complete nominal sizedness and declaration validation. Prepare the exact
   field instances required by metadata and layout queries.
3. Prove each selected unsizing conversion. Consume that selection in body
   construction and lowering, reusing prefix layout and tail metadata.

Try the [generic array cast](../../validation/suite/rust-unsized-types/tests/spec/casts/reference-unsizing/const-generic.rs)
in an ordinary function and inspect the resulting slice with a pattern.
The type carries a const parameter, but the call runs at runtime. rust-constant-evaluation
evaluates the same cast in a constant initializer.

## Raw pointer boundary

Support safe reference-to-pointer coercions, pointer mutability weakening,
array/struct-tail unsizing and the explicit casts covered by the manifest.
Raw casts may reinterpret pointees when their metadata kinds agree; wide-to-thin
casts discard metadata. When [extracting just the address](../../validation/suite/rust-unsized-types/tests/spec/casts/thin-data.rs)
of a slice, evaluate the input once and load only its data pointer. A cast
that discards the length needs no separate load of it. This also applies to
empty views and mutable pointers. Integer addresses require a thin pointer.
Comparisons of wide pointers include the slice or string length. Ordering
compares the address before the metadata.
In a built-in comparison with a raw pointer on the left, coerce the
right operand to that pointer type. A [reference to a static](../../validation/suite/rust-unsized-types/tests/spec/pointers/comparisons/cast-left.rs)
can supply its address. A reference to an incompatible pointee still fails.
These tests never dereference a fabricated or dangling pointer.

A cast to `*const _` can take its pointee from the reference being
[cast](../../validation/suite/rust-unsized-types/tests/spec/casts/inferred-pointee/inferred.rs) after surrounding
uses have had a chance to determine it. A shared reference cannot supply
[a mutable pointer](../../validation/suite/rust-unsized-types/tests/spec/casts/inferred-pointee/mutability.rs).

`&raw const` and `&raw mut` require an initialized permitted place. They check
conflicts at address creation and create no lasting reference loan or alignment
promise. Direct `&raw const *p` / `&raw mut *p` forms a pointer without reading
through `p`; other raw dereferences/projections need rust-unsafe-semantics's unsafe semantics.
Implicit conversions preserve embedded lifetime obligations even though a raw
pointer does not keep its outer reference loan alive.

Constant pointer values preserve allocation identity or absolute address bits
and the selected length. Constant pointer comparisons and pointer-to-integer
casts reject, including in dead branches. Immutable static addresses are covered.
Mutable statics are outside the rust-unsized-types profile. rust-pattern-matching defines the structural
constant-pattern subset, and rust-unsized-types adds raw-pointer constants to it. A thin
raw-pointer constant whose value is an integer address, such as
`const UNINIT: *mut u8 = 1 as *mut u8`, is a pattern that matches by address.
Exhaustiveness treats each such pattern as opaque: only a wildcard covers it, so
a later equal constant is still reachable and address constants never make a
match exhaustive. A pointer into an allocation, a wide pointer and a function
pointer cannot be patterns. Const evaluation cannot test an address pattern,
even inside an aggregate constant, because it cannot compare pointers
(`tests/spec/constants/pointer-patterns/`).

Packed declaration containment is distinct from physical alignment. The pinned
compiler permits aligned elements behind array/slice fields while rejecting a
direct aligned struct field. Completed declaration checks authorize the same
rule for sized and unsized layouts; a reference to an unaligned field still
rejects, while its raw address can be formed.

Carry type information into a partially specified raw pointer cast.
[Matching structures](../../validation/suite/rust-unsized-types/tests/spec/casts/nominal-placeholder.rs) and
[an array widened to a slice](../../validation/suite/rust-unsized-types/tests/spec/casts/slice-placeholder.rs)
can determine the element type. Respect a result type supplied by
[the surrounding expression](../../validation/suite/rust-unsized-types/tests/spec/casts/context-pointer.rs).
[An integer address alone](../../validation/suite/rust-unsized-types/tests/spec/casts/unknown-pointer.rs)
leaves the pointee unknown.

## Command-line interface

Use rust-procedural-lowering's `rustgm --emit-lowir` interface and input/output options.
Emit deterministic LowIR after successful checking. A source error exits
1 with a diagnostic and empty standard output. Keep the earlier inspection
modes available.

## Run the tests

Run the rust-unsized-types test target from the repository root.

```sh
make validation FEATURES=rust-unsized-types
```

[The manifest](../../validation/suite/rust-unsized-types/tests/manifest.json) covers slice and string metadata,
concrete and generic tails, prefix and tail projections, reborrows, and
illegal conversions. Exercise empty tails, zero-sized elements, and
nested tails sharing the same completed layout. Use the
[rust-procedural-lowering backend procedure](../rust-procedural-lowering/README.md#run-the-tests-and-an-executable)
for executable examples.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
