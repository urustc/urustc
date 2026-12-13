// N3485 focus: 9.2p1 and 9.2p7 [class.mem]: a member-declaration's
// attribute-specifier-seq appertains to the declared members, so it may not
// appear when the member-declarator-list is absent. An empty attribute
// followed only by a semicolon is not a member-declaration.
// SPDX-License-Identifier: Apache-2.0
struct crate {
  [[ ]];
};
