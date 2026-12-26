// The listing of a naked function has its statements alone, in the section,
// group and binding of any other function, and assembles to the same code.
extern "C" __attribute__((naked)) long four_times(long value)
{
    asm("lsl x0, x0, #2 // the result\n\tret");
}

__attribute__((naked, section(".text.other"))) long next_times(long value)
{
    asm("stp x29, x30, [sp, #-16]!\n\tadd x0, x0, #1");
    asm("bl four_times\n\tldp x29, x30, [sp], #16\n\tret");
}

static __attribute__((naked, used)) long twice(long value)
{
    asm("b 1f\n0:\tret\n1:\tadd x0, x0, x0\n\tb 0b");
}

template <int N>
__attribute__((naked)) long shared(long value)
{
    asm("add x0, x0, #3\n\tret");
}

int main()
{
    return four_times(5) != 20 || next_times(5) != 24 || twice(4) != 8 || shared<1>(4) != 7;
}
