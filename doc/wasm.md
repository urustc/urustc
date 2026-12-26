# Build the WASI command

The compiler runs as a single-threaded WASI Preview 1 command. It exports
`memory` and `_start` and imports only `wasi_snapshot_preview1`. The host
that runs the compiler and the target selected by the C++ command line
are independent. The browser inspector can emit Wasm and x86-64 objects.

Use the pinned Rust toolchain, a host C++ compiler and WASI SDK 34. Set
`WASI_SDK_PATH` to the SDK root.

```sh
rustup target add wasm32-wasip1
WASI_SDK_PATH=/path/to/wasi-sdk make wasm
compiler="${CARGO_TARGET_DIR:-target}/wasm32-wasip1/release/urc.wasm"
```

To build all ten [release commands](releases.md), run
`WASI_SDK_PATH=/path/to/wasi-sdk sh tools/wasm.sh --all-tools`.
`urustc.wasm` and the eight stage tools appear beside `urc.wasm`. The script
also takes the names of the commands to build, as in `sh tools/wasm.sh urustc`.

The WASI build uses eight codegen units, optimization level 2 and a 16 MiB
linear-memory stack, or 64 MiB for `urustc`. Its startup code, C library, compiler builtins and
binary128 conversion routines come from the same SDK. These options are
local to this build. It needs no PGO data.

## Compile Rust

This part is about the compiler as a module. For Rust programs as modules, see
[Compile Rust on Linux](releases.md#compile-rust-on-linux).

`urustc.wasm` takes the options of the native `urustc`, compiles for x86-64
Linux by default and writes the same files. Its sysroot is the working folder, unless
`--sysroot` names another. Build the standard library there once. The Rust
sources need a `--dir` option of their own, because Wasmtime does not follow a
symbolic link out of a folder that it was given. The folders above that name have
to exist:

```sh
mkdir -p lib/rustlib/src
sources="$(rustc +1.98.0 --print sysroot)/lib/rustlib/src/rust"
wasmtime --dir . --dir "$sources::lib/rustlib/src/rust" urustc.wasm --urustc-build-sysroot
wasmtime --dir . urustc.wasm --edition=2024 --crate-type=lib -O example.rs
```

The first command compiles one library after the other. Libraries that a native
`urustc` installed serve as well.

It links modules without another program, so it compiles programs for WASI from
start to end. It takes the C library from a WASI SDK, in a folder of its own:

```sh
wasmtime --dir . --dir "$sources::lib/rustlib/src/rust" urustc.wasm --target wasm32-wasip1 --urustc-build-sysroot
wasmtime --dir . --dir "$WASI_SDK_PATH::/sdk" --env WASI_SDK_PATH=/sdk \
  urustc.wasm --target wasm32-wasip1 --edition=2024 -O hello.rs
wasmtime hello.wasm
```

A WASI command cannot start other programs. `urustc.wasm` therefore refuses to
link a program, a `cdylib` or a `proc-macro` crate for Linux, and to expand a procedural
macro. `--emit=metadata` and `--emit=llvm-ir` work for those crate types too. A
module has at most 4 GB of memory, so a crate with more initialized data is refused.

Wasmtime limits the call stack to 512 KiB by default. That serves ordinary crates
and the standard library. An expression with thousands of operators, or a constant
function that calls itself hundreds of times, needs more, for example
`-W max-wasm-stack=16777216`.

`python3 tools/check_wasm_rust.py native/bin wasm/bin` compares the modules with native
commands of the same revision. Both `urustc` commands build the standard library for
x86-64 Linux and for WASI, and at `-O0` and `-O3` programs of every Rust lesson that has
hosted ones. Those of `rust-wasi` they link into modules. The `urc`
commands compile sizes that need more than 32 bits. The release workflow runs it on
the finished downloads.

## Compare with the frozen cppgm compiler

This separate [compatibility job](../.github/workflows/compatibility.yml) uses the [historical baseline](../validation/baseline.json). Use Python 3.11 or newer and Wasmtime (tested with 50.0.1). Verify the
official [cppgm v0.13.11 release](https://github.com/vishvananda/cppgm/releases/tag/v0.13.11)
WASI archive against SHA256SUMS and extract it. Pass the directory
containing `manifest.json`, `bundle.bin` and `unpack_wasi_inputs.py`.
The check runs the release's extractor, so use a trusted release.
It creates a temporary directory under the working directory by default.
Select a disk-backed location with `--work-dir` if needed.

```sh
python3 tools/verify_wasm.py "$compiler" /path/to/cppgm-v0.13.11-wasm32-wasip1 --jobs 4
```

Wasmtime runs the Rust compiler with the archived flags on all 547 sources and links the objects in manifest order. The script then clears the outputs and runs the newly linked C++ compiler on the same inputs. Each rebuilt object must match its archived SHA-256 digest, and the linked module must match the published C++ compiler. The v0.13.11 module digest is `aa850c7e7391f6e4679527bd9765aaf4a4e928682804def100d9a6a870dc848b`.

## Browser integration

From the incpption checkout, run
`python3 tools/build.py --inspector-urc /absolute/path/to/urc.wasm --output build/local-rust`.
The opt-in build uses the Rust module for the inspector. Project builds
and the release self-build still use cppgm. Serve this directory locally
with the isolation headers described in that repository.

The Rust command uses a fresh Wasm instance per invocation. It has no
stack snapshot and restore exports. The site's worker can reuse the
compiled module and mounted input files across commands.

## Browser measurements on 2026-12-14

The [follow-up profile](wasm-profile.md) compares native and browser
semantic analysis, instance reuse, optimization levels and ThinLTO.

All three Wasm modules ran in Chromium 153.0.8010.12 on the same Linux
host. The C++ source was cppgm v0.13.9 at revision
`245df713a29076ad7ba397ffae6caf81dfccc1e5`. The shipped module was built
by cppgm, and rebuilding it with itself produced the same bytes.
The LLVM comparison used the reference project's
`wasm_selfbuild_benchmarks.py` Clang producer profile with WASI SDK 34
and Clang 23.1.0. Both C++ builds use `-O3`. Rust used the settings above
at `ea5daccb`. Gzip sizes use level 6 and a zero timestamp for each file.

| Module | Bytes | Gzip bytes | Rebuild 1 | Rebuild 2 | Rebuild 3 | Median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| cppgm built by cppgm | 17,821,006 | 5,855,782 | 79.08 s | 57.75 s | 60.35 s | 60.35 s |
| cppgm built by Clang | 14,696,110 | 4,242,398 | 63.14 s | 56.28 s | 59.65 s | 59.65 s |
| urc | 13,279,841 | 4,214,272 | 73.94 s | 61.53 s | 64.65 s | 64.65 s |

Each run launched the three builds together, with six compile workers
per compiler. Wall time includes object verification and linking after
initialization. Each produced 547 matching objects and the exact released
cppgm Wasm module. Relative to each C++ build's median wall time, Rust
took 7.1% longer than the shipped build and 8.4% longer than the LLVM
build. LLVM finished first in all three runs. Rust finished ahead of the
shipped compiler once. Shared CPU and memory traffic limit precision.

### Individual commands

For each of three passes the browser ran one worker per compiler, one
command at a time. Each case had one warm-up and 12 measured rounds per
compiler, rotating the order through all six permutations. These are
pooled medians in milliseconds across 36 samples per cell. All output
bytes matched. The workers used the site's normal process reuse rules.
Several runs overlapped with other validation jobs.

| Workload | Self-built cppgm | Clang-built cppgm | urc |
| --- | ---: | ---: | ---: |
| UTF-8 object, O3 | 163.3 | 156.6 | 184.7 |
| x86-64 floating-point object, O2 | 43.1 | 53.3 | 51.7 |
| Parser LowIR, O0 | 365.0 | 353.2 | 410.6 |
| Parser object, O0 | 415.1 | 384.6 | 463.8 |
| Parser LowIR, O3 | 673.2 | 654.7 | 751.7 |
| Parser object, O3 | 662.5 | 643.1 | 756.1 |

The geometric mean of the six Rust time ratios was 1.138 against either
C++ build. The earlier two-compiler result of 1.093 used ten timed rounds
and is separate from the three-way runs. See
`tests/compare_wasm_compilers.mjs` in the incpption checkout to repeat
either the individual commands or the full builds.
