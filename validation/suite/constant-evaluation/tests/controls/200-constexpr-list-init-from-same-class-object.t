// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467, 5.19 [expr.const]: a
// constexpr aggregate direct-list-initialized from one constexpr object of
// its own type is a constant copy of it.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct reading { int level; };
constexpr reading original = {9};
constexpr reading duplicate{original};
static_assert(duplicate.level == 9, "member copied");
int main() { return duplicate.level == 9 ? 0 : 1; }
