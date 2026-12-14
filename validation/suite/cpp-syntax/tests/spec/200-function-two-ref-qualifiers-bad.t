// N3485 focus: 8p4 [dcl.decl] parameters-and-qualifiers, 8.3.5 [dcl.fct]:
// a function declarator accepts one optional ref-qualifier after its
// cv-qualifier-seq. A second ref-qualifier is a syntax error.
// SPDX-License-Identifier: Apache-2.0
struct meter {
  int reading() const && &;
};
