// N3485 12.2p5 [class.temporary], 5.19p2 [expr.const], 12.8 [class.copy]: a
// namespace-scope const reference bound to an empty temporary extends its
// lifetime with static storage duration, and a constexpr object may be
// copied through that reference.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
const blank& held_blank = blank();
constexpr blank frozen = held_blank;
int main() { return 0; }
