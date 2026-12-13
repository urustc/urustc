// N3485 12.8p15-p16 [class.copy], 5.19p2 [expr.const]: four members of a
// class that itself holds one empty member are all empty subobjects, so the
// memberwise copy reads nothing.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct shell { blank core; };
struct quartet { shell first, second, third, fourth; };
quartet shared_quartet;
constexpr quartet frozen = shared_quartet;
int main() { return 0; }
