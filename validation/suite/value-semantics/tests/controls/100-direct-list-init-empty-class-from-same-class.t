// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137: a class
// object list-initialized from a single element of its own class type is
// initialized from that element. An empty aggregate could not take one
// initializer, so only the single-element rule makes this valid.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct hollow {};
int main() {
  hollow origin;
  hollow replica{origin};
  (void)replica;
  return 0;
}
