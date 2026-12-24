# Std and platform bootstrap

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-std-bootstrap/tests/) · [Consumers contract](../../validation/suite/rust-std-bootstrap/tests/suite.json)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

Run `make validation FEATURES=rust-std-bootstrap` to grade the original Rust 1.98.0 `std` crate graph
in strict mode (zero bring-up records) across all 15 native consumers
(`validation/suite/rust-std-bootstrap/tests/std-consumer-outcomes.json`, covering stdout/stderr, `HashMap`,
`env::args`, filesystem I/O, stdin, exit codes, TLS/sync, paths/time, panic
hooks, float math, and threads) plus deterministic LowIR reproducibility.

Build the original Rust 1.98.0 standard library for Linux x86-64 with
aborting panics. Use [rust-core-bootstrap's core](../rust-core-bootstrap/README.md) and
[rust-alloc-bootstrap's alloc](../rust-alloc-bootstrap/README.md), plus the selected dependency graph
and build inputs from [rust-crate-builds](../rust-crate-builds/README.md).

## Required implementation

Support the original library's platform and runtime contracts, including
initialization, thread-local storage, threads and synchronization, I/O,
errors, process entry, and symbol visibility. Keep the library algorithms
in upstream Rust. Use declared native providers through the C ABI for
host services.

The selected source can require compiler-private features, target
operations, and configuration. Implement the active subset needed by this
profile. Build on [rust-core-bootstrap's target prerequisites](../rust-core-bootstrap/README.md#required-target-support-for-core)
and check reached operations against the pinned backend. Unwinding is a
follow-on assignment.

In the [command environment consumer](../../validation/suite/rust-std-bootstrap/tests/spec/std-consumers/command-env.rs),
removing a key records an explicit removal. After clearing the environment,
removing that key leaves no entry. Check both states without launching a child.

When joining the library and client, match the calling convention of each
import with its definition. Preserve parameter types, result storage and
object layout. A library can prove the size and exclusive use of a private
receiver even when the client cannot. Keep those guarantees where proved.
Their absence at the call site must not cause a signature conflict.

A program without a `#[global_allocator]` uses std's own. The entries that
`alloc` calls pass each [size and alignment](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-default-allocator/main.rs)
on to it, also when a block is zeroed or moved. An allocator that a
[library declares](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-counting-allocator/counted.rs)
serves the whole program, with std and `alloc`. A
[failed allocation](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-allocation-failure/main.rs)
is reported and aborts the process. No destructor runs.

### Thread-local statics

Each thread has its own copy of a `#[thread_local]` static. The attribute needs
the [feature `thread_local`](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-thread-local-feature-reject/main.rs),
which the library enables. The static's type needs no `Sync`. The copy ends
with the thread, so a [borrow of it](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-thread-local-borrow-reject/main.rs)
ends with the function or closure that takes it. A `static mut` and a foreign
static are reached through a raw pointer, whose borrows nothing bounds. A
constant and the [initial value of a static](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-thread-local-constant-reject/main.rs)
are the same in every thread and cannot name such a static. The attribute
belongs on [nothing but a static](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-thread-local-owner-reject/main.rs).

A thread's address of such a static is a value of the running program. Compute
it where the source uses the static: no promoted constant, table or initial
value holds it, and a future that another thread resumes
[computes it again](../../validation/suite/rust-async-lowering/tests/spec/hosted-thread-local-across-await/main.rs)
after the `.await`. [The program](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-thread-local-statics/main.rs)
uses statics of its own and of a library, whose inline and generic functions
name them too. An executable knows the distance of its statics from the
thread's pointer. The code of a library may end up in a shared object that a
running program loads, so it must ask for the address in a way that holds there.

The target has the fact `target_thread_local`, with which the library's
`thread_local!` uses these statics. A `cfg` that names it needs
[a feature of its own](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-thread-local-query-reject/main.rs),
`cfg_target_thread_local`. The library registers each value's destructor with
the thread, so [destructors](../../validation/suite/rust-std-bootstrap/tests/spec/hosted-thread-local-destructors/main.rs)
run when the thread ends, also [after a panic](../../validation/suite/rust-panic-unwinding/tests/spec/hosted-thread-local-unwind/main.rs).

## Tool surface

Build the original Rust sources and all selected target Rust dependencies
with RustGM. Link native objects through CPPGM and the declared platform
providers. Retain platform libraries, build-time inputs, and linker
configuration for replay.

## Check your implementation

Build default-feature `serde_json` and run consumers against the new
standard library. Exercise runtime initialization, thread-local state,
I/O, error propagation, and resource destruction. Repeat the build with
the same inputs and compare artifacts. Record whole-library compile time
and memory. The `alloc`-only graph in [rust-upstream-crates](../rust-upstream-crates/README.md) remains a
separate check.

Next use this library to compile [build scripts in rust-build-scripts](../rust-build-scripts/README.md).

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
