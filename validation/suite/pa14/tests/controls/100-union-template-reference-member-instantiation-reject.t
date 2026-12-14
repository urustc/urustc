// N3485 9.5p2 [class.union], 14.7.1 [temp.inst]: instantiating a union
// template with a reference type gives the union a reference member, which
// is ill-formed. Taking sizeof of the specialization forces that
// instantiation.
// SPDX-License-Identifier: Apache-2.0
// expect reject
template<typename T> union cell { T content; };
cell<int&>* cursor;
int main() { return sizeof(cell<int&>); }
