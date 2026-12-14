// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const]: copying a non-const
// local object of an empty class reads no value, so a constexpr local may
// be initialized from it.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
int main() {
  blank scratch;
  constexpr blank frozen = scratch;
  (void)frozen;
  return 0;
}
