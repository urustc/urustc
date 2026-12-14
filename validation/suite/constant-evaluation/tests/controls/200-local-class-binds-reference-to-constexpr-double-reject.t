// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local]: binding a reference to a
// constexpr local is an odr-use, and a local class may not odr-use an
// automatic variable of the enclosing function.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int main() {
  constexpr double ratio = 2.5;
  struct gauge { const double& read() { return ratio; } };
  return 0;
}
