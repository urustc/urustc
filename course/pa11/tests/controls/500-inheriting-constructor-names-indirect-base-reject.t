// N3485 7.3.3p3 [namespace.udecl], 12.9 [class.inhctor]: a
// using-declaration that names a constructor must name a direct base
// class. Naming an indirect base's constructor is ill-formed.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct ground { ground(int) {} };
struct floor_level : ground { floor_level(int v) : ground(v) {} };
struct roof : floor_level { using ground::ground; };
