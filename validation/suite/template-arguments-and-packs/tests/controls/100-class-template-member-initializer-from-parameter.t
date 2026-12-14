// N3485 9.2 [class.mem], 12.6.2 [class.base.init], 14.7.1 [temp.inst]: the
// default member initializer of a class template's member is instantiated
// with the specialization's argument when its implicit constructor is used.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<int Seed> struct bucket { int depth = Seed; };
int main() {
  bucket<8> pail;
  return pail.depth == 8 ? 0 : 1;
}
