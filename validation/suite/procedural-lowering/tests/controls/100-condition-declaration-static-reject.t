// N3485 6.4p1 [stmt.select], compare 6.5.4p2 [stmt.ranged]: a
// storage-class-specifier may not appear in a condition's declaration, so
// a static variable cannot be declared there.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int main() {
  if (static int width = 9)
    return 0;
  return 2;
}
