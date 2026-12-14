// N3485 5.19p2 [expr.const], 9.5 [class.union]: when the union's empty
// member is active, reading its int member in a constant expression is an
// lvalue-to-rvalue conversion of an inactive member.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct blank {};
union either {
  blank none;
  int number;
  constexpr either() : none() {}
};
struct carrier { either payload; };
constexpr carrier original = { either() };
constexpr carrier duplicate = original;
static_assert(duplicate.payload.number == 11, "inactive member read");
