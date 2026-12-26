#include <cstdio>
extern "C" long total(long value);
int main() {
    if (total(20) != 3072) return 1;
    if (total(30) != 40102) return 2;
    std::puts("statics written by assembly passed");
}
