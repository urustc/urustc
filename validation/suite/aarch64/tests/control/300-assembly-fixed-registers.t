// Register variables in registers that callees preserve, and in those that a
// compiler wants for addresses. The arrays put operands out of an offset's
// reach.
long big[4096];

__attribute__((noinline)) int registers(long a, long b)
{
    long pad[6000];
    pad[5999] = a;
    pad[5500] = b;
    register long r9 asm("x9") = pad[5999];
    register long r10 asm("x10") = pad[5500];
    register long r11 asm("x11") = 3;
    register long r15 asm("x15") = 0x123456789abcdef;
    register long r16 asm("x16") = 5;
    register long r17 asm("x17") = big[4000];
    register long r20 asm("x20") = 7;
    register double v16 asm("v16") = 0.1;
    register double v17 asm("v17") = 2.5;
    register double v9 asm("v9") = 1.4;
    asm volatile("add x9, x9, x10\n\tadd x10, x10, x11\n\tadd x11, x11, x15\n\t"
                 "add x15, x15, x16\n\tadd x16, x16, x17\n\tadd x17, x17, x20\n\t"
                 "sub x20, x20, #1\n\t"
                 "fadd d16, d16, d17\n\tfadd d17, d17, d9\n\tfadd d9, d9, d9"
                 : "+r"(r9), "+r"(r10), "+r"(r11), "+r"(r15), "+r"(r16), "+r"(r17), "+r"(r20),
                   "+w"(v16), "+w"(v17), "+w"(v9));
    pad[1] = r9;
    pad[4000] = r10;
    if (pad[1] != a + b || pad[4000] != b + 3 || r11 != 0x123456789abcdef + 3 || r15 != 0x123456789abcdef + 5)
        return 1;
    if (r16 != 5 + big[4000] || r17 != big[4000] + 7 || r20 != 6)
        return 2;
    if (v16 != 0.1 + 2.5 || v17 != 2.5 + 1.4 || v9 != 2.8)
        return 3;
    return 0;
}

// x17 can also be an operand of a statement that leaves by a label.
int leave(int x)
{
    register int r17 asm("w17") = x;
    int out = 0;
    asm goto("add w17, w17, #1\n\tcbz %w[x], %l[zero]\n\ttbnz %w[x], #1, %l[two]"
             : "+&r"(r17), "=&r"(out) : [x] "r"(x) : : zero, two);
    return r17;
zero:
    return 100 + r17;
two:
    return 200 + r17;
}

int main()
{
    double kept = 1.25;
    long count = 11;
    for (int i = 0; i < 3; ++i) {
        big[4000] = i * 9;
        if (int wrong = registers(i, 40 + i))
            return wrong;
        kept += 1;
        count += i;
    }
    if (kept != 4.25 || count != 14)
        return 4;
    if (leave(0) != 101)
        return 5;
    if (leave(1) != 2)
        return 6;
    return leave(2) != 203 ? 7 : 0;
}
