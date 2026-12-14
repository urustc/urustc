// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const], 12.2p5
// [class.temporary]: a constexpr function may return its const reference
// parameter bound to a temporary; the temporary lives to the end of the
// full-expression, and copying it reads nothing.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
constexpr const blank& pass_through(const blank& item) { return item; }
constexpr blank frozen = pass_through(blank());
int main() { return 0; }
