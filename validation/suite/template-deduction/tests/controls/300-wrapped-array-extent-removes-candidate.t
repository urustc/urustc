// N3485 14.8.2p8 [temp.deduct], 8.3.4 [dcl.array]: a defaulted type
// argument "array of T with bound sizeof(T) - 5" wraps to an enormous
// unsigned bound for int on LP64, which is an invalid array type, so the
// non-template fallback is chosen; for long the bound is small and the
// template is chosen.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct one_byte { char c; };
struct many_bytes { char c[8]; };
template<typename T, typename = T[sizeof(T) - 5]> one_byte measure(T);
many_bytes measure(...);
static_assert(sizeof(measure(0)) == sizeof(many_bytes), "int bound wraps");
static_assert(sizeof(measure(0L)) == sizeof(one_byte), "long bound fits");
int main() { return 0; }
