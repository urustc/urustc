// N3485 5.19p2 [expr.const], 12.8p16 [class.copy]: a reference member of a
// non-constant object has no constant initialization, so copying that
// object cannot be a constant expression.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct blank {};
int pool = 3;
struct mixed { blank core; int& link; };
mixed shared_mixed = { blank(), pool };
constexpr mixed frozen = shared_mixed;
