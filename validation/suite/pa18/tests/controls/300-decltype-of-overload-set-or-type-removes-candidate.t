// N3485 7.1.6.2p4 [dcl.type.simple], 14.8.2p8 [temp.deduct]: decltype of a
// qualified name is invalid when the name denotes an overload set or a
// type, so those candidates are dropped; when the names denote static data
// members, the candidates are chosen.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct one_byte { char c; };
struct overloaded_names {
  static int act(int);
  static int act(long);
  typedef int kind;
};
struct plain_names {
  static int act;
  static int kind;
};
template<typename T> auto test_act(int) -> decltype(T::act)*;
template<typename T> one_byte test_act(...);
template<typename T> auto test_kind(int) -> decltype(T::kind)*;
template<typename T> one_byte test_kind(...);
static_assert(sizeof(test_act<overloaded_names>(0)) == sizeof(one_byte), "set");
static_assert(sizeof(test_kind<overloaded_names>(0)) == sizeof(one_byte), "type");
static_assert(sizeof(test_act<plain_names>(0)) == sizeof(int*), "member");
static_assert(sizeof(test_kind<plain_names>(0)) == sizeof(int*), "member");
int main() { return 0; }
