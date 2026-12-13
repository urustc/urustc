// N3485 14.5.3p5 [temp.variadic]: a typedef naming the pack itself leaves
// the pack unexpanded.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename... Kinds> struct roster {
  typedef Kinds kind_type;
};
roster<int> sample;
