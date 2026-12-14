// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const], 5.2.5 [expr.ref]: an
// empty-class member of a non-const object can be copied in a constant
// expression; naming the member reads no value.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct container { int count; blank marker; };
container shared_container;
constexpr blank frozen = shared_container.marker;
int main() { return 0; }
