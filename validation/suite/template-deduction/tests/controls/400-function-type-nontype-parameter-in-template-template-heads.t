// N3485 8.3.5p2 [dcl.fct], 14.1p8 [temp.param], 14.3.3 [temp.arg.template]:
// a function-type non-type parameter with a trailing return type is also
// accepted inside a template template parameter's head, and inside the head
// of a template template parameter nested two levels deep.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<template<auto Inner() -> int> class Slot> struct first_level {};
template<template<template<auto Deep() -> int> class> class Holder>
struct second_level {};
int main() { return 0; }
