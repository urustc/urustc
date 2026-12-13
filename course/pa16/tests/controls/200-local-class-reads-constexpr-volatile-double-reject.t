// N3485 5.19p2 [expr.const], 3.2p2 [basic.def.odr], 9.8p1 [class.local]: a
// volatile variable cannot appear in a constant expression, so reading a
// constexpr volatile local from a local class odr-uses it.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int main() {
  constexpr volatile double ratio = 2.5;
  struct gauge { double read() { return ratio; } };
  return 0;
}
