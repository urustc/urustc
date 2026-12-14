// N3485 focus: 7.5p2 [dcl.link]: braced linkage-specifications naming
// "C" and "C++" are accepted.
// SPDX-License-Identifier: Apache-2.0
extern "C" {
  int from_c(int);
}
extern "C++" {
  int from_cxx(int);
}
int main() { return 0; }
