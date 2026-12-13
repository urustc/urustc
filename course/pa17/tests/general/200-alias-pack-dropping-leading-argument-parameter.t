// N3485 14.5.7 [temp.alias] with CWG 1558: an alias template that discards
// its leading argument and forwards only the trailing pack is not
// equivalent to the class template, but its discarded argument still takes
// part in substitution. A pack applied to it as a function parameter type
// is accepted, and the declared function keeps the alias in its signature.
// SPDX-License-Identifier: Apache-2.0
template<typename Head, typename... Tail> struct record {};
template<typename Head, typename... Tail> using tail_record = record<Tail...>;
template<typename... Ts> void accept(tail_record<Ts...>);
int main() {
  accept<int, char>({});
  return 0;
}
