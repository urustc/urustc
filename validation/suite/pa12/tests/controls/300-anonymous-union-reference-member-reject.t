// N3485 9.5p2 [class.union]: a union shall not have a non-static data
// member of reference type; this applies to an anonymous union at block
// scope too.
// SPDX-License-Identifier: Apache-2.0
// expect reject
int main() {
  union {
    int number;
    int& alias = number;
  };
  return 0;
}
