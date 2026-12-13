// N3485 14.3.2p1 and p5 [temp.arg.nontype], 5.19p3 [expr.const]: a class
// object whose constexpr conversion function yields a value of the
// parameter's own scoped enumeration type is a valid converted constant
// expression for that parameter.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
enum class hue { teal = 5 };
struct hue_source { constexpr operator hue() const { return hue::teal; } };
template<hue H> struct tinted { static constexpr hue value = H; };
static_assert(tinted<hue_source{}>::value == hue::teal, "argument is teal");
int main() { return 0; }
