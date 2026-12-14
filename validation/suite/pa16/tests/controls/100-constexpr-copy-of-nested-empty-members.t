// N3485 12.8p15-p16 [class.copy], 5.19p2 [expr.const]: a class holding a
// member of a class with one empty member, plus an empty member of its own,
// has nothing to read when copied.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct shell { blank core; };
struct nest { shell inner; blank own; };
nest shared_nest;
constexpr nest frozen = shared_nest;
int main() { return 0; }
