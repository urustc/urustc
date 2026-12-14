// N3485 9.2 [class.mem], 14.1 [temp.param], 14.7.1 [temp.inst]: a member
// class template over a value of an unscoped enumeration type can default
// a const int member to that value.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
enum priority { priority_high = 12 };
struct registry {
  template<priority P> struct marker { const int value = P; };
};
int main() {
  registry::marker<priority_high> tag;
  return tag.value == 12 ? 0 : 1;
}
