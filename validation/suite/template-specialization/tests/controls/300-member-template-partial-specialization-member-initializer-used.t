// N3485 9.2 [class.mem], 14.5.5 [temp.class.spec], 14.7.1 [temp.inst]: a
// member class template's partial specialization applies its default member
// initializer, taken from the second argument, when an object is created.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct registry {
  template<int A, int B> struct pair_entry;
  template<int B> struct pair_entry<1, B> { int value = B; };
};
int main() {
  registry::pair_entry<1, 4> item;
  return item.value == 4 ? 0 : 1;
}
