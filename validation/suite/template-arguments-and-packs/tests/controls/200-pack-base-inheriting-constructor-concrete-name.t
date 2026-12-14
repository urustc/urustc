// N3485 7.3.3p3 [namespace.udecl], 12.9 [class.inhctor], 14.5.3 [temp.variadic]:
// the direct-base requirement for an inheriting constructor is checked after
// substitution. A class template whose bases come from a pack expansion may
// name a concrete class that turns out to be one of its direct bases.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct counter_base {
  int stored;
  counter_base(int v) : stored(v) {}
};
template<typename... Bases> struct assembled : Bases... {
  using counter_base::counter_base;
};
int main() {
  assembled<counter_base> item(13);
  return item.stored == 13 ? 0 : 1;
}
