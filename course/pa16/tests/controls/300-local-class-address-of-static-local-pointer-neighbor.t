// N3485 9.8p1 [class.local], 3.7.1 [basic.stc.static]: the local-class
// restriction covers only automatic variables, so a member function may
// take the address of a static local pointer.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int beacon = 41;
int main() {
  static int* spot = &beacon;
  struct finder { int** where() { return &spot; } };
  return **finder().where() == 41 ? 0 : 1;
}
