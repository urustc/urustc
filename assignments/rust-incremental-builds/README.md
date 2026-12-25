# Incremental builds

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-incremental-builds/tests/) · [Cases](../../validation/suite/rust-incremental-builds/tests/outcomes.json)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

Change one line in the lowest crate of a workspace, and Cargo starts your
compiler for every crate above it. Most of them would come out as before.
Make your compiler notice that, and put the earlier result back.

This lesson extends [rust-cargo-builds](../rust-cargo-builds/README.md). No
other lesson needs it, so you can do it later or not at all.

## Try it

The [workspace](../../validation/suite/rust-incremental-builds/tests/workspaces/chain/)
`chain` has these crates:

| Crate | What it is |
| --- | --- |
| `leaf` | A library with functions, constants, a macro and the type `Meter` |
| `mid` | A library that uses `leaf` and `words`, and passes on a constant and a type of `leaf` |
| `side` | A library that its build script writes. It does not use `leaf` |
| `app` | A program that uses all of them |
| `words` | A macro crate |
| `witness` | A macro crate that the tests need |

Copy it, build it, change `n * 2` to `n * 3` in
[`leaf`](../../validation/suite/rust-incremental-builds/tests/workspaces/chain/leaf/src/lib.rs)
and build it again. The function `weigh` is private, and only `total`
calls it:

```sh
export RUSTC=path/to/rustgm WITNESS=/tmp/witness
cargo build --offline --locked
sed -i 's/n \* 2/n * 3/' leaf/src/lib.rs
cargo build --offline --locked -v
```

Cargo starts your compiler for `leaf`, `mid` and `app`. Only `leaf` needs a
compilation. `mid` calls `total` by its symbol, so its library is the same
as before. The code of `app` is the same too, but `app` must be linked with the
new `leaf`.

## What Cargo does

Cargo compares the times of files. If one that a unit has read is newer than
the unit's last build, Cargo starts the compiler for that unit and then for all
that depend on it. Neither the content of the file nor the compiler's result
makes a difference. Four more things matter to you:

- Cargo passes `-C incremental=DIR` for the crates of the workspace in a
  development build. It doesn't for crates from a registry, and
  `CARGO_INCREMENTAL` sets it for all profiles.
- Before it starts the compiler, Cargo may delete the unit's old outputs. Keep
  copies of your own.
- Cargo takes the time of a unit's outputs to decide what is out of date next
  time. A file that you put back must be new.
- Cargo reads standard error. It waits there for the notice of each `.rmeta` and
  `.rlib`, and shows the warnings to the user.

## The rule

After any series of edits, every library and program is byte for byte what your
compiler makes of the same sources in an empty folder. When in doubt, compile. A
unit that you compile without need costs a moment. One that you put back wrongly
costs its user a day.

## What a unit depends on

You may put a unit back if everything that it was compiled from is as it was.
List all of that when you compile it:

- your compiler itself and its sysroot
- the command line. Think about which words may differ without a difference in
  the result, such as `DIR`
- each file that was read, with a hash of its content
- each file that was looked for and *not* there. `mod part;` tries `part.rs` and
  `part/mod.rs`
- each environment variable that was read, set or not
- the macro crates that ran, and what they read (see below)
- the interface of every crate that the unit can reach, not only those on its
  command line

`mid` re-exports `LIMIT` of `leaf`, and `app` uses it as the length of an array.
If `LIMIT` changes, `mid` may well come out the same. `app` doesn't.

A macro can list a folder or read a variable, and it tells nobody. rustc runs all
macros again whenever Cargo runs rustc, so its users see the new folder. Yours
must see it too, but a unit that is put back runs no macro. Two ways to find out
what a macro reads:

- Your macro host is a program that you link. If it defines `open64`, `opendir`,
  `statx`, `getenv` and the like, the macros in it call yours. Note the name,
  then call the C library's own (`dlsym` with `RTLD_NEXT`).
- The host can run under `ptrace` or a similar supervisor, which sees each system
  call. A variable that is read makes none.

A macro may also read the clock or start a program. Then no list helps, and its
unit is compiled each time. What a macro *writes* is not an input. `witness` shows
that.

## What an interface is

The metadata of a library holds everything that a dependent may use. If it is
the same as before, every dependent comes out the same. So begin with a hash of
all of it. Go through these edits of `leaf` and say who has to be compiled:

1. the body of an ordinary private function
2. the body of a generic function that `mid` uses for `u32`
3. the value of a constant that `app` gets through `mid`
4. one more private field in a type that `app` holds by value
5. an `impl` that a method call in `app` now prefers
6. a `Drop` for the private type of a private field

Then the reverse. A new private function should change nothing for a dependent.
Neither should three blank lines above an ordinary function, although its panic
message now names another line. Whether that holds depends on your metadata:

- **Numbers.** Suppose that a dependent knows a declaration by its number, and
  that all declarations are counted in order. Then a new private function
  moves the number of everything after it. Count so that it doesn't.
- **Places.** The lines of an ordinary function matter to nobody else. Those of a
  generic one do. A dependent compiles a copy of it, and a panic there names the
  line.
- **What is private.** `app` can't name `Needle`, but it holds one in each
  `Meter`. What a dependent can *reach* is not what it can name.

A dependent of a changed library must still be refused if it was built against
something else than what is there now. The cases of rust-cargo-builds check
that with stale and mismatched libraries.

## Store and put back

Keep a unit's outputs and the list of what it depended on below `DIR`, in
`DIR/<crate name>-<anything>/`. The format is yours.

- Write a new file and rename it. Two builds may run at the same time, and one
  can be stopped at any moment.
- A file in `DIR` can be deleted, changed or cut in half between two builds.
  Notice that, and compile.
- Do not keep a unit that failed. It fails again, with the same errors.
- Print the warnings again that the unit had when it was compiled, and the
  notices of its artifacts.
- Keep more than one result. After an edit and its undoing, every unit is put
  back. Decide when a result is old enough to go.

A program is linked from its own object and from the libraries. Its object may be
the same while a library isn't. Keep the object, and link it again.

## Required implementation

- **Option.** `-C incremental=DIR` allows your compiler to keep files in `DIR`
  and to use them. Without it, each unit is compiled. The option changes no
  output.
- **Outputs.** A unit that is put back leaves the same files with the same bytes.
  They are new files. The unit prints the same messages and artifact notices as
  when it was compiled, and has the same exit status.
- **Compiled** means that the macros of the crate are expanded. A unit that is
  put back runs none of them.
- **Linked** means that the linker is started. A program is linked if a crate in it
  has new code.
- **Report.** If `URUSTC_REUSE_REPORT` names a file, each run that builds a unit
  appends one line to it, a JSON object:

  | Key | Value |
  | --- | --- |
  | `crate` | The crate's name |
  | `test` | Whether it is built as a test program |
  | `action` | `"compiled"` or `"reused"` |
  | `linked` | Whether the linker ran |
  | `reason` | Why the unit was compiled, in your words |

  You'll want the last one yourself.

## Grading

Run `make validation FEATURES=rust-incremental-builds`, or one case:

```sh
make -C validation/suite/rust-incremental-builds test CASE=reuse/private-body
```

A [case](../../validation/suite/rust-incremental-builds/tests/outcomes.json)
builds `chain`, makes an edit, builds again, and so on. The
[runner](../../validation/suite/rust-course/reuse_suite.py) needs no clock to see what your
compiler did:

- Each crate begins with `witness::compiled!();`. This macro expands to nothing and
  writes down the crate's name. If the unit is put back, the macro doesn't run.
- The linker is a script that writes down the name of the output and calls
  `cc`.

After each edit it compares:

- the crates that were compiled and linked with those of the case. A crate under
  `open` may be compiled or not. A better interface decides more of these
- the output of the program, the results of the tests, the errors and the
  warnings with those of the pinned rustc for the same sources

At the end, one more build must start no unit, and a build in an empty folder must
give the same libraries and programs.

## Milestones

1. `touched`, `comment`, `damaged` and `cut-short`. The store works, and a unit
   is put back if no input has changed.
2. `private-body`, `public-body` and `constant-through`, with a hash of the whole
   metadata. `edited-after-reuse` fails if a unit that was put back is taken for
   unchanged from then on.
3. The other edits after which a dependent must be compiled: `const-fn`,
   `private-field`, `drop-added`, `impl-added`, `exported-macro`, `generic-body`.
4. The other inputs, and messages: `data-file`, `variable`, `module-moved`,
   `generated-same`, `generated-new`, `macro-body`, `macro-folder`,
   `macro-variable`, `warnings`, `error-stays`, `signature`.
5. `private-item` and `moved-lines`. They need the numbers and places above.
6. `profiles`, `tests`, `check`, `switched-off`, `report`, and at last `series`,
   which makes many of these edits one after another.

Then edit a workspace of your own at random. Compare each build with one in an empty
folder, and keep the edit whenever they differ.
