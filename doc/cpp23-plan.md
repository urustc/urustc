# C++ correctness and a partial C++23 profile

**Plan written against v0.14.5.** See the [v0.14.6 user guide](cpp23.md) for the implemented profile and validation limits.

Fix silent C++20 errors first. Land the library-independent language fixes in C++20 wherever they apply. Add an opt-in C++23 mode with an explicit feature list. Keep the default dialect, C modes and frozen compatibility inputs unchanged.

The [Finite report](https://gist.github.com/anotherjesse/7e56b77de93e2b8babc51b0b15c0ca68/9dd9e170a34fe704a6a1ae589c4b4fee78f1e1fa) used CPPGM 0.13.12. Of 28 translation units, 15 passed its GCC 13 C++23 control. Two passed CPPGM C++20. Reaching 15 required disabling a large section of a system header and adding a deduction guide to the application. Our target is the same 15 **without source or header changes**. The generated CXX bridge is a separate milestone. No complete Finite build is implied.

Follow the [compile-time-first architecture spec](https://github.com/vishvananda/cppgm/blob/4ce048f93c9e00461b22ef3942136948da35275e/spec.md), identical to the historical checkout's spec. Use one parse, typed facts, canonical identities, demand-driven instantiation and the existing LowIR path. No header recognition, library-specific semantic shortcuts, host-compiler fallback or reparsing. Paths below are relative to `crates/frontend-cpp/src` unless otherwise indicated.

## What reproduced on 19 December 2026

I checked the published Linux x86-64 [v0.14.5](https://github.com/urustc/urustc/releases/tag/v0.14.5) at `78fa4725` against GCC and libstdc++ 13.3. Compile each small source to an object, link with the same GCC driver, then compare values and side effects. The first three rows reproduce at both `-O0` and `-O3`.

| C++20 case | urc | Control |
| --- | --- | --- |
| Designate a member following a base with a defaulted field | Base 9, field 0 | Base 17, field 9 |
| Skip a direct member with a default | Fields 0, 9 | Fields 17, 9 |
| Constrained and unconstrained destructors, in either declaration order | Both objects run the counting destructor, or neither does | Only the second object counts, in both orders |
| Designate a field after an empty base | Rejects brace elision | Accepts |
| Deduce a one-field aggregate or an array member and its bound | No viable guide | Deduces both |
| Define a member template of a constrained partial specialization out of class | Cannot match declaration | Accepts |
| Use a known enclosing alias template inside a nested class | Requests `typename` | Accepts |
| Check a valid integer format string at compile time | Rejects immediate conversion | Formats 42 |

Both initialization bugs also affect namespace-scope objects and fail `static_assert`. An explicit `.id = {}` correctly gives zero. An explicit positional empty base also works. The destructor error is an additional finding. Clang 22 agrees with GCC on both destructor orders.

An isolated debug build added edition 23 with `__cplusplus=202302L` and `__cpp_concepts=202002L`. All other compiler code stayed at v0.14.5. Under untouched GCC 13 headers it ran basic `expected` success/error and void cases, scoped-enum detection, `to_underlying`, `byteswap`, both `contains` probes and a dead `unreachable` branch. **It failed the trivial-destructor check for `std::expected<int, int>`.** It also stopped in `<ranges>` at line 6163. The published release rejects `-std=c++23`. Those passing examples cover only the operations exercised. The Finite source tree at `ecbe7ee90` was unavailable locally, so the application counts above come from the report.

## 1. Restore correct C++20 initialization

In [analyzer_initialization.rs](../crates/frontend-cpp/src/sema/analyzer_initialization.rs), `designated_list` starts at the first member and makes empty braces for gaps. Both `members_accept` and `aggregate_members` consume bases first. The latter takes a default member initializer only after exhausting the supplied list. Prepending empty braces fixes the shift alone.

* Give designated lists a compact ordered mapping from explicit clauses to their actual subobjects. Advance a cursor through bases and members in declaration order. A gap means omission. Keep explicit empty braces as a supplied expression. Preserve anonymous-union selection, unnamed bit-field handling and diagnostics for duplicate, inherited, mixed and out-of-order designators.
* Share the mapping rule between overload viability and committed initialization. Use scratch storage for speculative checks. Keep the selected mapping on the winning list and reuse it in `sema/constant_construction.rs`, `lower/aggregate_lowering/` and `lower/global_lowering/`. Never mark an initializer used just to test a losing candidate. Reuse the [aggregate initialization rules](https://timsong-cpp.github.io/cppwp/n4950/dcl.init.aggr) for omitted bases, defaults, missing references and zero initialization.
* Keep positional lists and C designators on their existing paths. Aim for one forward walk and storage proportional to explicit clauses. Avoid allocating a node per skipped member or adding a field to every expression.

Start with two independent cases of `Packet p{.x = 9};`. In the first, inherit `int id = 17;` from a public base. In the second, declare it directly before `x`. Both must yield `id == 17 && x == 9`. Test local, static and constant objects, multiple bases, a constructor in a base, overload arguments, union members, explicit empty braces and invalid positional initialization of an empty base. This additional order check currently returns 11. It must return 123, with each call executed once.

```cpp
int n;
int next() { return ++n; }
struct R { int a = next(); int b; int c = a + b; };
int main() {
    R r{.b = next()};
    return 100 * r.a + 10 * r.b + r.c;
}
```

## 2. Select constrained special members before exposing more library code

[declare_destructor](../crates/frontend-cpp/src/sema/analyzer_construction/destruction.rs) takes the first function in the lookup result. The [destructor selection rule](https://timsong-cpp.github.io/cppwp/n4950/class.dtor) requires overload resolution among prospective destructors. The probe below returns 12, or 0 after swapping the declarations. GCC and Clang return 1 in both orders on x86-64.

```cpp
int count;
template<class T> struct Box {
    ~Box() requires (sizeof(T) == 4) = default;
    ~Box() { ++count; }
};
int main() {
    { Box<int> a; }
    int first = count;
    { Box<char> b; }
    return first * 10 + count;
}
```

Resolve the eligible set at class completion, deferring dependent cases until the specialization is demanded. Use `sema/function_constraints.rs` and existing overload ordering. Retain the direct path for an unconstrained singleton. A sole constrained declaration still needs a satisfaction check. Store the selected declaration once on the class so triviality, deletion, exception specifications, cleanup and emission agree. Check ambiguity, unsatisfied constraints, deleted winners, copy/move construction and assignment, and actual destruction on success and unwind.

Treat [conditionally trivial special members](https://en.cppreference.com/w/cpp/language/constraints#Notes) as a prerequisite for `__cpp_concepts=202002L`. Keep the current value until the behavior passes. Verify trivial and nontrivial `expected<T,E>` in both states, `expected<void,E>`, copies, moves and destruction. Check the ABI across translation units with GCC. A wrong triviality fact can change how an object is passed.

## 3. Close the two independent template gaps

**Constrained owners and aliases.** Start at `qualified_class_definition` in `sema/analyzer_classes/enumerations.rs`. Trace the selected prefix scope before the final lookup. Match the defining template heads and constraints to the existing partial specialization using `sema/template_specializations.rs` and its index. Resolve the nested declaration in that owner's scope. Keep the primary, other partials and mismatched definitions distinct. Reuse canonical scope and name keys. Never cache an unsuccessful dependent lookup beyond the substitution context that makes it valid. Avoid instantiating the whole class family.

```cpp
template<class T> concept Large = sizeof(T) > 1;
template<class T> struct A {};
template<class T> requires Large<T> struct A<T> { template<bool> struct B; };
template<class T> requires Large<T> template<bool V>
struct A<T>::B { int x; };
int main() { A<int>::B<true> b{7}; return b.x != 7; }
```

Separately, test `using Item = Seq::Item<V>;` in an out-of-class definition of `Seq<T>::Reader<V>` where `Seq` declares `template<bool> using Item = T;`. A plain `using Alias = T::type;` already works in C++20. Inspect `kTypeOnly` and `typename_implied` in `syntax/parser_specifiers.rs` and the owner check in `sema/analyzer_types/specifiers.rs`. Distinguish known types from [dependent names in type-only contexts](https://timsong-cpp.github.io/cppwp/n4950/temp.res). Preserve errors in ambiguous expression contexts. Recheck GCC 13 `chunk_view` and `join_with_view` with unmodified headers. Run actual view iteration after include-only success.

**Aggregate class template argument deduction.** In `sema/class_deduction.rs` and `sema/class_deduction_guides.rs`, form the [aggregate deduction candidate](https://timsong-cpp.github.io/cppwp/n4950/over.match.class.deduct) only for eligible C++20+ calls with nonempty initialization and no user-defined guide. Derive parameters from the actual initializer, respecting bases, designators, brace elision, dependent elements, arrays and packs. Feed the candidate to existing deduction and ranking. Keep it local to this query. The shared `class_deduction_sets_` cache is keyed by class and cannot hold an initializer-specific candidate.

Test a single field, a nested array with deduced bound, different shapes in both orders, explicit-guide suppression, the copy candidate, ambiguity and a header-free analogue of Finite's enum descriptor. Retain C++17 behavior. Keep `__cpp_deduction_guides` at its existing value until alias deduction also meets the [feature-test contract](https://en.cppreference.com/w/cpp/feature_test.html).

## 4. Introduce an opt-in C++23 profile

Start the mode plumbing alongside steps 1–3 to make hosted testing possible. Publish the initial profile after those correctness gates and the hosted checks pass. Track formatting and explicit object parameters separately.

1. Extend `ReadLanguageMode` in `lex/language_mode.rs` for `c++23`, `gnu++23` and their `2b` spellings. Preserve strict versus GNU behavior. Carry edition 23 through token tools, preprocessing, parsing, semantic analysis, the source driver, batch workers and target probes. The parser currently carries flags through C++20. Derive its C++23 flag once per unit. Semantic analysis already stores the edition.
2. Use `202302L` for `__cplusplus` in the new mode in `preprocess/preprocessor/directives.rs`. Select feature values in `preprocess/macro/feature_probes/recognition.rs`. Audit built-in macro filtering in the driver. GCC 13's `<expected>` also checks `__cpp_concepts >= 202002L`. Raise it for this profile only after the constrained special-member checks in section 2. Leave library macros to the headers. Test strict and GNU spellings, old editions, invalid flags and alternating standards in one batch.
3. Extend the C++ sidecar allowlist in [CppgmBatchWorker.pm](../validation/suite/scripts/CppgmBatchWorker.pm) for canonical `c++23` and `gnu++23`. Cover aliases through command-line tests. Use the existing `.t`, `.cxx-standard` and Perl runners. Keep ordinary C++20 cases running explicitly in that mode.
4. Exercise `expected`, `unexpected`, `is_scoped_enum_v`, `to_underlying`, `byteswap`, `ranges::contains`, `string_view::contains` and a nonexecuted `unreachable` branch. Pin GCC 13.3 for the first hosted job. Distinguish `<algorithm>` from including `<ranges>` and constructing views. Document the tested host and unsupported features in the user guide and driver help.

## 5. Make format checking work without weakening constant evaluation

* **C++20 virtual calls.** Including `<format>`, constructing the checking scanner and running `std::vformat` all worked independently. Evaluating GCC 13's scanner on `"{}"` failed at `format:3525` on the virtual call. A header-free base with a pure virtual `constexpr` member, a wrapper calling it and a derived override fails the same way. Start there. [constant_statements.rs](../crates/frontend-cpp/src/sema/constant_statements.rs) explicitly rejects virtual calls in several paths.
* Resolve the final overrider from the live constant object's known dynamic type, subobject path and construction phase. Reuse `sema/analyzer_virtual.rs` and existing layout facts. Adjust the receiver before invoking through the normal interpreter. Keep direct calls cheap. Cover member pointers, conversions, qualified calls, unknown dynamic types, expired objects, non-constant overrides and pre-C++20 rejection. Respect the [constant expression rules](https://timsong-cpp.github.io/cppwp/n4950/expr.const). Surface the first failure at the diagnostic boundary from `sema/immediate_functions.rs` without eagerly rendering failed substitutions.
* **C++23 placeholder casts.** The report's secondary failure at `basic_string.tcc:599` uses `auto(expr)`. Both `auto(x)` and `auto{x}` fail independently in the scratch mode. In `sema/analyzer_expressions/member_access.rs`, route [placeholder casts](https://timsong-cpp.github.io/cppwp/n4950/expr.type.conv) through shared deduction and initialization. Test value results, reference and cv removal, array decay, single evaluation, copy/move effects and invalid arity. Only then expose `__cpp_auto_cast=202110L` in C++23.
* Recheck valid and invalid format strings, literal text, integer substitution, escaping and exact runtime output. Keep `consteval` intact. Reduce further failures independently. GCC 13 lacks `<print>`. GCC 15.2 printed 42, while the scratch compiler using GCC 15 headers reached an immediate-conversion failure. Add that hosted check after formatting works.

Use this constant-evaluation test before retrying the full header. The active object has a known type and the override returns 25.

```cpp
struct Reader {
    virtual constexpr int read() const = 0;
    constexpr int run() const { return read(); }
};
struct Meter : Reader {
    constexpr int read() const override { return 25; }
};
static_assert(Meter{}.run() == 25);
int main() {}
```

## 6. Support explicit object parameters as a separate extension

The report found these uses outside the original 15 files. Start with named members such as `int read(this auto& self)` and then recursive generic lambdas. Represent the explicit first parameter in the parsed declarator. Reuse abbreviated-template invention, constraints, overload resolution and lambda call-operator analysis. Carry the selected receiver through lowering once, with no extra implicit object argument.

Test const and derived receivers, lvalue/rvalue deduction, recursion, ordinary function pointers, mangling and mixed-object calls. Reject misplaced parameters, packs, static or virtual declarations, conflicting qualifiers and implicit uses of `this`. Verify [explicit object parameter rules](https://timsong-cpp.github.io/cppwp/n4950/dcl.fct) with Clang. Clang 22 ran both minimal cases and GCC 13 rejected both. Advertise `__cpp_explicit_this_parameter=202110L` only after the supported semantics and ABI pass.

## Delivery and performance

Land small changes with their regressions. Steps 1 and 2 have priority and can ship independently of the new mode. The two template fixes, constant interpreter and edition plumbing can proceed separately. Require the initialization and template tests before promoting the Finite sample. Require formatting before claiming the full generated wrapper compiles.

| Checkpoint | Evidence |
| --- | --- |
| Each fix | Fresh, header-free tests under the relevant [feature](../assignments/feature-map.md). Use `class-layout`, `constant-evaluation`, `template-specialization`, `template-deduction`, `auto-lambdas-and-range-for` and `hosted-extensions`. Check diagnostics, constant results, object execution at both optimization levels and side effects. Keep exact semantic and work-counter assertions in maintainer tests. |
| Hosted integration | Use `standard-header-compilation` and `standard-header-linkage` for real headers. Run the existing hosted matrix. Keep toolchain-specific requirements in dedicated jobs. Check generated glue with both GCC and urc, preserve success and exception callbacks and verify exactly one cleanup before reporting an error. Keep C++ exceptions inside the bridge. |
| Application replay | With authorized Finite sources at `ecbe7ee90`, record the GCC-passing file list and flags first. Compile those same files with urc and report each first failure. Keep all 13 control failures separate. Run CSV quoting and error locations, span and projection checks, ellipse geometry and enum metadata. Record wrapper object emission, linking and execution separately. |
| Integration gate | Run `make quality`, debug and release workspace tests, [active validation and historical checks](validation.md), including C, supported targets and native/WASI bootstrap. Compare unaffected LowIR, objects, diagnostics and deterministic work counters. Review intentional corrections individually. Keep the historical fixtures, pins and accepted differences fixed. |

### Cost baseline

On the Xeon E5-2696 v4 host, I pinned the published binary to CPU 20, warmed each input and took the median of five compilations with `perf stat -e cycles:u,instructions:u`. I used the GCC 13.3 include paths explicitly, the verified [PA36 workload and flags](../validation/suite/compiler-performance/README.md#the-workload), and separate C++20 files containing one include and an empty `main`. The table gives both user cycles and retired user instructions in millions. Each set produced identical objects.

| Input | O0 cycles | O0 instructions | O3 cycles | O3 instructions |
| --- | ---: | ---: | ---: | ---: |
| Frozen semantic workload | 2,943 | 2,862 | 7,554 | 8,450 |
| `<ranges>` | 368 | 467 | 362 | 470 |
| `<format>` | 496 | 635 | 501 | 638 |

These are orientation measurements on a shared host. Rebuild both sides under the same settings for a change decision. The scratch debug build supplies no timing evidence.

* **Each change.** Interleave baseline and candidate on a pinned core. Compare syntax-only, `-O0`, `-O3` and the two header inputs. Collect `--stats` separately. For the frozen `-O0` case v0.14.5 recorded 31,467 specializations, 21,518 constant evaluations, 38,039 resolutions and 174,683 candidates. Investigate unrelated work increases and changes in peak RSS. Keep release builds free of PGO.
* **Scaling.** Double aggregate width with sparse designators, independent template families, repeated CTAD shapes and constant calls. Check candidate visits, allocations and completed facts. Expect costs to follow visited elements, matching declarations and actual calls. Avoid global invalidation, repeated scans from the first member and any extra per-expression lookup in ordinary code.
* **Before merging hot changes.** Apply the [project performance review](change-review.md#compiler-build-options) across 32 link layouts and four rounds, including syntax, native, indexing and Wasm workloads. Investigate increases over 0.3% with uncertainty. Preserve the 2% per-workload freeze budget and 5% native O0/O3 bound against matched CPPGM. Check the actual release binary too. Compare newly supported programs with their first correct build. Record runtime and code size separately from compiler cost.
