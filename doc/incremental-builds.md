# Incremental builds

Cargo runs the compiler again for every crate above an edited one. With
`-C incremental=DIR`, `urustc` keeps each unit's outputs in `DIR` and puts them back
if a compilation would give the same bytes. A library that is put back costs
the time to read and compare what it depends on. A program is linked again only if
its code, that of a crate below it, or the link itself has changed.

Cargo passes the option for the workspace's crates in a development build. Set
`CARGO_INCREMENTAL=1` for a release build, or `CARGO_INCREMENTAL=0` to compile
everything that Cargo runs.

## With Cargo

`cargo urc` runs Cargo with the `urustc` beside it. Put its folder in `PATH`, and
[build the standard library](releases.md#compile-rust-on-x86-64-linux) once.

~~~sh
cargo urc build
cargo urc test -p app
cargo urc build --explain-reuse
~~~

It takes every command and option of Cargo and differs from
`RUSTC=urustc cargo` in three ways:

* The build goes to `target/urc`, so that it does not replace the results of rustc.
  `--target-dir` names another folder.
* Release builds are incremental too.
* Units that no build has used for 30 days are removed.

| Option | Effect |
| --- | --- |
| `--explain-reuse` | Lists each unit, what was done with it and why |
| `--check-reuse` | Compiles what would be reused as well, and fails if the two differ |
| `--no-reuse` | The same as `CARGO_INCREMENTAL=0` |

After a changed private function in the crate `leaf`, the explanation is:

~~~text
compiled  leaf  the file leaf/src/lib.rs
linked    app   leaf has new code
reused    mid   leaf was written again, with the same interface
1 compiled, 2 reused, 1 linked
~~~

## What compiles a unit again

* Another compiler or sysroot, another working folder, or another command line. The
  folder `DIR` and the form of the messages do not count.
* A source file, or a file that `include!`, `include_str!` or `include_bytes!`
  read, with other content. Its time does not matter. A file is read again to tell
  only if its inode, its length or its change time, which no program can set, is
  another.
* A module file that appeared where the compiler had looked for one.
* A variable that `env!` or `option_env!` read. If the unit ran procedural
  macros, the package's own variables count too.
* A procedural macro crate with other bytes.
* A crate that it uses, if something that it relies on is another.

The last point decides how far an edit goes. A library's metadata has an
interface and parts that are read by key:

| Edit in a library | Its dependents |
| --- | --- |
| The body of a function that they call by its symbol | Are reused |
| A new private item, or one that moved | Are reused |
| Lines above a function | Are reused, unless they compiled its body |
| The body of a generic or `#[inline]` function, or of a small one that they copy | Are compiled if they compiled that body, or one of its closures |
| A signature, a type or its private fields, an implementation, a macro, a constant's value | Are compiled |

The interface has only what a dependent can reach from the public names. An
unreachable item becomes part of it when a public signature, a field or a
published body names it.

After a changed comment, or a new item that nothing uses, no program is linked. A
link is always done with a `-C link-arg` that may name further outputs, and with a
linker that has no `--dependency-file`. A new system library outside the usual
folders that hides the one linked before is not noticed.

An inline `const { .. }` block and the decision whether dependents may compile a body
belong to the interface. A change of one of them compiles all dependents.

## Trust in a result

A reused output is byte for byte what a new folder would get. To check this in a
workspace, build with `cargo urc build --check-reuse`. A difference is an error that
names the unit and the file, and keeps both versions in the unit's folder. Please
report it with that folder.

Without a file named by `URUSTC_REUSE_REPORT`, nothing is reported. With one, each
run that builds a unit appends a JSON object with `crate`, `test`, `action`,
`linked` and `reason`. Its `microseconds` end when all outputs are in place, those of
a linker included.

A unit with an error is not kept. A stored file that is missing or damaged is no
error, the unit is compiled. You can delete `DIR` at any time.

## Changing the compiler

`DIR/<crate>-<hash>/state-<number>/` holds a record and the files of one result, and
in `marks` what the sources' inodes were. Two results are kept, so that undoing an
edit finds the earlier one. Beside them, `link-<output>` says what the last link took
and read, and `linked-<output>` is a second name of the file that it wrote. The code is in
[`crates/driver/src/rust/reuse`](../crates/driver/src/rust/reuse/mod.rs).

* **Inputs.** A compilation reads files and variables only through
  [`files.rs`](../crates/driver/src/rust/files.rs), which notes them. A new kind of input
  has to be noted there. Add a case to the
  [lesson](../assignments/rust-incremental-builds/README.md) for it.
* **Metadata.** A section belongs to the interface unless
  [`section::BY_KEY`](../crates/frontend-rust/src/metadata/mod.rs) lists it. A reader of
  such a section notes [what it asked](../crates/frontend-rust/src/metadata/asked.rs),
  and the unit's record keeps the answers' hashes. To read one without noting
  that is an error that only shows as a stale result.
* **Links.** A link's inputs are the linker's command, the object, the objects in the
  archives and the files that the linker reports
  ([`linked.rs`](../crates/driver/src/rust/reuse/linked.rs)).
* **Numbers.** Declarations are known by their place among the
  [published ones](../crates/frontend-rust/src/metadata/reach.rs). Nothing that a client
  sees may depend on a definition's own number, a syntax node, a hash table's
  order or the order of threads.

`URUSTC_VERIFY_METADATA=1` checks each library that a unit uses, including that
every reference ends at a published declaration.

~~~sh
make validation FEATURES="rust-incremental-builds rust-cargo-builds"
python3 tools/reuse_edits.py WORKSPACE --urustc target/release/urustc --count 1000
~~~

The second command edits a copy of a workspace at random. It compares reused
units with compiled ones, and the whole build with one in an empty folder.
