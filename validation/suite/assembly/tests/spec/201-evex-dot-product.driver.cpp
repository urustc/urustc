extern "C" void dot_bytes(unsigned*, const unsigned char*, const signed char*, unsigned);

int main() {
    // The runner also checks the disassembly on hosts without AVX-512 VNNI.
    if (!__builtin_cpu_supports("avx512vnni")) return 0;
    unsigned char lhs[64];
    signed char rhs[64];
    unsigned out[32] = {};
    for (int i = 0; i < 64; ++i) {
        lhs[i] = 192 + i;
        rhs[i] = i - 23;
    }
    const unsigned lanes = 0xa55a;
    for (unsigned i = 0; i < 16; ++i) out[i] = 100 + i;
    dot_bytes(out, lhs, rhs, lanes);
    for (unsigned i = 0; i < 16; ++i) {
        unsigned merged = 100 + i, broadcast = 0;
        if (lanes & (1u << i)) {
            for (unsigned j = 0; j < 4; ++j) {
                merged += lhs[4*i + j] * rhs[4*i + j];
                broadcast += lhs[4*i + j] * rhs[4 + j];
            }
            broadcast += merged;
        }
        if (out[i] != merged || out[i + 16] != broadcast) return 1;
    }
    return 0;
}
