// N3485 14.5.7 [temp.alias], 14.5.3 [temp.variadic] with CWG 1558: an alias
// template that expands a type pack into the static value of each type,
// applied to itself over a pack plus one explicit class instance, is
// equivalent to its fully substituted type; with an empty pack that type
// is the class template over the single value 1.
// SPDX-License-Identifier: Apache-2.0
template<int... Vs> struct values { static const int one = 1; };
template<typename... Ts> using lift = values<Ts::one...>;
template<typename... Ts> using lift_twice = lift<lift<Ts..., values<4>>>;
lift_twice<> lifted;
template<typename A, typename B> struct same_type;
template<typename A> struct same_type<A, A> {};
same_type<decltype(lifted), values<1>> proof;
