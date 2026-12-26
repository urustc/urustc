# urustc downloads

Choose a host package to run the compiler, or either source archive to build it.
The [release workflow](https://github.com/urustc/urustc/actions/workflows/release.yml)
uses the same platform names as cppgm. The seven files are named
`urustc-<tag>-<variant>.tar.gz`. This layout starts with
[v0.14.3](https://github.com/urustc/urustc/releases/tag/v0.14.3).

| Variant | Contents |
| --- | --- |
| `linux-x86_64` | Native tools and libraries for x86-64 Linux, built on Ubuntu 24.04 |
| `linux-aarch64` | Native tools and libraries for 64-bit Arm Linux, built on Ubuntu 24.04 |
| `macos-x86_64` | Native tools and libraries for Intel Macs |
| `macos-arm64` | Native tools and libraries for Apple Silicon |
| `wasm32-wasip1` | Ten WASI Preview 1 commands |
| `source` | Rust workspace, lockfile, toolchain selection, runtime, public headers and build instructions |
| `source-with-tests` | The same compiler with Rust integration tests and examples, active compliance suite, benchmarks, assignment exports and review tools |

Each download has a matching `-provenance.json` with the source commit and
archive digest. Download `SHA256SUMS` with your chosen files. From that directory
run `sha256sum -c --ignore-missing SHA256SUMS` on Linux. On macOS, compare
`shasum -a 256 <archive>` with the matching line.

## Run a native download

From the unpacked directory, try the compiler with the system C++ toolchain
installed. Hosted programs use its headers and linker. The provenance record
identifies the build host's C++ compiler.

```sh
bin/urc --version
printf 'int main() { return 0; }\n' > hello.cpp
bin/urc -O3 hello.cpp -o hello
./hello
```

`bin/cppgm` is an alias of `bin/urc`. The eight stage tools and
`install-wasm-headers` are alongside them. The LowIR C interface is in
`include/lowir_interface.h`. Link with the static `lib/liburc_c_api.a` or
the shared library (`.so` on Linux, `.dylib` on macOS). For a program next
to the `lib/` directory, pass `-Llib -lurc_c_api` and add
`'-Wl,-rpath,$ORIGIN/lib'` on Linux or `-Wl,-rpath,@loader_path/lib` on macOS.

### Compile Rust on Linux

`bin/urustc` takes the options of rustc 1.98.0 and compiles for the computer it
runs on, x86-64 or Arm64. It builds its own `core`, `alloc` and `std` from the
sources of that toolchain. Do this once, in the unpacked directory:

```sh
rustup toolchain install 1.98.0 --profile minimal --component rust-src
mkdir -p lib/rustlib/src
ln -s "$(rustc +1.98.0 --print sysroot)/lib/rustlib/src/rust" lib/rustlib/src/rust
bin/urustc --urustc-build-sysroot
```

Afterwards, `bin/urustc --edition=2024 hello.rs` builds a program.
`bin/urc` starts the same frontend for a `.rs` file or after `-x rust`. The
host's `cc` links the programs.

Each package also compiles for the other processor. Build the libraries for that
target once, and name a linker that knows it:

```sh
bin/urustc --target aarch64-unknown-linux-gnu --urustc-build-sysroot
bin/urustc --target aarch64-unknown-linux-gnu -Clinker=aarch64-linux-gnu-gcc hello.rs
```

For WebAssembly, `urustc` links the module itself. It takes the C library from a
[WASI SDK](https://github.com/WebAssembly/wasi-sdk):

```sh
export WASI_SDK_PATH=/path/to/wasi-sdk
bin/urustc --target wasm32-wasip1 --urustc-build-sysroot
bin/urustc --target wasm32-wasip1 hello.rs
wasmtime hello.wasm
```

For Cargo, add `bin` to `PATH` and run `cargo urc build`. This also
[skips the crates that an edit leaves as they were](incremental-builds.md). Or
set `RUSTC` to the absolute path of `bin/urustc` and run Cargo as usual.

The WASI package has `bin/urc.wasm`, `bin/urustc.wasm` and the same eight stage
tools as separate modules. Try `wasmtime --dir . bin/urc.wasm --emit-lowir hello.cpp -o hello.lowir`.
Provide headers under a directory the module can read. See the
[WASI guide](wasm.md) for build and browser instructions, and for
[compiling Rust](wasm.md#compile-rust).

## LowIR library and linker garbage collection

Starting with v0.17.0, the library reports ABI 8. It accepts modules created
for ABI levels 2 through 8 with their existing target restrictions. Clients
that check for exactly 7 need to update that check and their library pin
together.

ABI 8 adds `CPPGM_ELEMENT_F16`, the aggregate element of a 16-bit
floating-point value for AArch64. An object of two bytes, or a record of up to
four, with this element crosses a call in vector registers. An older library
rejects the element. The unary operations `CPPGM_UNARY_FLOOR`, `CPPGM_UNARY_CEIL`,
`CPPGM_UNARY_TRUNCATE` and `CPPGM_UNARY_NEAREST` round an `f32` or `f64` to a whole number,
on AArch64 and WebAssembly only.

ABI 7 came with v0.16.0. It adds fused multiply-add for x86-64: the vector operations
`CPPGM_VECTOR_FMADDPS` and `CPPGM_VECTOR_FMADDPD`, and the scalar operation that
AArch64 already had. Test the processor for FMA3 before the program reaches
one. An older library rejects these instructions, so a client that uses them
checks that `cppgm_lowir_abi_version` returns at least 7.

ABI 6 came with v0.15.0. The original `cppgm_lowir_compile` call still works on
every target. For Linux x86-64 and AArch64, use the new entry point in `lowir_interface.h`
to give the linker separate input sections for functions and globals.

```c
uint32_t flags = CPPGM_COMPILE_FUNCTION_SECTIONS | CPPGM_COMPILE_DATA_SECTIONS;
int ok = cppgm_lowir_compile_with_flags(module, 3, CPPGM_CODE_PIC, flags);
```

Check `ok` before reading the object bytes. On failure, read
`cppgm_lowir_error(module)` and destroy the module. Each flag works on its
own. Passing zero is equivalent to the original call. Unknown bits and
nonzero flags on macOS or Wasm targets are errors. AArch64 already emits
ordinary globals separately.

Link the resulting object with `cc main.o generated.o -Wl,--gc-sections -o app`.
The linker follows references from live code and data. Explicitly grouped
definitions, aliases and COMDAT groups can still share a lifetime. Use a
linker root such as `-Wl,-u,entry_name` for an entry reached only by name.
Section splitting does not skip optimization or code generation.

Starting with v0.15.5, Linux x86-64 object builds with function sections
also associate each ordinary function's exception table with its code.
GNU ld and LLD can discard those tables with unused functions. Extra
section headers can increase the size of intermediate objects. COMDAT
groups retain their existing ownership rules.

## Build from either source archive

Each archive extracts into `urustc-<tag>/`. Use separate directories when
comparing them. Install the Rust toolchain specified in `rust-toolchain.toml`
along with Make and a C++ compiler (`g++` on Linux or `clang++` on macOS) first.
The workspace builds without fetching crates or initializing a submodule.

```sh
cargo build --release --locked --workspace --offline
make library
target/release/urc --version
```

Use `-Icrates/c-api/include` to compile a C client from a source checkout.

With `source-with-tests`, try the following on Linux with Python 3.12, Make
and Perl installed. The [validation guide](validation.md) covers extra
dependencies for the full suite. Historical comparisons use the Git history
of a full clone. The active suite runs directly from the unpacked sources.

```sh
cargo test --locked --workspace --offline
make validation BIN_DIR=target/release FEATURES="preprocessing-tokens cpp-syntax"
python3 tools/export_assignment.py utf8-decode student
```

## Rehearse and publish

From a checkout, use `gh workflow run release.yml --ref main` to rehearse a
release. Manual runs and pull requests leave the verified downloads in the
`verified-downloads` Actions artifact. They cannot publish a release.

The workflow checks both source archives against the tracked files. Each
native runner builds the source-only archive, tests the extracted commands,
links and runs a generated program, and exercises the static and shared
libraries. On both Linux runners the extracted `urustc` also builds its
libraries and programs that use them. Linux x86-64 also runs a subset of the
packaged suite and exports a lesson outside Git. The WASI job checks every module's format and runs the
compilers and the tokenizer in Wasmtime. Assembly checks all seven provenance
records against one commit and writes the checksums. It then runs
`tools/check_wasm_rust.py` on the x86-64 Linux and WASI downloads, whose Rust
compilers must write the same files.

For a development release, update the workspace version in `Cargo.toml` and
refresh `Cargo.lock`. Rehearse that commit, then push its matching `vX.Y.Z`
tag. Only a matching tag push enables publication. The workflow uploads all
assets to a draft, then publishes it as a GitHub prerelease. It leaves the
latest stable release unchanged.
