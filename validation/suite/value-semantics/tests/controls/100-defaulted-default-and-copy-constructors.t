// N3485 8.4.2p1 [dcl.fct.def.default]: an explicitly-defaulted function
// must be a special member function whose declared type matches the one
// it would have if implicitly declared. A defaulted default constructor and
// a defaulted copy constructor taking a const reference qualify.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct cell {
  int value;
  cell() = default;
  cell(const cell&) = default;
};
int main() {
  cell first{};
  first.value = 31;
  cell second(first);
  return second.value == 31 ? 0 : 1;
}
