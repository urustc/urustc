# Build scripts

[Course guide](../rustgm.md) · [Test inputs](../../validation/suite/rust-build-scripts/tests/) · [Host-tools contract](../../validation/suite/rust-build-scripts/tests/suite.json)

> This lesson also requires host-tools. The original RustGM commands describe the required checks. See the course guide for runner availability.

Compile and run the build-time tools of a crate graph. In
[rust-crate-builds](../rust-crate-builds/README.md) the pinned host toolchain built the driver
script. Now use your compiler and the [rust-std-bootstrap standard library](../rust-std-bootstrap/README.md)
to build it. The pinned rustc supplies reference results and recorded
configuration. Your compiler builds every non-sysroot script.

## Build scripts

Plan the standard library's own graph as the pinned Cargo does. Use its
selected features. Use its build-script outputs, recorded from the pinned
toolchain as hosted configuration, instead of hand-written cfg values.

Compile every other build script with your compiler, link it and run it
under the rust-crate-builds contract. Preserve these inputs and outputs.

- the package root as its working directory
- its declared environment
- ordered directives
- a dedicated output directory

Record its compiler-version probes as configuration inputs.

Compile each library with Cargo's environment. Supply its package's `CARGO_PKG_*` values and `CARGO_MANIFEST_DIR` from the
original manifest, `CARGO_CRATE_NAME`, and its script's `rustc-env` values and
`OUT_DIR`. A fixture package without a manifest declares its folder's name and
version 0.0.0. Its script runs with the same package values.

## Check your implementation

Run `make validation FEATURES=rust-build-scripts` from the root. Start with the rust-crate-builds driver and
check that running it twice produces the same output. Next compare the
[directives](../../validation/suite/rust-build-scripts/tests/build-scripts/directives/build.rs) and generated files.
The [library](../../validation/suite/rust-build-scripts/tests/build-scripts/directives/src/lib.rs) reads its package
environment, includes generated Rust and text, and selects code using cfg.
Its [client](../../validation/suite/rust-build-scripts/tests/native/generated.rs) must print the same result as
the reference build.

Also build the original proc-macro2 and quote scripts. The procedural
macro hosts that use their output come in [rust-proc-macro-host](../rust-proc-macro-host/README.md).
Keep the script's output directory, feature settings and environment
distinct for each build. A nonzero exit or a panic must reach the driver
with its declared diagnostic.

The [suite](../../validation/suite/rust-build-scripts/tests/outcomes.json) grades six scripts, the rust-crate-builds replay
and the native client. To isolate scripts in a student checkout, run
`python3 scripts/verify_assignment.py pa36 --family scripts`. A full
grade includes both families.

Adapted from the RustGM handout under Apache-2.0. Copyright 2026 The RustGM Authors.
