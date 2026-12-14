// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const]: a
// floating-to-integral conversion is never allowed in a converted constant
// expression, so a class converting to double cannot be an int argument.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct gives_real { constexpr operator double() const { return 3.0; } };
template<int N> struct int_box {};
int_box<gives_real{}> holder;
