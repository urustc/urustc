// N3485 5.19p2 [expr.const] as revised by CWG 1405: the implicit copy
// constructor reads every member, and a constant expression may not read a
// mutable subobject of a constexpr object.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct shelf {
  mutable int slot;
  constexpr shelf() : slot() {}
};
constexpr shelf original{};
constexpr shelf duplicate = original;
