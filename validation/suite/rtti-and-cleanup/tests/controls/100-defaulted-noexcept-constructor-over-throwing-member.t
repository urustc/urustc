// N3485 12.1 [class.ctor], 15.4p14 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: a member whose default constructor is
// noexcept(false) makes the implicit default constructor
// potentially-throwing; the course accepts a noexcept default constructor
// defaulted out of line (P1286R2).
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct risky_init { risky_init() noexcept(false) {} };
struct owner {
  risky_init part;
  owner() noexcept;
};
owner::owner() noexcept = default;
int main() {
  owner local_owner;
  (void)local_owner;
  return 0;
}
