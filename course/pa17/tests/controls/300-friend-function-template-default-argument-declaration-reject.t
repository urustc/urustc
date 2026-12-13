// N3485 14.1p9 [temp.param]: a friend function template declaration that
// specifies a default template argument must be a definition.
// SPDX-License-Identifier: Apache-2.0
// expect reject
struct ticket {
  template<typename T = int> friend int redeem(ticket);
};
