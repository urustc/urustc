// N3485 12.8p15-p16 [class.copy], 5.19p2 [expr.const] with CWG 1405: a
// mutable member of empty class type holds no value, so copying the
// enclosing class still reads nothing.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct loose_shell { mutable blank core; };
loose_shell shared_shell;
constexpr loose_shell frozen = shared_shell;
int main() { return 0; }
