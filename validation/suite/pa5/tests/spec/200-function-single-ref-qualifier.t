// N3485 focus: 8p4 [dcl.decl] parameters-and-qualifiers, 8.3.5 [dcl.fct]:
// each member function declarator may carry one ref-qualifier, either alone
// or after a cv-qualifier.
// SPDX-License-Identifier: Apache-2.0
struct meter {
  int reading() &;
  int reading() &&;
  int peek() const &;
};
int main() { return 0; }
