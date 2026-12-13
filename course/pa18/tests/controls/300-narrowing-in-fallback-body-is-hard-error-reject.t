// N3485 14.8.2p8 [temp.deduct], 14.3.2p5 [temp.arg.nontype]: the narrowing
// default argument drops the first candidate silently, but the chosen
// fallback's body then names a specialization whose argument narrows,
// outside any immediate context, which is a hard error.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<int V> struct yields { constexpr operator int() const { return V; } };
template<signed char C> struct small_box {};
struct one_byte { char c; };
struct many_bytes { char c[8]; };
template<typename T, signed char = T{}> one_byte pick(int);
template<typename T> many_bytes pick(...) {
  small_box<T{}> local;
  (void)local;
  return many_bytes();
}
int main() {
  pick<yields<1000>>(0);
  return 0;
}
