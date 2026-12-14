// N3485 focus: 7.5p2 [dcl.link]: a linkage-specification names its language
// with a string-literal. A string literal carrying a ud-suffix is a
// user-defined-literal, not a string-literal, so it cannot name a linkage.
// SPDX-License-Identifier: Apache-2.0
extern "C"_abi {
  int bridge(int);
}
