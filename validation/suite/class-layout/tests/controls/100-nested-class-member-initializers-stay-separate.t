// N3485 9.2 [class.mem], 12.6.2p8 [class.base.init]: an enclosing class and
// its nested class each apply their own default member initializer to their
// own member, even when the members share a name.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct frame {
  int width = 4;
  struct pane { int width = 9; };
};
int main() {
  frame outer_object;
  frame::pane inner_object;
  return (outer_object.width == 4 && inner_object.width == 9) ? 0 : 1;
}
