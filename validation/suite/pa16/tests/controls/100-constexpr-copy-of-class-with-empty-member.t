// N3485 12.8p15-p16 [class.copy], 5.19p2 [expr.const]: a class whose only
// member is an empty-class object is copied without reading any value, so a
// non-const global of it can initialize a constexpr object.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct shell { blank core; };
shell shared_shell;
constexpr shell frozen = shared_shell;
int main() { return 0; }
