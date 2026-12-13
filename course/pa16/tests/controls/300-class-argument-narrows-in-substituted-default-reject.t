// N3485 14.3.2p5 [temp.arg.nontype], 14.1 [temp.param], 8.5.4p7
// [dcl.init.list]: a default template argument that brace-value-initializes
// the first parameter's type is substituted when the specialization is
// named; with a class yielding 1000 the unnamed signed char parameter's
// argument narrows.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<int V> struct yields { constexpr operator int() const { return V; } };
template<typename T, signed char = T{}> struct tagged {};
tagged<yields<1000>> holder;
