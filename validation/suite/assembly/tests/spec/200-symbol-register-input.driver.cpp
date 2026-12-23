#include <cstdio>
extern "C" unsigned long bytes;
extern "C" unsigned long sum;
extern "C" unsigned long first();
extern "C" void add(unsigned long);
extern "C" unsigned long called();
int main() {
    if (first() != 11) return 1;
    bytes = 33;
    if (first() != 33) return 2;
    add(9);
    if (sum != 42) return 3;
    if (called() != 7) return 4;
    std::puts("registers hold the addresses of the named symbols");
}
