// N3485 14.8.2p8 [temp.deduct], 14.5.3 [temp.variadic]: the type of a
// non-type template parameter pack is substituted even when the pack is
// empty, so an enable-if type that does not exist removes the candidate.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct one_byte { char c; };
struct many_bytes { char c[8]; };
template<bool B, typename R = int> struct enable_when {};
template<typename R> struct enable_when<true, R> { typedef R type; };
template<int V, typename enable_when<V == 0>::type... Rest> one_byte which();
template<int V, typename enable_when<V != 0>::type... Rest> many_bytes which();
static_assert(sizeof(which<0>()) == sizeof(one_byte), "zero branch");
static_assert(sizeof(which<1>()) == sizeof(many_bytes), "non-zero branch");
int main() { return 0; }
