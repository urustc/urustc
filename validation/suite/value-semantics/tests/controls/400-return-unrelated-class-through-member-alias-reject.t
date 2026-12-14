// N3485 6.6.3p2 [stmt.return], 8.5 [dcl.init]: a return statement
// copy-initializes the result. The returned class has only a private
// conversion to int and no relation to the declared return type, so there is
// no conversion.
// SPDX-License-Identifier: Apache-2.0
// expect reject
class concealed {
  typedef int amount;
  operator amount() const { return 0; }
};
struct envelope { using contents = concealed; };
using envelope_alias = envelope;
envelope_alias open_envelope() { return envelope_alias::contents(); }
