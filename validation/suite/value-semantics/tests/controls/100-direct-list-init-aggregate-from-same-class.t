// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137: an
// aggregate direct-list-initialized from one element of its own type is
// copied from it instead of having its first member initialized.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct reading { int level; };
int main() {
  reading origin = {12};
  reading replica{origin};
  return replica.level == 12 ? 0 : 1;
}
