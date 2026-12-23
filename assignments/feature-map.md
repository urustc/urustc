# Feature directories and ordered lessons

Each active test group has a descriptive directory under [validation/suite](../validation/suite/). Each standalone lesson lives under `assignments/<lesson-id>/`. The Origin column links to the cppgm v0.13.11 student handouts or the adapted RustGM lesson. Use the active suite’s clean-room C++ cases for new lessons.

A **feature** owns tests. A **lesson** defines one implementable contract, the permitted scaffold files and selected cases. A **track** lists lesson IDs in teaching order. Each ID stays the same across tracks. A lesson can use multiple features, and a feature can support several lessons.

For example, [aarch64](../validation/suite/aarch64/) covers both Linux and Apple Silicon tests. A student could take just the Linux ABI lesson, start an Arm course with it, or skip it and use a supplied ABI implementation in the next lesson.

## Feature directories

[The catalog](../validation/features.toml) defines the active names. Follow a feature to its tests or its origin to the original student materials. New features can omit the historical number. The [RustGM migration plan](rustgm.md) covers the second frontend.

<!-- features:start -->

### Preprocessing and tokens

| Feature | Origin | Coverage |
| --- | --- | --- |
| [preprocessing-tokens](../validation/suite/preprocessing-tokens/) | [PA1](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa1/README.md) | Source characters, line splicing, comments and preprocessing tokens |
| [tokens-and-literals](../validation/suite/tokens-and-literals/) | [PA2](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa2/README.md) | Token classification, literal values and string concatenation |
| [preprocessor-expressions](../validation/suite/preprocessor-expressions/) | [PA3](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa3/README.md) | Integer expressions in conditional directives |
| [macros-and-directives](../validation/suite/macros-and-directives/) | [PA4](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa4/README.md) | Macro expansion, includes, conditional inclusion and full preprocessing |

### Parsing, semantics and lowering

| Feature | Origin | Coverage |
| --- | --- | --- |
| [cpp-syntax](../validation/suite/cpp-syntax/) | [PA5](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa5/README.md) | Parsing and AST output |
| [types-and-lookup](../validation/suite/types-and-lookup/) | [PA6](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa6/README.md) | Scopes, declarations, bindings and canonical types |
| [expressions-and-calls](../validation/suite/expressions-and-calls/) | [PA7](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa7/README.md) | Conversions, initialization and overload resolution |
| [procedural-lowering](../validation/suite/procedural-lowering/) | [PA10](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa10/README.md) | Functions, control flow and globals lowered to LowIR |
| [auto-lambdas-and-range-for](../validation/suite/auto-lambdas-and-range-for/) | [PA20](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa20/README.md) | Type deduction, braced initialization, closures, structured bindings and range-for |
| [rtti-and-cleanup](../validation/suite/rtti-and-cleanup/) | [PA21](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa21/README.md) | Dynamic casts, type information, initializer lists and exception cleanup |
| [c-frontend](../validation/suite/c-frontend/) | [PA38](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa38/README.md) | C parsing, semantics, ABI and lowering |

### C++ object model

| Feature | Origin | Coverage |
| --- | --- | --- |
| [class-layout](../validation/suite/class-layout/) | [PA11](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa11/README.md) | Members, access, alignment, construction and lifetime |
| [value-semantics](../validation/suite/value-semantics/) | [PA12](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa12/README.md) | Copy, move, assignment, passing and returning objects |
| [virtual-dispatch](../validation/suite/virtual-dispatch/) | [PA13](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa13/README.md) | Virtual functions, destructors, overrides and vtables |
| [multiple-inheritance](../validation/suite/multiple-inheritance/) | [PA22](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa22/README.md) | Multiple non-virtual bases, lookup and inherited constructors |
| [virtual-inheritance](../validation/suite/virtual-inheritance/) | [PA23](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa23/README.md) | Shared bases, multiple vtables and cross-casts |

### Templates and compile-time evaluation

| Feature | Origin | Coverage |
| --- | --- | --- |
| [template-instantiation](../validation/suite/template-instantiation/) | [PA14](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa14/README.md) | Function and class templates, dependent names and instantiation |
| [template-arguments-and-packs](../validation/suite/template-arguments-and-packs/) | [PA15](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa15/README.md) | Non-type arguments, packs, explicit specializations and static assertions |
| [constant-evaluation](../validation/suite/constant-evaluation/) | [PA16](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa16/README.md) | Constant expressions and constexpr execution |
| [template-specialization](../validation/suite/template-specialization/) | [PA17](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa17/README.md) | Template declarations, ownership and specialization selection |
| [template-deduction](../validation/suite/template-deduction/) | [PA18](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa18/README.md) | Argument deduction, substitution and SFINAE |
| [template-integration](../validation/suite/template-integration/) | [PA19](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa19/README.md) | Interactions across lookup, deduction, instantiation and lowering |

### LowIR, optimization and targets

| Feature | Origin | Coverage |
| --- | --- | --- |
| [lowir](../validation/suite/lowir/) | [PA8](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa8/README.md) | Program construction, parsing, verification and canonical output |
| [lowir-optimization](../validation/suite/lowir-optimization/) | [PA33](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa33/README.md) | IR passes, function folding, optimization levels and preserved behavior |
| [machine-optimization](../validation/suite/machine-optimization/) | [PA34](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa34/README.md) | Native code quality, ABI, unwinding and debug information |
| [x86-64](../validation/suite/x86-64/) | [PA24](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa24/README.md) | LowIR to native x86-64 programs |
| [wasm32](../validation/suite/wasm32/) | [PA37](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa37/README.md) | WebAssembly objects, modules, ABI and execution |
| [aarch64](../validation/suite/aarch64/) | [PA39](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa39/README.md) | Linux and Apple Silicon code generation, ABI and linking |
| [i386-linux](../validation/suite/i386-linux/) | [PA40](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa40/README.md) | Experimental 32-bit x86 Linux backend |

### ABI, toolchain and hosted C++

| Feature | Origin | Coverage |
| --- | --- | --- |
| [itanium-mangling](../validation/suite/itanium-mangling/) | [PA9](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa9/README.md) | ABI facts to C++ symbol names |
| [objects-and-linking](../validation/suite/objects-and-linking/) | [PA25](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa25/README.md) | Compile mode, separate compilation and the internal linker |
| [exception-unwinding](../validation/suite/exception-unwinding/) | [PA26](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa26/README.md) | Exception tables, unwind metadata and host runtime calls |
| [host-objects](../validation/suite/host-objects/) | [PA27](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa27/README.md) | Relocatable objects, external symbols and host linker compatibility |
| [host-cpp-abi](../validation/suite/host-cpp-abi/) | [PA28](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa28/README.md) | Mixed-compiler C++ calls, object behavior and runtime interoperation |
| [assembly](../validation/suite/assembly/) | [PA29](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa29/README.md) | Integrated assembler and inline assembly |
| [hosted-extensions](../validation/suite/hosted-extensions/) | [PA30](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa30/README.md) | Vendor syntax, builtins, intrinsics and system headers |
| [standard-header-compilation](../validation/suite/standard-header-compilation/) | [PA31](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa31/README.md) | Compiling substantial C++ standard library headers |
| [standard-header-linkage](../validation/suite/standard-header-linkage/) | [PA32](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa32/README.md) | Linking and running code emitted from headers |

### Whole-compiler checks

| Feature | Origin | Coverage |
| --- | --- | --- |
| [cppgm-bootstrap](../validation/suite/cppgm-bootstrap/) | [PA35](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa35/README.md) | Rebuilding the frozen C++ compiler and checking the result |
| [compiler-performance](../validation/suite/compiler-performance/) | [PA36](https://github.com/vishvananda/cppgm-assignments/blob/a897a8c3a7d34b006b2f93066173e4d03b663820/pa36/README.md) | Compiler workloads and generated code performance |

### Rust frontend

| Feature | Origin | Coverage |
| --- | --- | --- |
| [rust-tokens](../validation/suite/rust-tokens/) | [RustGM PA1](rust-tokens/README.md) | Rust 2024 source normalization, token boundaries, byte spans and diagnostics |

<!-- features:end -->

## Groups with overlapping cases

PA20 and PA21 each cover several independent features. When a focused lesson needs lambdas, for example, select individual cases from both groups. Split a directory later if its parts have clear, separate test commands.

PA22 even contains a [parameter pack regression](../validation/suite/multiple-inheritance/tests/general/310-callback-enclosing-parameter-pack.t) with no inheritance. A lesson on packs should be able to cite that case by its exact path alongside PA15 cases. Keep one copy of each test. Review a case move separately from a behavior change.

For PA30–32, choose the group by the first operation that fails. A missing builtin belongs in `hosted-extensions`, failure to compile a large standard header in `standard-header-compilation`, and a missing definition at link time in `standard-header-linkage`.

## Lesson dependencies

Track the operations a lesson needs in its manifest. Keep suggested prior knowledge in the brief and teaching order in the track. Using a working LowIR writer should never require completing a lesson on how to write one.

Take [template deduction](../validation/suite/template-deduction/README.md). The current suite runs C++ source through `--emit-lowir -O0`. In a focused exercise we can instead hand the student a function template's parameter patterns and the argument types, then check the deduced bindings or failure directly.

| Lesson | Student implements | Scaffold supplies | Maintainer integration checks |
| --- | --- | --- | --- |
| Deduce template arguments | Match patterns, reconcile deductions and apply defaults | Type representation, type queries and a table of deduction cases | Place the implementation in the compiler. Run source cases and compare exit status and exact LowIR. |
| Lower template calls to LowIR | Lower an already resolved call | Resolved calls, a working LowIR builder, verifier and writer | Compile the original C++ and compare the output with the focused case. |
| Write LowIR text | Serialize a typed program | LowIR data types, constructed programs and expected text | Run callers, including the template suite, with the new writer. |

For example, the [default argument case](../validation/suite/template-deduction/tests/general/100-defaulted-nontype-deduction-overrides-default.t) should deduce `A = 1` and `B = 4` even though `B` defaults to `1`. The [conflicting types case](../validation/suite/template-deduction/tests/general/100-bad-deduction.t) should fail because `T` would be both `int` and `long`. Both decisions can be checked before lowering. The same cases still exercise the complete compiler during integration.

This excerpt illustrates the first lesson. The [decoder manifest](utf8-decode/lesson.toml) shows the complete format, including files, revision and support definitions.

```toml
id = "deduce-template-arguments"
implements = ["template-argument-deduction"]
supplied = ["type-model", "type-queries", "deduction-test-runner"]
integration = ["template-deduction"]
```

* **Student work** gets an interface and an unfinished implementation. Tests must fail when it is missing or deliberately wrong.
* **Supplied dependencies** get working implementations. Resolve their own dependencies recursively from reviewed support files and record the exact revisions in the export. Reject missing or conflicting providers and any route back to the solved student operation. Build and test the result in isolation. The [current frontend crate](../crates/frontend-cpp/Cargo.toml) pulls in LowIR and native code generation, so a small deduction-only handout would need an isolated interface first.
* **Integration** names the feature suites to run after installing the student's work in a clean compiler. Their full build dependencies stay in CI.

By default, each lesson works alone. A cumulative track could explicitly substitute a student's earlier implementation for a supplied one with the same interface. Check that the earlier result is available, compatible and passes its contract tests. Reject cycles and missing submissions in that mode. Keep the standalone version available separately. If another handout would reveal a graded solution, use captured data or move the consuming test to integration before distributing the track.

## Ordered exports

[Preview or export a track](README.md#export-a-track) using the lesson IDs. Only the export directory names get numeric prefixes. Each support service declares its files and may require other services from the same lesson. The exporter checks the dependencies and the feature IDs. Instructors still review the implementation of each service for unintended solutions.

Consider the [Arm aggregate passing case](../validation/suite/aarch64/tests/abi/400-homogeneous-and-indirect.t). The ABI lesson can extract two small classification problems from it, one for four floats and one for three long integers. The object generation lesson can use the original [two-unit interoperability check](../validation/suite/aarch64/tests/abi/400-homogeneous-and-indirect.arm-expect) during integration. Neither lesson needs to ship the full target suite.

For example, a future `assignments/tracks/arm-linux.toml` could contain the following list. These [Arm lessons](aarch64.md) are design examples. The [Rust track](tracks/rust.toml) demonstrates a working export of two independent lessons.

```toml
title = "Arm on Linux"
lessons = [
  "aarch64-linux-abi",
  "aarch64-linux-leaf-functions",
  "aarch64-linux-objects",
]
```

The exporter would write the following tree into a fresh destination.

```text
arm-linux/
  README.md
  01-aarch64-linux-abi/
  02-aarch64-linux-leaf-functions/
  03-aarch64-linux-objects/
```

1. Resolve the whole list first. Reject duplicate or unknown IDs and missing scaffolds before writing anything. A preview should list each lesson's student work, supplied dependencies, integration checks and any missing pieces.
2. Use the [single-lesson exporter](../tools/export_assignment.py) for each entry. By default supply the services each lesson needs even when an earlier lesson teaches that service. For example, the leaf-function task gets a working ABI service. Keep full compiler integration tests outside the handout.
3. Generate a linked index with the lesson IDs, titles, prerequisites and test commands. Derive the directory prefixes from the list positions. Independent lessons can appear in any order. For a cumulative track, check that every reused submission comes from an earlier lesson. Submissions and tests identify a lesson by its ID and revision.
4. Verify each directory works alone, with the same files and checks as a standalone export. For a partial track, select the lessons explicitly. Never silently omit an unavailable lesson.

Run `python3 tools/features.py --course` to print the C++ index in the original order, including experimental PA40. Each link names an exact commit in cppgm-assignments. Use `python3 tools/features.py --course rustgm` for imported RustGM lessons in their own course order. One group such as LowIR may yield several lessons, and whole-compiler checks can remain instructor exercises.
