// N3485 13.3.1.7 [over.match.list], 14.8.2p8 [temp.deduct]: in
// copy-list-initialization, selecting an explicit constructor makes the
// initialization ill-formed; inside a decltype in a trailing return type
// that is a substitution failure.
// SPDX-License-Identifier: Apache-2.0
// expect exit 0
struct one_byte { char c; };
struct many_bytes { char c[8]; };
struct strict { explicit strict(int) {} };
struct relaxed { relaxed(int) {} };
template<typename T> void consume(T) {}
template<typename T> auto offer(int) -> decltype(consume<T>({1}), one_byte());
template<typename T> many_bytes offer(...);
static_assert(sizeof(offer<strict>(0)) == sizeof(many_bytes), "explicit drops");
static_assert(sizeof(offer<relaxed>(0)) == sizeof(one_byte), "implicit fits");
int main() { return 0; }
