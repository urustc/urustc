// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137,
// 12.8p8 [class.copy]: a volatile element of the same class must be copied,
// and the implicit copy constructor's const reference parameter cannot bind
// to a volatile lvalue.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct hollow {};
int main() {
  volatile hollow origin;
  hollow replica{origin};
  (void)replica;
  return 0;
}
