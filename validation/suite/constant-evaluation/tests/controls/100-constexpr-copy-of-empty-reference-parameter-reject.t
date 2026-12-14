// N3485 5.19p2 [expr.const]: an id-expression naming a reference that has
// no preceding initialization by a constant expression is not a core
// constant expression, so copying an empty object through a reference
// parameter cannot initialize a constexpr local.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct blank {};
int absorb(blank& incoming) {
  constexpr blank frozen = incoming;
  (void)frozen;
  return 0;
}
int main() { return 0; }
