// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local]: reading the value of a
// constexpr double local from a local class's member function applies the
// lvalue-to-rvalue conversion at once, so the automatic variable is not
// odr-used.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int main() {
  constexpr double ratio = 2.5;
  struct gauge { double read() { return ratio; } };
  return gauge().read() == 2.5 ? 0 : 1;
}
