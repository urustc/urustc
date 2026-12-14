// N3485 8.5.4p3 [dcl.init.list], 8.5.1p7 [dcl.init.aggr]: with two
// elements the single-element rule does not apply, and an empty aggregate
// cannot take any initializer-clause.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct hollow {};
int main() {
  hollow origin;
  hollow replica{origin, origin};
  (void)replica;
  return 0;
}
