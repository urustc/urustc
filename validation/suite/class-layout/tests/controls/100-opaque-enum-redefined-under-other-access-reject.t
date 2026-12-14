// N3485 11.1p4 [class.access.spec]: a member redeclared within its class
// definition must keep the access of its first declaration. Defining an
// opaque enumeration counts as redeclaring it, so moving the definition from
// public to private is an access mismatch.
// SPDX-License-Identifier: Apache-2.0
// expect reject
class palette {
public:
  enum tint : int;
private:
  enum tint : int {};
};
