extern "C" const unsigned assembled_words[], assembled_end[], expected_words[];
extern "C" int printf(const char*, ...);

int main()
{
    int wrong = 0;
    for (long i = 0; i < assembled_end - assembled_words; ++i)
        if (assembled_words[i] != expected_words[i]) {
            printf("instruction %ld: %08x, expected %08x\n", i, assembled_words[i], expected_words[i]);
            ++wrong;
        }
    return wrong != 0 || assembled_end - assembled_words < 1000;
}
