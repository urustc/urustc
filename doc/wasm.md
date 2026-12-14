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

The WASI build uses eight codegen units, optimization level 2 and a 16 MiB
linear-memory stack. Its startup code, C library, compiler builtins and
binary128 conversion routines come from the same SDK. These options are
local to this build. It needs no PGO data.

## Verify the compiler

Use Python 3.11 or newer and Wasmtime (tested with 50.0.1). Verify the
official [cppgm v0.13.9 release](https://github.com/vishvananda/cppgm/releases/tag/v0.13.9)
WASI archive against SHA256SUMS and extract it. Pass the directory
containing `manifest.json`, `bundle.bin` and `unpack_wasi_inputs.py`.
The check runs the release's extractor, so use a trusted release.
It creates a temporary directory under the working directory by default.
Select a disk-backed location with `--work-dir` if needed.

```sh
python3 tools/verify_wasm.py "$compiler" /path/to/cppgm-v0.13.9-wasm32-wasip1 --jobs 4
```

Wasmtime compiles the Rust command once. The script runs it on all 547
sources from the bundle and checks each object against the release's
provenance. It links those objects in manifest order and compares the
result with the published C++ compiler. The v0.13.9 result was
`344b1149919a753a8f3267eca42ce1ef14ee1cf03bb44fab0ede74330a9dff4f`.

## Browser integration

From the incpption checkout, run
`python3 tools/build.py --inspector-urc /absolute/path/to/urc.wasm --output build/local-rust`.
The opt-in build uses the Rust module for the inspector. Project builds
and the release self-build still use cppgm. Serve this directory locally
with the isolation headers described in that repository.

The Rust command uses a fresh Wasm instance per invocation. It has no
stack snapshot and restore exports. The site's worker can reuse the
compiled module and mounted input files across commands.
