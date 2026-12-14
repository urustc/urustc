// N3485 14.5.7 [temp.alias], 14.5.3 [temp.variadic] with CWG 1558: inside a
// class template, a member alias template that names the enclosing
// template, a member alias applying the enclosing template to the trailing
// pack, and a member alias applying the member alias template to that pack
// are all valid while no specialization is instantiated.
// SPDX-License-Identifier: Apache-2.0
template<typename Head, typename... Tail> struct chain {
  template<typename H, typename... T> using relink = chain<H, T...>;
  using rest_direct = chain<Tail...>;
  using rest_relinked = relink<Tail...>;
};
