# Rust for Arm64 Linux

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-aarch64/tests/) · [Runner](../../validation/suite/rust-course/cross.py)

> The checks compile the original Rust sources. [Set them up](../rustgm.md#original-sources) first.

So far your compiler has had one target. Give it a second one,
`aarch64-unknown-linux-gnu`. Most programs need no new code for that. This lesson
is about finding every place where your frontend took x86-64 for granted.

It extends [rust-cargo-builds](../rust-cargo-builds/README.md) and needs a backend
for Arm64, such as that of [aarch64](../aarch64.md). No other lesson needs it, so
you can do it later or not at all.

## Try it

You need a linker for Arm64 and, on another computer, an emulator:

```sh
sudo apt install gcc-aarch64-linux-gnu qemu-user
```

Build the libraries once, then a program:

```sh
export TARGET=aarch64-unknown-linux-gnu
rustgm --target $TARGET --urustc-build-sysroot
rustgm --target $TARGET -Clinker=aarch64-linux-gnu-gcc hello.rs
qemu-aarch64 -L /usr/aarch64-linux-gnu ./hello
```

Start with a program that has an empty `main`, in a crate with `#![no_std]`. Then go on to
`core`, `alloc` and `std` in this order, as you did for x86-64.

## What the target decides

Search your frontend for each of these. Put the answers in one type that you
make from `--target`, and pass it along. A constant or a global variable will be wrong
in a build that has two targets, and Cargo makes such builds.

| Question | x86-64 Linux | Arm64 Linux |
| --- | --- | --- |
| `target_arch`, and which `core::arch` module exists | `x86_64` | `aarch64` |
| Features that every processor has | `sse`, `sse2`, `fxsr` | `neon` |
| Atomics without a feature | up to 64 bits | up to 128 bits |
| `c_char` | `i8` | `u8` |
| `VaList` | 24 bytes, two save areas | 32 bytes, two save areas with their ends |
| The sign of the NaN that `0.0 * f64::INFINITY` gives | set | clear |
| Conversion of a float that is out of range | needs a comparison | is what `as` requires |
| `mul_add` | needs the feature `fma`, or calls `fma` | [has an instruction](../../validation/suite/rust-aarch64/tests/spec/floats/main.rs) |
| `floor`, `ceil`, `trunc`, `round_ties_even` | need `sse4.1`, or call the C library | have instructions |

[`target`](../../validation/suite/rust-aarch64/tests/spec/target/main.rs) prints most
of them. Don't let your compiler compute a NaN's sign as the host does.

A library has code for one target. Write the target into its metadata, and
refuse a library that has another one:

```text
error[E0461]: couldn't find crate `part` with expected target triple aarch64-unknown-linux-gnu: this one is for x86_64-unknown-linux-gnu
```

A macro crate is the exception. Your compiler loads it, so it is always for the
host.

## Calls

Rust functions may call each other as you like. An `extern "C"` function follows the
[procedure call standard](https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst):

- The first eight integers and pointers are in `x0` to `x7`, the first eight floats and
  vectors in `v0` to `v7`. The two are counted separately.
- A structure of one to four members of the same floating-point or vector type has
  one vector register for each. Look through nested structures and arrays. If too
  few registers are left, all of it goes on the stack.
- Another structure of up to 16 bytes is in one or two general registers. One with
  an alignment of 16 starts at an even one.
- For a larger one the caller makes a copy and passes its address.
- A larger result is written to the address in `x8`. That register is not the
  first argument, and the function doesn't return it. In LowIR the parameter has
  `pass=indirect_result`.
- A slice, a string, an `Option<u64>` or a `u128` is a pair of registers. The frontend
  hands the backend a value of two words as one `i128`, made with shifts by 64. The
  [`aarch64` lesson](../../validation/suite/aarch64/README.md#code-quality) shows how to
  keep both words in registers. Almost every Rust function gains from it.
- Bits above a small integer are undefined. The function that reads one extends it.
  On x86-64 the caller did.
- `"efiapi"` is the same convention under another name. `"sysv64"` and `"win64"` exist
  on x86-64 only: refuse them here (E0570).

[`calls`](../../validation/suite/rust-aarch64/tests/spec/calls/main.rs) and
[`results`](../../validation/suite/rust-aarch64/tests/spec/results/main.rs) call through
pointers and between crates. If both sides are your own, a mistake can cancel itself out.
Compare the assembly with that of rustc as well.
[`variadic`](../../validation/suite/rust-aarch64/tests/spec/variadic/main.rs) passes
integers and floats to `...` until both kinds are on the stack.
[`pairs`](../../validation/suite/rust-aarch64/tests/spec/pairs/main.rs) lets the two words
of a value change places, live across calls and arrive on the stack.

## NEON

`core::arch::aarch64` has over 4,000 functions. You write none of them. Most are made of
the portable `simd_*` operations that you have from
[rust-target-features](../rust-target-features/README.md). The others call an LLVM
intrinsic:

```rust
#[link_name = "llvm.aarch64.neon.uhadd.v8i8"]
fn _vhadd_u8(a: uint8x8_t, b: uint8x8_t) -> uint8x8_t;
```

Give each of these its instruction. The types in the name choose the arrangement,
here `uhadd v0.8b, v1.8b, v2.8b`. A table works well. With the types left out of the
names, about 250 rows are enough for everything but SVE.

- Some instructions read the register that they write, as `mla`, `tbx` and `sha256h` do.
- `ld3` and `tbl` take registers with consecutive numbers.
- An operand such as a lane or a shift must be a constant. A shift to the right goes
  up to the width of an element, one to the left doesn't.
- A `poly64x1_t` or a `float16x4_t` has the register of any other vector of its size.

The programs `neon-*` call functions of each family with fixed numbers and print the
results. Some need an extension like `fp16` or `sha3`. Check it at the call, where
Rust wants `unsafe` or the feature in the caller, and tell the assembler with
`.arch_extension`.

## Assembly

| Class | Registers | `{}` | Modifiers |
| --- | --- | --- | --- |
| `reg` | `x0` to `x30` without `x19` and `x29` | `x0` | `w`, `x` |
| `vreg` | `v0` to `v31` | `v0` | `b`, `h`, `s`, `d`, `q`, `v` |
| `vreg_low16` | `v0` to `v15` | `v0` | the same |
| `preg` | `p0` to `p15`, `ffr` | clobbers only | |

`w3` and `x3` are one register, and so are `s3`, `d3` and `v3`. `x19`, `x29` and `sp` can't
be operands. `{}` is `x0` for a `u32` too. `options(att_syntax)` belongs to x86, and
the flags are those of `nzcv`.

A naked function has no `ret` of its own.
[`naked`](../../validation/suite/rust-aarch64/tests/spec/naked/main.rs) also unwinds
through one, which takes the right `.cfi` lines. In `global_asm!`, `.word` has four bytes on
Arm64 and two on x86-64.

## Libraries that a program loads

A `cdylib` contains the parts of `std` that it uses, so the code of any library can end
up in a shared object. There it can't use the address computation of a program:

- A thread-local static has no fixed distance from the thread's pointer. Its *descriptor*
  gives the distance:

  ```asm
  adrp x0, :tlsdesc:TOTAL
  ldr  x1, [x0, :tlsdesc_lo12:TOTAL]
  add  x0, x0, :tlsdesc_lo12:TOTAL
  .tlsdesccall TOTAL
  blr  x1
  mrs  x1, tpidr_el0
  add  x0, x1, x0
  ```

  The function in `x1` keeps every register but `x0` and `x30`. For a program the linker
  replaces the first five lines, and it expects just these registers.
- A symbol that the object only declares, such as `environ`, may be in another shared
  object. Load its address from the global offset table (`:got:` and `:got_lo12:`).
  Do this for programs, too: `cc` makes them position-independent, and some versions of
  GNU `ld` refuse to give them the distance to a library's data.

A later pass of yours may know that `blr` ends the life of `x2` to `x18`. That is wrong for
this one.

## Required implementation

- **Option.** `--target` takes both names. `--print cfg` and `--print target-features`
  answer for the chosen one. Without the option your compiler takes the computer
  that it runs on.
- **Libraries.** Those for `TARGET` are in `lib/rustlib/TARGET/lib`. `--urustc-build-sysroot`
  with `--target` makes them. If they are missing, say how to get them.
- **Linker.** Use the one in `-Clinker`, with the words of `-Clink-arg`.
- **Assembly.** `asm!`, `naked_asm!` and `global_asm!` follow the table above.
  [`refusals`](../../validation/suite/rust-aarch64/tests/spec/refusals/main.rs) has one
  `cfg` for each mistake, and for each convention of another target.
- **Atomics.** All widths up to 128 bits and all orderings work on every Arm64 processor. In
  a function with `lse` they may use its instructions.
- **Cargo.** `cargo run --target` compiles build scripts and macros for the host and the
  rest for the target.

## Grading

Run `make validation FEATURES=rust-aarch64`, or one program:

```sh
make -C validation/suite/rust-aarch64 test CASE=tests/hosted-calls.json
```

The runner looks for `aarch64-linux-gnu-gcc`, or for Clang with lld, and for `qemu-aarch64`.
You can name others as for Cargo:

```sh
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=my-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="my-emulator --option"
```

On an Arm64 computer it needs neither. It checks that

- the 17 programs of this lesson print what those of the pinned rustc print, with and
  without optimization
- a library for one target is refused for the other
- the [workspace](../../validation/suite/rust-aarch64/tests/workspace/) with a build script and a
  macro runs and passes its tests under Cargo, and its program
  [`loader`](../../validation/suite/rust-aarch64/tests/workspace/app/src/bin/loader.rs) loads a
  library while a thread is running
- the programs over `std` of all earlier lessons do the same on Arm64 as on x86-64

[`suite.json`](../../validation/suite/rust-aarch64/tests/suite.json) lists the 81 programs that
are left out, almost all because they use x86's own instructions.

## Milestones

1. `target` compiles, and an empty `main` runs. The libraries need most of the rest.
2. `calls`, `pairs`, `results`, `variadic` and `floats`.
3. `atomics`, `operands`, `naked` and `refusals`.
4. The programs of the earlier lessons.
5. `neon-integers`, `neon-shifts`, `neon-floats` and `neon-memory`, then the extensions.
6. The workspace.

If a program of an earlier lesson fails, first compile it with `--emit=llvm-ir` for both
targets and compare. The first difference that you can't explain is often the mistake.
