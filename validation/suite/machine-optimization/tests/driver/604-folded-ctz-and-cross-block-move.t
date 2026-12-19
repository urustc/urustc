// Exercise O3 folded-convert ctz->shift coalescing, single-predecessor
// cross-block redundant register-copy elimination, and 9-byte packed struct
// unaligned 64-bit word round-trips.

typedef unsigned long long u64;
typedef unsigned int u32;

struct PackedOptionU64 {
  unsigned char tag;
  unsigned char bytes[8];
};

extern "C" __attribute__((noinline)) u64 packed_option_roundtrip(u64 x) {
  PackedOptionU64 opt;
  opt.tag = 0;
  for (unsigned i = 0; i < 8; ++i) {
    opt.bytes[i] = static_cast<unsigned char>((x >> (i * 8)) & 0xffULL);
  }
  if (opt.tag != 0) return 0;
  u64 out = 0;
  for (unsigned i = 0; i < 8; ++i) {
    out |= static_cast<u64>(opt.bytes[i]) << (i * 8);
  }
  return out;
}

extern "C" __attribute__((noinline)) int union_find_step(
    const unsigned *tags, const int *parents, unsigned len, int x) {
  int cur = x;
  while (cur >= 0 && static_cast<unsigned>(cur) < len) {
    if (tags[cur] != 1U) break;
    cur = parents[cur];
  }
  return cur;
}

extern "C" __attribute__((noinline)) unsigned probe_ctz_lanes(
    const unsigned *entries, u64 matches, unsigned target) {
  while (matches != 0ULL) {
    unsigned bit = static_cast<unsigned>(__builtin_ctzll(matches));
    unsigned lane = bit >> 3;
    if (entries[lane] == target) {
      return lane;
    }
    matches &= matches - 1ULL;
  }
  return 99U;
}

int main() {
  u64 v = 0x89abcdef01234567ULL;
  if (packed_option_roundtrip(v) != v) return 1;

  unsigned tags[5] = {0, 1, 1, 1, 0};
  int parents[5] = {0, 0, 1, 2, 4};
  if (union_find_step(tags, parents, 5, 3) != 0) return 2;
  if (union_find_step(tags, parents, 5, -1) != -1) return 3;
  if (union_find_step(tags, parents, 5, 4) != 4) return 4;

  unsigned entries[8] = {10, 20, 30, 40, 50, 60, 70, 80};
  u64 mask = (1ULL << 8) | (1ULL << 32) | (1ULL << 56);
  if (probe_ctz_lanes(entries, mask, 50) != 4U) return 5;
  if (probe_ctz_lanes(entries, mask, 80) != 7U) return 6;
  if (probe_ctz_lanes(entries, mask, 999) != 99U) return 7;
  return 0;
}
