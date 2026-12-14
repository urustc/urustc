// N3485 6.4p1 [stmt.select], 7.1.5 [dcl.constexpr]: constexpr is one of the
// decl-specifiers the course permits in a condition's declaration.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
constexpr int base_count() { return 4; }
int main() {
  if (constexpr int count = base_count())
    return count == 4 ? 0 : 1;
  return 2;
}
