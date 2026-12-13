// N3485 14.5.3p5 [temp.variadic]: a typedef of the pack's nested type,
// named with typename but not expanded, leaves the pack unexpanded.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename... Kinds> struct roster {
  typedef typename Kinds::label label_type;
};
struct badge { typedef int label; };
roster<badge> sample;
