// N3485 5.19p2 [expr.const], 12.8p16 [class.copy]: copying a class with an
// int member reads that member, and a non-const global's member is not a
// constant, so the copy is not a constant expression.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct filled { int amount; };
filled shared_filled = {5};
constexpr filled frozen = shared_filled;
