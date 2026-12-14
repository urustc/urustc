// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137: when
// the single element has a type derived from the target class, the target
// is initialized from it by copying, which slices the derived object.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct reading { int level; };
struct tuned_reading : reading { tuned_reading() { level = 44; } };
int main() {
  tuned_reading source;
  reading sliced{source};
  return sliced.level == 44 ? 0 : 1;
}
