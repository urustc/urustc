// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local], 5.19p2 [expr.const]:
// reading the value of a constexpr local of a scoped enumeration type from a
// member function of a local class applies the lvalue-to-rvalue conversion
// at once, so it is not an odr-use of the automatic variable.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
enum class signal { amber = 6 };
int main() {
  constexpr signal chosen = signal::amber;
  struct relay { signal fetch() { return chosen; } };
  return relay().fetch() == signal::amber ? 0 : 1;
}
