// N3485 5.3.3p5 [expr.sizeof], 14.5.7p2 [temp.alias]: an alias template that
// counts its type pack with sizeof... must stay dependent when another
// alias forwards its own pack with one extra type in front or at the end,
// so the count reflects the final argument list.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
typedef decltype(sizeof(0)) count_type;
template<count_type N> struct count_tag {};
template<typename... Ts> using counted = count_tag<sizeof...(Ts)>;
template<typename... Ts> using with_front = counted<char, Ts...>;
template<typename... Ts> using with_back = counted<Ts..., char>;
int probe(count_tag<1>*) { return 0; }
int probe(count_tag<2>*) { return 0; }
int probe(count_tag<5>*) { return 0; }
int main() {
  with_front<> front_zero;
  with_front<int> front_one;
  with_front<int, long, short, bool> front_four;
  with_back<> back_zero;
  with_back<int> back_one;
  with_back<int, long, short, bool> back_four;
  return probe(&front_zero) | probe(&front_one) | probe(&front_four) |
         probe(&back_zero) | probe(&back_one) | probe(&back_four);
}
