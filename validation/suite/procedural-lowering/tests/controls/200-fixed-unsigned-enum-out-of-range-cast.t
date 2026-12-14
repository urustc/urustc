// N3485 7.2p7 [dcl.enum], 5.2.9p10 [expr.static.cast], 4.5p4 [conv.prom]:
// converting an out-of-range value to an enumeration whose fixed underlying
// type is unsigned char yields the underlying type's converted value, so -1
// becomes 255. The value promotes to a non-negative int and never compares
// equal to -1 in either operand order.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
enum pixel : unsigned char { pixel_off, pixel_dim, pixel_on };
int raw_input = -1;
int fetch_raw() { return raw_input; }
pixel current;
int matches;
void note_match() { ++matches; }
int main() {
  current = static_cast<pixel>(fetch_raw());
  if (current == -1) note_match();
  if (-1 == current) note_match();
  return matches;
}
