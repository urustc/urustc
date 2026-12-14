// N3485 8.5.3p5 [dcl.init.ref] as revised by CWG 2352: "pointer to const
// int" and "pointer to int" are similar, hence reference-related, so no
// temporary is created and an rvalue reference to the former cannot bind
// to an lvalue of the latter.
// SPDX-License-Identifier: Apache-2.0
// expect reject
void inspect(int* origin) {
  const int*&& view = origin;
}
