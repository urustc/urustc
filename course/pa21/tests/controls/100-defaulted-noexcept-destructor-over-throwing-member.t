// N3485 12.4 [class.dtor], 15.4p14 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: a member whose destructor is noexcept(false) makes
// the implicit destructor potentially-throwing. N3485 requires a defaulted
// destructor's explicit specification to be compatible, but the course
// follows later standards (P1286R2): a noexcept destructor defaulted out of
// line is accepted and its declared specification takes effect.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct risky { ~risky() noexcept(false) {} };
struct owner {
  risky part;
  ~owner() noexcept;
};
owner::~owner() noexcept = default;
int main() {
  owner local_owner;
  (void)local_owner;
  return 0;
}
