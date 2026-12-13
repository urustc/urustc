#include <assert.h>
#include <stdarg.h>
#include <stdint.h>

typedef uint32_t V32 __attribute__((vector_size(32)));
typedef uint32_t V64 __attribute__((vector_size(64)));
typedef V64 (*Unary64)(V64);
typedef V32 (*Stack32)(double, double, double, double, double, double, double, double, V32, int);
typedef V64 (*Stack64)(double, double, double, double, double, double, double, double, V64, int);

extern V32 wide32(int, V32, double);
extern V64 wide64(Unary64, V64);
extern V32 stack32(Stack32, V32);
extern V64 stack64(Stack64, V64);
extern V32 incoming_stack32(double, double, double, double, double, double, double, double, V32);
extern V32 var32(V32);
extern V32 incoming_var32(int, ...);

__attribute__((target("avx")))
V32 host32(int tag, V32 value, double scalar)
{
    assert(tag == 9 && scalar == 2.5);
    return value + 3;
}

__attribute__((target("avx")))
static V32 host_stack32(double a, double b, double c, double d,
                       double e, double f, double g, double h, V32 value, int tag)
{
    assert(a == 1 && b == 2 && c == 3 && d == 4 && e == 5 && f == 6 && g == 7 && h == 8 && tag == 19);
    assert((uintptr_t)&value % 32 == 0);
    return value + 5;
}

__attribute__((target("avx")))
V32 host_var32(int tag, ...)
{
    va_list ap;
    va_start(ap, tag);
    V32 value = va_arg(ap, V32);
    double next = va_arg(ap, double);
    va_end(ap);
    assert(tag == 31 && next == 2.5);
    return value + 13;
}

__attribute__((target("avx512f")))
static V64 host64(V64 value)
{
    return value + 7;
}

__attribute__((target("avx512f")))
static V64 host_stack64(double a, double b, double c, double d,
                       double e, double f, double g, double h, V64 value, int tag)
{
    assert(a == 1 && b == 2 && c == 3 && d == 4 && e == 5 && f == 6 && g == 7 && h == 8 && tag == 23);
    assert((uintptr_t)&value % 64 == 0);
    return value + 11;
}

__attribute__((target("avx")))
static int check32(void)
{
    V32 value = {1, 2, 3, 4, 1234, 5678, 314159, 271828};
    V32 direct = wide32(9, value, 2.5);
    V32 stack = stack32(host_stack32, value);
    V32 incoming = incoming_stack32(1, 2, 3, 4, 5, 6, 7, 8, value);
    V32 var = var32(value);
    V32 from_varargs = incoming_var32(33, value);
    for (unsigned i = 0; i < 8; ++i)
        if (direct[i] != value[i] + 3 || stack[i] != value[i] + 5 || incoming[i] != value[i] ||
            var[i] != value[i] + 13 || from_varargs[i] != value[i])
            return 1;
    return 0;
}

__attribute__((target("avx512f")))
static int check64(void)
{
    V64 value = {1, 2, 3, 4, 10, 11, 12, 13, 101, 202, 303, 404, 55, 66, 77, 88};
    V64 indirect = wide64(host64, value);
    V64 stack = stack64(host_stack64, value);
    for (unsigned i = 0; i < 16; ++i)
        if (indirect[i] != value[i] + 7 || stack[i] != value[i] + 11)
            return 2;
    return 0;
}

int main(void)
{
    if (__builtin_cpu_supports("avx") && check32() != 0)
        return 1;
    if (__builtin_cpu_supports("avx512f") && check64() != 0)
        return 2;
    return 0;
}
