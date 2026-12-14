// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137,
// 12.8 [class.copy]: a single xvalue element of the same aggregate type is
// moved from, so the move-only member is moved exactly once and the source
// member is left zeroed.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int moves_made;
struct token {
  int id;
  token(int v) : id(v) {}
  token(token&& other) : id(other.id) { other.id = 0; ++moves_made; }
};
struct wallet { token held; };
int main() {
  wallet origin = {8};
  moves_made = 0;
  wallet target{static_cast<wallet&&>(origin)};
  if (target.held.id != 8) return 1;
  if (origin.held.id != 0) return 2;
  if (moves_made != 1) return 3;
  return 0;
}
