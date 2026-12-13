// N3485 focus: 7p1 [dcl.dcl], 9p1 [class], 9.2p1 [class.mem], 7.1p1
// [dcl.spec]: an attribute-specifier-seq may begin a namespace-scope
// simple-declaration, follow the class-key, begin a member-declaration and
// follow a complete decl-specifier-seq.
// SPDX-License-Identifier: Apache-2.0
[[audit::first]] int tally;
struct [[audit::second]] ledger {
  [[audit::third]] int opening;
  int [[audit::fourth]] closing;
};
int main() { return 0; }
