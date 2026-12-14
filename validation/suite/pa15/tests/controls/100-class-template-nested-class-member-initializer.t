// N3485 9.2 [class.mem], 12.6.2 [class.base.init], 14.7.1 [temp.inst]: an
// ordinary class nested in a class template takes its default member
// initializer from the enclosing template's argument when that nested class
// of a specialization is used.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<int Seed> struct garden {
  struct bed { int rows = Seed; };
};
int main() {
  garden<5>::bed plot;
  return plot.rows == 5 ? 0 : 1;
}
