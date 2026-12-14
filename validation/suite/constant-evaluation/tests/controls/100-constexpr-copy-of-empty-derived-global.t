// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const]: a class derived from
// an empty class is itself empty, and its implicit copy constructor reads
// nothing, so a non-const global of it can be copied into a constexpr
// object.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct derived_blank : blank {};
derived_blank shared_derived;
constexpr derived_blank frozen = shared_derived;
int main() { return 0; }
