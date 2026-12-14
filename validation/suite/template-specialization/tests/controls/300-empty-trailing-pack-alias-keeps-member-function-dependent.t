// N3485 14.5.3 [temp.variadic], 14.5.7 [temp.alias], CWG 1558: with an empty
// trailing pack the alias's result no longer mentions its leading argument,
// but the expansion over the member template's pack still depends on it, so
// the trait is evaluated only when the member function template is called
// after the helpers are complete.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<typename... Ts> struct type_list {};
template<typename Lead, typename... Rest>
using pair_each = type_list<type_list<Lead, Rest>...>;
template<typename... Ts> struct all_ok;
template<bool B> struct only_if;
template<bool B> using only_if_t = typename only_if<B>::type;
template<typename... Ts> struct gathering {
  template<typename... Us, only_if_t<all_ok<pair_each<Us, Ts...>...>::value> = 0>
  int poll() { return 0; }
};
gathering<> empty_gathering;
template<typename... Ts> struct all_ok { static const bool value = true; };
template<bool B> struct only_if { typedef int type; };
int main() { return empty_gathering.poll<int, char>(); }
