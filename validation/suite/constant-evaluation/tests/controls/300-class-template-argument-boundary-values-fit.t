// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const], 8.5.4p7
// [dcl.init.list]: constant values at the edges of each parameter type's
// range do not narrow: -128 and 127 for signed char, 0 and 255 for unsigned
// char, and 0 and 1 for bool.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<int V> struct yields { constexpr operator int() const { return V; } };
template<signed char C> struct small_box { static const signed char value = C; };
template<unsigned char C> struct byte_box { static const unsigned char value = C; };
template<bool B> struct flag_box { static const bool value = B; };
static_assert(small_box<yields<-128>{}>::value == -128, "signed low edge");
static_assert(small_box<yields<127>{}>::value == 127, "signed high edge");
static_assert(byte_box<yields<0>{}>::value == 0, "unsigned low edge");
static_assert(byte_box<yields<255>{}>::value == 255, "unsigned high edge");
static_assert(!flag_box<yields<0>{}>::value, "false");
static_assert(flag_box<yields<1>{}>::value, "true");
int main() { return 0; }
