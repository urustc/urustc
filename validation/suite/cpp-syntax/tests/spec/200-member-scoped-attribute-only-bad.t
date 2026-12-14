// N3485 focus: 9.2p1 and 9.2p7 [class.mem]: an attribute-specifier-seq
// cannot form a member-declaration on its own; a scoped attribute with no
// member-declarator-list before the semicolon is a syntax error.
// SPDX-License-Identifier: Apache-2.0
struct crate {
  [[audit::orphan]];
};
