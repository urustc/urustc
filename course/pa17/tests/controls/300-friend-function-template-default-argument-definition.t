// N3485 14.1p9 [temp.param], 3.4.2 [basic.lookup.argdep]: a friend function
// template with a default template argument is allowed when the friend
// declaration defines it; the function is found by argument-dependent
// lookup.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct ticket {
  template<typename T = int> friend int redeem(ticket) { return 5; }
};
int main() {
  ticket pass;
  return redeem(pass) == 5 ? 0 : 1;
}
