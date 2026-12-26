// A shift of a 128-bit integer by a constant needs no test of the count: EXTR
// takes the bits that cross from one word to the other, and from 64 on only
// one word is left.
extern "C" {
typedef unsigned long word;
typedef unsigned __int128 pair;

pair left_12(pair p) {
    return p << 12;
}
pair right_12(pair p) {
    return p >> 12;
}
__int128 signed_right_12(__int128 p) {
    return p >> 12;
}
pair left_70(pair p) {
    return p << 70;
}
pair right_70(pair p) {
    return p >> 70;
}
__int128 signed_right_70(__int128 p) {
    return p >> 70;
}
}

// Every count, against the shift by a count that is not known.
pair shift(pair p, unsigned count, int kind) {
    if (kind == 0)
        return p << count;
    return kind == 1 ? p >> count : (pair)((__int128)p >> count);
}
template <unsigned count>
struct Counts {
    static bool agree(pair p, pair (*volatile unknown)(pair, unsigned, int)) {
        return unknown(p, count, 0) == p << count && unknown(p, count, 1) == p >> count
            && unknown(p, count, 2) == (pair)((__int128)p >> count)
            && Counts<count - 1>::agree(p, unknown);
    }
};
template <>
struct Counts<0> {
    static bool agree(pair p, pair (*volatile unknown)(pair, unsigned, int)) {
        volatile pair kept = p;
        return unknown(p, 0, 0) == kept << 0 && unknown(p, 0, 1) == kept >> 0
            && unknown(p, 0, 2) == kept;
    }
};
extern "C" bool counts_agree(pair p) {
    return Counts<127>::agree(p, shift);
}
