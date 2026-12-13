// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467, 5.19 [expr.const]: a
// braced list holding a prvalue of the same class initializes the constexpr
// object from that prvalue.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct reading { int level; };
constexpr reading duplicate{reading{9}};
static_assert(duplicate.level == 9, "member copied");
int main() { return duplicate.level == 9 ? 0 : 1; }
