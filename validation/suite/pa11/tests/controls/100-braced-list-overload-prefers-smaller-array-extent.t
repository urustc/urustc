// N3485 13.3.3.2 [over.ics.rank] as revised by CWG 1307: when one braced
// list can initialize references to arrays of the same element type with
// different bounds and both are viable, the smaller bound is the better
// conversion.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int extent(const int (&)[2]) { return 2; }
int extent(const int (&)[3]) { return 3; }
int main() {
  if (extent({}) != 2) return 1;
  if (extent({5}) != 2) return 2;
  if (extent({5, 6}) != 2) return 3;
  if (extent({5, 6, 7}) != 3) return 4;
  return 0;
}
