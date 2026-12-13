// N3485 focus: 7.1p1 [dcl.spec], 11.3 [class.friend]: inside a friend
// declaration an attribute-specifier-seq cannot sit between the friend
// specifier and the type specifier that follows it.
// SPDX-License-Identifier: Apache-2.0
struct gate {
  friend [[audit::trace]] int inspect();
};
