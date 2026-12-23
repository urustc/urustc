# Rust maintainer cases

The [reduction manifest](reductions/manifest.json) records 120 checks with input hashes, configuration and expected status. It reuses 14 fixtures from the named course directories. The [original notes](reductions/ORIGIN.md) describe their RustGM drivers and the extra environment and native cases. The [backend inputs](backend/) cover LowIR, interoperation, assembly, exceptions and the library interface.

These are maintainer inputs outside the 46 student groups. The [course audit](../../../../tools/rust_course.py) verifies reduction sources. The historical drivers stay in RustGM.

The [language rules](language/run.py) are 467 small programs over the installed libraries, most of one line, for rules that real crates depend on and the lessons do not single out. They cover what is accepted, where errors and lints are reported, and programs of several crates. `--oracle` checks the inputs themselves with rustc 1.98.0. The [random programs](random/run.py) compare the compiler with rustc on generated moves, borrows, lifetimes, destructors and aggregates. Run them after a change to the checks, to drop planning or to lowering. Each takes about 15 seconds on 40 cores.

```sh
python3 validation/suite/rust-course/maintainer/language/run.py target/release/urustc
python3 validation/suite/rust-course/maintainer/random/run.py target/release/urustc --count 200
python3 validation/suite/rust-course/maintainer/random/run.py target/release/urustc loans ownership --first 5000 --count 5000
```

A fault found here gets a reduced test in the lesson that teaches the rule. Add a line here only for a neighbor that the lesson need not show.

The [placement audit](../../../../tools/rust_placement.py) checks that no test uses what a later lesson teaches. It proves this from the declared features, the crates and the reference output of a case. Constructs that it only finds in a source are for review. Run it after adding a test, and give the reason in [placement.json](placement.json) if a reported test belongs where it is.

```sh
python3 tools/rust_placement.py --hosted
```

The [round-trip check](round_trip.py) compiles every accepted course program from its public LowIR and compares the objects with those of the direct backend. The [integration notes](../../../../doc/rust-integration.md#rust-lowir-round-trip) states the contract.
