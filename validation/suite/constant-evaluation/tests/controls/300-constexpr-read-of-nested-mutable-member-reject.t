// N3485 5.19p2 [expr.const] as revised by CWG 1405: a mutable member stays
// unreadable in a constant expression when it is reached through members of
// enclosing classes.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct drawer { mutable int slot = 2; };
struct cabinet { drawer lower; };
struct room { cabinet storage; };
constexpr room office{};
constexpr int count = office.storage.lower.slot;
