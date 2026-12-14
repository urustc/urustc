// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local], 4.10 [conv.ptr]: a
// constexpr local of the type of nullptr can be read from a local class and
// converted to a null pointer to int without an odr-use.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
typedef decltype(nullptr) null_kind;
int main() {
  constexpr null_kind nothing = nullptr;
  struct finder { int* where() { return nothing; } };
  return finder().where() == 0 ? 0 : 1;
}
