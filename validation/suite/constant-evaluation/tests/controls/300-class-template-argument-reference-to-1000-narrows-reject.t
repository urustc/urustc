// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const]: when the
// constexpr conversion function returns a reference to a constant, the
// value read through it still has to fit, and 1000 narrows to signed char.
// SPDX-License-Identifier: Apache-2.0
// expect reject
constexpr int big_value = 1000;
struct refers { constexpr operator const int&() const { return big_value; } };
template<signed char C> struct small_box {};
small_box<refers{}> holder;
