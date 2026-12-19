// Exercise Batch 97 O3 machine optimizations: dead GPR write elimination after
// dead frame store removal and branch threading, dying-register reuse on homed
// temps across calls, 0 - idx lowering to neg, integer-domain SSE2 movdqu/movdqa
// with same-input punpcklqdq coalescing, and ctz nonzero sentinel elimination.

#include <emmintrin.h>

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;

struct Big {
  u64 f0, f1, f2, f3, f4, f5;
};

extern "C" __attribute__((noinline)) u64 dead_zero_fields(int flag, u64 x) {
  Big b = {0, 0, 0, 0, 0, 0};
  if (flag) {
    b.f2 = x + 3;
  } else {
    b.f2 = x + 7;
  }
  return b.f2;
}

extern "C" __attribute__((noinline)) u64 neg_bucket_load(const u64 *end, u64 idx) {
  return end[0ULL - idx - 1ULL];
}

extern "C" __attribute__((noinline)) u64 call_barrier(u64 x) {
  return (x * 0x9e3779b97f4a7c15ULL) ^ (x >> 17);
}

extern "C" __attribute__((noinline)) int probe_group_sse2(
    const u8 *ctrl, const u64 *buckets_end, u8 tag, u64 want) {
  __m128i group = _mm_loadu_si128(reinterpret_cast<const __m128i *>(ctrl));
  __m128i needle = _mm_set1_epi8(static_cast<char>(tag));
  u16 mask = static_cast<u16>(_mm_movemask_epi8(_mm_cmpeq_epi8(group, needle)));
  while (mask != 0) {
    u32 bit = static_cast<u32>(__builtin_ctz(static_cast<u32>(mask) | 0x10000U));
    mask = static_cast<u16>(mask & (mask - 1U));
    u64 got = buckets_end[0ULL - static_cast<u64>(bit) - 1ULL];
    if (call_barrier(got) == want) {
      return static_cast<int>(bit);
    }
  }
  return -1;
}

int main() {
  if (dead_zero_fields(1, 10) != 13ULL) return 1;
  if (dead_zero_fields(0, 10) != 17ULL) return 2;

  u64 buckets[16];
  for (int i = 0; i < 16; ++i) {
    buckets[15 - i] = 1000ULL + static_cast<u64>(i) * 11ULL;
  }
  const u64 *buckets_end = buckets + 16;
  if (neg_bucket_load(buckets_end, 5) != 1055ULL) return 3;

  u8 ctrl[16] = {0xff, 0xff, 0x2a, 0xff, 0xff, 0x2a, 0xff, 0xff,
                 0xff, 0xff, 0x2a, 0xff, 0xff, 0xff, 0xff, 0xff};
  u64 target_hash = call_barrier(1000ULL + 10ULL * 11ULL);
  if (probe_group_sse2(ctrl, buckets_end, 0x2a, target_hash) != 10) return 4;
  if (probe_group_sse2(ctrl, buckets_end, 0x77, target_hash) != -1) return 5;
  return 0;
}
