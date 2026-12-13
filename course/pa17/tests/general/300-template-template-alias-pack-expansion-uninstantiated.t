// N3485 14.5.7 [temp.alias], 14.3.3 [temp.arg.template], 14.7.1 [temp.inst]
// with CWG 1558: a member alias template that expands two packs into a
// template template parameter is not instantiated when the class template
// is used as a base with a two-parameter alias template as its argument,
// so the course accepts the expansion into the alias's fixed parameters.
// SPDX-License-Identifier: Apache-2.0
template<template<typename...> class Apply, typename... Outer> struct binder {
  template<typename... Inner> using bound = Apply<Outer..., Inner...>;
};
template<typename A, typename B> struct chooser;
template<typename B> struct chooser<int, B> { typedef B type; };
template<typename A, typename B> using choose = typename chooser<A, B>::type;
struct user_binding : binder<choose> {};
