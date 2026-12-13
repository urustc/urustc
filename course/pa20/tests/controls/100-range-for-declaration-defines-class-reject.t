// N3485 6.5.4p2 [stmt.ranged]: the decl-specifiers of a
// for-range-declaration are limited, and the course rejects a
// class-specifier that defines a class there.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int main() {
  int readings[2] = {3, 4};
  for (struct local_tally { local_tally(int) {} } entry : readings) {}
  return 0;
}
