// N3485 9.5p2 [class.union]: a union shall not have a non-static data
// member of reference type.
// SPDX-License-Identifier: Apache-2.0
// expect reject
union slot {
  int& target;
};
