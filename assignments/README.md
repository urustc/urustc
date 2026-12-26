# Rebuilding compiler components

A student should be able to start with a compiling scaffold, implement one part of the compiler from its contract and compliance tests, and use the result in the real compiler. The same task should work for someone who has never completed a previous assignment.

The [UTF-8 decoder](utf8-decode/) and [Rust lexer](rust-tokens/) have standalone exports. The [AArch64 backend](aarch64.md) is the first larger design.

The [feature map](feature-map.md) connects the active test groups to their course material. The [Rust course](rustgm.md) contains 49 handouts with named test groups and an ordered export. The [integration notes](../doc/rust-integration.md) cover the v1opus compiler, benchmarks and self-hosting.

## Export one lesson

```sh
python3 tools/export_assignment.py utf8-decode target/student-utf8
cd target/student-utf8
cargo test --offline --locked
```

The starter deliberately fails six tests. Edit only `src/decode.rs`. To run the same cases against the production implementation from the repository root, use `cargo test -p urc-common --test utf8_decode`. The export has its own Cargo workspace and needs no checkout, network or reference binary once the Rust toolchain is installed.

To work on Rust token boundaries, start again from the repository root.

~~~sh
python3 tools/export_assignment.py rust-tokens target/student-tokens
cd target/student-tokens
perl test.pl --check
make test
~~~

Edit `src/lexer.rs`. The supplied driver handles input, UTF-8, CRLF and record formatting. The stub passes the empty and invalid UTF-8 cases. The other 49 cases exercise the missing lexer. This lesson uses the same Perl runner and reference files as the [compiler suite](../validation/suite/rust-tokens/).

## Export the full Rust course

~~~sh
python3 tools/export_assignment.py --course rustgm --preview
python3 tools/export_assignment.py --course rustgm target/rust-course
~~~

The complete course targets students building their own compiler. The [course guide](rustgm.md) describes the expected interface, shared support and which checks run now. Use the tracks below for standalone starters with editable code.

## Export a track

The [foundations track](tracks/foundations.toml) starts with the decoder. The [Rust track](tracks/rust.toml) adds the lexer. Use the preview to inspect the student task, supplied services and integration suites. Export into a new directory to get a linked index and one standalone workspace per lesson.

```sh
python3 tools/export_assignment.py --track assignments/tracks/foundations.toml --preview
python3 tools/export_assignment.py --track assignments/tracks/foundations.toml target/foundations
python3 tools/export_assignment.py --track assignments/tracks/rust.toml target/rust-lessons
```

For another order or subset, write a TOML file with a `title` and an ordered `lessons` array of IDs. The [lesson manifest](utf8-decode/lesson.toml) names the editable starter, allowed files and support dependencies. Change its revision when the contract, support or fixtures change. Only reviewed services reachable from `supplied` are copied. The exporter validates the full list before creating any directories. Tracks currently supply all support independently.

## What belongs in a handout

Use the [feature map](feature-map.md) to trace requirements and examples to the original C++ course. Its cumulative C++ build instructions assume an entirely different starting point. Each new Rust assignment needs one student-facing brief that can be understood in isolation.

1. Give a concrete input, expected output and a command to try. Explain the part of the compiler the student is rebuilding and what their caller already guarantees.
2. Name the editable files and public entry points. Specify ordering, errors, target and language options, ownership, allowed allocations or resource bounds where relevant, and what must remain unchanged on failure.
3. Describe required behavior with examples, including malformed inputs and edge cases. Cite the relevant language or ABI clauses and the originating course cases. Supply any required excerpts or references that can be redistributed.
4. Provide small milestones with a focused test command and a final compliance command. Separate correctness, interoperability, exact output and performance criteria. Say which require a native runner.
5. State the submission format and which dependencies are allowed. The starter should build and fail predictably on the missing behavior. It should never route a missing operation to the solved implementation.

Keep maintainer notes, mappings to production files and the reference integration procedure outside the student archive. A handout must explain any behavior the tests require. If a reference mismatch reveals an unstated rule, first decide whether the brief or the test needs correction.

## How much infrastructure to provide

Start from the input and output contracts. Pull in the smallest *working* set of supporting types and operations needed to exercise them. Include the source of support code so students can inspect and debug it. Review the dependency closure for solved subproblems before making it part of the scaffold. The [lesson dependency model](feature-map.md#lesson-dependencies) shows when to supply LowIR and when to keep it in integration tests.

| Layer | Default treatment | Example for Arm object generation |
| --- | --- | --- |
| Interfaces and data | Supply concrete types, constructors, diagnostics and a small invocation harness. | Typed LowIR, target options, symbol IDs and an empty object builder |
| Shared mechanisms | Supply tested implementations when their behavior is outside the learning objective. | LowIR reader and verifier, byte storage, checked section writes, ELF serialization |
| Student decisions | Supply signatures and explicit unfinished paths. Leave internal design open. | Instruction selection, argument placement, frame layout and emitted fixups |
| Adjacent stages | Replace with portable input fixtures, independent consumers or narrow test adapters. | Captured LowIR, Clang callers, LLD and QEMU |
| Full compiler | Keep in maintainer CI for integration and regression checks. | Parsing, other targets, whole-program linking, optimizers, self-build |

A function used by two targets may still implement the lesson. For an allocation assignment, supply liveness facts and a register model but omit allocation and spill decisions. For an instruction-selection assignment, supply an allocator or use a small fixed register convention. For a whole backend, give reusable target-independent analyses and require the student to choose registers, spills and conventions. Make this decision per assignment, record a reason for each dependency, and test a build with every student-owned implementation removed.

## Candidate boundaries

| Assignment | Input → output | Provided support and initial evidence |
| --- | --- | --- |
| [UTF-8](utf8-decode/) | Byte prefix → scalar, consumed length or diagnostic | Fixed result types. All valid Unicode scalars and malformed prefixes run against both implementations. |
| Tokenization | Source bytes and language mode → ordered token spellings, positions and diagnostics | Character decoding and a token sink. Replay PA1, then PA2 for literal interpretation. |
| Preprocessing | Token stream, virtual file tree and predefined macros → expanded tokens and dependencies | Deterministic include resolver, clock and diagnostics. PA3 expression and PA4 macro/include fixtures. |
| Parsing | Token tape and a supplied name-classification interface → syntax events and diagnostics | Recording adapter for scope queries. Specify query order and ambiguities before extracting parser state. |
| Semantics and lowering | Syntax events plus a controlled semantic context → bindings, diagnostics or typed LowIR | Start with a single operation such as conversion ranking. Separate the operation from the context that answers its queries. Full translation units stay in integration tests. |
| LowIR reader, verifier and writer | Text ↔ typed program, or program → validation errors | Supply the data model. Withhold the individual operation being assessed. Round-trip and negative tests cover names, target, block order and invalid programs. |
| Optimization | Verified program and options → transformed, verified program | Supply parsing, verification, printing and an execution oracle. A single pass can use the other analyses. A full optimizer owns pass scheduling too. |
| [Native code generation](aarch64.md) | Target-specific typed LowIR and options → relocatable object contents | Supply common object storage and serialization. Use PA39 for Arm and PA25–34 for the corresponding x86 milestones. |
| Wasm code generation | Typed LowIR and target profile → Wasm object or module | Supply validation, imports and a pinned engine. Split instruction selection from serialization and linking. Start with PA37. |
| Linking | Object sections, symbols, archives and link options → image or diagnostic | Supply object readers and a loader. Assign resolution and layout separately from architecture-specific relocation arithmetic. PA25, PA26 and PA39 provide integration checks. |

These are proposed teaching boundaries. Cargo crates help locate the code, but several contain both reusable mechanisms and the behavior being taught. Avoid reorganizing production crates solely to produce an exercise.

## Export and acceptance plan

1. **Map the contract.** Record the input format version, entry points, target features, supplied services, student files, fixture IDs, licenses and checks in a small manifest per assignment. Track original PA tests as direct, captured, integration-only or unsupported, with a reason. Count each original once even when it expands into several tests.
2. **Prove a replacement.** Run the public cases with the production component behind the proposed interface. Remove that component and verify the scaffold still builds and fails the same cases. Include negative controls that detect a bypass, for example a deliberately wrong register or relocation.
3. **Export from an allowlist.** Assemble an independent workspace from reviewed starter files, pinned support, cases, tools, lockfile and notices. Exclude Git history, the solved module, unrelated backends, compiler binaries and build products. Test from a clean location offline. The decoder already exercises this path.
4. **Reintegrate.** Apply only the allowed student files to a clean tree using the same interface. Rebuild from source and run focused, then end-to-end tests. Treat submissions as untrusted code and run them without publication credentials. Restore the original runner and fixtures for grading.
5. **Version and measure.** Pin the compiler, support and fixture revisions together. Regenerate inputs only on reviewed updates. Preserve exact LowIR bytes for the port. Grade an independently implemented backend against its published object, ABI and behavior contracts. Use exact instruction bytes only where specified. Run performance checks separately on comparable hosts.

The next useful milestone is one removable AArch64 ABI classifier followed by a Linux leaf-function object generator. Both should pass independently before combining them. A broad export can then reuse the same interfaces with more components assigned to the student.
