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
| `wasm32-wasip1` | Nine WASI Preview 1 commands |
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

`bin/urustc` and `bin/cppgm` are aliases of `bin/urc`. The eight stage tools
and `install-wasm-headers` are alongside them. The LowIR C interface is in
`include/lowir_interface.h`. Link with the static `lib/liburc_c_api.a` or
the shared library (`.so` on Linux, `.dylib` on macOS). For a program next
to the `lib/` directory, pass `-Llib -lurc_c_api` and add
`'-Wl,-rpath,$ORIGIN/lib'` on Linux or `-Wl,-rpath,@loader_path/lib` on macOS.

The WASI package has `bin/urc.wasm` and the same eight stage tools as separate
modules. Try `wasmtime --dir . bin/urc.wasm --emit-lowir hello.cpp -o hello.lowir`.
Provide headers under a directory the module can read. See the
[WASI guide](wasm.md) for build and browser instructions.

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
libraries. Linux also runs a subset of the packaged suite and exports a
lesson outside Git. The WASI job checks every module's format and runs the
compiler and tokenizer in Wasmtime. Assembly checks all seven provenance
records against one commit and writes the checksums.

For a development release, update the workspace version in `Cargo.toml` and
refresh `Cargo.lock`. Rehearse that commit, then push its matching `vX.Y.Z`
tag. Only a matching tag push enables publication. The workflow uploads all
assets to a draft, then publishes it as a GitHub prerelease. It leaves the
latest stable release unchanged while the Rust frontend and self-compilation
are in development.
