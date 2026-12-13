// N3485 3.2p2 [basic.def.odr], 9.8p1 [class.local], 9.2 [class.mem]: in a
// function template, a local class's default member initializer may copy a
// constexpr local pointer to a string literal, because reading the pointer
// is not an odr-use.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<typename T> int inspect() {
  constexpr const char* label = "lattice";
  struct viewer { const char* text = label; };
  return viewer().text[2] == 't' ? 0 : 1;
}
int main() { return inspect<int>() + inspect<double>(); }
