#include <cstdio>

extern "C" double named_vector_registers(double, double);
extern "C" float repeated_vector_register(float);
extern "C" double vector_register_alternatives(double);

int main() {
    if (named_vector_registers(1.5, 2.25) != 3.75) return 1;
    if (repeated_vector_register(4) != 14) return 2;
    if (vector_register_alternatives(-0.5) != -0.5) return 3;
    std::puts("GNU local register variables name vector registers");
}
