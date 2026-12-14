// N3485 11.1p4 [class.access.spec]: the access of a redeclared member must
// match its first declaration; this holds for a scoped enumeration whose
// definition follows its opaque declaration under a different access.
// SPDX-License-Identifier: Apache-2.0
// expect reject
class palette {
public:
  enum class tint : int;
private:
  enum class tint : int {};
};
