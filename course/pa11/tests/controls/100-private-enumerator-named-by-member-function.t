// N3485 11p1-p4 [class.access], 7.2 [dcl.enum]: an enumerator of a private
// member enumeration defined outside the class is still usable by the
// class's own member functions.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
class locker {
  enum code : int;
public:
  static int unlock_code();
};
enum locker::code : int { unlocked = 7 };
int locker::unlock_code() { return unlocked; }
int main() { return locker::unlock_code() == 7 ? 0 : 1; }
