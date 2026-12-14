// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const], 5.2.1 [expr.sub]:
// the second element of a non-const array of empty objects can be copied in
// a constant expression, because the copy reads nothing.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
blank blank_pair[2];
constexpr blank frozen = blank_pair[1];
int main() { return 0; }
