// The last call of a function may not become a jump while the callee can
// still reach one of the function's locals. An over-aligned local lies in
// the frame that such a jump gives back, although it is found through a
// register of its own. Each reader fills a larger local than its caller
// has before it reads what it was given.
struct alignas(32) Row { unsigned long long cells[4]; };
struct alignas(64) Table { Row rows[2]; };

extern "C" __attribute__((noinline)) void fill(unsigned long long* cells, unsigned count, unsigned long long first) {
    for (unsigned i = 0; i < count; ++i) cells[i] = first + i;
}

extern "C" __attribute__((noinline)) unsigned long long sum(const unsigned long long* cells) {
    volatile unsigned long long room[40];
    for (unsigned i = 0; i < 40; ++i) room[i] = i;
    return cells[0] + 10 * cells[1] + 100 * cells[2] + 1000 * cells[3] + room[0];
}

extern "C" __attribute__((noinline)) unsigned long long whole_object(unsigned long long first) {
    Row row;
    fill(row.cells, 4, first);
    return sum(row.cells);
}

extern "C" __attribute__((noinline)) unsigned long long inner_object(unsigned long long first) {
    Table table;
    fill(table.rows[0].cells, 8, first);
    return sum(table.rows[1].cells);
}

extern "C" __attribute__((noinline)) unsigned long long one_of_two(unsigned long long first, bool other) {
    Row row, spare;
    fill(row.cells, 4, first);
    fill(spare.cells, 4, first + 4);
    if (other) return sum(spare.cells);
    return sum(row.cells);
}

int main() {
    if (whole_object(1) != 4321 || inner_object(1) != 8765)
        return 1;
    if (one_of_two(1, false) != 4321 || one_of_two(1, true) != 8765)
        return 2;
    return 0;
}
