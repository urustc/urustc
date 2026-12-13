// N3485 5.1.2p11-p12 [expr.prim.lambda], 3.2p2 [basic.def.odr]: comparing
// the address of a constexpr local pointer with nullptr odr-uses the
// variable, and a lambda without a capture-default cannot capture it.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int stored_value = 12;
int main() {
  constexpr int* spot = &stored_value;
  bool present = []() { return &spot != nullptr; }();
  return present ? 0 : 1;
}
