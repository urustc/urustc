// N3485 7.2p4 [dcl.enum]: an opaque member enumeration may be defined later
// at namespace scope through its class-qualified name. The enumeration and
// its enumerator stay members of the class.
// SPDX-License-Identifier: Apache-2.0
struct device {
  enum status : int;
};
enum device::status : int { ready };
int main() { return 0; }
