// N3485 14.3.2p5 [temp.arg.nontype], 5.2.9 [expr.static.cast]: an explicit
// static_cast applied before the object is used as a template argument
// performs the conversion itself, so the argument already has the
// parameter's type and nothing narrows.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<int V> struct yields { constexpr operator int() const { return V; } };
template<signed char C> struct small_box { static const signed char value = C; };
template<bool B> struct flag_box { static const bool value = B; };
static_assert(small_box<static_cast<signed char>(yields<1000>{})>::value ==
              static_cast<signed char>(1000), "cast value");
static_assert(flag_box<static_cast<bool>(yields<2>{})>::value, "cast to true");
int main() { return 0; }
