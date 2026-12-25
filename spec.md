# urustc compiler specification

Compile time is a design constraint. Preserve the language, diagnostics, ABI
and object contracts at every optimization level. The [feature map](assignments/feature-map.md)
and [Rust course](assignments/rustgm.md) define the supported behavior.

## One typed path to the object

- urustc implements each language from source through object emission. Use
  upstream library and crate sources unchanged. External compilers can seed
  builds and check results. Never delegate a compilation phase or special-case
  a workload, filename or library implementation. Recognize builtins through
  their language or ABI contract.
- Select the target and language context up front. Keep source bytes, compact
  spans, expansion origins and hygiene. Intern names on input. Parse once and
  reuse parsed templates and fragments. Bound speculative lookahead.
- Record resolutions, adjustments, effects, layout and ABI choices where
  decided. Later phases read these facts or request deferred work from the
  owner. Never recover a missing fact by searching names or reparsing a listing.
- Both frontends build the shared typed LowIR directly in memory. Tools expose
  views of the same phases. Keep text and the C ABI at external boundaries.
  Every backend input must survive [LowIR replay](doc/rust-integration.md#rust-lowir-round-trip)
  with byte-identical objects at the same settings. Encode machine instructions
  directly. Preserve language-specific overflow, aliasing and cleanup semantics.

## Do the required work once

- Compare types and entities by canonical ID. Keep rendered names out of
  semantic keys. Key queries by every input that changes the answer,
  including target, owner, substitutions, binders and assumptions. Keep output
  order independent of hash iteration, scheduling and cache hits.
- Demand only the facts needed. Reuse completed answers. Distinguish pending,
  cyclic and failed queries. Cache negative answers only when their dependencies
  are settled. Wake affected dependents through indexed, deduplicated worklists.
  Exhausting a budget never proves a fact.
- For Rust, prove initialization, ownership, regions and loans once per generic
  body under its bounds. Resolve concrete dispatch, constants and drops per
  instance. Preserve obligations through normalization. Emit each required
  instance, shim and ABI entry once.
- Check external input and validate tables when publishing them. Trust sealed
  results on ordinary reads. Put repeated validation in explicit audit modes.
  Probe in place and roll back the whole trial on failure.

## Bound time and storage

- Index candidates by scope and name. Filter cheaply before costly proofs.
  Keep work proportional to input, demanded facts, dependency edges and
  emitted IR. Bound fixed points and explain wider costs with scaling tests.
- Share immutable data. Avoid per-node heap allocation and whole-tree copies.
  Reuse scratch and release it at its owner's boundary. Keep rewritable IR
  local to a function. Give optional passes a cheap exit and an explicit
  budget. Keep `-O0` cheap.
- Count visits, retries and allocations where cost can grow. Observe existing
  work without changing it. Render diagnostics only when needed.

## Landing changes

Land one independently testable fix or improvement with its regression case.
Compare the complete change against its integration base. **User-mode
instruction counts may increase by at most 0.5% on each frozen compile
workload at each tested optimization level.**
Run both languages for shared changes. Follow the [review and measurement
procedure](doc/change-review.md#landing-a-change) for controls, exceptions
and evidence.
