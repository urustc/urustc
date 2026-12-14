// N3485 12.8p13-p16 [class.copy], 5.19p2 [expr.const], 3.6.2 [basic.start.init]:
// a global empty object whose user-provided default constructor runs at
// dynamic initialization can still be copied into a constexpr object,
// because the trivial copy reads nothing. The constexpr converting
// constructor makes the class a literal type.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int constructions;
struct tracked {
  tracked() { ++constructions; }
  constexpr tracked(int) {}
};
tracked shared_tracked;
constexpr tracked frozen = shared_tracked;
int main() { return constructions == 1 ? 0 : 1; }
