// N3485 8.5.4p3 [dcl.init.list], 8.5.1 [dcl.init.aggr]: in a doubly-braced
// list the outer list has one element that is itself a list, so aggregate
// initialization applies and the inner list must initialize the int member
// from a class object, which is ill-formed.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct reading { int level; };
int main() {
  reading origin = {3};
  reading replica{{origin}};
  return replica.level;
}
