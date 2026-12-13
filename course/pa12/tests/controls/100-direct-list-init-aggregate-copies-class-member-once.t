// N3485 8.5.4p3 [dcl.init.list] as revised by CWG 1467 and CWG 2137: an
// aggregate list-initialized from one object of its own type is copied, so
// its class member is copy-constructed exactly once from the source member.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
int copies_made;
struct gear {
  int teeth;
  gear(int t) : teeth(t) {}
  gear(const gear& other) : teeth(other.teeth) { ++copies_made; }
};
struct gearbox { gear drive; };
int main() {
  gearbox origin = {5};
  copies_made = 0;
  gearbox replica{origin};
  if (replica.drive.teeth != 5) return 1;
  if (copies_made != 1) return 2;
  return 0;
}
