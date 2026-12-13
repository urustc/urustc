// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local]: returning a constexpr
// local pointer to data member as a reference to a const pointer-to-member
// binds a reference to the variable, an odr-use that a local class may not
// make.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct gauge { int level; };
int main() {
  constexpr int gauge::* field = &gauge::level;
  struct leaker { int gauge::* const& expose() { return field; } };
  return 0;
}
