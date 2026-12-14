// N3485 14.3.2p5 [temp.arg.nontype], 6.6.3p2 [stmt.return], 4.7p2
// [conv.integral]: a conversion function declared to return unsigned char
// that returns 256 converts the value to 0 inside its own body by an
// ordinary conversion. That is not part of the argument's implicit
// conversion sequence, so the argument is accepted and equals 0.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct wraps { constexpr operator unsigned char() const { return 256; } };
template<unsigned char C> struct byte_box { static const unsigned char value = C; };
static_assert(byte_box<wraps{}>::value == 0, "wrapped in the function body");
int main() { return 0; }
