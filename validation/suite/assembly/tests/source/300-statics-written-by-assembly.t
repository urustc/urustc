// The text names two statics. `used` says so to the compiler, which could
// otherwise take their first values for constants.
static long kept __asm__("kept_word") __attribute__((used));
static long mangled __attribute__((used)) = 3;
static const long constant = 11;
static long operand;

asm(".text\n"
    ".globl set_kept\n"
    "set_kept:\n"
    "movq %rdi, kept_word(%rip)\n"
    "movq %rdi, _ZL7mangled(%rip)\n"
    "ret\n");
extern "C" void set_kept(long value);

static void set_operand(long value) {
    asm("movq %1, %0" : "=m"(operand) : "r"(value));
}

extern "C" long total(long value) {
    long before = kept + mangled;
    set_kept(value);
    set_operand(value + 1);
    return before * 1000 + kept + mangled + operand + constant;
}
