# urustc

This workspace builds a C and C++ compiler in Rust. It targets native x86-64, AArch64 and WebAssembly. The C and C++ behavior and course tests track cppgm v0.13.9. The Rust language frontend currently exposes only the shared target and program types.

## Build and run

Use Rust 1.98.0 with rustfmt and Clippy. The [toolchain file](rust-toolchain.toml) selects them through rustup. The build probes a host C++ compiler for the system headers and linker configuration. The tested Linux setup uses `g++`. Set `CPPGM_BUILD_HOST_CXX` to select the host compiler and `CPPGM_STDLIB_FLAGS` for its standard library options.

```sh
cargo build --locked --workspace --release
printf 'int twice(int i) { return i + i; }\n' > /tmp/twice.cpp
target/release/urc --emit-lowir -O0 /tmp/twice.cpp -o /tmp/twice.lowir
target/release/urc -c /tmp/twice.cpp -o /tmp/twice.o
```

`urc`, `urustc` and `cppgm` enter the same compiler. The course tools are `pptoken`, `posttoken`, `ppexpr`, `preproc`, `abimangle`, `lowir`, `lowiropt` and `lowir2native`. Cargo writes these binaries under `$CARGO_TARGET_DIR/release` when that variable is set.

The [Broadwell experiments](doc/build-options.md) use ThinLTO and CPU-specific settings. They produce non-PIE executables for compatible x86-64 Linux hosts. The ordered benchmark build met the performance budget.

To run the compiler itself in a browser or Wasmtime, see [Build the WASI command](doc/wasm.md).

## Find an implementation

| Packages under [crates](crates/) | Responsibility |
| --- | --- |
| [memory](crates/memory/) and [host](crates/host/) | Independent libraries for allocation, ownership and lifetime primitives, and for operating system and host ABI calls |
| [common](crates/common/) and [runtime](crates/runtime/) | Shared compiler primitives, target definitions and runtime headers |
| [asm](crates/asm/), [lowir](crates/lowir/) and [lowir-opt](crates/lowir-opt/) | Assembly, the intermediate representation, its readers, builders, verifier and optimization passes |
| [frontend-cpp](crates/frontend-cpp/) and [frontend-rust](crates/frontend-rust/) | C and C++ lexing, preprocessing, parsing, semantic analysis and lowering, plus the reserved Rust interface |
| [codegen-native](crates/codegen-native/), [codegen-wasm](crates/codegen-wasm/) and [backend](crates/backend/) | Machine code generation, object writing and target selection |
| [driver](crates/driver/) and [c-api](crates/c-api/) | Command-line tools, compiler orchestration, process entry and the LowIR C interface |

Every package uses the `urc-` prefix. For example, `cargo test -p urc-memory` runs the memory tests. The [source index](notes/source-paths.tsv) maps a file in the original translation to its starting point here. Related operations often live in adjacent submodules. Some private module identifiers retain their earlier names to keep symbol order comparable.

Only `urc-memory`, `urc-host` and `urc-c-api` can contain unsafe code. The first two are leaves. The C entry points sit above the driver. [Boundary checks](tools/boundaries.py) verify dependencies and lint inheritance. The [safety audit](tools/safety.py) checks each unsafe construct against [its recorded review](notes/unsafe.json).

## Check changes

Use Python 3.12 or later for the audit tools. Run the commands from the workspace root.

```sh
python3 -m venv /tmp/urc-audit
. /tmp/urc-audit/bin/activate
python -m pip install -r tools/requirements.txt
make quality PYTHON=python
python -m unittest discover -s tools
cargo test --workspace --locked
cargo test --workspace --locked --release
```

`make fmt` formats the Rust sources. `make review FILES="crates/lowir/src/lowir_model.rs"` checks formatting and size on a selection. `make duplicates` reports possible shared implementations. See [change review](doc/change-review.md) for the size limits, consolidation decisions and validation sequence.

## Course

The [student distribution](course/) retains its starter project and reference wrappers. `make course-test` copies it into a temporary directory, connects the built Rust tools and runs PA1–4. Select other assignments or reuse an existing build with the following command.

```sh
make course-test PA="1 2 3 4 16 38" BIN_DIR="$PWD/target/release"
```

PA35 bootstrap and PA36 measurements use the separate compiler validation harness. The distribution includes 175 clean-room test changes. Its resulting Git tree is `d7287485d7da32649621cbf82a63c52c1f830c11`.

See [LICENSE](LICENSE) and [NOTICE](NOTICE) for licensing and attribution.
