// N3485 8.4.2p1 [dcl.fct.def.default], 12.8p2 [class.copy]: an ellipsis
// changes a function's declared type, so a constructor taking a const
// reference to its class followed by an ellipsis cannot be defaulted.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct cell {
  cell(const cell&, ...) = default;
};
