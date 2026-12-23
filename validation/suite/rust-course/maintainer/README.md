# Rust maintainer cases

The [reduction manifest](reductions/manifest.json) records 120 checks with input hashes, configuration and expected status. It reuses 14 fixtures from the named course directories. The [original notes](reductions/ORIGIN.md) describe their RustGM drivers and the extra environment and native cases. The [backend inputs](backend/) cover LowIR, interoperation, assembly, exceptions and the library interface.

These are maintainer inputs outside the 46 student groups. The [course audit](../../../../tools/rust_course.py) verifies reduction sources. Move behavioral tests to their owning passes during frontend integration. The historical drivers stay in RustGM.

The [round-trip check](round_trip.py) compiles every accepted course program from its public LowIR and compares the objects with those of the direct backend. The [integration plan](../../../../doc/rust-integration.md#required-rust-lowir-round-trip) states the contract.
