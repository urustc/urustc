// N3485 6.6.3p2 [stmt.return], 8.5.4p3 [dcl.init.list] as revised by
// CWG 1467 and CWG 2137: returning a braced list whose only element is a
// reference to an object of the return type copies that object.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct reading { int level; };
reading echo(const reading& source) { return {source}; }
int main() {
  reading origin = {23};
  reading result = echo(origin);
  return result.level == 23 ? 0 : 1;
}
