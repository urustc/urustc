// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const], 7.1.5 [dcl.constexpr]:
// passing a non-const empty object by value to a constexpr function copies
// it without reading anything, so the call is a constant expression.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
constexpr int weigh(blank) { return 17; }
blank shared_blank;
constexpr int weight = weigh(shared_blank);
int main() { return weight == 17 ? 0 : 1; }
