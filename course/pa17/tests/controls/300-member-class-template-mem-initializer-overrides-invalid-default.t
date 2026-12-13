// N3485 12.6.2p8-p9 [class.base.init], 14.7.1 [temp.inst]: a user-written
// default constructor whose mem-initializer gives the member its value means
// the invalid default member initializer is never instantiated.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct registry {
  template<typename T> struct probe {
    int value = T::amount;
    probe() : value(14) {}
  };
};
int main() {
  registry::probe<int> item;
  return item.value == 14 ? 0 : 1;
}
