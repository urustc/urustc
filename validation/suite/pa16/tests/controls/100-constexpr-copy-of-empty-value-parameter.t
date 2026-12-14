// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const]: a by-value parameter
// is an object, not a reference, and copying an empty one reads nothing, so
// a constexpr local can be initialized from it in an ordinary function.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
int absorb(blank incoming) {
  constexpr blank frozen = incoming;
  (void)frozen;
  return 0;
}
int main() { return absorb(blank()); }
