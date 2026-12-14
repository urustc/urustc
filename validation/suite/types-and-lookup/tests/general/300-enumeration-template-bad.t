// N3485 14p1 [temp]: the declaration in a template-declaration must declare
// or define a function or class, define a member of a class template or a
// member template, or be an alias-declaration. A namespace-scope
// enumeration cannot be a template.
// SPDX-License-Identifier: Apache-2.0
template<typename T> enum shade : int { pale };
