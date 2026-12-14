// N3485 5.1.2p11-p12 [expr.prim.lambda], 3.2p2 [basic.def.odr]: taking the
// address of a constexpr local pointer is an odr-use, which a lambda with a
// by-reference capture-default handles by capturing the variable.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int stored_value = 12;
int main() {
  constexpr int* spot = &stored_value;
  int result = [&]() { return **&spot; }();
  return result == 12 ? 0 : 1;
}
