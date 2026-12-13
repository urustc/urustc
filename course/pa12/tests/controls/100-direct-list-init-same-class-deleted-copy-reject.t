// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137,
// 8.4.3 [dcl.fct.def.delete]: the class is a C++11 aggregate because neither
// constructor is user-provided, but a single same-class element is copied,
// and the copy constructor is deleted.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct sealed {
  sealed() = default;
  sealed(const sealed&) = delete;
};
int main() {
  sealed origin;
  sealed replica{origin};
  (void)replica;
  return 0;
}
