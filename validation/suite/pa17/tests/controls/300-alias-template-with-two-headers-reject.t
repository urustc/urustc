// N3485 14p1 [temp], 14.5.2p1 [temp.mem], 14.5.7 [temp.alias]: only a member
// of a class template defined outside its class takes the class's template
// header followed by its own. A namespace-scope alias template has no
// enclosing class template, so a second header is ill-formed.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename A> template<typename B> using first_of = A;
