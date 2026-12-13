// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const]: the implicit copy
// constructor of an empty class is trivial and constexpr and reads no
// member, so copying even a non-const object performs no lvalue-to-rvalue
// conversion and is a constant expression.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
blank shared_blank;
constexpr blank frozen = shared_blank;
int main() { return 0; }
