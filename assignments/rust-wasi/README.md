# Rust for WASI

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-wasi/tests/) · [Runner](../../validation/suite/rust-course/cross.py)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

The target `wasm32-wasip1` is further from x86-64 than Arm64 was. It is not Linux, a
word has 32 bits, and there are no registers, no threads and no way to unwind. A program is
a WebAssembly module that a host such as Wasmtime runs.

This lesson extends [rust-aarch64](../rust-aarch64/README.md), where you gathered in one
type what the target decides. It needs a backend and a linker for WebAssembly, such as
those of [wasm32](../../validation/suite/wasm32/README.md). No other lesson needs it, so
you can do it later or not at all.

## Try it

You need [Wasmtime](https://wasmtime.dev) and a
[WASI SDK](https://github.com/WebAssembly/wasi-sdk), which has the C library:

```sh
perl validation/suite/scripts/install_wasm_tools.pl --prefix "$PWD/wasm-tools"
export PATH="$PWD/wasm-tools/bin:$PATH" WASI_SDK_PATH="$PWD/wasm-tools/wasi-sdk"
```

Build the libraries once, then a program:

```sh
rustgm --target wasm32-wasip1 --urustc-build-sysroot
rustgm --target wasm32-wasip1 hello.rs
wasmtime hello.wasm
```

## What the target decides

| Question | Linux | WASI |
| --- | --- | --- |
| `usize`, addresses, lengths, `c_long` | 64 bits | 32 bits |
| `target_os`, `target_env`, `target_family` | `linux`, `gnu`, `unix` | `wasi`, `p1`, `wasm` |
| The panic strategy without an option | `unwind` | `abort`, and nothing else |
| Features without an option | those of every processor | `bulk-memory`, `multivalue`, `mutable-globals`, `nontrapping-fptoint`, `reference-types`, `sign-ext` |
| A function with `#[target_feature]` | is `unsafe` to call from others | any function may call it |
| The function that the C library calls | `main(argc, argv)` | `__main_void()` |
| Where `extern "C"` functions come from | another object or library | another object, or the host |
| Crate types | all | no `dylib`, no `proc-macro` |
| Files | `NAME`, `libNAME.so` | `NAME.wasm` |

A feature belongs to the module, not to a function: a host refuses the module if it
doesn't know one of its instructions. So `is_x86_feature_detected!` has no counterpart.

## Words

Look for every 8, 64 and `u64` in your frontend that means a word. A width that is 64
by coincidence is the hardest to find, because the program works on Linux:

- `usize` arithmetic wraps at 32 bits, in constants too. `0usize.wrapping_sub(1)` is
  `0xffff_ffff`. If the frontend folds constants in a `u64`, cut the result.
- A slice is two words, so it is as large as a `u64` and passes as well in one.
- The niche of `Option<&str>`, the discriminant of an `Option<usize>` and a vtable's
  entries have the size of a word.
- An `isize` offset may be negative. Extend it with its sign when an address
  needs 64 bits.
- `memcpy`, `memset` and `malloc` take a length of one word. WebAssembly checks the type
  of a function at the call, so a wrong one doesn't link or traps.
- `i64` and `f64` still have an alignment of 8, unlike on 32-bit x86.

[`words`](../../validation/suite/rust-wasi/tests/spec/words/main.rs) and
[`target`](../../validation/suite/rust-wasi/tests/spec/target/main.rs) print sizes, layouts
and results at the limits.

## Calls

`extern "C"` follows the
[basic C ABI](https://github.com/WebAssembly/tool-conventions/blob/main/BasicCABI.md):

- A record or union with one scalar in it, however nested, passes as that scalar. An array
  of one element counts as its element.
- Any other passes by address, and the caller owns the copy. An empty one is left out.
- A result follows the same rule. If it doesn't fit, the caller passes an address first,
  and the function returns nothing.
- An integer below 32 bits is an `i32` that the caller extends.
- An `i128` passes as two `i64`, and its result by address.
- The arguments of `...` are in memory at their own alignment, and the call passes the
  address. An `int` has 4 bytes there. In LowIR state each type with `argument_type`: a
  constant that an optimization puts in place of a variable would be an `i64`.

A call through a pointer traps unless the function has exactly the type of the
call. That also holds for two declarations of one function. On Linux many such mistakes stay
hidden. [`calls`](../../validation/suite/rust-wasi/tests/spec/calls/main.rs) has both directions
and calls the C library.

## The host

The host gives a module functions, each with the name of its module and its own:

```rust
#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    #[link_name = "random_get"]
    fn fill(buffer: *mut u8, length: usize) -> u16;
}
```

Two modules may use the same name, and the C library may define it too. So make the
symbol from both names, and [state the import](../../validation/suite/lowir/lowir.md) in LowIR:

```text
import @host_random_get "wasi_snapshot_preview1" "random_get"
```

[`imports`](../../validation/suite/rust-wasi/tests/spec/imports/main.rs) has all three.
A module that imports anything but the host's functions doesn't start.

The original `std` does the rest, once its `cfg`s choose the sources for WASI.
[`system`](../../validation/suite/rust-wasi/tests/spec/system/main.rs) reads and writes files in
the one folder that it may open. It also starts a thread, a process and a connection, which
all give an error of the kind `Unsupported`.

## One thread

No other thread can see the steps of an atomic operation, so load, add and store will
do. A `fetch_add` on an `AtomicU8` still wraps at 8 bits. A thread-local static is a
static. [`memory`](../../validation/suite/rust-wasi/tests/spec/memory/main.rs) has atomics, locks,
channels and thread-locals, and lets the memory grow.

## Panics

A panic calls the hook and then aborts: no destructor runs, and `catch_unwind` doesn't
return. Wasmtime exits with 134. You need no landing pads and no tables, and no second
set of libraries. [`panics`](../../validation/suite/rust-wasi/tests/spec/panics/main.rs)
prints what still happens.

## Vectors and memory

`core::arch::wasm32` is small. Most of its functions are portable `simd_*` operations, and
45 others call an LLVM intrinsic such as `llvm.wasm.swizzle`. If your LowIR has x86's
vector operations, they serve here, with a step more where the two differ:

| Intrinsic | Difference |
| --- | --- |
| `swizzle` | An index above 15 gives 0. `pshufb` looks at the top bit only. |
| `minimum`, `maximum` | A NaN wins, and -0 is less than 0. `minps` returns its second operand. |
| `q15mulr.sat.signed` | -1 times -1 is 32767. `pmulhrsw` wraps. |
| `alltrue`, `anytrue` | give an `i32`. Compare with zero first, then use `ptest`. |

A `relaxed` one may give any of a few results at the edges, so it needs no such step.
`memory.size` and `memory.grow` are the LowIR operations `memory_size` and `memory_grow`.
[`simd`](../../validation/suite/rust-wasi/tests/spec/simd/main.rs) has operands at the edges.

`f32::floor`, `ceil`, `trunc` and `round_ties_even` are single instructions. Rust's `as`
and `i32.trunc_sat_f64_s` agree on every input.

## Linking

A module has one program's code, so there are no shared objects. Link the startup file
`crt1-command.o`, your objects and archives, and `libc.a` from the SDK. Leave out what
nothing refers to, but keep `#[used]` statics and exported functions.

A `cdylib` has no `main`. Link it with `crt1-reactor.o`. The host calls `_initialize` first and
then any `#[no_mangle]` function:

```sh
wasmtime run --invoke scaled counter.wasm 5 0.5
```

## Required implementation

- **Option.** `--target wasm32-wasip1`, with `--print cfg` and `--print target-features` for it.
- **Libraries.** `--urustc-build-sysroot` makes them, for `panic=abort` only.
- **Crate types.** Leave out a `dylib` or a macro crate with rustc's warning. Refuse one that
  has no other type.
- **Assembly.** `asm!` needs the feature `asm_experimental_arch` (E0658). An empty
  template, which `black_box` has, needs to work in `core`.
- **Refusals.** [`refusals`](../../validation/suite/rust-wasi/tests/spec/refusals/main.rs)
  has one `cfg` for each mistake.
- **Cargo.** `cargo run`, `test` and `build` with `--target wasm32-wasip1` compile build
  scripts and macros for the host.

## Grading

Run `make validation FEATURES=rust-wasi`, or one program:

```sh
make -C validation/suite/rust-wasi test CASE=tests/hosted-calls.json
```

The runner looks for `wasmtime`. You can name another host as for Cargo:

```sh
export CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime run --dir=."
```

It checks that

- the nine programs of this lesson print what those of the pinned rustc print, with and
  without optimization
- a library for one target is refused for the other
- the [workspace](../../validation/suite/rust-wasi/tests/workspace/) with a build script and a
  macro runs and passes its tests under Cargo, and the host calls the functions of its module
  [`counter`](../../validation/suite/rust-wasi/tests/workspace/counter/src/lib.rs)
- the programs over `std` of all earlier lessons do in a module what they do on x86-64

[`suite.json`](../../validation/suite/rust-wasi/tests/suite.json) lists the 129 programs that
are left out: 81 use x86's own instructions, 29 unwind a panic, and the others need
threads, 64-bit words, `cfg(unix)` or ELF. Three programs print sizes and have their own output.

## Milestones

1. An empty `main` in a crate with `#![no_std]`, then `target`.
2. `words`. Then build `core`, `alloc` and `std` in this order.
3. `calls`, `imports` and `system`.
4. `memory`, `panics` and `refusals`.
5. The programs of the earlier lessons.
6. `simd`, and the workspace.

When a program traps, `wasmtime` prints the functions that were running. If an earlier
lesson's program differs, compile it with `--emit=llvm-ir` for both targets and look for
the first `i64` that should be a word.
