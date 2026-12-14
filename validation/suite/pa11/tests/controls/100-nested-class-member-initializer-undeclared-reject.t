// N3485 9.2 [class.mem], 12.6.2 [class.base.init]: a default member
// initializer of an ordinary class is checked when the class is complete,
// even if no constructor ever uses it. A nested class whose member
// initializer names an undeclared identifier is ill-formed.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct frame {
  struct pane { int width = undeclared_width; };
};
int main() { return 0; }
