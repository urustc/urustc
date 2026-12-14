// N3485 14.5.3 [temp.variadic], 14.5.7 [temp.alias], CWG 1558: an alias
// applied to each element of a pack and expanded stays dependent on that
// pack even when its own trailing pack is empty and the result no longer
// mentions the element. The constructor template's parameter type must not
// be evaluated early, while the trait and enable-if templates are still
// incomplete.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<typename... Ts> struct type_list {};
template<typename Lead, typename... Rest>
using pair_each = type_list<type_list<Lead, Rest>...>;
template<typename... Ts> struct all_ok;
template<bool B> struct only_if;
template<bool B> using only_if_t = typename only_if<B>::type;
template<typename... Ts> struct gathering {
  template<typename... Us, only_if_t<all_ok<pair_each<Us, Ts...>...>::value>>
  gathering(Us...);
  gathering() {}
};
gathering<> empty_gathering;
template<typename... Ts> struct all_ok { static const bool value = true; };
template<bool B> struct only_if { typedef int type; };
int main() { return 0; }
