#include <cpuid.h>

extern "C" void permute(const int*, float*, const double*, double*);
extern "C" void widen(const unsigned short*, float*);

int main() {
    if (!__builtin_cpu_supports("avx")) return 0;
    const int ints[] = {-11, 7, 13, 42, 3, -100, 28, -5};
    const double pairs[] = {1.25, -2.5, 3.75, -4};
    float floats[12] = {};
    double out[4] = {};
    permute(ints, floats, pairs, out);
    for (unsigned i = 0; i < 8; ++i)
        if (floats[i] != float(ints[i ^ 3])) return 1;
    for (unsigned i = 0; i < 4; ++i)
        if (out[i] != pairs[i ^ 1]) return 2;

    unsigned a, b, c, d;
    if (!__get_cpuid(1, &a, &b, &c, &d) || !(c & bit_F16C)) return 0;
    const unsigned short halves[] = {0x3800, 0xbc00, 0x4000, 0x4200, 0xc400, 0x4500, 0x4600, 0x4700};
    const float expected[] = {0.5f, -1, 2, 3, -4, 5, 6, 7};
    widen(halves, floats);
    for (unsigned i = 0; i < 12; ++i)
        if (floats[i] != expected[i < 8 ? i : i - 4]) return 3;
    return 0;
}
