// N3485 5.1.2p11-p12 [expr.prim.lambda], 3.2p2 [basic.def.odr]: a
// capture-less lambda may read constexpr locals (a pointer to a global, a
// double and a function pointer) because each read applies the
// lvalue-to-rvalue conversion at once and is not an odr-use.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int stored_value = 10;
int five() { return 5; }
int main() {
  constexpr int* spot = &stored_value;
  constexpr double half = 0.5;
  constexpr int (*producer)() = five;
  double total = []() { return *spot + half + producer(); }();
  return total == 15.5 ? 0 : 1;
}
