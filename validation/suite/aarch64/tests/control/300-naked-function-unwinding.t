// An exception passes through a naked function and through module assembly by
// the frames their directives describe, and saved registers come back.
extern "C" int destroyed;

extern "C" __attribute__((naked)) void through_naked(int)
{
    asm("stp x29, x30, [sp, #-32]!\n\t.cfi_adjust_cfa_offset 32\n\t"
        ".cfi_rel_offset x29, 0\n\t.cfi_rel_offset lr, 8\n\t"
        "stp d8, d9, [sp, #16]\n\t.cfi_offset d8, -16\n\t.cfi_offset v9, -8\n\t"
        "movi d8, #0\n\tbl thrower\n\t"
        "ldp d8, d9, [sp, #16]\n\tldp x29, x30, [sp], #32\n\t.cfi_def_cfa sp, 0\n\tret");
}

asm(R"(
.text
.globl through_module
.type through_module, %function
through_module:
    .cfi_startproc
    sub sp, sp, #48
    .cfi_def_cfa_offset 48
    str x30, [sp, #40]
    str x20, [sp]
    .cfi_offset w30, -8
    .cfi_offset x20, -48
    mov x20, sp
    .cfi_def_cfa_register x20
    mov x9, #1
    bl through_naked
    .cfi_remember_state
    ldr x30, [sp, #40]
    ldr x20, [sp]
    .cfi_restore x20
    .cfi_def_cfa_register sp
    add sp, sp, #48
    .cfi_def_cfa_offset 0
    ret
    .cfi_restore_state
    .cfi_endproc
.size through_module, . - through_module
)");
extern "C" void through_module(int);

int catches(int value)
{
    register long saved asm("x20") = 0x1234;
    register double kept asm("d8") = 1.5;
    asm volatile("" : "+r"(saved), "+w"(kept));
    long keep = saved;
    double half = kept;
    try {
        through_module(value);
    } catch (int caught) {
        return caught + (keep == 0x1234) + (half == 1.5);
    }
    return 0;
}

int main()
{
    if (catches(1) != 0 || destroyed != 1)
        return 2;
    return catches(7) != 9 || destroyed != 2 ? 3 : 0;
}
