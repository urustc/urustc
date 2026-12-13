// N3485 5.19p2 [expr.const], 7.1.5 [dcl.constexpr]: when the selected copy
// constructor is user-provided and not constexpr, the copy calls a
// non-constexpr function and cannot appear in a constant expression.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct chatty {
  constexpr chatty() {}
  chatty(const chatty&) {}
};
chatty shared_chatty;
constexpr chatty frozen = shared_chatty;
