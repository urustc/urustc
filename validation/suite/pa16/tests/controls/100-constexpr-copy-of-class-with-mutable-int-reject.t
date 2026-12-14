// N3485 5.19p2 [expr.const] as revised by CWG 1405: copying a constexpr
// object reads its mutable int member, and a constant expression may not
// read a mutable subobject.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct blank {};
struct mixed { blank core; mutable int amount; };
constexpr mixed original = { blank(), 4 };
constexpr mixed duplicate = original;
