// A later subtraction must yield the full distance, even if a preceding
// branch tested an identical subtraction for zero.
extern "C" __attribute__((noinline)) long distance(long end, long begin) {
    if (end - begin)
        return end - begin;
    return 0;
}

extern "C" __attribute__((noinline)) bool digits(const char *p, long n) {
    if (n < 1)
        return false;
    if (n - 1) {
        const char *first = p + 1;
        const char *last = first + (n - 1);
        do {
            if (*first < '0' || *first > '9')
                return false;
        } while (++first != last);
    }
    return true;
}

int main() {
    if (distance(9, 2) != 7 || distance(2, 9) != -7 || distance(3, 3) != 0)
        return 1;
    if (!digits("i", 1) || !digits("i32", 3) || digits("i32f16", 6))
        return 2;
    return 0;
}
