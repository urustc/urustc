// N3485 9.2 [class.mem], 12.6.2 [class.base.init], 14.7.1 [temp.inst]: the
// default member initializer of a member class template is instantiated
// only when a constructor that uses it is; an unused member template is
// fine.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct registry {
  template<int N> struct entry { int value = N; };
};
int main() { return 0; }
