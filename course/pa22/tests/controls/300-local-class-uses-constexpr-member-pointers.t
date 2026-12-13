// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local], 5.5 [expr.mptr.oper]:
// reading constexpr local pointers to a data member and to a const member
// function from a local class applies the lvalue-to-rvalue conversion at
// once, so neither automatic variable is odr-used.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct gauge {
  int level;
  int read() const { return level; }
};
int main() {
  constexpr int gauge::* field = &gauge::level;
  constexpr int (gauge::* method)() const = &gauge::read;
  struct summer {
    int total(gauge& g) { return g.*field + (g.*method)(); }
  };
  gauge sample;
  sample.level = 9;
  return summer().total(sample) == 18 ? 0 : 1;
}
