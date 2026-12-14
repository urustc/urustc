// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local]: dereferencing a
// constexpr local pointer reads the pointer's value at once, so a local
// class may use it without odr-using the automatic variable.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int beacon = 41;
int main() {
  constexpr int* spot = &beacon;
  struct finder { int read() { return *spot; } };
  return finder().read() == 41 ? 0 : 1;
}
