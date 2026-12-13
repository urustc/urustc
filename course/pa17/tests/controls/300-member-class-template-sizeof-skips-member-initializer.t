// N3485 9.2 [class.mem], 12.6.2 [class.base.init], 14.7.1 [temp.inst]:
// sizeof completes a member class template specialization but uses no
// constructor, so a default member initializer naming a static member that
// int does not have is never instantiated.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct registry {
  template<typename T> struct probe { int value = T::amount; };
};
int main() { return sizeof(registry::probe<int>) == sizeof(int) ? 0 : 1; }
