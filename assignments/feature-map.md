# Feature directories and ordered lessons

Each active test group has a descriptive directory under [validation/suite](../validation/suite/). Each standalone lesson lives under `assignments/<lesson-id>/`. The original [C++ student distribution](../course/) keeps its published paths and instructions.

A **feature** owns tests. A **lesson** defines one implementable contract, the permitted scaffold files and selected cases. A **track** lists lesson IDs in teaching order. Each ID stays the same across tracks. A lesson can use multiple features, and a feature can support several lessons.

For example, [aarch64](../validation/suite/aarch64/) covers both Linux and Apple Silicon tests. A student could take just the Linux ABI lesson, start an Arm course with it, or skip it and use a supplied ABI implementation in the next lesson.

## Feature directories

[The catalog](../validation/features.toml) defines the active names. Follow a feature to its tests or its origin to the original student materials. New features can omit the historical number. The [RustGM migration plan](rustgm.md) covers the second frontend.

<!-- features:start -->

### Preprocessing and tokens

| Feature | Origin | Coverage |
| --- | --- | --- |
| [preprocessing-tokens](../validation/suite/preprocessing-tokens/) | [PA1](../course/pa1/) | Source characters, line splicing, comments and preprocessing tokens |
| [tokens-and-literals](../validation/suite/tokens-and-literals/) | [PA2](../course/pa2/) | Token classification, literal values and string concatenation |
| [preprocessor-expressions](../validation/suite/preprocessor-expressions/) | [PA3](../course/pa3/) | Integer expressions in conditional directives |
| [macros-and-directives](../validation/suite/macros-and-directives/) | [PA4](../course/pa4/) | Macro expansion, includes, conditional inclusion and full preprocessing |

### Parsing, semantics and lowering

| Feature | Origin | Coverage |
| --- | --- | --- |
| [cpp-syntax](../validation/suite/cpp-syntax/) | [PA5](../course/pa5/) | Parsing and AST output |
| [types-and-lookup](../validation/suite/types-and-lookup/) | [PA6](../course/pa6/) | Scopes, declarations, bindings and canonical types |
| [expressions-and-calls](../validation/suite/expressions-and-calls/) | [PA7](../course/pa7/) | Conversions, initialization and overload resolution |
| [procedural-lowering](../validation/suite/procedural-lowering/) | [PA10](../course/pa10/) | Functions, control flow and globals lowered to LowIR |
| [auto-lambdas-and-range-for](../validation/suite/auto-lambdas-and-range-for/) | [PA20](../course/pa20/) | Type deduction, braced initialization, closures, structured bindings and range-for |
| [rtti-and-cleanup](../validation/suite/rtti-and-cleanup/) | [PA21](../course/pa21/) | Dynamic casts, type information, initializer lists and exception cleanup |
| [c-frontend](../validation/suite/c-frontend/) | [PA38](../course/pa38/) | C parsing, semantics, ABI and lowering |

### C++ object model

| Feature | Origin | Coverage |
| --- | --- | --- |
| [class-layout](../validation/suite/class-layout/) | [PA11](../course/pa11/) | Members, access, alignment, construction and lifetime |
| [value-semantics](../validation/suite/value-semantics/) | [PA12](../course/pa12/) | Copy, move, assignment, passing and returning objects |
| [virtual-dispatch](../validation/suite/virtual-dispatch/) | [PA13](../course/pa13/) | Virtual functions, destructors, overrides and vtables |
| [multiple-inheritance](../validation/suite/multiple-inheritance/) | [PA22](../course/pa22/) | Multiple non-virtual bases, lookup and inherited constructors |
| [virtual-inheritance](../validation/suite/virtual-inheritance/) | [PA23](../course/pa23/) | Shared bases, multiple vtables and cross-casts |

### Templates and compile-time evaluation

| Feature | Origin | Coverage |
| --- | --- | --- |
| [template-instantiation](../validation/suite/template-instantiation/) | [PA14](../course/pa14/) | Function and class templates, dependent names and instantiation |
| [template-arguments-and-packs](../validation/suite/template-arguments-and-packs/) | [PA15](../course/pa15/) | Non-type arguments, packs, explicit specializations and static assertions |
| [constant-evaluation](../validation/suite/constant-evaluation/) | [PA16](../course/pa16/) | Constant expressions and constexpr execution |
| [template-specialization](../validation/suite/template-specialization/) | [PA17](../course/pa17/) | Template declarations, ownership and specialization selection |
| [template-deduction](../validation/suite/template-deduction/) | [PA18](../course/pa18/) | Argument deduction, substitution and SFINAE |
| [template-integration](../validation/suite/template-integration/) | [PA19](../course/pa19/) | Interactions across lookup, deduction, instantiation and lowering |

### LowIR, optimization and targets

| Feature | Origin | Coverage |
| --- | --- | --- |
| [lowir](../validation/suite/lowir/) | [PA8](../course/pa8/) | Program construction, parsing, verification and canonical output |
| [lowir-optimization](../validation/suite/lowir-optimization/) | [PA33](../course/pa33/) | IR passes, optimization levels and preserved behavior |
| [machine-optimization](../validation/suite/machine-optimization/) | [PA34](../course/pa34/) | Native code quality, ABI, unwinding and debug information |
| [x86-64](../validation/suite/x86-64/) | [PA24](../course/pa24/) | LowIR to native x86-64 programs |
| [wasm32](../validation/suite/wasm32/) | [PA37](../course/pa37/) | WebAssembly objects, modules, ABI and execution |
| [aarch64](../validation/suite/aarch64/) | [PA39](../course/pa39/) | Linux and Apple Silicon code generation, ABI and linking |
| [i386-linux](../validation/suite/i386-linux/) | [PA40](../course/pa40/) | Experimental 32-bit x86 Linux backend |

### ABI, toolchain and hosted C++

| Feature | Origin | Coverage |
| --- | --- | --- |
| [itanium-mangling](../validation/suite/itanium-mangling/) | [PA9](../course/pa9/) | ABI facts to C++ symbol names |
| [objects-and-linking](../validation/suite/objects-and-linking/) | [PA25](../course/pa25/) | Compile mode, separate compilation and the internal linker |
| [exception-unwinding](../validation/suite/exception-unwinding/) | [PA26](../course/pa26/) | Exception tables, unwind metadata and host runtime calls |
| [host-objects](../validation/suite/host-objects/) | [PA27](../course/pa27/) | Relocatable objects, external symbols and host linker compatibility |
| [host-cpp-abi](../validation/suite/host-cpp-abi/) | [PA28](../course/pa28/) | Mixed-compiler C++ calls, object behavior and runtime interoperation |
| [assembly](../validation/suite/assembly/) | [PA29](../course/pa29/) | Integrated assembler and inline assembly |
| [hosted-extensions](../validation/suite/hosted-extensions/) | [PA30](../course/pa30/) | Vendor syntax, builtins, intrinsics and system headers |
| [standard-header-compilation](../validation/suite/standard-header-compilation/) | [PA31](../course/pa31/) | Compiling substantial C++ standard library headers |
| [standard-header-linkage](../validation/suite/standard-header-linkage/) | [PA32](../course/pa32/) | Linking and running code emitted from headers |

### Whole-compiler checks

| Feature | Origin | Coverage |
| --- | --- | --- |
| [cppgm-bootstrap](../validation/suite/cppgm-bootstrap/) | [PA35](../course/pa35/) | Rebuilding the frozen C++ compiler and checking the result |
| [compiler-performance](../validation/suite/compiler-performance/) | [PA36](../course/pa36/) | Compiler workloads and generated code performance |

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

For example, a future `assignments/tracks/arm-linux.toml` could contain the following list. These [Arm lessons](aarch64.md) are design examples. Only [utf8-decode](utf8-decode/) has a working export today.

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

Run `python3 tools/features.py --course` to print a Markdown reading index in the original numeric order, including experimental PA40. Its links are relative to the repository root. A Rust course can follow that sequence by listing the corresponding lessons explicitly. One group such as LowIR may yield several lessons, and whole-compiler checks can remain instructor exercises.
