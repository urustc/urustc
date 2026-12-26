# AArch64 as a component assignment

**Design proposal.** A student gets a tiny Rust workspace, builds it and sees a failing test for a leaf function. They can inspect the input LowIR, the expected return value and the object they produced. By the end, a program compiled by Clang can call their functions and their code can call Clang's. They can replace the Arm backend in the full compiler without having to write a C++ parser first.

This is the design for a family of assignments. There is no Arm starter yet. [PA39](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa39/README.md) supplies the original conformance requirements and examples.

## Where to draw the line

Use **target-specific, verified LowIR in and relocatable object contents out** for the main assignment. A text fixture makes a stable distribution format. The starter reads that text into the same typed program that the production compiler consumes. Students work on the typed program. Their code adds sections, bytes, symbols, alignments and relocation requests to an object builder. The supplied writer serializes those results for an independent reader and linker.

The production entry point is [compile_object](../crates/codegen-native/src/aarch64/backend/object_emission.rs). It receives mutable program and object references, optimization level, position independence, an optional machine-IR dump, and object options. Preserve the meaning of each supported option. A reduced profile should reject an unsupported option explicitly. In particular, general-register-only mode affects upstream vectorization, and fixed x18 affects register selection. A fixture must identify its target and the stage at which optimization was applied.

The [driver of LowIR compilation](../crates/backend/src/backend/compile/program.rs), [source driver](../crates/driver/src/driver/toolchain/execution/native_inputs.rs) and [LowIR C API](../crates/backend/src/backend/lowir_c_module/native_compilation.rs) all reach this operation. A replacement must eventually work on all three paths. Keep the production call sites stable and put any conversion in the instructor's adapter.

### Three useful sizes

| Student task | Student owns | Scaffold supplies | Decisive check |
| --- | --- | --- | --- |
| Classify and place arguments | Map type and aggregate shape to pieces, register banks, stack positions and indirect results. Advance the argument state. | [Argument and bank types](../crates/codegen-native/src/aarch64/abi.rs), type sizes, input shapes, a table runner and a caller harness. Omit [the classifier and cursor logic](../crates/codegen-native/src/aarch64/abi/arguments.rs). | Exhaustion of register banks, aligned spills, homogeneous aggregates and calls across a Clang boundary in both directions. |
| Generate one function | Select instructions, assign registers and spill slots, resolve parallel moves, build a frame and emit function bytes and fixups. | Verified function, symbol handles, specified ABI service, object builder, instruction packer if encoding is outside the task, and an independent linker. | A leaf, a branch with phi inputs, then a nested call. Execute and inspect saved registers, stack alignment and relocations. |
| Generate an Arm object | Own the previous decisions, target encoding, symbols, data, relocations, unwind information and coordination across functions. | Verified module and target, shared data structures and generic analyses, storage, file writers and test runtime. | Link real multi-unit programs, run mixed-producer ABI cases, check object metadata and replay the full source path. |

A separate linking assignment can consume the objects produced here. It can own archive selection, symbol resolution, target fixups, startup and image layout. An assembler assignment can own assembly parsing and instruction encoding. Students can combine these exercises, or use supplied implementations of the neighboring stages.

## Shared infrastructure policy

Give the student the mechanisms needed to express an answer. Withhold the code that decides the answer.

* **Ship source** for the LowIR model, parser and verifier, the necessary target descriptions, errors and storage. Provide an [object model](../crates/codegen-native/src/native/object/object_file.rs) and the [ELF](../crates/codegen-native/src/native/object/elf_object_writer.rs) or [Mach-O](../crates/codegen-native/src/native/object/macho_object_writer.rs) serializer. Define relocation identifiers and builder invariants. Students decide where to emit each relocation and its symbol and addend.
* **Review shared machine helpers individually.** A liveness query or a list of phi inputs is reasonable support for instruction selection. A helper that already chooses moves, spill slots or branch layouts can give away a task. Document each allowed service, the facts it returns and why the student still has to make the decision being graded.
* **Keep the internal representation open.** The current [selector](../crates/codegen-native/src/aarch64/selector.rs) carries ABI, frame, exception and deferred-edge state. Requiring students to fill in those fields would prescribe a particular implementation. Expose semantic inputs and observable outputs at the outer boundary. Use the existing machine representation only for exercises that explicitly teach a pass on it.
* **Exclude unnecessary solutions.** The native crate also holds x86 code, object writers, assembly and linking. Some shared writers import Arm relocation definitions and shared assembly code calls Arm helpers. Copying the crate leaks answers. Deleting the Arm directory breaks the shared code. Identify declarations separately from implementations, supply the small declarations and build the reduced dependency closure with the solution physically absent.
* **Keep integration outside the handout.** Use source capture to remove the frontend and optimizer from the student build. Preserve the full source program, flags and original tests in CI. A reference build can prepare fixtures. It must never compile student inputs on the candidate's behalf during grading.

## What PA39 can and cannot prove

The 134 top-level PA39 cases in [the urustc suite](../validation/suite/aarch64/tests/) break down as follows. Reproduce this table with `python3 tools/arm_cases.py` or list the units, flags, targets and test requirements with `--json`.

| PA39 group | Source | LowIR |
| --- | ---: | ---: |
| abi | 11 | 0 |
| control | 20 | 4 |
| link | 10 | 0 |
| memory | 1 | 0 |
| quality | 62 | 0 |
| runtime | 21 | 3 |
| target | 2 | 0 |

Only the three switch-temporary cases, the unused-value case and the inline-unwind case already start with LowIR. All five also have hosted program expectations. None is a self-contained first lesson. Start with small, hand-written LowIR functions and explicit calling conventions.

For the 126 source cases, retain one origin record per fixture. Capture each candidate translation unit after target selection, with its target, options, optimization stage, symbol relationships and expected outputs. Keep independent caller units as separately built inputs. A capture qualifies for a standalone check only after the production backend reproduces the original behavior from that capture. Source diagnostics, driver options, LTO, archive extraction and system startup need separate end-to-end coverage. A single replay cannot replace those tests.

[The atomics experiment](../tools/check_arm_boundary.py) captures the PA39 memory case at O0. At O0 through O3, the direct and replayed production objects match byte for byte and the guest exits with the expected status 17. This establishes that the proposed boundary works for that example. It does not establish equivalence for every fixture. The original PA39 suite still runs in full.

## Progression and completion

1. Start on Linux AArch64 with a constant return and integer arguments. Use a provided linker and QEMU. Check the object independently before executing it.
2. Add loads, stores, branches, phi edges, calls and stack frames. Test both directions of ABI interoperability. A compiler can agree with itself about a wrong convention.
3. Add floating point, vectors, aggregates, variadics, atomics, position-independent code, TLS and unwind support in named profiles. Give each profile direct inputs and a list of previously passing cases.
4. Add Darwin as a distinct profile with its own data model, ABI and Mach-O obligations. Distinguish format inspection from native Apple Silicon execution.
5. Reintegrate the submitted component, run full PA39 and cross-target regressions, then assess optimized code and resource usage on a comparable host. Preserve byte-exact canonical LowIR for the production port. Allow different correct instruction sequences in a student exercise unless its contract explicitly grades encoding or code quality.

A successful export has a small offline build, an inspectable test runner and an explicit dependency list. Removing the student's implementation must make the relevant tests fail. Replacing it with the production implementation must pass without changing the tests, and installing an independently written solution must require no edits outside the advertised boundary.
