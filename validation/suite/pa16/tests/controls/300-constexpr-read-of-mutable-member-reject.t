// N3485 5.19p2 [expr.const] as revised by CWG 1405: reading the mutable
// member of a constexpr local is not allowed in a constant expression.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct shelf { mutable int slot = 3; };
int main() {
  constexpr shelf stock{};
  constexpr int count = stock.slot;
  return count;
}
