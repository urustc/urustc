// N3485 12.8p8 [class.copy], 5.2.11 [expr.const.cast], 5.19p2 [expr.const]:
// casting a volatile empty object to a reference to const non-volatile
// makes the implicit copy constructor viable; the copy reads nothing, so no
// volatile access happens.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
volatile blank shaky_blank;
constexpr blank frozen = const_cast<const blank&>(shaky_blank);
int main() { return 0; }
