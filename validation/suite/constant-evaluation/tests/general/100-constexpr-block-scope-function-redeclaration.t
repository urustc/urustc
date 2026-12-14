// N3485 3.5p6 [basic.link], 7.1.5 [dcl.constexpr]: a block-scope function
// declaration denotes the matching namespace-scope function, here a
// constexpr redeclaration inside another constexpr function. The default
// GNU C++11 course mode accepts this declaration statement before the
// return statement. Nothing needs code, so the LowIR is empty.
// SPDX-License-Identifier: Apache-2.0
constexpr bool ready() { return true; }
constexpr bool relay() {
  constexpr bool ready();
  return ready();
}
static_assert(relay(), "the block-scope declaration names the same function");
