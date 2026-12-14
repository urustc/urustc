// N3485 7.1.3 [dcl.typedef], 3.4.3.1 [class.qual]: a member type alias
// reached through a namespace-scope alias of its class names the original
// class.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
class concealed {
  typedef int amount;
  operator amount() const { return 0; }
};
struct envelope { using contents = concealed; };
using envelope_alias = envelope;
int main() {
  return sizeof(envelope_alias::contents) == sizeof(concealed) ? 0 : 1;
}
