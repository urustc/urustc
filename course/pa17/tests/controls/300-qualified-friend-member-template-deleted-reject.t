// N3485 11.3p6 [class.friend], 8.4.3 [dcl.fct.def.delete]: a function can be
// defined in a friend declaration only if its name is unqualified, and a
// deleted definition is a definition.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct worker { template<typename T> void run(T); };
struct supervisor {
  template<typename T> friend void worker::run(T) = delete;
};
