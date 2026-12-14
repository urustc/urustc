// N3485 14.5.2p1 [temp.mem]: a member class template of a class template
// defined outside its class takes the enclosing class's template header
// followed by its own and the qualified name.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<typename T> struct outer {
  template<typename U> struct inner;
};
template<typename T> template<typename U> struct outer<T>::inner { int value; };
int main() {
  outer<char>::inner<long> item = {19};
  return item.value == 19 ? 0 : 1;
}
