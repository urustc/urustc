// N3485 5.3.4p15 [expr.new], 8.5p17 [dcl.init], 14.8.2p8 [temp.deduct]: a
// parenthesized new-initializer with two expressions is invalid for a
// scalar type, so the candidate using it is dropped for int and chosen for
// a class with a two-int constructor.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct one_byte { char c; };
struct many_bytes { char c[8]; };
struct duo { duo(int, int) {} };
template<typename T> auto build(int) -> decltype(new T(1, 2), one_byte());
template<typename T> many_bytes build(...);
static_assert(sizeof(build<int>(0)) == sizeof(many_bytes), "scalar drops");
static_assert(sizeof(build<duo>(0)) == sizeof(one_byte), "class accepted");
int main() { return 0; }
