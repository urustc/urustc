// N3485 13.3.3.1.5 [over.ics.list] as revised by CWG 1467 and CWG 2137: for a
// braced list holding one object of class X, the conversion to an X
// parameter is that of the element itself, an exact match, which beats a
// user-defined conversion to another class.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct seed {};
struct sprout { sprout(seed) {} };
int classify(seed) { return 0; }
int classify(sprout) { return 1; }
int main() {
  seed kernel;
  return classify({kernel});
}
