typedef float float4 __attribute__((vector_size(16)));

extern "C" double named_vector_registers(double base, double extra) {
    register double source asm("xmm9") = base;
    register double other asm("%xmm3") = extra;
    register double result asm("xmm12");
    asm ("movapd %%xmm9, %%xmm12\n\taddsd %%xmm3, %%xmm12" : "=x" (result) : "x" (source), "x" (other));
    return result;
}

extern "C" float repeated_vector_register(float input) {
    register float4 value asm("xmm15") = {input, 1, 2, 3};
    asm ("addps %[before], %0" : "+x" (value) : [before] "x" (value));
    return value[0] + value[3];
}

extern "C" double vector_register_alternatives(double input) {
    register double source asm("xmm5") = input;
    unsigned long bits;
    asm ("movq %%xmm5, %0" : "=r,r" (bits) : "r,x" (source));
    register unsigned long moved asm("r13") = bits;
    register double result asm("xmm6");
    asm ("movq %%r13, %%xmm6" : "=x" (result) : "r" (moved));
    return result;
}
