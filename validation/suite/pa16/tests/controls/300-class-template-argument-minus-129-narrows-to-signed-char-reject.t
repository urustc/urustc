// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const], 8.5.4p7
// [dcl.init.list]: -129 lies below the range of signed char, so converting
// the class object's value to the parameter type narrows.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<int V> struct yields { constexpr operator int() const { return V; } };
template<signed char C> struct small_box {};
small_box<yields<-129>{}> holder;
