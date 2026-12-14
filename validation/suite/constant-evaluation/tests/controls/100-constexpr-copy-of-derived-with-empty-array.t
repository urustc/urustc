// N3485 12.8p15-p16 [class.copy], 5.19p2 [expr.const]: a class deriving from
// a class with one empty member and adding an array of empty objects has
// only empty subobjects, so its copy reads nothing.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct shell { blank core; };
struct layered : shell { blank extras[2]; };
layered shared_layered;
constexpr layered frozen = shared_layered;
int main() { return 0; }
