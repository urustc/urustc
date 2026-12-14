// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const], 8.5.4p7
// [dcl.init.list]: 256 does not fit in unsigned char, so the converted
// constant expression for an unsigned char parameter narrows.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<int V> struct yields { constexpr operator int() const { return V; } };
template<unsigned char C> struct byte_box {};
byte_box<yields<256>{}> holder;
