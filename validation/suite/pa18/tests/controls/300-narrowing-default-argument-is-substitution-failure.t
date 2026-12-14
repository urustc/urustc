// N3485 14.8.2p8 [temp.deduct], 14.3.2p5 [temp.arg.nontype]: a narrowing
// conversion that arises while substituting a default template argument is
// a substitution failure, so the candidate is dropped and the ellipsis
// fallback is chosen; when the value fits, the constrained template wins.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<int V> struct yields { constexpr operator int() const { return V; } };
struct one_byte { char c; };
struct many_bytes { char c[8]; };
template<typename T, signed char = T{}> one_byte pick(int);
template<typename T> many_bytes pick(...);
static_assert(sizeof(pick<yields<1000>>(0)) == sizeof(many_bytes), "fallback");
static_assert(sizeof(pick<yields<127>>(0)) == sizeof(one_byte), "constrained");
int main() { return 0; }
