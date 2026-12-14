// N3485 focus: 14.1 [temp.param], 14.6p2-p3 [temp.res]: after typename a
// template-parameter needs an optional identifier (a type-parameter) or a
// nested-name-specifier followed by an identifier (a typename-specifier).
// A decltype-specifier with no following ::name is neither.
// SPDX-License-Identifier: Apache-2.0
template<typename decltype(3)> struct holder {};
