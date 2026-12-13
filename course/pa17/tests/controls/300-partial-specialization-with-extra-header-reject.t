// N3485 14p1 [temp], 14.5.5 [temp.class.spec]: a namespace-scope partial
// specialization of a class template takes exactly one template header; an
// extra leading header matches no enclosing class template.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename T> struct shape {};
template<typename U> template<typename T> struct shape<T*> {};
shape<int*> pointed;
