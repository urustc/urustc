# Feature directories and ordered lessons

**Proposal for review.** Give each active test group a descriptive directory under `validation/suite/`. Keep each standalone lesson under `assignments/<lesson-id>/`. The original [C++ student distribution](../course/) keeps its published paths and instructions.

A **feature** owns tests. A **lesson** defines one implementable contract, the permitted scaffold files and selected cases. A **track** lists lesson IDs in teaching order. Each ID stays the same across tracks. A lesson can use multiple features, and a feature can support several lessons.

For example, the proposed `validation/suite/aarch64/` would own both Linux and Apple Silicon tests. A student could take just the Linux ABI lesson, start an Arm course with it, or skip it and use a supplied ABI implementation in the next lesson.

## Proposed directory names

The headings group related features for browsing. Keep the directories at the same depth as today so paths to shared tools and inputs still work. Each PA link opens the current group. The numbers record where the tests came from. A new feature can be added without a number.

### Preprocessing and tokens

| Proposed directory | Current | Coverage |
| --- | --- | --- |
| `preprocessing-tokens` | [PA1](../validation/suite/pa1/) | Source characters, line splicing, comments and preprocessing tokens |
| `tokens-and-literals` | [PA2](../validation/suite/pa2/) | Token classification, literal values and string concatenation |
| `preprocessor-expressions` | [PA3](../validation/suite/pa3/) | Integer expressions in conditional directives |
| `macros-and-directives` | [PA4](../validation/suite/pa4/) | Macro expansion, includes, conditional inclusion and full preprocessing |

### Parsing, semantics and lowering

| Proposed directory | Current | Coverage |
| --- | --- | --- |
| `cpp-syntax` | [PA5](../validation/suite/pa5/) | Parsing and AST output |
| `types-and-lookup` | [PA6](../validation/suite/pa6/) | Scopes, declarations, bindings and canonical types |
| `expressions-and-calls` | [PA7](../validation/suite/pa7/) | Conversions, initialization and overload resolution |
| `procedural-lowering` | [PA10](../validation/suite/pa10/) | Functions, control flow and globals lowered to LowIR |
| `auto-lambdas-and-range-for` | [PA20](../validation/suite/pa20/) | Type deduction, braced initialization, closures, structured bindings and range-for |
| `rtti-and-cleanup` | [PA21](../validation/suite/pa21/) | Dynamic casts, type information, initializer lists and exception cleanup |
| `c-frontend` | [PA38](../validation/suite/pa38/) | C parsing, semantics, ABI and lowering |

### C++ object model

| Proposed directory | Current | Coverage |
| --- | --- | --- |
| `class-layout` | [PA11](../validation/suite/pa11/) | Members, access, alignment, construction and lifetime |
| `value-semantics` | [PA12](../validation/suite/pa12/) | Copy, move, assignment, passing and returning objects |
| `virtual-dispatch` | [PA13](../validation/suite/pa13/) | Virtual functions, destructors, overrides and vtables |
| `multiple-inheritance` | [PA22](../validation/suite/pa22/) | Multiple non-virtual bases, lookup and inherited constructors |
| `virtual-inheritance` | [PA23](../validation/suite/pa23/) | Shared bases, multiple vtables and cross-casts |

### Templates and compile-time evaluation

| Proposed directory | Current | Coverage |
| --- | --- | --- |
| `template-instantiation` | [PA14](../validation/suite/pa14/) | Function and class templates, dependent names and instantiation |
| `template-arguments-and-packs` | [PA15](../validation/suite/pa15/) | Non-type arguments, packs, explicit specializations and static assertions |
| `constant-evaluation` | [PA16](../validation/suite/pa16/) | Constant expressions and constexpr execution |
| `template-specialization` | [PA17](../validation/suite/pa17/) | Template declarations, ownership and specialization selection |
| `template-deduction` | [PA18](../validation/suite/pa18/) | Argument deduction, substitution and SFINAE |
| `template-integration` | [PA19](../validation/suite/pa19/) | Interactions across lookup, deduction, instantiation and lowering |

### LowIR, optimization and targets

| Proposed directory | Current | Coverage |
| --- | --- | --- |
| `lowir` | [PA8](../validation/suite/pa8/) | Program construction, parsing, verification and canonical output |
| `lowir-optimization` | [PA33](../validation/suite/pa33/) | IR passes, optimization levels and preserved behavior |
| `machine-optimization` | [PA34](../validation/suite/pa34/) | Native code quality, ABI, unwinding and debug information |
| `x86-64` | [PA24](../validation/suite/pa24/) | LowIR to native x86-64 programs |
| `wasm32` | [PA37](../validation/suite/pa37/) | WebAssembly objects, modules, ABI and execution |
| `aarch64` | [PA39](../validation/suite/pa39/) | Linux and Apple Silicon code generation, ABI and linking |
| `i386-linux` | [PA40](../validation/suite/pa40/) | Experimental 32-bit x86 Linux backend |

### ABI, toolchain and hosted C++

| Proposed directory | Current | Coverage |
| --- | --- | --- |
| `itanium-mangling` | [PA9](../validation/suite/pa9/) | ABI facts to C++ symbol names |
| `objects-and-linking` | [PA25](../validation/suite/pa25/) | Compile mode, separate compilation and the internal linker |
| `exception-unwinding` | [PA26](../validation/suite/pa26/) | Exception tables, unwind metadata and host runtime calls |
| `host-objects` | [PA27](../validation/suite/pa27/) | Relocatable objects, external symbols and host linker compatibility |
| `host-cpp-abi` | [PA28](../validation/suite/pa28/) | Mixed-compiler C++ calls, object behavior and runtime interoperation |
| `assembly` | [PA29](../validation/suite/pa29/) | Integrated assembler and inline assembly |
| `hosted-extensions` | [PA30](../validation/suite/pa30/) | Vendor syntax, builtins, intrinsics and system headers |
| `standard-header-compilation` | [PA31](../validation/suite/pa31/) | Compiling substantial C++ standard library headers |
| `standard-header-linkage` | [PA32](../validation/suite/pa32/) | Linking and running code emitted from headers |

### Whole-compiler checks

| Proposed directory | Current | Coverage |
| --- | --- | --- |
| `cppgm-bootstrap` | [PA35](../validation/suite/pa35/) | Rebuilding the frozen C++ compiler and checking the result |
| `compiler-performance` | [PA36](../validation/suite/pa36/) | Compiler workloads and generated code performance |

## Which names need a closer look?

PA20 and PA21 each cover several independent features. I would start with the two broad names above. When a focused lesson needs lambdas, for example, select individual cases from both groups. Split a directory later if its parts have clear, separate test commands.

PA22 even contains a [parameter pack regression](../validation/suite/pa22/tests/general/310-callback-enclosing-parameter-pack.t) with no inheritance. A lesson on packs should be able to cite that case by its exact path alongside PA15 cases. Keep one copy of each test. Review misplaced cases separately from the directory rename so the original and relocated groups can be compared exactly.

For PA30–32, choose the group by the first operation that fails. A missing builtin belongs in `hosted-extensions`, failure to compile a large standard header in `standard-header-compilation`, and a missing definition at link time in `standard-header-linkage`.

## Lesson dependencies

Track the operations a lesson needs in its manifest. Keep suggested prior knowledge in the brief and teaching order in the track. Using a working LowIR writer should never require completing a lesson on how to write one.

Take [template deduction](../validation/suite/pa18/README.md). The current suite runs C++ source through `--emit-lowir -O0`. In a focused exercise we can instead hand the student a function template's parameter patterns and the argument types, then check the deduced bindings or failure directly.

| Lesson | Student implements | Scaffold supplies | Maintainer integration checks |
| --- | --- | --- | --- |
| Deduce template arguments | Match patterns, reconcile deductions and apply defaults | Type representation, type queries and a table of deduction cases | Place the implementation in the compiler. Run source cases and compare exit status and exact LowIR. |
| Lower template calls to LowIR | Lower an already resolved call | Resolved calls, a working LowIR builder, verifier and writer | Compile the original C++ and compare the output with the focused case. |
| Write LowIR text | Serialize a typed program | LowIR data types, constructed programs and expected text | Run callers, including the template suite, with the new writer. |

For example, the [default argument case](../validation/suite/pa18/tests/general/100-defaulted-nontype-deduction-overrides-default.t) should deduce `A = 1` and `B = 4` even though `B` defaults to `1`. The [conflicting types case](../validation/suite/pa18/tests/general/100-bad-deduction.t) should fail because `T` would be both `int` and `long`. Both decisions can be checked before lowering. The same cases still exercise the complete compiler during integration.

An illustrative entry for the first lesson could look like this.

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

Consider the [Arm aggregate passing case](../validation/suite/pa39/tests/abi/400-homogeneous-and-indirect.t). The ABI lesson can extract two small classification problems from it, one for four floats and one for three long integers. The object generation lesson can use the original [two-unit interoperability check](../validation/suite/pa39/tests/abi/400-homogeneous-and-indirect.arm-expect) during integration. Neither lesson needs to ship the full target suite.

For example, a future `assignments/tracks/arm-linux.toml` could contain the following list. These [Arm lessons](aarch64.md) are design examples. Only [utf8-decode](utf8-decode/) has a working export today.

```toml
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

To reproduce **the old order**, sort the historical groups numerically by PA and generate a reading index linking to the original briefs. Include PA40 as an experimental appendix. A Rust course can follow that sequence by listing the corresponding lessons explicitly. One group such as LowIR may yield several lessons, and whole-compiler checks can remain instructor exercises.

## Migration after review

An in-memory trial against `e050b4f3` mapped 49,034 paths. Reversing the mapping recovered all 50,690 suite entries with identical paths, modes, file contents and link targets. This checks the proposed names. Running the inherited tools against the new layout still needs a separate test.

1. Record the approved names and optional historical aliases in one catalog. Generate the directory table from it. Keep tracks separate. A new feature should work with the normal test runner without acquiring a PA alias.
2. Rename the active groups in one mechanical change. Preserve case names and contents. The optimizer groups have 27 relative symlinks into other groups. Retarget each link to the same case and verify its resolved file. Keep the original course, frozen compiler inputs and import untouched.
3. Teach [validation staging](../tools/validation.py) to present the historical paths and link targets to the inherited Makefiles in its isolated working copy. Update direct consumers such as [the Arm inventory](../tools/arm_cases.py), documentation, CI paths and Git attributes. Avoid duplicate trees in the checkout.
4. Compare the staged result with the pre-move suite by path, mode and bytes, including symlink text. Have the [compatibility checker](../tools/compatibility.py) apply the same reversible path mapping to the Git index before comparing against the immutable import. Require every group and fixture to be accounted for, reject collisions and retain all existing difference reviews. Run the strict suite, bootstrap and benchmark checks before switching over.
