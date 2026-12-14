// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137: a
// const source object of the same aggregate type is copied by
// copy-list-initialization.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct reading { int level; };
int main() {
  const reading origin = {12};
  reading replica = {origin};
  return replica.level == 12 ? 0 : 1;
}
