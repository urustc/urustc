# Compiling and running programs of well-known crates

[run.py](run.py) builds 12 programs with urustc and with rustc 1.98.0 and compares what
compiling them costs and the speed of the generated code. They are the runtime benchmarks of
[rustc-perf](https://github.com/rust-lang/rustc-perf). The
[benchmark queue](../../../../.github/workflows/benchmark-queue.yml) runs it as the suite
`rust-runtime`.

```sh
rustup component add rust-src
cargo build --release --locked --workspace --bins
python3 tools/rust_benchmarks.py runtime --compiler target/release/urustc \
  --output target/rust-runtime --jobs 4
python3 tools/rust_benchmarks.py report target/rust-runtime
```

With a compiler that has its libraries, `run.py` measures single programs, also at other
levels:

```sh
python3 run.py bin/urustc RUSTC --cache /tmp/rustc-perf --program text-search --level 0
```

## On Arm64

The suite `rust-arm` runs the same programs on Linux Arm64. An x86-64 machine builds them
with both compilers for `aarch64-unknown-linux-gnu` and keeps the executables with their
hashes. A native Arm runner then runs exactly those files. It has no compiler, so the
report gives what compiling costs on the first machine and the speed on the second one.

```sh
sudo apt-get install gcc-aarch64-linux-gnu libc6-dev-arm64-cross
rustup target add aarch64-unknown-linux-gnu
python3 tools/rust_benchmarks.py arm --compiler target/release/urustc \
  --output target/rust-arm --jobs 4
# On the Arm machine, with this repository and the folder target/rust-arm:
python3 tools/rust_benchmarks.py time target/rust-arm
python3 tools/rust_benchmarks.py report target/rust-arm
```

Without an Arm machine, an emulator shows whether the programs give the right answers. Its
times say nothing about a processor:

```sh
python3 tools/rust_benchmarks.py time target/rust-arm --iterations 1 \
  --runner 'qemu-aarch64 -L /usr/aarch64-linux-gnu'
```

The job fails if one of the programs does. Its report is in the summary of the job and in
the artifact `rust-arm64-timings`. Like the other native Arm results it has no badge.

## On WASI

The suite `rust-wasm` builds the programs for `wasm32-wasip1` and runs them in Wasmtime on
the same machine. The C library comes from a WASI SDK. The
[test tools](../../scripts/install_wasm_tools.pl) have one:

```sh
perl validation/suite/scripts/install_wasm_tools.pl --prefix target/wasm-tools
export PATH="$PWD/target/wasm-tools/bin:$PATH" WASI_SDK_PATH="$PWD/target/wasm-tools/wasi-sdk"
rustup target add wasm32-wasip1
python3 tools/rust_benchmarks.py wasm --compiler target/release/urustc \
  --output target/rust-wasm --jobs 4
```

A module sees neither a CPU clock nor a counter of instructions. It reports the time that
passes, so nothing else may run on the machine. The host compiles a module before the
module's clock starts. How fast the code is depends on that second compiler too: it undoes
some of the differences between two modules and adds others.

## The programs

| Program | Work |
| --- | --- |
| `arc-rc` | Creating, cloning, reading and dropping `Rc` and `Arc` |
| `bufreader` | Compressing 64 MB with snap and reading them back through `BufReader` |
| `compression` | Compressing and decompressing text with brotli |
| `css` | Parsing a style sheet with lightningcss |
| `fmt` | Formatting numbers, text and derived `Debug` |
| `hashmap` | Inserting, finding and removing integers in hashbrown's map |
| `nbody` | Forces between 5,000 bodies, in `f64` |
| `nes` | Emulating a game console that solves a puzzle |
| `parsing` | Parsing JSON with nom |
| `raytracer` | Rendering spheres, in `f32` |
| `svg` | Parsing and rendering a large map with resvg |
| `text-search` | Regular expressions over a novel, with regex |

The programs are built unchanged, in Cargo's release profile with one codegen unit and
the versions of rustc-perf's lock files. Only its library `benchlib` is replaced, by the
[one of this folder](benchlib/src/lib.rs) with the same interface. The original needs a
logger, a command line parser and a serializer, which are not what this suite measures,
and counts events that hosted runners do not allow.

Both compilers build `std` and the dependencies as well, so the result includes them. Each
has its own build of the standard library, and both allocate with the C library.

## Reading a result

Each process prepares its input, runs every benchmark once to fill the caches, and then
measures five more runs of the benchmark alone. The processes of the two compilers
alternate, two for each. The report gives the median CPU time, and the user-mode
instructions where the system allows a counter. A ratio above 1 means that urustc's
program costs more.

The speed is the geometric mean over the programs. A program with several benchmarks
counts once, with the geometric mean of its own. `arc-rc` has 16, and some of them are
loops of a few instructions, such as `rc_deref`, which show single instructions and little
about a program.

Where a benchmark returns text, bytes or a number, both programs must return the same.
A program that urustc does not build, that fails or that returns something else stays in
the suite. The report lists it with the reason, the speed leaves it out, and the badge
shows the number of such programs in place of the speed.

The programs do not run at `-O0` in the hosted suite: compression alone would take more
time than all programs do at `-O3`. The suite [rust-codegen](../rust-codegen/README.md)
measures small programs at that level.

## The cost of compiling

Each compiler builds each program once at `-O0` and once at `-O3`, with all its
dependencies in parallel. The cost is the CPU time of the compiler and of the linker that
it starts, over the units that both compiled. The report names a unit that only one of
them compiled. Cargo, the running build scripts and the standard library do not count.
The speed is again the geometric mean over the programs.

One build is one sample. The suite [rust-crates](../rust-crates/README.md) repeats the
compilation of single crates and is the better judge of small changes. A program that
compiles and then fails counts here, and as a failure at run time only.

## Sources and licenses

Nothing of these programs is in this repository. [rustc-perf.json](../rustc-perf.json)
pins the commit of rustc-perf, which is under the MIT license, "The Rust Project
Developers". Cargo verifies the checksum of every crate, and the run ends if Cargo would
use one that rustc-perf's lock file does not name. The game that `nes` emulates is under
a BSD license.
