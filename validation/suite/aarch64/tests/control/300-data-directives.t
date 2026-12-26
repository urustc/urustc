struct __attribute__((packed)) Values {
    unsigned char byte, zero;
    unsigned short half;
    unsigned word;
    unsigned long long doubled, address, distance;
    unsigned short two, three;
    unsigned four;
    unsigned long long eight;
};

extern "C" const Values values;
extern "C" long by_number(long left, long right);

int main()
{
    if (values.byte != 1 || values.half != 0x1122 || values.word != 0x33445566)
        return 1;
    if (values.doubled != 0x1122334455667788)
        return 2;
    if (values.address != reinterpret_cast<unsigned long long>(&values.doubled))
        return 3;
    if (values.distance != sizeof(Values) || values.eight != 8)
        return 4;
    if (values.two != 2 || values.three != 3 || values.four != 4)
        return 5;
    // An inline block has them too.
    register long left asm("x0") = 20;
    register long right asm("x1") = 7;
    asm(".inst 0x8b010000" : "+r"(left) : "r"(right));
    return left == 27 && by_number(30, 7) == 42 ? 42 : 6;
}
