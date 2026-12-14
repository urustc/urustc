// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local]: returning a reference to
// a constexpr local pointer binds a reference to the variable, an odr-use
// that a local class may not make.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int beacon = 41;
int main() {
  constexpr int* spot = &beacon;
  struct finder { int* const& where() { return spot; } };
  return 0;
}
