// N3485 5.3.3p5 [expr.sizeof], 14.5.7p2 [temp.alias]: an alias template that
// counts a pack of unsigned values must stay dependent when another alias
// forwards its pack with one extra value in front or at the end.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
typedef decltype(sizeof(0)) count_type;
template<count_type N> struct count_tag {};
template<count_type... Vs> using counted = count_tag<sizeof...(Vs)>;
template<count_type... Vs> using with_front = counted<7, Vs...>;
template<count_type... Vs> using with_back = counted<Vs..., 7>;
int probe(count_tag<1>*) { return 0; }
int probe(count_tag<2>*) { return 0; }
int probe(count_tag<5>*) { return 0; }
int main() {
  with_front<> front_zero;
  with_front<3> front_one;
  with_front<3, 4, 5, 6> front_four;
  with_back<> back_zero;
  with_back<3> back_one;
  with_back<3, 4, 5, 6> back_four;
  return probe(&front_zero) | probe(&front_one) | probe(&front_four) |
         probe(&back_zero) | probe(&back_one) | probe(&back_four);
}
