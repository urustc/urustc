// N3485 12.4 [class.dtor], 15.4p14 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: the empty dynamic exception specification throw()
// on both declarations of a defaulted destructor is accepted by the course
// (P1286R2) even though a member's destructor is noexcept(false).
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct risky { ~risky() noexcept(false) {} };
struct owner {
  risky part;
  ~owner() throw();
};
owner::~owner() throw() = default;
int main() {
  owner local_owner;
  (void)local_owner;
  return 0;
}
