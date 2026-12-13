// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local]: taking the address of a
// constexpr local pointer variable odr-uses it, which a local class may not
// do.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int beacon = 41;
int main() {
  constexpr int* spot = &beacon;
  struct finder { const void* where() { return &spot; } };
  return 0;
}
