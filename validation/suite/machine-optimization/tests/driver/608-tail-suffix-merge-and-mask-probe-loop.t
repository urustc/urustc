// Exercise Batch 99 O3 optimizations: MIR common-suffix tail merging for
// shared drop + large-struct sret copies, non-negative interval preservation
// through register-register `mask &= mask - 1`, direct `tzcnt` without
// redundant `movzwl`, and redundant 16-bit `test` elimination after `and`.

#include <emmintrin.h>

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;

struct Big {
  u64 words[9];
};

static u64 g_drops = 0;

extern "C" __attribute__((noinline)) void fill_big(Big *dst, u64 seed) {
  for (int i = 0; i < 9; ++i) {
    dst->words[i] = seed + static_cast<u64>(i);
  }
}

extern "C" __attribute__((noinline)) void drop_guard(u64 *g) {
  g_drops += *g + 1ULL;
}

extern "C" __attribute__((noinline)) Big dispatch_big(int tag, u64 x) {
  u64 guard = x & 7ULL;
  switch (tag) {
    case 0: {
      Big b0;
      fill_big(&b0, x + 10ULL);
      drop_guard(&guard);
      return b0;
    }
    case 1: {
      Big b1;
      fill_big(&b1, x + 20ULL);
      drop_guard(&guard);
      return b1;
    }
    case 2: {
      Big b2;
      fill_big(&b2, x + 30ULL);
      drop_guard(&guard);
      return b2;
    }
    case 3: {
      Big b3;
      fill_big(&b3, x + 40ULL);
      drop_guard(&guard);
      return b3;
    }
    default: {
      Big b4;
      fill_big(&b4, x + 50ULL);
      drop_guard(&guard);
      return b4;
    }
  }
}

extern "C" __attribute__((noinline)) Big dispatch_flag_suffix(int tag, u64 x) {
  u64 guard = x & 7ULL;
  Big b;
  switch (tag) {
    case 0: {
      u64 v = (x == 11ULL) ? 100ULL : 200ULL;
      fill_big(&b, v);
      drop_guard(&guard);
      return b;
    }
    case 1: {
      u64 v = (x == 22ULL) ? 100ULL : 200ULL;
      fill_big(&b, v);
      drop_guard(&guard);
      return b;
    }
    case 2: {
      u64 v = (x == 33ULL) ? 100ULL : 200ULL;
      fill_big(&b, v);
      drop_guard(&guard);
      return b;
    }
    default: {
      u64 v = (x == 44ULL) ? 100ULL : 200ULL;
      fill_big(&b, v);
      drop_guard(&guard);
      return b;
    }
  }
}

extern "C" __attribute__((noinline)) void fill_big8(
    Big *dst, u64 a, u64 b, u64 c, u64 d, u64 e, u64 f, u64 g) {
  dst->words[0] = a;
  dst->words[1] = b;
  dst->words[2] = c;
  dst->words[3] = d;
  dst->words[4] = e;
  dst->words[5] = f;
  dst->words[6] = g;
  dst->words[7] = f + g;
  dst->words[8] = a + g;
}

extern "C" __attribute__((noinline)) Big dispatch_stack_args(int tag, u64 x) {
  u64 guard = x & 7ULL;
  Big b;
  switch (tag) {
    case 0:
      fill_big8(&b, 1, 2, 3, 4, 5, x + 10ULL, 99ULL);
      drop_guard(&guard);
      return b;
    case 1:
      fill_big8(&b, 1, 2, 3, 4, 5, x + 20ULL, 99ULL);
      drop_guard(&guard);
      return b;
    case 2:
      fill_big8(&b, 1, 2, 3, 4, 5, x + 30ULL, 99ULL);
      drop_guard(&guard);
      return b;
    default:
      fill_big8(&b, 1, 2, 3, 4, 5, x + 40ULL, 99ULL);
      drop_guard(&guard);
      return b;
  }
}

extern "C" __attribute__((noinline)) int probe_u16_bitmask(
    const u8 *ctrl, const u32 *keys, u64 mask, u8 tag, u32 want) {
  __m128i needle = _mm_set1_epi8(static_cast<char>(tag));
  __m128i empty = _mm_set1_epi8(static_cast<char>(0xff));
  u64 pos = 0;
  u64 stride = 0;
  for (;;) {
    __m128i group = _mm_loadu_si128(reinterpret_cast<const __m128i *>(ctrl + pos));
    u16 bits = static_cast<u16>(_mm_movemask_epi8(_mm_cmpeq_epi8(group, needle)));
    while (bits != 0) {
      u64 bit = static_cast<u64>(__builtin_ctz(static_cast<u32>(bits)));
      u64 idx = (pos + bit) & mask;
      if (keys[idx] == want) {
        return static_cast<int>(idx);
      }
      bits = static_cast<u16>(bits & static_cast<u16>(bits - 1U));
    }
    u16 emp = static_cast<u16>(_mm_movemask_epi8(_mm_cmpeq_epi8(group, empty)));
    if (emp != 0) {
      return -1;
    }
    stride += 16ULL;
    pos = (pos + stride) & mask;
  }
}

int main() {
  for (int t = 0; t < 5; ++t) {
    Big r = dispatch_big(t, 100ULL);
    if (r.words[0] != 100ULL + static_cast<u64>((t + 1) * 10) ||
        r.words[8] != 108ULL + static_cast<u64>((t + 1) * 10)) {
      return 1 + t;
    }
  }
  if (g_drops != 5ULL * 5ULL) {
    return 10;
  }
  const u64 keys_tag[4] = {11ULL, 22ULL, 33ULL, 44ULL};
  for (int t = 0; t < 4; ++t) {
    Big hit = dispatch_flag_suffix(t, keys_tag[t]);
    Big miss = dispatch_flag_suffix(t, keys_tag[t] + 1ULL);
    if (hit.words[0] != 100ULL || miss.words[0] != 200ULL) {
      return 12 + t;
    }
    Big sa = dispatch_stack_args(t, 100ULL);
    if (sa.words[5] != 100ULL + static_cast<u64>((t + 1) * 10) || sa.words[6] != 99ULL ||
        sa.words[7] != 199ULL + static_cast<u64>((t + 1) * 10)) {
      return 30 + t;
    }
  }

  u8 ctrl[64];
  u32 keys[64];
  for (int i = 0; i < 64; ++i) {
    ctrl[i] = 0x11;
    keys[i] = static_cast<u32>(i * 7);
  }
  ctrl[2] = 0x55;
  ctrl[5] = 0x55;
  ctrl[11] = 0x55;
  ctrl[19] = 0xff;
  keys[2] = 111U;
  keys[5] = 222U;
  keys[11] = 333U;
  if (probe_u16_bitmask(ctrl, keys, 31ULL, 0x55, 333U) != 11) {
    return 20;
  }
  if (probe_u16_bitmask(ctrl, keys, 31ULL, 0x55, 999U) != -1) {
    return 21;
  }
  return 0;
}
