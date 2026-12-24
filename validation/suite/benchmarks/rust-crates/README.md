# Compiling well-known crates

[run.py](run.py) compiles 20 crates with urustc and with rustc 1.98.0. They are the
"Primary" compile-time benchmarks of [rustc-perf](https://github.com/rust-lang/rustc-perf),
with which the Rust project measures its own compiler. The
[benchmark queue](../../../../.github/workflows/benchmark-queue.yml) runs it as the suite
`rust-crates`.

```sh
rustup component add rust-src
cargo build --release --locked --workspace --bins
python3 tools/rust_benchmarks.py crates --compiler target/release/urustc \
  --output target/rust-crates --jobs 4
python3 tools/rust_benchmarks.py report target/rust-crates
```

With a compiler that has its libraries, `run.py` measures single crates:

```sh
python3 run.py bin/urustc RUSTC --cache /tmp/rustc-perf --crate syn-2.0.101 --level 3
```

Name the rustc of the toolchain itself, as `rustup which rustc` gives it. The network is
needed until `--cache` has the sources, about 1.5 GB.

## What is measured

1. **The cold build.** Each compiler builds the crate with all its dependencies, in
   Cargo's release profile with one codegen unit, no debug information and the crate's
   options from rustc-perf. Several compilations run at once.
2. **The crate itself.** Then the compilers take turns at compiling the crate alone
   (ABBA), one process at a time. As in rustc-perf, a crate that it marks for a single
   run gets one compilation by each compiler.

The speed is the geometric mean of rustc's CPU time divided by urustc's for the crates
themselves, so each counts once whatever its size. The dependencies have a table of their
own. Their costs come from the parallel build, so they vary more. Build scripts and
procedural macros are built at `-O0`, as Cargo does, and are part of the dependencies.

A crate that urustc cannot build stays in the suite. The report lists it with the first
errors, the speed leaves it out, and the badge shows the number of such crates in place
of the speed. A compilation that rustc refuses as well is not listed, because build
scripts try features in that way. Repeated compilations by urustc must give the same
files.

Without hardware counters, as on hosted runners, the report has CPU seconds. Otherwise it
also has user-mode instructions, which hardly vary on a busy machine.

## Sources and licenses

Nothing of these crates is in this repository. [rustc-perf.json](../rustc-perf.json) pins
the commit of rustc-perf. Git verifies the commit, and Cargo the checksum of every
dependency in the lock file that rustc-perf has for each crate.

rustc-perf itself is under the MIT license. Each crate that it copies keeps its own,
recorded in rustc-perf's `collector/compile-benchmarks/REUSE.toml` and in our pin:

| License | Crates |
| --- | --- |
| MIT OR Apache-2.0 | clap_derive, diesel, html5ever, libc, regex-automata, serde, serde_derive, stm32f4, syn, typenum, unicode-normalization |
| MIT | helloworld, hyper, image, tokio |
| MIT OR Unlicense | ripgrep |
| Apache-2.0 | nalgebra |
| Apache-2.0 WITH LLVM-exception | cranelift-codegen |
| MPL-2.0 | bitmaps |
| EUPL-1.2 | eza |

The one Primary benchmark left out is `cargo-0.101.0`. It compiles OpenSSL from its C
sources for each compiler and level, and needs as much time as the other crates together.
eza compiles libgit2 from C where the system does not have it. That is part of its elapsed
seconds and of no compiler's cost.
