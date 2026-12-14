// N3485 4.5p4 [conv.prom], 13.3.3.2p4 [over.ics.rank] as revised by CWG 1601:
// for an unscoped enumeration with a fixed underlying type, the promotion to
// the underlying type ranks above the promotion to the promoted underlying
// type, so an overload on the underlying type beats one on int.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
enum glyph : char { glyph_a = 3 };
enum octet : unsigned char { octet_a = 4 };
enum span : long { span_a = 5 };
int route_glyph(char) { return 10; }
int route_glyph(int) { return 11; }
int route_octet(unsigned char) { return 20; }
int route_octet(int) { return 21; }
int route_span(long) { return 30; }
int route_span(int) { return 31; }
int main() {
  if (route_glyph(glyph_a) != 10) return 1;
  if (route_octet(octet_a) != 20) return 2;
  if (route_span(span_a) != 30) return 3;
  return 0;
}
