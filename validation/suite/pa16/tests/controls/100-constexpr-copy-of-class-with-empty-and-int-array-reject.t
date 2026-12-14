// N3485 5.19p2 [expr.const], 12.8p16 [class.copy]: copying a class with an
// array of three ints reads each element, so a non-const global source is
// not a constant expression.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct blank {};
struct mixed { blank core; int amounts[3]; };
mixed shared_mixed;
constexpr mixed frozen = shared_mixed;
