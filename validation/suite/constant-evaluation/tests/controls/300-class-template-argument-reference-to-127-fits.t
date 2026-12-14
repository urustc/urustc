// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const], 8.5.4p7
// [dcl.init.list]: the value 127 read through the conversion function's
// reference fits in signed char, so the argument is accepted.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
constexpr int edge_value = 127;
struct refers { constexpr operator const int&() const { return edge_value; } };
template<signed char C> struct small_box { static const signed char value = C; };
static_assert(small_box<refers{}>::value == 127, "argument is 127");
int main() { return 0; }
