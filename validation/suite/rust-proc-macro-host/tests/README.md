# PA38 fixture ownership

[outcomes.json](outcomes.json) declares every case before any reference was
recorded, and `scripts/grade_host_tools.py` refuses an undeclared `.rs` file.
`scripts/host_tools_oracle.py --record` records the pinned rustc's results in
[oracles/](oracles) and their hashes in [oracles.json](oracles.json). It
refuses to record when rustc contradicts a declared outcome. Never edit an
oracle by hand.

| Folder | Family | Contents |
| --- | --- | --- |
| `macros/` | host/target split | Five macro crates: `introspect` (transport and span callbacks), `isolation` (statics, output, environment and failures), `hygiene` (call, mixed and def sites), `course` (over original proc-macro2 and quote) and `generator` (entries that `macro_rules!` expansions define) |
| `expansion/` | token transport, isolation, expansion failures | One crate per case. A success defines `OUT`; the rustc-built program prints it |
| `libraries/` | macro paths | `facade` re-exports a procedural macro crate under another name. The declarative macros of `numbers` send `$crate` paths through one |
| `native/` | native runs | Programs built through the LowIR pipeline and run |

The original crates (unicode-ident 1.0.26, proc-macro2 1.0.107, quote 1.0.47)
come from `scripts/setup_rust_src.py --with-upstream-crates`, checked against their
locked SHA-256s. PA36 provides the two prerequisite scripts. A failed prerequisite stops the grade.

The `macro-use` expansion imports just `describe` from a renamed
procedural macro crate and calls it inside a child module.
The `reexported-host` program depends only on `facade`. It calls
`make_function!` through the re-export and `triple!` through a
`$crate` path, then prints the generated function's result and
the value of the forwarded expression.

The `crate-marker` program calls macros of `numbers` that pass `$crate`
paths through `rebuild!`, once inside a new `macro_rules!` definition.
The returned `$crate` names `numbers` and not the program, which has a
function of the same name. The `crate-capture` expansion shows that
`$crate` is one identifier in a captured expression. In
`unbalanced-text` only the macro sees the error of `from_str`, while
`lex-error` is an error of the compilation.

The `located-names` program reads bindings through names whose span is
located at one token and resolved at the call site or as another token.
Declarative macros write the calls, and one of them defines another.

A new case is declared in `outcomes.json` first. A failure case also declares
`rustc_status`, which the oracle checks. It is null where rustc has no
counterpart, such as a host that times out or cannot start. Attribute and
derive entries are PA39 cases.

The [literal parsing case](expansion/literal-parsing.rs) compares a
negative literal with a separated minus sign and checks both positions
of a block comment. A second parse preserves the doc text across CRLF
line endings. The [native client](native/introspection.rs) also forwards
an expression through a delimiter-free group.
