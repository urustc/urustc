// N3485 13.3.3.1.5 [over.ics.list] as revised by CWG 1467 and CWG 2137: the
// course ranks a braced single element of the parameter's own class as an
// exact match for non-aggregate classes too.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct seed { seed() {} };
struct sprout { sprout(seed) {} };
int classify(seed) { return 0; }
int classify(sprout) { return 1; }
int main() {
  seed kernel;
  return classify({kernel});
}
