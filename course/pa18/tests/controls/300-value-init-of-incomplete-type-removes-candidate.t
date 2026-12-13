// N3485 14.8.2p8 [temp.deduct], 8.5p7 [dcl.init]: value-initializing an
// incomplete class type inside a trailing decltype is invalid, so the
// pointer candidate is dropped and the by-value template is chosen; for a
// complete class the pointer candidate is the better match.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct one_byte { char c; };
struct whole {};
struct partial;
template<typename T> auto shape(T*) -> decltype(T{})*;
template<typename T> one_byte shape(T);
static_assert(sizeof(shape(static_cast<whole*>(0))) == sizeof(whole*), "complete");
static_assert(sizeof(shape(static_cast<partial*>(0))) == sizeof(one_byte), "incomplete");
int main() { return 0; }
