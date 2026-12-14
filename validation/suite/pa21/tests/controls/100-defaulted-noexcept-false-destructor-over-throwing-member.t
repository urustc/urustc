// N3485 12.4 [class.dtor], 15.4p14 [except.spec], 8.4.2p2
// [dcl.fct.def.default]: declaring the defaulted destructor noexcept(false)
// on both declarations matches the implicit specification and is
// compatible.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct risky { ~risky() noexcept(false) {} };
struct owner {
  risky part;
  ~owner() noexcept(false);
};
owner::~owner() noexcept(false) = default;
int main() {
  owner local_owner;
  (void)local_owner;
  return 0;
}
