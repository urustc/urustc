// N3485 14.5.3p5 [temp.variadic]: a parameter pack named in a declaration
// must be expanded. A member array of one pointer to the unexpanded pack is
// ill-formed.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename... Kinds> struct roster {
  Kinds* entries[1];
};
roster<int> sample;
