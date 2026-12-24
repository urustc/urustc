# Procedural macro hosts

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-proc-macro-host/tests/) · [Host-tools contract](../../validation/suite/rust-proc-macro-host/tests/suite.json)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

Use the [rust-build-scripts build scripts](../rust-build-scripts/README.md) to configure macro
dependencies. Build each host with your compiler, using the original
[rust-std-bootstrap standard library](../rust-std-bootstrap/README.md) and the abort profile. The
grader prepares the proc-macro2 and quote scripts even when you run
this assignment alone. rust-build-scripts owns their results.

## Procedural macros

Compile the original `proc_macro` library from the pinned sources. Compile a
procedural-macro crate and its dependencies into one host executable:

- Generate the entry table that rustc's proc-macro harness generates, in
  source order. Like rustc, collect the entries after expansion: an entry
  that a `macro_rules!` expansion at the crate root defines is one, in the
  expansion's place.
- Link the bridge's server half that your compiler supplies.
- Record an interface: each entry's name, kind, derive helpers and
  definition location, and the identity of the executable.

When a target crate invokes a function-like macro:

1. Identify the macro's defining crate and exported entry. An
   [extern crate with `#[macro_use(describe)]`](../../validation/suite/rust-proc-macro-host/tests/expansion/macro-use.rs)
   makes the named entry available in nested modules, even when the
   crate has a local alias. A library can also
   [re-export the entire macro crate](../../validation/suite/rust-proc-macro-host/tests/libraries/facade/src/lib.rs).
   Its [client](../../validation/suite/rust-proc-macro-host/tests/native/reexported-host.rs) can reach those entries
   through the library's public alias or through a `$crate` path in
   the library's declarative macro. Both paths invoke the defining host.
2. Run the macro in its host process.
3. Transfer typed token streams that keep each token's delimiter, spelling,
   span and hygiene.
4. Preserve the input's source origins and associate generated tokens with
   their expansion.
5. Feed the returned tokens into the ordinary expansion pipeline.

A `$crate` that a declarative macro wrote into the input is one identifier. A
macro may return it, and it [still names the crate of that declarative macro](../../validation/suite/rust-proc-macro-host/tests/native/crate-marker.rs).
`Span::resolved_at` gives a token the location of one span and the hygiene of
another. Only its hygiene decides [which binding a name means](../../validation/suite/rust-proc-macro-host/tests/native/located-names.rs).
Keep every expansion of that hygiene when declarative macros wrote the tokens.
`TokenStream::from_str` reports malformed tokens as errors of the compilation.
For [unbalanced delimiters](../../validation/suite/rust-proc-macro-host/tests/expansion/unbalanced-text.rs)
it only returns its error, which the macro may handle.

Isolate host macro execution from frontend state. Convert each of these
into a diagnostic at the invocation location:

- a host that fails to start
- a panic, abort or timeout
- output that does not parse

Use the abort profile for build scripts and macro hosts in rust-proc-macro-host and
[rust-derive-and-attributes](../rust-derive-and-attributes/README.md). The host's panic hook can report a string
payload before termination. A non-string payload still identifies a
panic. A direct abort has no panic payload. Distinguish all three in
the [isolation macro](../../validation/suite/rust-proc-macro-host/tests/macros/isolation/src/lib.rs). A macro that
catches its own panic and continues requires [rust-panic-unwinding](../rust-panic-unwinding/README.md).

Preserve the selected host, target and dependency identities in the build
graph.

## Tool surface

Use the crate-build interface to build host tools and pass the selected
interface to the target compilation. Use the crate expansion view
(`--emit-expanded-crate`) to inspect the invocation and its output, and the
LowIR pipeline to build and run target programs. The pinned Rust Reference
describes [procedural macros](../../validation/suite/rust-course/reference/src/procedural-macros.md).

## Check your implementation

- **Macros:** test token and span round trips with a small macro crate, then
  with a macro crate over the original `proc-macro2` and `quote`. Check:
  - nested and delimiter-free groups
  - punctuation spacing
  - retained source locations
  - hygiene
  - failure diagnostics
- **Native runs:** build and run target programs that use the generated syntax.

### Check token origins

Run the [span case](../../validation/suite/rust-proc-macro-host/tests/expansion/spans.rs) with overflow checks enabled
in your compiler. The first token comes directly from source and can have
no parent expansion. Check its span and edition before following any parent
link. Now trace the [nested invocation](../../validation/suite/rust-proc-macro-host/tests/expansion/crate-root.rs)
and the forwarded expressions in the [native client](../../validation/suite/rust-proc-macro-host/tests/native/introspection.rs).
The spelling of a token alone cannot tell you which expansion supplied it.

Run each of these cases with your compiler. The runner builds what it needs.

```sh
for name in expansion/spans expansion/crate-root native/introspection; do
    make -C validation/suite/rust-proc-macro-host test CASE="tests/$name.rs"
done
```

## Grading

Run `make validation FEATURES=rust-proc-macro-host` at the root for all 48 checks. The suite is
[outcomes.json](../../validation/suite/rust-proc-macro-host/tests/outcomes.json), declared before any reference existed;
[tests/README.md](../../validation/suite/rust-proc-macro-host/tests/README.md) describes its families. The pinned rustc's
results are recorded under `tests/oracles/`, with their hashes in
`tests/oracles.json`. The runner builds every host tool with your compiler.

- **Macros:** each macro crate builds into a host, over original crates that
  the scripts your compiler built have configured.
- **Expansions:** each case's `OUT` constant, read from the crate expansion
  view, equals what the rustc-built program prints. Each failure case fails
  with status 1 and names its cause.
- **Programs:** native programs print what the rustc-built programs print.
- **Identity and scaling:** the same sources and options make the same host, and a
  macro's cost grows linearly with its input.

The interface records attribute and derive entries, and rust-proc-macro-host grades
function-like expansion. [rust-derive-and-attributes](../rust-derive-and-attributes/README.md) applies attribute and
derive entries on top of this host boundary.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
