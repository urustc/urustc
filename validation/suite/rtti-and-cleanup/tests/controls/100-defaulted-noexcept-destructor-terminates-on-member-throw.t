// N3485 15.5.1 [except.terminate], 15.4p9 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: the course accepts a noexcept destructor defaulted
// over a member whose destructor throws (P1286R2), and the declared
// specification takes effect, so the escaping exception calls
// std::terminate. The course runtime's terminate path ends the process
// normally with status 134 (not a signal).
// SPDX-License-Identifier: Apache-2.0
// expect exit 134
struct thrower { ~thrower() noexcept(false) { throw 37; } };
struct owner {
  thrower part;
  ~owner() noexcept;
};
owner::~owner() noexcept = default;
int main() {
  owner local_owner;
  (void)local_owner;
}
