// N3485 8.5p16 [dcl.init], 5.19p3 [expr.const], 4.7 [conv.integral]:
// ordinary copy-initialization is not converted-constant initialization,
// so a constexpr signed char and a constexpr bool may be initialized from
// class objects yielding 1000 and 2; the values wrap and become true.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
template<int V> struct yields { constexpr operator int() const { return V; } };
constexpr signed char squeezed = yields<1000>{};
constexpr bool truthy = yields<2>{};
static_assert(squeezed == static_cast<signed char>(1000), "wrapped value");
static_assert(truthy, "converted to true");
int main() {
  signed char runtime_squeezed = yields<1000>{};
  return runtime_squeezed != squeezed;
}
