// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const], 8.5.4p7
// [dcl.init.list]: a class object used as a template argument for a signed
// char parameter must form a converted constant expression; after its
// constexpr conversion to int only non-narrowing integral conversions are
// allowed, and 1000 does not fit in signed char.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<int V> struct yields { constexpr operator int() const { return V; } };
template<signed char C> struct small_box {};
small_box<yields<1000>{}> holder;
