// N3485 7.2p4 [dcl.enum]: an enum-specifier with a qualified name must
// refer to an enumeration declared earlier directly in the named class or
// namespace, and the definition must appear in a namespace that encloses
// that declaration. Defining the member enumeration with its qualified name
// inside the class itself is ill-formed.
// SPDX-License-Identifier: Apache-2.0
struct device {
  enum status : int;
  enum device::status : int { ready };
};
