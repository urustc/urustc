// N3485 focus: 5.1.1p8 [expr.prim.general], 14.6p3 [temp.res]: a
// decltype-specifier may start a nested-name-specifier, so typename,
// decltype(object), :: and a member name form a typename-specifier that can
// give a non-type template parameter its type.
// SPDX-License-Identifier: Apache-2.0
struct catalog { typedef int index_type; };
catalog shelf;
template<typename decltype(shelf)::index_type Slot> struct locator {};
int main() { return 0; }
