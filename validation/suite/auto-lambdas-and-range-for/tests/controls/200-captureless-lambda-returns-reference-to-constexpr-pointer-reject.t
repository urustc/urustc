// N3485 5.1.2p11-p12 [expr.prim.lambda], 3.2p2 [basic.def.odr]: returning a
// constexpr local pointer as a reference to a const pointer binds a
// reference to the variable, an odr-use that a capture-less lambda cannot
// make.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int stored_value = 12;
int main() {
  constexpr int* spot = &stored_value;
  (void)[]() -> int* const& { return spot; };
  return 0;
}
