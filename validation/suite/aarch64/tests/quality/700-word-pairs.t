// Two words that travel as one 128-bit integer stay in their registers. The
// shifts by 64 bits, the widening and the join only name the halves.
extern "C" {
typedef unsigned long word;
typedef unsigned __int128 pair;

pair join(word low, word high) {
    return (pair)high << 64 | low;
}
pair swap(pair p) {
    return p << 64 | p >> 64;
}
word both(pair p) {
    return (word)p ^ (word)(p >> 64);
}
void keep(pair* out, word low, word high) {
    *out = (pair)high << 64 | low;
}
void keep_low(pair* out, word low) {
    *out = low;
}
void keep_tagged(pair* out, word low) {
    *out = (pair)9 << 64 | low;
}

// A pair in a call: its words come from one pair and go to another.
pair cut(pair text, word count);
word measure(pair text);
word rest(const word* text, word count) {
    pair p = cut((pair)text[1] << 64 | text[0], count);
    return (word)p * 3 + (word)(p >> 64);
}
word tail(word start, word end) {
    return measure((pair)(end - start) << 64 | start);
}
// The first halves arrive in registers and the last ones on the stack.
__attribute__((noinline)) word many(pair a, pair b, pair c, pair d, pair e, pair f) {
    return (word)a + (word)(b >> 64) * 2 + (word)c * 3 + (word)(d >> 64) * 5
        + (word)e * 7 + (word)(e >> 64) * 11 + (word)(f >> 64) * 13;
}
word spread(word a, word b) {
    return many(a, (pair)b << 64, b, (pair)a << 64 | b, (pair)a << 64 | 9, (pair)b << 64 | a);
}
// The words live across a call, and the pair is also read whole.
word around(pair p, word count) {
    word n = measure(p);
    return n + (word)p * 5 + (word)(p >> 64) + measure(p >> 64 | p << 64) * count;
}
// A loop carries the pair, whose halves change places.
word turns(pair p, word n) {
    word sum = 0;
    for (word i = 0; i < n; ++i) {
        sum = sum * 31 + (word)p;
        p = measure(p) & 1 ? p << 64 | p >> 64 : p + 1;
    }
    return sum + (word)(p >> 64);
}
}
