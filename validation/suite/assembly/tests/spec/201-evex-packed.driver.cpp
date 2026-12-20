#include <cpuid.h>

extern "C" unsigned packed_compare(const float*, const float*, float*, unsigned);
extern "C" void packed_half(unsigned short*, unsigned);

int main() {
    // The runner also checks disassembly on hosts without these extensions.
    if (!__builtin_cpu_supports("avx512f")) return 0;
    float values[16], upper[8];
    const float threshold = 11.0f;
    for (unsigned i = 0; i < 16; ++i) values[i] = float(i);
    if (packed_compare(values, &threshold, upper, 0xaaaa) != (0x7ff & 0xaaaa))
        return 1;
    for (unsigned i = 0; i < 8; ++i)
        if (upper[i] != values[i + 8]) return 2;

#ifdef bit_AVX512FP16
    unsigned a, b, c, d;
    if (__builtin_cpu_supports("avx512bw") && __get_cpuid_count(7, 0, &a, &b, &c, &d)
        && (d & bit_AVX512FP16)) {
        unsigned short out[32] = {};
        // The low word is half-precision 2. The high word must be ignored.
        packed_half(out, 0xdead4000u);
        for (auto lane : out)
            if (lane != 0x4800) return 3; // max(4 * 2, min(2, 4)) = 8
    }
#endif
    return 0;
}
