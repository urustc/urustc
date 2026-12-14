// N3485 12.8p15-p16 [class.copy], 5.19p2 [expr.const]: passing a non-const
// global whose only member is empty by value to a constexpr function reads
// nothing, so the call can be checked by a static assertion.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct shell { blank core; };
constexpr int weigh(shell) { return 6; }
shell shared_shell;
static_assert(weigh(shared_shell) == 6, "the by-value copy reads nothing");
int main() { return 0; }
