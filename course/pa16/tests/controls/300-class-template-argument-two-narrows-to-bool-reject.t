// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const]: the course
// treats an integral-to-bool conversion in a converted constant expression
// like a narrowing check, accepting only 0 and 1, so 2 is rejected.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<int V> struct yields { constexpr operator int() const { return V; } };
template<bool B> struct flag_box {};
flag_box<yields<2>{}> holder;
