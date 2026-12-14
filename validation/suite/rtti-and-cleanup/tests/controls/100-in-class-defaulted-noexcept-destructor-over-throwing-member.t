// N3485 12.4 [class.dtor], 15.4p14 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: as later standards allow (P1286R2), the course
// accepts a destructor declared noexcept and defaulted on its first
// declaration even though a member's destructor is noexcept(false).
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct risky { ~risky() noexcept(false) {} };
struct owner {
  risky part;
  ~owner() noexcept = default;
};
owner global_owner;
int main() { return 0; }
