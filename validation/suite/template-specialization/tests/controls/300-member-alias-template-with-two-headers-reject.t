// N3485 14p1 [temp], 14.5.2p1 [temp.mem]: a member alias template declared
// inside its class template takes one template header; the enclosing
// class's header is already in force, so two headers are too many.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename T> struct toolkit {
  template<typename A> template<typename B> using second_of = B;
};
