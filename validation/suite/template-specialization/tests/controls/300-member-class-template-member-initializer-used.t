// N3485 9.2 [class.mem], 12.6.2 [class.base.init], 14.7.1 [temp.inst]: the
// implicit default constructor of a member class template specialization
// applies the default member initializer with the specialization's value.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct registry {
  template<int N> struct entry { int value = N; };
};
int main() {
  registry::entry<6> item;
  return item.value == 6 ? 0 : 1;
}
