# Cargo builds

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-cargo-builds/tests/) · [Cargo contract](../../validation/suite/rust-cargo-builds/tests/suite.json)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

Build real Cargo workspaces with your compiler. Cargo plans the build and
runs build scripts. Your compiler compiles every crate, including build
scripts and procedural-macro crates. The host links the resulting objects as in
[rust-std-bootstrap](../rust-std-bootstrap/README.md). No rustc compiles anything in a graded build.

Cargo calls your compiler directly, as it would call rustc:

```sh
RUSTC=path/to/rustgm cargo build --offline --locked
rustgm --edition 2024 main.rs && ./main
```

Your compiler answers Cargo's `-vV` and `--print` queries itself. Each
invocation compiles the unit Cargo selected. It imports the checked
libraries its dependencies produced.

- **Library.** Check the crate against its dependencies. Fail its unit on an
  error. Write checked metadata at the requested `.rmeta` path and include
  both the metadata and a native object in its `.rlib`.
- **C-compatible shared library.** Link a `cdylib` as a native shared
  object and expose its `no_mangle` and `export_name` symbols. When Cargo
  asks for both `cdylib` and `rlib`, produce both from the same compilation.
- **Procedural macro.** Build a host as in [rust-proc-macro-host](../rust-proc-macro-host/README.md) and
  [rust-derive-and-attributes](../rust-derive-and-attributes/README.md). Leave what your users need at the `.so` path.
- **Program or build script.** Compile the root crate and link it with the
  compiled libraries and the build scripts' link directives.
- **Probe.** A build script may test the compiler with a file or standard
  input. The probe succeeds exactly when the crate compiles.

For [long constant evaluations](../../validation/suite/rust-cargo-builds/tests/direct/compiled/long_eval.rs),
count loop backedges and calls. At two million, apply
`long_running_const_eval` at the constant being evaluated. The default
is deny. An allowance on a constant also covers its array length.
Take the lint level from the constant even if evaluation enters another
function. Point the diagnostic at the loop or call that reaches the
limit. Keep a separate guard against runaway evaluations.

## Separate compilation

Extend [rust-core-bootstrap](../rust-core-bootstrap/README.md)'s standalone `core` approach through
`alloc`, `std`, `proc_macro`, `test` and the libraries Cargo builds. A
dependency chain of length *n* should check *n* crates. Reading each
dependency's source again at every step would check *n(n + 1)/2* crates.

1. **Prepare the sysroot.** The runner copies your compiler to `bin/urustc` of
   a new folder, puts the original sources under `lib/rustlib/src/rust` and
   runs `bin/urustc --urustc-build-sysroot`. Implement
   this setup command in your compiler. Keep the features, options and build
   script outputs of the
   [recorded standard library configuration](../../validation/suite/rust-course/shared/hosted/configuration.json) in it. Build the hosted libraries from
   those sources for unwind and abort. Extend the unwind set with the
   test-specific crates. Install the checked metadata and optimized native
   objects under `lib/rustlib/x86_64-unknown-linux-gnu/lib`. A later
   invocation must work with the installed artifacts alone, even when the
   library sources are absent. Keep a version for the installed Rust ABI
   with those objects. Reject a sysroot built with incompatible field
   layouts or calling conventions before linking. To test this, compile
   a small `Vec<u32>` program with `--sysroot` pointing at the previous
   layout and then at a freshly built installation. Only the second build
   should produce an executable.
   Build the procedural-macro bridge's server once against the unwind
   libraries. Install its checked metadata and optimized object alongside
   them. Only macro hosts need this extension. Link each generated harness
   with that server and the macro crate Cargo selected. Compile the macro
   crate and its dependencies with their own profile settings. The
   [mixed workspace](../../validation/suite/rust-cargo-builds/tests/workspaces/mixed/Cargo.toml) uses different
   debug assertions for the macro and its caller. Both must work after the
   server sources have been removed.
2. **Publish each library.** Reuse the indexed declaration and checked
   generic-body metadata from [rust-crate-metadata](../rust-crate-metadata/README.md) and rust-core-bootstrap.
   Preserve visibility, defining editions, crate identities, macro
   re-exports, allocator requirements and native links. Include enough
   information to locate transitive dependencies. A list of build inputs
   alone cannot satisfy a consumer. The on-disk encoding is yours.
   A public result type can live in a private module. Publish the
   [generic methods](../../validation/suite/rust-cargo-builds/tests/direct/compiled/wrapper.rs) a client can call
   even when the client cannot write a path to that type. A metadata-only
   request checks bodies and preserves [calling conventions](../../validation/suite/rust-cargo-builds/tests/direct/compiled/calling.rs)
   without requiring native code for those conventions.
   For a concrete Rust function marked `#[inline]` or a small accessor
   without an inline hint, make the checked body available to the
   client's optimizer for direct calls. Also publish a native entry for
   function pointers and vtables. The optimizer can decide which calls
   to inline.
   Most `#[inline]` functions of a library, such as its derived methods,
   are used by none of its clients. You can leave each of them to the
   crates that use it. A client then compiles the checked body for its
   [calls, function pointers and vtables](../../validation/suite/rust-cargo-builds/tests/spec/hosted-library-inline-functions/main.rs).
   Every copy keeps the library's overflow checks and uses the same statics.
   Estimate the work a client would repeat. A short call that passes
   a closure or function to a generic helper can bring that helper and
   its callees into every client. For a concrete wrapper without an
   inline hint, reuse the provider's native entry in this case. Keep
   explicit inline hints and bodies needed for constant evaluation.
3. **Load on demand.** For `--extern`, admit each compiled crate once per
   invocation. Check its identity and dependency mapping. Read a generic
   template when the client needs it. Generate the client's own instances
   with distinct local symbols. Use the library's object for its existing
   functions and statics. Two branches of a diamond may instantiate the same
   template, but they must link the shared provider just once.
   An imported generic function marked `#[inline]` may just pass its
   arguments unchanged to another function and return its result.
   After specialization, check the calling convention, argument order,
   result, side effects and drops. In the [level-zero client](../../validation/suite/rust-cargo-builds/tests/direct/compiled/use_relays.rs),
   call the indexing function directly through two such wrappers.
   Keep the wrapper available for function pointers and respect
   `#[inline(never)]`. Use the ordinary library metadata at both provider
   optimization levels.
   A package can [depend on itself for tests](../../validation/suite/rust-cargo-builds/tests/workspaces/tested/calc/Cargo.toml)
   to enable a feature. Cargo can then supply the same library under the
   same alias twice. Accept repeated bindings to the same provider, keep
   distinct aliases, and reject a use of an alias naming two providers.
   Keep the full crate identity on symbols used across objects. You
   can shorten a generated name if it stays local to a single object.
   Still distinguish the units within one object. Preserve explicit
   export names, weak definitions and declarations. The
   [two providers](../../validation/suite/rust-cargo-builds/tests/direct/compiled/twin.rs) share a crate name
   but have different metadata and private data. Their
   [client](../../validation/suite/rust-cargo-builds/tests/direct/compiled/use_twin.rs) must see both versions.
   In the [reader library](../../validation/suite/rust-cargo-builds/tests/direct/compiled/reader.rs), an optional
   input source needs a foreign symbol. The [client](../../validation/suite/rust-cargo-builds/tests/direct/compiled/use_reader.rs)
   always passes `false`. At optimization level 3, propagate that argument
   through the imported `read` body so the optional call disappears.
   The same client reads each byte through `peek`, through a function
   pointer returned by the library and through `dyn Input`. All three
   routes must also report the end of the slice. The [second client](../../validation/suite/rust-cargo-builds/tests/direct/compiled/read_external.rs)
   supplies the foreign symbol and calls `read` through a function pointer.
   Preserve both branches in that callable entry. At level 0 you can call
   the provider's native entry directly when the function needs no caller
   substitution. Keep the body available for constant evaluation and
   optimized clients. In particular, `next_index(255)` wraps to zero at
   runtime because the library was built with overflow checks off. This
   holds even when the client checks its own arithmetic.
   The [accessor library](../../validation/suite/rust-cargo-builds/tests/direct/compiled/accessor.rs) exports
   `Table::entry` and `free_entry` without inline hints. Its `Entry` type
   derives `Clone` and `Copy`. A [second library](../../validation/suite/rust-cargo-builds/tests/direct/compiled/reexport_accessor.rs)
   stores function pointers in a constant and a static. After removing
   both libraries' sources, [the optimized client](../../validation/suite/rust-cargo-builds/tests/direct/compiled/use_accessor.rs)
   must get the same values through the pointers and direct calls. Use
   the small body of `Table::contains_index` to see that index 3 is valid.
   The client must link without `missing_entry` or the unused foreign
   fallback in the inlined `Table::lookup`. A [client
   that defines the fallback](../../validation/suite/rust-cargo-builds/tests/direct/compiled/accessor_external.rs)
   must still be able to call it through a pointer at levels 0 and 3.
   In the same example, `read_first` passes a capturing closure and
   `record` passes a function pointer. Both should work from the compiled
   library alone. The explicit `#[inline]` on `record_choice` lets the
   first client eliminate the unused foreign call. The second client
   calls both branches through a function pointer.
   Preserve the cleanup of a [temporary box](../../validation/suite/rust-cargo-builds/tests/direct/compiled/boxed_receiver.rs)
   in a generic closure. Its type may first appear behind a pointer
   in a field. When a client instantiates the closure, copying the
   payload to a method still leaves the allocation to be freed.
   When the client instantiates a [recursive tree](../../validation/suite/rust-cargo-builds/tests/direct/compiled/boxed_tree.rs),
   determine whether the value inside each box needs destruction.
   The client may first encounter the type through a field of an
   imported generic record. Dropping that record must visit all owned
   children exactly once.
   Preserve lifetimes when a client supplies the input type of a generic
   function. In the [token reader](../../validation/suite/rust-cargo-builds/tests/direct/compiled/read_tokens.rs),
   the library defines `Stream::Token` for a slice as a borrow from the
   slice. The caller supplies that slice's lifetime. When the client
   [leaves the result unannotated](../../validation/suite/rust-cargo-builds/tests/direct/compiled/add_tokens.rs),
   use the input to infer the token type before looking up a method
   on the result. A client cannot
   [extend it to `'static`](../../validation/suite/rust-cargo-builds/tests/direct/compiled/escape_token.rs).
   A client may need to [borrow an associated constant](../../validation/suite/rust-cargo-builds/tests/direct/compiled/read_palette.rs).
   Load the selected initializer when checking promotion. Preserve the
   [restriction on interior mutability](../../validation/suite/rust-cargo-builds/tests/direct/compiled/escape_counts.rs).
   Emit separate function sections for the installed sysroot, libraries
   and final crate. With ABI 6, pass `CPPGM_COMPILE_FUNCTION_SECTIONS`
   and `CPPGM_COMPILE_DATA_SECTIONS` together to
   `cppgm_lowir_compile_with_flags`. For the text backend, pass
   `-ffunction-sections`.
   Let the host linker discard unreachable sections with
   `-Wl,--gc-sections`. An archive member can contain a function you
   need alongside one with unresolved references you never use.
   Keep the entry point, required initializers and native exports live.
   Honor an explicit linker and pass through its arguments in order.
   You may use the host's LLD for the default link when available. A
   system with the usual C compiler and GNU linker must still work.
4. **Let Cargo decide when to rebuild.** Report the inputs of this unit in
   its dep-info. A change to a library must reach its dependents. A change
   confined to the program must leave its dependencies reusable.
   `cargo check` can use metadata alone. A native link needs the corresponding
   objects. Check that the provider is the build its dependents used,
   even when a later build reused the same crate name and output paths.
   Reject incompatible or incomplete artifacts with a diagnostic.

The `direct/compiled-*` cases include clients built after removing the provider sources.
Pass one as `CASE=direct/compiled-allocators`.
The [rebuild checks](../../validation/suite/rust-cargo-builds/tests/README.md#families) exercise Cargo's invalidation.

## Required implementation

Make your compiler a replacement for rustc 1.98 on
`x86_64-unknown-linux-gnu`. Given no course mode (`--emit-MODE` or
`--count-MODE`), it must accept the command lines that Cargo, build scripts
and people give rustc. Course modes stay your own extensions. `-vV` and
`--version` print rustc's format for the language version you implement,
because Cargo and build scripts parse them.

- **Command line.** Accept rustc's stable command line, including `@file`
  arguments. The [option census](../../validation/suite/rust-cargo-builds/tests/README.md#option-census) puts every
  option, `--print` kind, `--emit` kind, `-C` setting and environment
  variable in one of three classes:
  - the same behaviour as rustc, the default
  - a documented difference, only for behaviour that comes from LLVM, such
    as `--emit=llvm-ir`
  - rejected with an error naming the option

  Coverage may start partial. This assignment requires what Cargo sends for
  its units and profile keys and what a person types, such as
  `rustgm main.rs`, `-o` and `--extern`. Reject each later entry by name
  until you implement it. Never ignore an option silently. Reject `-Z`, as stable rustc does, and any
  target but `x86_64-unknown-linux-gnu`.
- **Diagnostics.** Write rustc's human format, `error[E0308]: …` with
  `--> path:line:column`, and with `--error-format=json` write rustc's
  message objects. The wording is yours, but the primary span must name the
  file that rustc's names. For [expansion errors](../../validation/suite/rust-cargo-builds/tests/diagnostics/expansion/first.rs),
  report the line and column of the call in the client when the offending
  tokens come from imported rules. Keep the position of an argument supplied
  by the caller. When `format_args!` has too few operands for its implicit
  placeholders, point to the first such placeholder in the source string.
  For a missing numbered argument, point at its index. Locate width
  and precision errors at the count or precision dot, an invalid trait
  at its specifier, and unused arguments at their values. Map decoded
  text back to the written literal, including escapes and raw delimiters.
- **Lints in macro output.** Most lints are for the crate that wrote the code,
  so leave out those about code that another crate's macro wrote. A token that
  a procedural macro gives the span of its call site is
  [the macro's own](../../validation/suite/rust-cargo-builds/tests/direct/macro_items_user.rs).
  One that it returns with the span from its input is still the caller's. An
  item belongs to the macro when either its first or its last token does. As
  in rustc, some lints are reported in any code, such as `unused_must_use`,
  `deprecated`, `missing_docs` and `unreachable_code`.
- **Outputs.** Leave every file the requested emit kinds name, using Cargo's
  names. A library built with `--emit=dep-info,metadata,link` leaves
  `lib<crate><extra>.rlib`, `lib<crate><extra>.rmeta` and `<crate><extra>.d`.
  A program leaves `<crate><extra>`. A procedural macro or `cdylib` leaves
  `lib<crate><extra>.so`. Report each `.rmeta` and `.rlib` with a JSON
  artifact message on standard error when Cargo asks for `--json=artifacts`.
- **Sysroot.** Keep the std sources and the hosted configuration in a
  sysroot laid out as rustc's, `lib/rustlib` beside your compiler's `bin`.
  `--sysroot` overrides it, and `--print sysroot` names it.
- **Queries.** Compute every answer. `--print cfg` must list exactly the
  cfgs your compiler evaluates as true, because Cargo picks
  target-specific dependencies from it.
- **Tests.** `--test` builds the crate as a test program, as rustc's
  harness does: `cfg(test)` is on, and a generated `main` passes every
  `#[test]` function to the sysroot's `test` crate, sorted by name, with
  its `#[ignore]` and `#[should_panic]` settings and its source span. Each
  test executable must accept libtest's options and print libtest's
  output. Even a crate with [only documentation](../../validation/suite/rust-cargo-builds/tests/direct/documented_harness.rs)
  or no active items must run an empty test list successfully, and so must one
  that its own [`#![cfg]` removes](../../validation/suite/rust-cargo-builds/tests/direct/configured_out_harness.rs).
  If a test repeats `#[ignore]` or `#[should_panic]`, the [first one counts](../../validation/suite/rust-cargo-builds/tests/direct/repeated_harness.rs).
  In a test's name, a [keyword](../../validation/suite/rust-cargo-builds/tests/direct/raw_names_harness.rs)
  has its `r#`, as in `module_path!`.
  `cargo test --lib --bins --tests` must report rustc's results.
  `-C panic=abort` with `--test` is an error, as on stable rustc.
- **Build-script environment.** A unit's environment, `OUT_DIR` and its build
  script's `rustc-env` variables included, belongs to that crate. Its
  compiled output must retain the effects of those values when another
  crate imports it under a different environment.

Extend the source-graph options of [rust-crate-builds](../rust-crate-builds/README.md):

- **Crate keys.** `--source-guest NAME@EDITION=PATH` names a guest by its
  key. `--source-guest-crate-name KEY=NAME` gives it a different crate name.
  One graph can then hold:
  - two versions of one crate
  - a library and the program of one package
  - a crate named like one of std's own dependencies (`cfg_if`, `libc`,
    `hashbrown`)

  A renamed guest's identity uses its key as the disambiguator, so symbols
  stay distinct.
- **Extern lists.** `--source-guest-extern KEY` gives the guest its own list
  in place of every earlier crate. `--source-guest-extern KEY=ALIAS=TARGET`
  adds the earlier guest `TARGET` under `ALIAS`, as Cargo's
  `--extern ALIAS=...` does for a renamed dependency. Such a guest still
  reaches `core`, `alloc`, `std`, `proc_macro` and `test` by name. A target
  that is not an earlier guest is a usage error.
- **Dependency files.** `--source-guest-dep-info KEY=PATH` writes rustc's
  Makefile dep-info for that guest. It lists every file the guest's
  expansion read: module files, `#[path]` targets, `include!`,
  `include_str!` and `include_bytes!`. It adds one `# env-dep:NAME=VALUE`
  line per variable read by `env!` or `option_env!`, or `# env-dep:NAME`
  when the variable was absent. Cargo uses this file to decide what to
  rebuild.
- **Stable channel.** `--source-guest-stable KEY` compiles the guest as
  stable rustc would. Any `#![feature]` is error E0554, even for a feature
  your compiler implements. Build scripts such as anyhow's and proc-macro2's
  depend on this: they probe for nightly features and must see the probe
  fail. The sysroot's own guests keep their features.

## Grading

Run `make validation FEATURES=rust-cargo-builds`. The [runner](../../validation/suite/rust-course/cargo_suite.py) runs every case
twice: first with the pinned rustc 1.98.0 and its Cargo, then with your
compiler as rustc, and compares the results. The pinned toolchain's results
are saved, so it only runs again after its inputs change. See
[`tests/README.md`](../../validation/suite/rust-cargo-builds/tests/README.md) for the details. The families are:

- **Options.** rustc's command line: queries, `--emit` naming, `-o`,
  `--out-dir`, `--extern`, `@file`, and options rejected by name.
- **Direct.** Command lines a person types, and the programs they build,
  including `--test` harnesses run with libtest's options.
- **Diagnostics.** The human, short and JSON formats, with rustc's files and
  error codes.
- **Workspaces.** Offline workspaces under `tests/workspaces/`, built by the
  pinned Cargo with `RUSTC` set to your compiler. They must produce the same
  units, and programs with the same output. `cargo test` must report
  rustc's test results.
- **Rebuilds.** A second build does nothing. Touching one file rebuilds
  exactly the units that depend on it.
- **Failures.** A type error in a dependency fails that crate's unit, and
  a failing test fails `cargo test`. In both cases Cargo exits with status
  101.
- **A real graph.** The `serde` workspace is a vendored crates.io graph (serde, serde_derive, syn and
  serde_json) with build scripts and derive macros. The [application](../../validation/suite/rust-cargo-builds/tests/workspaces/serde/app/src/main.rs)
  decodes an untagged revision from a number or a label. It must
  also reject a boolean that matches neither variant.

## Inspect optimized LowIR

Some [hosted cases](../../validation/suite/rust-cargo-builds/hosted/regressions.json) also check the optimized
LowIR of their own crate. Run the installed compiler at both `-O0` and
`-O3` and compare the programs with pinned Rust. A manifest can disable
overflow checks for the optimized run with
`installed_o3_overflow_checks`. Use the same options with
`--emit=llvm-ir` to inspect the textual LowIR before native optimization.

Each `lowir_checks` entry names a symbol, an operation and a regular
expression. `has` and `lacks` inspect just that definition, or the whole
module for `*`. `reaches` and `avoids` also follow direct calls and
addresses of functions defined in the same module. A missing entry function fails even a negative check. For
example, [the layout checks](../../validation/suite/rust-core-bootstrap/tests/hosted-compact-layouts.json)
inspect the field offsets and how an optional boolean is tested.

## Reproduce a crate regression

The lesson also runs
[small examples from the Cargo builds](../../validation/suite/rust-cargo-builds/hosted/regressions.json) against
the original standard library. Each entry names a test in the assignment
that introduces the feature, by its number in the original course. The runner
prepares the hosted sysroot once and uses
your rust-cargo-builds command line for every case. Each manifest declares the
output of its program, or the diagnostic that refuses it. A manifest with
`also_test_installed_o3` also runs
at `-Copt-level=3`. The panic and overflow settings stay the same.
The [rust-ffi aggregate example](../../validation/suite/rust-ffi/tests/hosted-aggregate-slots.json)
checks the storage of the C return value in both builds. The
[rust-unsafe-semantics slice example](../../validation/suite/rust-unsafe-semantics/tests/hosted-empty-slice-storage.json)
checks alignment and the addresses of empty views into a static.
The [rust-language-hooks pinned box](../../validation/suite/rust-language-hooks/tests/hosted-pinned-box.json) checks
both a virtual call and indexing a slice inside the same two wrappers.

To work on one case, run it from the lesson that has it. `test-hosted` selects
the programs of a lesson that comes before the standard library.

```sh
make -C validation/suite/rust-language-hooks test-hosted CASE=tests/hosted-forwarded-try.json
```

## Share definitions between crates

The lesson's own programs each build several crates. The crate that defines
an item records what a dependent needs in order to compile a body with it:

- A generic or inline body can read [a C library's variable](../../validation/suite/rust-cargo-builds/tests/spec/hosted-foreign-statics/clib.rs).
  Record the declaration's symbol. Every client can link it.
- A client can select [a trait's constant through its path](../../validation/suite/rust-cargo-builds/tests/spec/hosted-trait-constants/main.rs),
  as it can a trait's function.
- A constant can have [the lifetimes of its implementation](../../validation/suite/rust-cargo-builds/tests/spec/hosted-branded-constants/brand.rs)
  in its type. Record its lifetime parameters and outlives bounds. Each use
  chooses its own arguments.
- A client can [match on a constant](../../validation/suite/rust-cargo-builds/tests/spec/hosted-constant-patterns/main.rs) of
  another crate's enum or struct type. Load the comparison trait of the
  original `core` when the client itself compares nothing.
- [Closures and futures](../../validation/suite/rust-cargo-builds/tests/spec/hosted-shared-closures/main.rs) are one type in
  every crate. When a body of `middle` contains a closure of `base`, refer to
  the record in `base`. A second copy of it would be another type.
- The arguments of such a result can [still be open](../../validation/suite/rust-cargo-builds/tests/spec/hosted-open-results/main.rs)
  when the client awaits, calls or unsizes it. Apply the open arguments to
  the recorded signature.
- [Statics marked `#[used]`](../../validation/suite/rust-cargo-builds/tests/spec/hosted-kept-statics/hooks.rs) reach the
  program when nothing else needs their object. Record their symbols and ask
  the linker for each. Without them the hooks at startup and exit never run.

## Check your implementation

Start with a two-crate workspace and a renamed dependency. Then add a build
script that writes code to `OUT_DIR` and sets a `rustc-cfg` and a
`rustc-env`. Then add a local crate named `hashbrown`, and a derive macro.
Try a [derive entry generated by an item macro](../../validation/suite/rust-cargo-builds/tests/workspaces/mixed/derive_macros/src/lib.rs).
Expand the macro crate's root to discover the entry before compiling its host.
Run `cargo build` twice and check that the second build does nothing.
Compare your dep-info with rustc's, file by file.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
