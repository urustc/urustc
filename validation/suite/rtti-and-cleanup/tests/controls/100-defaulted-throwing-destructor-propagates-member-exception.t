// N3485 12.4 [class.dtor], 15.2 [except.ctor], 15.4p14 [except.spec]: a
// destructor defaulted out of line as noexcept(false) lets an exception
// thrown by a member's destructor propagate to the enclosing handler.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct thrower { ~thrower() noexcept(false) { throw 37; } };
struct owner {
  thrower part;
  ~owner() noexcept(false);
};
owner::~owner() noexcept(false) = default;
int main() {
  try {
    owner local_owner;
    (void)local_owner;
  } catch (int code) {
    return code == 37 ? 0 : 1;
  }
  return 2;
}
