// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local]: calling through a
// constexpr local function pointer reads the pointer's value at once, so the
// local class does not odr-use it.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int doubled(int v) { return v * 2; }
int main() {
  constexpr int (*operation)(int) = doubled;
  struct runner { int run() { return operation(21); } };
  return runner().run() == 42 ? 0 : 1;
}
