// N3485 8.5.4p3 [dcl.init.list], 8.5.1 [dcl.init.aggr]: the single-element
// rule needs the same class or a derived class. An object of an unrelated
// empty class cannot initialize an empty aggregate.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct left_side {};
struct right_side {};
int main() {
  left_side origin;
  right_side target{origin};
  (void)target;
  return 0;
}
