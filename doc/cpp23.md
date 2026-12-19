# Trying C++23 with urc

urustc v0.14.6 adds an experimental C++23 profile. Select it explicitly with
`-std=c++23` or `-std=gnu++23`. The spellings `c++2b` and `gnu++2b` work too.
The default dialect is unchanged. Use `-std=c++20` to get the C++20 fixes
without enabling C++23.

For example, this member takes its receiver by reference. A pointer to the
member is an ordinary function pointer.

```cpp
struct Counter {
    int value = 0;
    int add(this Counter& self, int n) { return self.value += n; }
};

int main() {
    Counter c;
    int (*add)(Counter&, int) = &Counter::add;
    return add(c, 4) != 4 || c.add(3) != 7;
}
```

Save the example as `counter.cc` and run it on a native host with a C++ toolchain.

```sh
urc -std=c++23 -O3 counter.cc -o counter
./counter
```

## Language support

* `auto(x)` and `auto{x}` deduce a value type and evaluate the expression once.
* Explicit object parameters work in named members and recursive generic
  lambdas. Use the named receiver to access members.
* C++23 reports `__cplusplus=202302L`, `__cpp_concepts=202002L`,
  `__cpp_auto_cast=202110L` and `__cpp_explicit_this_parameter=202110L`.
  The host headers supply library feature macros. The deduction guide macro
  stays at its previous value because alias template deduction is incomplete.

Several fixes also apply in C++20. Designated initialization now preserves
omitted bases and default member initializers in declaration order. Explicit
empty braces still request value initialization. Aggregate templates can deduce
arguments from the supplied elements, including array bounds. Nested definitions
in constrained specializations and enclosing alias templates work in more cases.
The compiler selects eligible special members for destruction, triviality and
argument passing. Constant evaluation can dispatch virtual calls on live
objects with a known dynamic type, including calls during construction.

## Hosted checks and limits

The profile covers part of C++23. Header availability and behavior depend on
the host toolchain. On Linux x86-64, the tests use unmodified libstdc++ 13.3
for `std::expected`, enum metadata, `byteswap`, `contains`, `chunk`, `join_with`
and `std::format`. They check that malformed constant format strings are
rejected. The separate `std::print` example needs newer headers and was tested
with libstdc++ 15.2. Other library versions and operations can still fail.

Run the hosted checks from a checkout or the source-with-tests archive.
The first command also exchanges `std::expected<int, int>` values with GCC.
The second exchanges explicit object members with Clang. Each compiler takes
a turn providing and calling the functions at both `-O0` and `-O3`.

```sh
python3 tools/check_cpp23.py target/release/urc --gcc g++-13
python3 tools/check_cpp23.py target/release/urc --gcc g++-15 --print-only --clang clang++-22
```

The [implementation plan](cpp23-plan.md) describes the original Finite report
and the application-level validation still to do. The independent checks do
not establish how many Finite translation units compile or whether its full
generated bridge links.
