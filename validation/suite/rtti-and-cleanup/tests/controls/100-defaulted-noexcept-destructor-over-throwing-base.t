// N3485 12.4 [class.dtor], 15.4p14 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: a base class whose destructor is noexcept(false)
// makes the implicit destructor potentially-throwing; the course accepts a
// noexcept destructor defaulted out of line (P1286R2).
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct risky { ~risky() noexcept(false) {} };
struct owner : risky {
  ~owner() noexcept;
};
owner::~owner() noexcept = default;
int main() {
  owner local_owner;
  (void)local_owner;
  return 0;
}
