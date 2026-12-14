// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137: the
// single-element same-class rule applies to copy-list-initialization as
// well, so an empty class initializes from = { object }.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct hollow {};
int main() {
  hollow origin;
  hollow replica = {origin};
  (void)replica;
  return 0;
}
