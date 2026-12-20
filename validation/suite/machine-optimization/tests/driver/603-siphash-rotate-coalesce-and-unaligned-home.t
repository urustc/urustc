// Exercise O3 commutative binary + constant-rotate register coalescing
// (SipHash-1-3 round pattern), unaligned 4-byte-offset stack home forwarding
// across calls, bulk-zero GPR skip between back-to-back 16-byte struct clears,
// and folded-convert indexed loads in an uncounted loop.

typedef unsigned long long u64;
typedef unsigned int u32;

struct SmallPair {
  u64 lo;
  u64 hi;
};

struct UnalignedFields {
  u32 tag;
  u32 a;
  u32 b;
  u32 c;
  u32 d;
};

static inline u64 rotl64(u64 x, unsigned k) {
  return (x << k) | (x >> (64U - k));
}

extern "C" __attribute__((noinline)) u64 siphash13_blocks(
    u64 k0, u64 k1, const u64 *words, unsigned count) {
  u64 v0 = k0 ^ 0x736f6d6570736575ULL;
  u64 v1 = k1 ^ 0x646f72616e646f6dULL;
  u64 v2 = k0 ^ 0x6c7967656e657261ULL;
  u64 v3 = k1 ^ 0x7465646279746573ULL;
  for (unsigned i = 0; i < count; ++i) {
    u64 m = words[i];
    v3 ^= m;
    v0 += v1;
    v1 = rotl64(v1, 13);
    v1 ^= v0;
    v0 = rotl64(v0, 32);
    v2 += v3;
    v3 = rotl64(v3, 16);
    v3 ^= v2;
    v0 += v3;
    v3 = rotl64(v3, 21);
    v3 ^= v0;
    v2 += v1;
    v1 = rotl64(v1, 17);
    v1 ^= v2;
    v2 = rotl64(v2, 32);
    v0 ^= m;
  }
  return v0 ^ v1 ^ v2 ^ v3;
}

extern "C" __attribute__((noinline)) void clobber_and_fill(
    UnalignedFields *out, u32 seed) {
  out->tag = seed ^ 0x11111111U;
  out->a = seed + 3U;
  out->b = seed * 7U + 5U;
  out->c = seed ^ 0x55555555U;
  out->d = seed + 19U;
}

extern "C" __attribute__((noinline)) u32 consume_pair(u32 x, u32 y) {
  return (x * 33U) ^ (y + 17U);
}

extern "C" __attribute__((noinline)) u32 unaligned_home_forwarding(u32 seed) {
  UnalignedFields f;
  clobber_and_fill(&f, seed);
  u32 r1 = consume_pair(f.a, f.b);
  u32 r2 = consume_pair(f.a, f.c);
  u32 r3 = consume_pair(f.b, f.d);
  return r1 ^ r2 ^ r3 ^ f.a ^ f.c;
}

extern "C" __attribute__((noinline)) void consume_two_pairs(
    const SmallPair *p1, const SmallPair *p2, u64 *out) {
  *out = (p1->lo ^ p1->hi) + (p2->lo ^ p2->hi) + 1ULL;
}

extern "C" __attribute__((noinline)) u64 bulk_zero_gpr_skip(u64 x) {
  SmallPair p1;
  SmallPair p2;
  p1.lo = 0;
  p1.hi = 0;
  u64 mix = (x * 131ULL) ^ (x >> 7);
  p2.lo = 0;
  p2.hi = 0;
  u64 out = 0;
  consume_two_pairs(&p1, &p2, &out);
  return out + mix;
}

extern "C" __attribute__((noinline)) u32 bitscan_index_load(
    const u32 *table, u64 mask) {
  u32 acc = 0;
  while (mask != 0) {
    u64 lowbit = mask & (~mask + 1ULL);
    unsigned bit = 0;
    u64 tmp = lowbit;
    while ((tmp & 1ULL) == 0ULL) {
      tmp >>= 1;
      ++bit;
    }
    acc = (acc * 31U) ^ table[bit >> 3];
    mask &= mask - 1ULL;
  }
  return acc;
}

int main() {
  u64 words[4] = {
      0x0102030405060708ULL,
      0x1122334455667788ULL,
      0xfedcba9876543210ULL,
      0x0011223344556677ULL,
  };
  u64 h1 = siphash13_blocks(0x0706050403020100ULL, 0x0f0e0d0c0b0a0908ULL, words, 4);
  u64 h2 = siphash13_blocks(0x0706050403020100ULL, 0x0f0e0d0c0b0a0908ULL, words, 4);
  if (h1 == 0 || h1 != h2) return 1;

  u32 u = unaligned_home_forwarding(42U);
  u32 expected_a = 45U;
  u32 expected_b = 299U;
  u32 expected_c = 42U ^ 0x55555555U;
  u32 expected_d = 61U;
  u32 expected_u = consume_pair(expected_a, expected_b) ^
                   consume_pair(expected_a, expected_c) ^
                   consume_pair(expected_b, expected_d) ^
                   expected_a ^ expected_c;
  if (u != expected_u) return 2;

  u64 bz = bulk_zero_gpr_skip(12345ULL);
  if (bz != 1ULL + ((12345ULL * 131ULL) ^ (12345ULL >> 7))) return 3;

  u32 tbl[8] = {11, 22, 33, 44, 55, 66, 77, 88};
  u32 bs = bitscan_index_load(tbl, (1ULL << 0) | (1ULL << 16) | (1ULL << 40));
  u32 expected_bs = (((0U * 31U ^ 11U) * 31U ^ 33U) * 31U ^ 66U);
  if (bs != expected_bs) return 4;

  return 0;
}
