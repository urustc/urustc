// N3485 5.19p2 [expr.const], 3.2p2 [basic.def.odr], 9.8p1 [class.local]: a
// const pointer that is not constexpr cannot appear in a constant
// expression, so using it from a local class odr-uses an automatic variable
// of the enclosing function, which a local class may not do.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int anchor;
int main() {
  int* const spot = &anchor;
  struct peeker { int* look() { return spot; } };
  return 0;
}
