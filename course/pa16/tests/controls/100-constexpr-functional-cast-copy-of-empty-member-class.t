// N3485 12.8p15-p16 [class.copy], 5.2.3 [expr.type.conv], 5.18 [expr.comma],
// 5.19p2 [expr.const]: inside a constexpr function a functional cast makes
// a temporary copy of a parameter with only an empty member; the copy reads
// nothing, so the comma expression stays constant.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct shell { blank core; };
constexpr int touch(shell item) { return (shell(item), 8); }
static_assert(touch(shell()) == 8, "the temporary copy reads nothing");
int main() { return 0; }
