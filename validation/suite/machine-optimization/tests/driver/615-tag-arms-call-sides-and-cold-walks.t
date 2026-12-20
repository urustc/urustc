// Exercise Batch 109: block placement gives the equal arm of a test against
// a nonzero constant a small share, the zero arm of a byte test a large one
// and the exit of a loop one pass in five; a call on one side of a test
// decides only between two sides that rejoin at once, where the side that
// calls takes the jump; a test left with both targets elsewhere takes one of
// them from below; at O3 a side that jumps to a test takes a copy of it only
// when the test is one instruction; and a function marked cold has its loops
// rotated like any other. Wherever the blocks end up, a chain of tag tests,
// a flag test, a test with a call on one side, two sides that rejoin at a
// test and the loops of a cold function must each compute what their source
// says.

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned char u8;

struct Item {
  u8 tag;
  u8 flag;
  u32 count;
  u64 value;
};

static u64 g_calls;

extern "C" __attribute__((noinline)) u64 helper(u64 x) {
  g_calls += 1;
  return x * 3 + 1;
}

// A chain of tests of one tag against nonzero constants: each takes its arm
// seldom, so the arms sit behind the chain.
extern "C" __attribute__((noinline)) u64 classify(const Item *p) {
  if (p->tag == 1) return p->value + 10;
  if (p->tag == 2) return p->value * 2;
  if (p->tag == 5) return p->value ^ 0xff;
  if (p->tag == 9) return helper(p->value);
  return p->value;
}

// A flag byte is mostly zero.
extern "C" __attribute__((noinline)) u64 flagged(const Item *p, u64 x) {
  u64 r = x + p->count;
  if (p->flag == 0) {
    r += p->value;
  } else {
    r ^= p->value << 1;
  }
  return r * 5;
}

// One side of the test calls and falls into what the test also reaches:
// the call does not send it behind the return.
extern "C" __attribute__((noinline)) u64 guarded(u64 x, u64 y) {
  u64 a = helper(x);
  if (a < y) {
    a = helper(a);
  }
  return helper(a) + 1;
}

// One side of the test calls, the other does not, and the two rejoin: one
// of them jumps past the other, and it is the side that calls.
extern "C" __attribute__((noinline)) u64 either(u64 x, u64 y) {
  u64 a = helper(x);
  u64 r;
  if (a < y) {
    r = helper(a);
  } else {
    r = a + 0x12345678;
  }
  return helper(r) + 1;
}

// Two sides store and rejoin at a test: of one field, and of two added.
extern "C" __attribute__((noinline)) u64 rejoin(Item *p, u64 *out, u32 c) {
  if (c) {
    *out = 1;
  } else {
    *out = 2;
  }
  if (p->count == 7) return helper(1);
  if (c) {
    *out += 4;
  } else {
    *out += 8;
  }
  if (p->count + p->value == 513) return helper(2);
  return helper(3);
}

// A short list walked to its end marker, then a tail that runs each time.
extern "C" __attribute__((noinline)) u64 walk(const Item *p, u64 n, u8 stop) {
  u64 sum = 0;
  u64 i = 0;
  for (; i < n; ++i) {
    if (p[i].tag == stop) break;
    sum += p[i].value;
  }
  return sum * 2 + i;
}

// A function that runs seldom still tests its loops at the bottom.
extern "C" __attribute__((noinline, cold)) u64 report(const Item *p, u64 n, u64 *flags) {
  u64 sum = 0;
  for (u64 i = 0; i < n; ++i) sum += p[i].count;
  u64 set = 0;
  for (u64 i = 0; i < n; ++i) {
    if (p[i].flag != 0) set += 1;
  }
  *flags = set;
  return sum;
}

int main() {
  Item items[6] = {
      {1, 0, 3, 100}, {2, 0, 5, 200}, {5, 1, 7, 300}, {9, 0, 11, 400}, {4, 1, 13, 500}, {7, 0, 17, 600},
  };

  if (classify(&items[0]) != 110) return 1;
  if (classify(&items[1]) != 400) return 2;
  if (classify(&items[2]) != (300 ^ 0xff)) return 3;
  if (classify(&items[3]) != 1201 || g_calls != 1) return 4;
  if (classify(&items[4]) != 500 || classify(&items[5]) != 600 || g_calls != 1) return 5;

  if (flagged(&items[0], 1) != (1 + 3 + 100) * 5) return 6;
  if (flagged(&items[2], 1) != ((1 + 7) ^ 600) * 5) return 7;

  g_calls = 0;
  // helper(1) = 4 < 9: helper(4) = 13, helper(13) = 40.
  if (either(1, 9) != 41 || g_calls != 3) return 8;
  // helper(1) = 4 >= 4: 4 + 0x12345678, then helper of it.
  if (either(1, 4) != (4 + 0x12345678ull) * 3 + 2 || g_calls != 5) return 9;

  u64 calls = g_calls;
  g_calls = 0;
  // helper(1) = 4 < 9: helper(4) = 13, helper(13) = 40.
  if (guarded(1, 9) != 41 || g_calls != 3) return 23;
  // helper(1) = 4 >= 4: helper(4) = 13.
  if (guarded(1, 4) != 14 || g_calls != 5) return 24;
  g_calls = calls;

  if (walk(items, 6, 9) != (100 + 200 + 300) * 2 + 3) return 10;
  if (walk(items, 6, 1) != 0) return 11;
  if (walk(items, 6, 8) != 2100 * 2 + 6) return 12;
  if (walk(items, 0, 8) != 0) return 13;

  u64 out = 0;
  g_calls = 0;
  // items[2].count is 7.
  if (rejoin(&items[2], &out, 1) != 4 || out != 1) return 17;
  if (rejoin(&items[2], &out, 0) != 4 || out != 2) return 18;
  // items[4]: 13 + 500 = 513.
  if (rejoin(&items[4], &out, 1) != 7 || out != 5) return 19;
  if (rejoin(&items[4], &out, 0) != 7 || out != 10) return 20;
  if (rejoin(&items[0], &out, 1) != 10 || out != 5) return 21;
  if (rejoin(&items[0], &out, 0) != 10 || out != 10 || g_calls != 6) return 22;

  u64 flags = 99;
  if (report(items, 6, &flags) != 56 || flags != 2) return 14;
  if (report(items, 0, &flags) != 0 || flags != 0) return 15;
  if (report(items, 1, &flags) != 3 || flags != 0) return 16;
  return 0;
}
