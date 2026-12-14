// N3485 9.2 [class.mem], 14.5.2 [temp.mem], 14.7.1 [temp.inst]: a member
// class template of a class template can default one member to each
// template's value, and both are applied when an object is constructed.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<int A> struct outer {
  template<int B> struct inner { int first = A; int second = B; };
};
int main() {
  outer<3>::inner<4> item;
  return (item.first == 3 && item.second == 4) ? 0 : 1;
}
