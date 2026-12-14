// N3485 9.5 [class.union], 12.8p16 [class.copy], 5.19p2 [expr.const]: a
// constexpr copy of a class holding a union copies the union's active int
// member, which the copy then reads as a constant.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
union either {
  blank none;
  int number;
  constexpr either() : number(11) {}
};
struct carrier { either payload; };
constexpr carrier original = { either() };
constexpr carrier duplicate = original;
static_assert(duplicate.payload.number == 11, "active member was copied");
int main() { return 0; }
