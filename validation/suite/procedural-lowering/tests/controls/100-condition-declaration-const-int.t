// N3485 6.4p1 [stmt.select]: a condition may declare a variable. The course
// allows only type specifiers, cv-qualifiers and constexpr among its
// decl-specifiers, so a const-qualified int is accepted and the controlled
// statement sees its value.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int main() {
  if (const int width = 9)
    return width == 9 ? 0 : 1;
  return 2;
}
