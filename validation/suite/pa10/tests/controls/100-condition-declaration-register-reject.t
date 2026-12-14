// N3485 6.4p1 [stmt.select], compare 6.5.4p2 [stmt.ranged]: the course
// limits a condition's decl-specifiers to type specifiers, cv-qualifiers and
// constexpr. The register storage-class-specifier is not allowed there.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int main() {
  if (register int width = 9)
    return 0;
  return 2;
}
