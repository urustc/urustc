// N3485 12.8p15-p16 [class.copy], 5.19p2 [expr.const]: a member that is a
// two-dimensional array of empty objects holds no value, so copying the
// enclosing class reads nothing.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct blank {};
struct grid { blank cells[2][3]; };
grid shared_grid;
constexpr grid frozen = shared_grid;
int main() { return 0; }
