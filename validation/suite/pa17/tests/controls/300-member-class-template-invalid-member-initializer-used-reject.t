// N3485 12.6.2 [class.base.init], 14.7.1 [temp.inst]: default-constructing
// the specialization uses its default member initializer, which names a
// static member that int does not have, so the instantiation is ill-formed.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct registry {
  template<typename T> struct probe { int value = T::amount; };
};
int main() {
  registry::probe<int> item;
  return item.value;
}
