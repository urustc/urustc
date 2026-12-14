// N3485 focus: 7.1p1 [dcl.spec]: an attribute-specifier-seq in a
// decl-specifier-seq may follow only the last decl-specifier. Placed between
// the typedef specifier and the class-specifier it is a syntax error.
// SPDX-License-Identifier: Apache-2.0
typedef [[layout::packed]] struct { int width; } extent;
