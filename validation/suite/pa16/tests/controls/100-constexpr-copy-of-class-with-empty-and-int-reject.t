// N3485 5.19p2 [expr.const], 12.8p16 [class.copy]: a class with an empty
// member and an int member reads the int when copied, and the int of a
// non-const global is not a constant.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct blank {};
struct mixed { blank core; int amount; };
mixed shared_mixed;
constexpr mixed frozen = shared_mixed;
