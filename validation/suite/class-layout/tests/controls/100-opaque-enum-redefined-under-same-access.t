// N3485 11.1p4 [class.access.spec]: when an opaque member enumeration is
// later defined under the same access, the redeclaration is well-formed.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
class palette {
private:
  enum tint : int;
  enum tint : int {};
};
int main() { return 0; }
