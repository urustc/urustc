// Operands of every size in vector registers: loaded and stored at their own
// width, and moved over from where a value of their type is.
typedef float float2 __attribute__((vector_size(8)));
typedef int int4 __attribute__((vector_size(16)));

int half_precision(float value)
{
    _Float16 halves[4] = {1, 2, 3, 4};
    float back;
    asm("fcvt %h0, %s1" : "=w"(halves[1]) : "w"(value));
    asm("fcvt %s0, %h1" : "=w"(back) : "w"(halves[1]));
    return back == value && halves[0] == 1 && halves[2] == 3 && halves[3] == 4;
}

int saturate(short left, short right)
{
    short sums[4] = {1, left, 3, 4};
    asm("sqadd %h0, %h0, %h1" : "+w"(sums[1]) : "w"(right));
    return sums[0] == 1 && sums[1] == 32767 && sums[2] == 3 && sums[3] == 4;
}

long bits_set(long value)
{
    asm("cnt %0.8b, %0.8b\n\taddv %b0, %0.8b" : "+w"(value));
    return value;
}

const char* through_vector(const char* text)
{
    const char* result;
    asm("fmov %0, %d1" : "=r"(result) : "w"(text));
    return result;
}

double constants(double addend)
{
    double result;
    asm("fmadd %d0, %d1, %d2, %d3" : "=w"(result) : "w"(2.5), "w"(3.0), "w"(addend));
    return result;
}

float pairs(float2 value)
{
    float result;
    asm("faddp %s0, %1.2s" : "=w"(result) : "w"(value));
    return result;
}

int sum(int4 value)
{
    int4 result;
    asm("addv %s0, %1.4s" : "=w"(result) : "w"(value));
    return result[0];
}

int main()
{
    if (!half_precision(2.5f))
        return 1;
    if (!saturate(32000, 1000))
        return 2;
    if (bits_set(0x10101f) != 7)
        return 3;
    if (*through_vector("vector") != 'v')
        return 4;
    if (constants(0.5) != 8)
        return 5;
    if (pairs(float2{1.5f, 2.5f}) != 4)
        return 6;
    return sum(int4{1, 2, 3, 4}) != 10 ? 7 : 0;
}
