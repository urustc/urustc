// Exercise Batch 105: a local whose one-past-the-end address is formed (the
// end of a walk over it) gets a spare word instead of pinning the frame, so
// the frame's objects are still shared, ordered and cleaned around it; and
// loops with several conditional latches, or with the exit of an inner loop
// as their latch, are rotated at O3.

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned char u8;

struct Rec {
  u32 key;
  u32 value;
};

static u64 g_a[4];
static u64 g_b[5];
static Rec g_recs[3];

extern "C" __attribute__((noinline)) void fill(u64 *begin, u64 *end, u64 seed) {
  for (u64 *p = begin; p != end; ++p) {
    *p = seed;
    seed = seed * 6364136223846793005ULL + 1442695040888963407ULL;
  }
}

extern "C" __attribute__((noinline)) u64 sum(const u64 *begin, const u64 *end) {
  u64 s = 0;
  while (begin != end) {
    s += *begin;
    ++begin;
  }
  return s;
}

extern "C" __attribute__((noinline)) u64 finish(
    u64 *a, u64 *b, Rec *recs, u64 seed, u64 guard1, u64 guard2, u64 *out_mid) {
  fill(a, a + 4, seed);
  fill(b, b + 5, seed + 1);
  for (Rec *r = recs; r != recs + 3; ++r) {
    r->key = static_cast<u32>(r - recs);
    r->value = static_cast<u32>(seed) + r->key;
  }
  u64 total = sum(a, a + 4) + sum(b, b + 5);
  for (const Rec *r = recs; r != recs + 3; ++r) {
    total += static_cast<u64>(r->key) * 7 + r->value;
  }
  *out_mid = guard1 + guard2;
  u64 back = 0;
  for (u64 *p = b + 5; p != b;) {
    --p;
    back = back * 3 + (*p & 0xff);
  }
  return total ^ back ^ guard1 ^ (guard2 << 1);
}

// The same walk over statics: no frame object is involved.
extern "C" __attribute__((noinline)) u64 walk_statics(u64 seed, u64 *out_mid) {
  return finish(g_a, g_b, g_recs, seed, seed ^ 0x1111, seed ^ 0x2222, out_mid);
}

// Arrays and scalars side by side in one frame; each array is walked to its
// end, forward and backward, and the scalars between them must survive.
extern "C" __attribute__((noinline)) u64 walk_locals(u64 seed, u64 *out_mid) {
  u64 a[4];
  u64 guard1 = seed ^ 0x1111;
  u64 b[5];
  u64 guard2 = seed ^ 0x2222;
  Rec recs[3];
  fill(a, a + 4, seed);
  fill(b, b + 5, seed + 1);
  for (Rec *r = recs; r != recs + 3; ++r) {
    r->key = static_cast<u32>(r - recs);
    r->value = static_cast<u32>(seed) + r->key;
  }
  u64 total = sum(a, a + 4) + sum(b, b + 5);
  for (const Rec *r = recs; r != recs + 3; ++r) {
    total += static_cast<u64>(r->key) * 7 + r->value;
  }
  *out_mid = guard1 + guard2;
  u64 back = 0;
  for (u64 *p = b + 5; p != b;) {
    --p;
    back = back * 3 + (*p & 0xff);
  }
  return total ^ back ^ guard1 ^ (guard2 << 1);
}

// Five latches: four early `continue`s, each with its own count, and the
// path that keeps the record.
extern "C" __attribute__((noinline)) u64 filter(
    const Rec *p, const Rec *end, u64 *kept) {
  u64 n = 0;
  for (; p != end; ++p) {
    if (p->key == 1) {
      n += 2;
      continue;
    }
    if (p->value == 2) {
      n += 3;
      continue;
    }
    if ((p->key ^ p->value) == 3) {
      n += 4;
      continue;
    }
    if (p->key + p->value == 40) {
      n += 5;
      continue;
    }
    n += 1;
    *kept += n;
  }
  return n;
}

// The latch of the outer loop is the exit of the inner one.
extern "C" __attribute__((noinline)) u64 rows(
    const volatile u64 *cell, u64 r, u64 c) {
  u64 acc = 0;
  for (u64 i = 0; i != r; ++i) {
    u64 a = acc;
    for (u64 j = 0; j != c; ++j) {
      a += *cell;
    }
    if (a == 42) {
      break;
    }
    acc = a;
  }
  return acc;
}

int main() {
  for (u64 seed = 1; seed != 6; ++seed) {
    u64 mid_locals = 0;
    u64 mid_statics = 0;
    u64 locals = walk_locals(seed * 977, &mid_locals);
    u64 statics = walk_statics(seed * 977, &mid_statics);
    if (locals != statics || mid_locals != mid_statics) return 1;
  }

  Rec recs[6] = {{1, 100}, {9, 2}, {5, 6}, {15, 25}, {7, 7}, {8, 1}};
  u64 kept = 0;
  // 2, +3 = 5, +4 = 9, +5 = 14, kept at 15, kept at 16
  u64 n = filter(recs, recs + 6, &kept);
  if (n != 16 || kept != 31) return 2;
  if (filter(recs, recs, &kept) != 0 || kept != 31) return 3;

  volatile u64 cell = 3;
  if (rows(&cell, 4, 5) != 60) return 4;
  cell = 14;
  if (rows(&cell, 4, 3) != 0) return 5;
  if (rows(&cell, 0, 3) != 0) return 6;
  return 0;
}
