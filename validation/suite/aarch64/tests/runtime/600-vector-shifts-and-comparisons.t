// A GNU vector shifted by one count for all lanes, and comparisons of
// floating-point lanes, which give zero or all ones.
typedef short Shorts __attribute__((vector_size(16)));
typedef unsigned Words __attribute__((vector_size(16)));
typedef int Ints __attribute__((vector_size(16)));
typedef unsigned long long Longs __attribute__((vector_size(16)));
typedef long SignedLongs __attribute__((vector_size(16)));
typedef float Floats __attribute__((vector_size(16)));
typedef double Doubles __attribute__((vector_size(16)));

template <class T> __attribute__((noinline)) T left(T value, int count) { return value << count; }
template <class T> __attribute__((noinline)) T right(T value, int count) { return value >> count; }

template <class M, class T> __attribute__((noinline)) int relations(T a, T b, int lane) {
    M masks[] = {a == b, a != b, a < b, a <= b, a > b, a >= b};
    int result = 0;
    for (int i = 0; i < 6; ++i) {
        if (masks[i][lane] != 0 && masks[i][lane] != -1) return -1;
        result |= (masks[i][lane] & 1) << i;
    }
    return result;
}

int main() {
    Shorts shorts = {1, -2, 0x4000, -0x8000, 5, 6, 7, -8};
    for (int count = 0; count < 16; ++count) {
        Shorts up = left(shorts, count), down = right(shorts, count);
        for (int i = 0; i < 8; ++i)
            if (up[i] != (short)(shorts[i] << count) || down[i] != shorts[i] >> count) return 1;
    }
    Words words = {1, 0x80000000u, 0xffffffffu, 0x12345678u};
    Ints ints = {1, -5, 0x7fffffff, -0x7fffffff};
    for (int count = 0; count < 32; ++count) {
        Words up = left(words, count), down = right(words, count);
        Ints signs = right(ints, count);
        for (int i = 0; i < 4; ++i)
            if (up[i] != words[i] << count || down[i] != words[i] >> count || signs[i] != ints[i] >> count)
                return 2;
    }
    Longs longs = {0x8000000000000001ull, 0x123456789abcdef0ull};
    for (int count = 0; count < 64; ++count) {
        Longs up = left(longs, count), down = right(longs, count);
        for (int i = 0; i < 2; ++i)
            if (up[i] != longs[i] << count || down[i] != longs[i] >> count) return 3;
    }
    // Equal, less, greater, and unordered, where only != holds.
    const int expected[] = {0b101001, 0b001110, 0b110010, 0b000010};
    Floats a = {-0.0f, 1.0f, 2.0f, __builtin_nanf("")}, b = {0.0f, 2.0f, 1.0f, 1.0f};
    for (int i = 0; i < 4; ++i)
        if (relations<Ints>(a, b, i) != expected[i]) return 4;
    Doubles c = {-0.0, 1.0}, d = {0.0, 2.0}, e = {2.0, 1.0}, f = {1.0, __builtin_nan("")};
    for (int i = 0; i < 2; ++i)
        if (relations<SignedLongs>(c, d, i) != expected[i] ||
            relations<SignedLongs>(e, f, i) != expected[i + 2]) return 5;
    return 61;
}
