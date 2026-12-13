// N3485 9.2 [class.mem], 12.6.2 [class.base.init], 14.7.1 [temp.inst]: with
// a type argument that has the named enumerator, the default member
// initializer is valid and is used by the implicit constructor.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct supply { enum { amount = 23 }; };
struct registry {
  template<typename T> struct probe { int value = T::amount; };
};
int main() {
  registry::probe<supply> item;
  return item.value == 23 ? 0 : 1;
}
