// N3485 6.5.4 [stmt.ranged]: a range-based for may declare its loop
// variable with an existing class type, which is constructed from each
// element through a non-explicit converting constructor.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct tally {
  int amount;
  tally(int v) : amount(v) {}
};
int main() {
  int readings[2] = {3, 4};
  int sum = 0;
  for (tally entry : readings) sum += entry.amount;
  return sum == 7 ? 0 : 1;
}
