// N3485 12.4p8 [class.dtor], 15.4p14 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: a noexcept destructor defaulted out of line over a
// noexcept(false) member, accepted by the course (P1286R2), still destroys
// the member exactly once.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int destroyed;
struct risky { ~risky() noexcept(false) { ++destroyed; } };
struct owner {
  risky part;
  ~owner() noexcept;
};
owner::~owner() noexcept = default;
int main() {
  {
    owner local_owner;
    (void)local_owner;
  }
  return destroyed == 1 ? 0 : 1;
}
