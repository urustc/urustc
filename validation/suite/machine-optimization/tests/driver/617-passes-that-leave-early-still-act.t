// Exercise Batch 111: four passes leave early where they have nothing to act
// on. Copy coalescing leaves a body with no slot, no store and no block copy;
// the pass of jump threading over constant inputs skips a block that no edge
// enters with one; tail merging stops where no two blocks end alike; and the
// split of packed phis stops reading once every candidate is ruled out.
// Where each does have something to act on it must still act, and either
// way the program must compute what its source says: a pair zeroed by stores,
// a table copied from a constant, a buffer one memset filled, a flag set to
// constants on some edges and computed on others, returns that share their
// last instructions, and two halves packed into a word through a join.

typedef unsigned long long u64;
typedef unsigned int u32;

struct Pair {
  u64 a, b;
};

static const Pair kPair = {111, 222};

// Stores of zero over the whole of a small object, then a copy out.
extern "C" __attribute__((noinline)) void zero_pair(Pair *out) {
  Pair z;
  z.a = 0;
  z.b = 0;
  *out = z;
}

// A local copy of a constant table, then a read.
extern "C" __attribute__((noinline)) u64 from_table(u64 i) {
  Pair t = kPair;
  const u64 *p = &t.a;
  return p[i];
}

// One memset and a read: no store and no block copy.
extern "C" __attribute__((noinline)) u64 uniform(u64 i) {
  u64 u[4];
  __builtin_memset(u, 1, sizeof u);
  return u[i];
}

// No slot, no store, no block copy.
extern "C" __attribute__((noinline)) u64 plain(u64 a, u64 b) { return (a + b) * 3; }

// Two edges bring a constant flag to the test, the third computes it.
extern "C" __attribute__((noinline)) u64 flagged(u64 x, u64 y) {
  int flag;
  if (x < 10)
    flag = 1;
  else if (x < 20)
    flag = 0;
  else
    flag = int(y & 1);
  u64 r = x * 7;
  if (flag)
    r += y;
  else
    r -= y;
  return r;
}

// No edge brings a constant.
extern "C" __attribute__((noinline)) u64 unflagged(u64 x, u64 y) {
  u64 f = x < 10 ? y & 1 : (y >> 1) & 1;
  u64 r = x * 7;
  if (f)
    r += y;
  else
    r -= y;
  return r;
}

// Three returns share their last instructions, the fourth ends otherwise.
extern "C" __attribute__((noinline)) u64 tails(u64 k, u64 *out) {
  switch (k & 3) {
    case 0:
      out[0] = k + 1;
      out[1] = 7;
      return k * 2;
    case 1:
      out[0] = k + 2;
      out[1] = 7;
      return k * 2;
    case 2:
      out[0] = k + 3;
      out[1] = 7;
      return k * 2;
    default:
      out[0] = k + 4;
      out[1] = 9;
      return k * 3;
  }
}

// Two halves packed into a word on each side of a join and taken apart.
extern "C" __attribute__((noinline)) u64 packed(u32 a, u32 b, int which) {
  u64 word;
  if (which)
    word = (u64(a) << 32) | b;
  else
    word = (u64(b) << 32) | a;
  u32 hi = u32(word >> 32), lo = u32(word);
  return u64(hi) * 3 + lo;
}

// The same join, with a reader of the whole word that rules the split out.
extern "C" __attribute__((noinline)) u64 packed_whole(u32 a, u32 b, int which) {
  u64 word;
  if (which)
    word = (u64(a) << 32) | b;
  else
    word = u64(b);
  if (word > 0x100000000ull) return word - 5;
  return u32(word >> 32) + u32(word);
}

int main() {
  Pair out = {5, 6};
  zero_pair(&out);
  if (out.a != 0 || out.b != 0) return 1;
  if (from_table(0) != 111 || from_table(1) != 222) return 2;
  for (u64 i = 0; i < 4; ++i)
    if (uniform(i) != 0x0101010101010101ull) return 3;
  if (plain(4, 5) != 27) return 4;
  for (u64 x = 0; x < 30; ++x)
    for (u64 y = 0; y < 4; ++y) {
      int flag = x < 10 ? 1 : x < 20 ? 0 : int(y & 1);
      u64 want = flag ? x * 7 + y : x * 7 - y;
      if (flagged(x, y) != want) return 5;
      u64 f = x < 10 ? y & 1 : (y >> 1) & 1;
      want = f ? x * 7 + y : x * 7 - y;
      if (unflagged(x, y) != want) return 6;
    }
  for (u64 k = 0; k < 8; ++k) {
    u64 o[2] = {0, 0};
    u64 r = tails(k, o);
    u64 m = k & 3;
    if (m == 3) {
      if (r != k * 3 || o[0] != k + 4 || o[1] != 9) return 7;
    } else if (r != k * 2 || o[0] != k + 1 + m || o[1] != 7) {
      return 8;
    }
  }
  if (packed(2, 3, 1) != 9) return 9;
  if (packed(2, 3, 0) != 11) return 10;
  if (packed_whole(2, 3, 1) != ((2ull << 32) | 3) - 5) return 11;
  if (packed_whole(2, 3, 0) != 3) return 12;
  if (packed_whole(0, 7, 1) != 7) return 13;
  return 0;
}
