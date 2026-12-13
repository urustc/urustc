// N3485 11p1-p4 [class.access], 7.2 [dcl.enum]: the enumerators of a private
// unscoped member enumeration are private members of the class, even when
// the enumeration is defined at namespace scope with a qualified name.
// Naming one from main is an access violation.
// SPDX-License-Identifier: Apache-2.0
// expect reject
class locker {
  enum code : int;
};
enum locker::code : int { unlocked };
int main() { return locker::unlocked; }
