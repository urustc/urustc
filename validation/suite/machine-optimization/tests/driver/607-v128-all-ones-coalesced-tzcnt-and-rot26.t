// Exercise Batch 98 O3 optimizations: all-ones V128 materialization via
// pcmpeqd, same-input punpcklqdq coalescing into global XMM reg, live 64-bit
// rotate preservation for rol $26 + h2 extraction, backward copy coalescing
// after tzcnt/bsf, and wide zero compare on pmovmskb masks.

#include <emmintrin.h>

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;

extern "C" __attribute__((noinline)) u64 probe_hash_and_empty(
    const u8 *ctrl, u64 raw_hash, u64 mask, u64 groups) {
  u64 rot = (raw_hash << 26) | (raw_hash >> 38);
  u64 idx = rot & mask;
  u8 tag = static_cast<u8>(rot >> 57);
  __m128i needle = _mm_set1_epi8(static_cast<char>(tag));
  __m128i empty = _mm_set1_epi8(static_cast<char>(0xff));
  u64 total = 0;
  for (u64 g = 0; g < groups; ++g) {
    u64 off = (idx + g * 16ULL) & mask;
    __m128i group = _mm_loadu_si128(reinterpret_cast<const __m128i *>(ctrl + off));
    u16 m_tag = static_cast<u16>(_mm_movemask_epi8(_mm_cmpeq_epi8(group, needle)));
    u16 m_emp = static_cast<u16>(_mm_movemask_epi8(_mm_cmpeq_epi8(group, empty)));
    if (m_tag != 0) {
      total += static_cast<u64>(__builtin_ctz(static_cast<u32>(m_tag))) + 1ULL;
    }
    if (m_emp != 0) {
      total += static_cast<u64>(__builtin_ctz(static_cast<u32>(m_emp))) * 100ULL;
    }
  }
  return total;
}

extern "C" __attribute__((noinline)) u32 swar_lookup(
    const u64 *words, const u32 *vals, u64 n, u8 want) {
  u64 splat = static_cast<u64>(want) * 0x0101010101010101ULL;
  for (u64 i = 0; i < n; ++i) {
    u64 x = words[i] ^ splat;
    u64 m = ~(((x & 0x7f7f7f7f7f7f7f7fULL) + 0x7f7f7f7f7f7f7f7fULL) | x) &
            0x8080808080808080ULL;
    while (m != 0) {
      u64 slot = static_cast<u64>(__builtin_ctzll(m)) >> 3;
      u32 v = vals[i * 8ULL + slot];
      if (v != 0) {
        return v;
      }
      m &= m - 1ULL;
    }
  }
  return 0;
}

int main() {
  u64 raw = 0x123456789abcdef0ULL;
  u64 rot = (raw << 26) | (raw >> 38);
  u64 idx = rot & 31ULL;
  u8 tag = static_cast<u8>(rot >> 57);
  u8 linear[64];
  for (int i = 0; i < 64; ++i) {
    linear[i] = 0x22;
  }
  linear[idx + 3] = tag;
  linear[idx + 9] = 0xff;
  u64 got = probe_hash_and_empty(linear, raw, 31ULL, 1ULL);
  if (got != (3ULL + 1ULL + 9ULL * 100ULL)) {
    return 1;
  }

  u64 words[2] = {0x0102030405060708ULL, 0x1122334455667788ULL};
  u32 vals[16] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 77, 0, 0, 0, 0, 0};
  if (swar_lookup(words, vals, 2, 0x66) != 77U) {
    return 2;
  }
  if (swar_lookup(words, vals, 2, 0x99) != 0U) {
    return 3;
  }
  return 0;
}
