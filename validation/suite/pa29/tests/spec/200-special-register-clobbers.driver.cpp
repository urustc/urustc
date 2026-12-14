#include <cassert>

extern "C" long double around_clobbers(long double);
extern "C" long double seed(long double input)
{
    return input * 2;
}

int main()
{
    assert(around_clobbers(1.5L) == 3.25L);
    assert(around_clobbers(-2.0L) == -3.75L);
}
