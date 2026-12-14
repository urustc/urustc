// N3485 8.3.5p2 [dcl.fct], 14.1p8 [temp.param]: a non-type template
// parameter declared with function type, written with an auto placeholder
// and a trailing return type, is adjusted to a pointer to function.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<auto Callback() -> int> struct callback_slot {};
int main() { return 0; }
