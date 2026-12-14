// N3485 14.5.7 [temp.alias] with CWG 1558: an alias template that names its
// class template with all of its arguments in order is equivalent to that
// class template, so a function parameter spelled through the alias over a
// pack has the class template specialization's type and mangled name.
// SPDX-License-Identifier: Apache-2.0
template<typename Head, typename... Tail> struct record {};
template<typename Head, typename... Tail> using same_record = record<Head, Tail...>;
template<typename... Ts> void accept(same_record<Ts...>);
int main() {
  accept<int, char>({});
  return 0;
}
