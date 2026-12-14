// N3485 14.5.3p5 [temp.variadic]: a constructor parameter of type
// "pointer to the pack" uses the pack without expanding it.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename... Kinds> struct roster {
  roster(Kinds*) {}
};
roster<int> sample(0);
