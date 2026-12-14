// N3485 12.8p8 [class.copy], 8.5.3 [dcl.init.ref]: the implicit copy
// constructor takes a reference to const non-volatile, which cannot bind to
// a volatile lvalue, so no copy constructor is viable.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct blank {};
volatile blank shaky_blank;
constexpr blank frozen = shaky_blank;
