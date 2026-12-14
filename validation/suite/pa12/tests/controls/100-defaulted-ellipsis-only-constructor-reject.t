// N3485 8.4.2p1 [dcl.fct.def.default], 12.1p5 [class.ctor]: a constructor
// whose whole parameter list is an ellipsis does not have the declared type
// of an implicit default constructor and cannot be defaulted.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct cell {
  cell(...) = default;
};
