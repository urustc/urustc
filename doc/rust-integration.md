# Integrating Rust into urustc

The [frontend-rust](../crates/frontend-rust/) crate compiles Rust 1.98.0 for Linux on x86-64 and Arm64 and for WASI Preview 1, and `urustc` takes the options of rustc. It began as a separate project, v1opus. This page records what was imported, where its parts live now, which decisions shape them and how the result is checked. The [course](../assignments/rustgm.md) is the contract. For the other two targets the evidence is the lessons [rust-aarch64](../assignments/rust-aarch64/README.md) and [rust-wasi](../assignments/rust-wasi/README.md), which also run the programs of all other lessons there. Other targets need their own.

## What was imported

| Source | Brought into urustc | Kept out |
| --- | --- | --- |
| RustGM `4ded05170a5bf319fd0b878dfb882cb7cedca59a` | [Named course map](../assignments/rustgm.md), handouts, dependency records, fixtures, expected results, benchmark inputs, attribution and source locks | Maintainer and starter implementations, grader and build scripts, backend bundles, compiler binaries, history and generated work directories |
| v1opus `d574f350c4` | The Rust frontend, its command and unit tests, and selected regression programs | Course layout, the bridge to a pinned backend, generated workspace, toolchain pins and work directories |

Material and implementation came in separate commits. One source file of v1opus was RustGM's own, the protocol of the procedural macro server. It stayed out. The driver has [its own host](../crates/driver/src/rust/macrohost.rs), written from the contract in the [lesson](../assignments/rust-proc-macro-host/README.md).

Two input digests in the RustGM generic-bounds manifest were stale before the import, those of the two `family-receiver-bound.rs` cases. Their files match the original Git tree. Both entries stay as they are.

## Where the code lives

| Responsibility | Owner |
| --- | --- |
| Lexer, literals, token trees, attributes, parser, macro expansion and names | `crates/frontend-rust/src/{lexer,literal,tree,attr,syntax,macros,expand,names}` |
| Types, traits, bodies, constants, ownership, regions, loans, drops and lints | `types`, `bodies`, `constants`, `ownership`, `regions`, `loans`, `drops` and `lints` in the same crate |
| Generic instances and crate metadata | `monomorphization` and `metadata` |
| Lowering | `lower` finishes procedures in `lowered/convert` using the shared body vectors of `crates/lowir`. `lowered/text` writes explicit listings. |
| Knowledge of the original library sources, such as language items and intrinsics | `sysroot` |
| Command line, files, linking, sysroot installation and the macro host | `crates/driver/src/rust` |
| Allocator of the compiler thread, stack and other host services | `crates/host` |
| Target support linked into Rust programs | `crates/runtime/src/rust` |

The [dependency checker](../tools/boundaries.py) lets the frontend use only `common` and `lowir`. The driver joins it to the optimizer and the code generator. No unsafe code lies outside the three crates that already had it.

## Decisions

* **One program in memory.** The frontend hands its verified LowIR program to the optimizer without writing text. The text remains the public contract, and the [round trip](#rust-lowir-round-trip) proves that it says as much.
* **Identical output.** Objects depend on the sources and options alone. Two builds of the compiler, whatever compiled them, write the same bytes.
* **Allocation.** The compiler thread takes small blocks from [a reserved region](../crates/host/src/thread_arena.rs) without locks. Only the executables install this allocator, so that a library user keeps its own.
* **Two sets of Unicode tables.** Rust 1.98.0 uses Unicode 17.0.0 for identifiers and normalization, the C++ frontend 15.1.0. [Generated tables](../tools/rust_unicode.py) of the Rust frontend are therefore separate. Merging them would change which programs one of the languages accepts.
* **Metadata is read on demand.** A client decodes a library's bodies, implementations and member lists when it first needs them. Metadata is published before optimization starts, so that Cargo can start the dependents.
* **Shared generic instances.** Without optimization a crate uses the instances that the crates it depends on already hold. Libraries keep a copy of each provided function for that purpose.
* **Finished types.** Goals and projections of types without parameters, regions or inference variables are proved once per crate. An answer records how far the proof looked at lifetimes, so that a check which needs more proves it again.

## Course results

The release build passes all 15,718 ordinary cases of the course, and all hosted programs. For 25 cases the expected output changed, where this compiler reports what rustc 1.98.0 does or emits shorter code. [differences.json](../validation/differences.json) has the reason for each. The [runner guide](../assignments/rustgm.md#running-tests) describes the hosted programs, the bootstrap lessons and the self-hosting check that the ordinary cases leave out.

Large workspaces found faults that the course had not. Each fix has a reduced program in the lesson that teaches the feature. `python3 tools/rust_placement.py --hosted` checks that no program needs a feature taught later.

## Rust LowIR round trip

Every optimization of a Rust program must be reproducible from its public LowIR. Writing and reading the text may take longer. It must not cost an optimization or need private state of the frontend.

For a native object, Rust lowering builds the shared LowIR instruction and operand vectors as each procedure finishes. It reuses the private block, call and instruction buffers for the next procedure. Once the unit knows which definitions survived and what names and signatures they have, it binds outstanding references in first-use order and moves the vectors into the shared program. An explicit listing keeps the private records until the text is written. A request for both products uses the same body writer.

The [maintainer check](../validation/suite/rust-course/maintainer/round_trip.py) compares five objects for each accepted LowIR case at every level from `-O0` to `-O3`.

1. Compile directly with observation disabled.
2. Compile again with `URUSTC_LOWIR_PROGRAM=PATH` to save the program passed to the backend.
3. Compile that saved program with `urc -c`.
4. Compile the public `--emit-lowir --object-view` listing with `urc -c`.
5. Rewrite the public listing with `lowiropt -O0` and compile the result with `urc -c`.

Every byte must agree, including relocations, bindings and unwind tables. Each replay runs in a separate process. Pass the same level to both Rust invocations and to the native backend because from `-O1` a unit repeats small bodies of the crates it calls. The check also compares the default level with `-O0`, changes a live return value at each level and checks that malformed LowIR produces no object.

~~~sh
cargo build --release --locked -p urc-c-api --bin urustc --bin urc --bin lowiropt
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --jobs 8
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --feature rust-drop --level 3
~~~

Add `--against PATH_TO_PREVIOUS_URUSTC` to compare objects and public listings with a saved compiler. With `--sysroot`, the check also builds Rust archives, a position-independent `cdylib` and an executable. It uses `URUSTC_LOWIR_OBJECT` to capture the object before personality binding, then replays LowIR with the same loading and section settings using the [standalone reader](../crates/driver/examples/rust_lowir_replay.rs). It compares the final files with observation disabled and enabled and when requesting both link and listing outputs. It checks separate sections, verifies the personality binding of the archive member and runs the executable. Use a matching installed sysroot.

~~~sh
cargo build --release --locked -p urc-driver --example rust_lowir_replay
python3 validation/suite/rust-course/maintainer/round_trip.py target/release --sysroot "$SYSROOT" --jobs 8
~~~

## What a change must pass

| Change | Checks |
| --- | --- |
| Any | Unit tests, the course cases, formatting, size, dependency and safety audits |
| Language, metadata or lowering | Hosted programs over the original libraries, the round trip |
| Shared crates | The C++ suite and the optimizer's instruction counts |
| Release | The [self-hosting check](../assignments/rust-frontend-acceptance/README.md#reproducible-builds). The compiler builds itself twice, both results must be equal, and all lessons run again with the result. |

Keep renames separate from changes in behavior so that a regression can be bisected.

## Known limits

* `-C debuginfo` is accepted and writes no debug information for Rust code. Turn it off for both compilers when comparing a build with rustc.
* `-C codegen-units` and `-C lto` are accepted without effect. [`-C incremental`](incremental-builds.md) reuses whole units, not parts of one. `--emit=obj`, `--emit=asm`, `-C save-temps`, coverage and profile-guided optimization are refused.
* A constant that a type depends on, such as an array length, cannot write through raw pointers. Other constants can.
* The lint `unused_unsafe` is not reported.
* A module for WASI may contain `v128` instructions whether or not the program enables `simd128`, so the host needs them. `cfg(target_feature = "simd128")` still follows the options, as in rustc. A panic always aborts, and `asm!` takes empty templates only. `-C link-arg` takes `-z stack-size=N` and `--export NAME`.
* The WASI package's `urustc.wasm` links programs for WASI. For Linux it writes libraries, metadata and LowIR only: a WASI command cannot start other programs, so it refuses to link a program, a `cdylib` or a `proc-macro` crate there, and to expand a procedural macro. It can address 4 GB: initialized data beyond that is refused too. See [Compile Rust](wasm.md#compile-rust).

Report a missing capability instead of weakening an expectation.

## Benchmarks

| Question | Runner |
| --- | --- |
| How good is the generated code? | [rust-codegen](../validation/suite/benchmarks/rust-codegen/) runs 21 cases against rustc |
| What does a real workspace cost? | [rust-cargo](../validation/suite/benchmarks/rust-cargo/) builds a Cargo workspace with both compilers and compares unit by unit |
| Does compile cost grow with the program? | [frontend_scaling](../validation/suite/benchmarks/frontend_scaling/) doubles generated programs |

Measure with a release build of the compiler. One with many codegen units, as a developer uses for quick builds, needs about a quarter more instructions for the same work.
