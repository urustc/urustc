// Exercise Batch 100 O3 optimizations: conditional-latch loop rotation with
// header IV step sinking (including exit-block step sinking and multi-latch
// scans) and dead-lea folding into indexed Store/Load/Cmp addressing modes.

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned char u8;

struct Pair {
  u64 k;
  u64 v;
};

struct Rec {
  u8 tag;
  u8 pad[3];
  u32 val;
  u64 extra[2];
};

struct MiniVec {
  u32 *data;
  u64 len;
  u64 cap;
};

extern "C" __attribute__((noinline)) u64 find_pair(
    const Pair *p, u64 len, u64 target) {
  while (len != 0) {
    len -= 1;
    const Pair *cur = p;
    p += 1;
    if (cur->k == target) {
      return cur->v;
    }
  }
  return ~0ULL;
}

extern "C" __attribute__((noinline)) const Rec *scan_exit_next(
    const Rec *p, const Rec *end, u32 *out_val) {
  while (p != end) {
    const Rec *cur = p;
    p += 1;
    if (cur->tag == 0xff) {
      *out_val = cur->val;
      return p;
    }
  }
  return nullptr;
}

extern "C" __attribute__((noinline)) void on_symbol_hit(
    u64 pos, const u64 *elem, u64 *acc) {
  *acc += pos + (*elem >> 8);
}

extern "C" __attribute__((noinline)) void scan_multi_latch(
    const u64 *p, const u64 *end, u64 *acc) {
  u64 pos = 0;
  while (p != end) {
    u64 at = pos;
    pos += 1;
    const u64 *cur = p;
    p += 1;
    if ((*cur & 0xffULL) == 3ULL) {
      on_symbol_hit(at, cur, acc);
    }
  }
}

extern "C" __attribute__((noinline)) int push_u32(MiniVec *v, u32 val) {
  u64 n = v->len;
  if (n == v->cap) {
    return 0;
  }
  u32 *slot = v->data + n;
  *slot = val;
  v->len = n + 1;
  return 1;
}

int main() {
  Pair pairs[5] = {{10, 100}, {20, 200}, {30, 300}, {40, 400}, {50, 500}};
  if (find_pair(pairs, 5, 40) != 400) return 1;
  if (find_pair(pairs, 5, 99) != ~0ULL) return 2;
  if (find_pair(pairs, 0, 10) != ~0ULL) return 3;

  Rec recs[4] = {};
  recs[2].tag = 0xff;
  recs[2].val = 12345;
  u32 out = 0;
  const Rec *after = scan_exit_next(recs, recs + 4, &out);
  if (after != recs + 3 || out != 12345) return 4;
  if (scan_exit_next(recs, recs + 2, &out) != nullptr) return 5;

  u64 words[4] = {0x1003ULL, 0x2001ULL, 0x3003ULL, 0x4000ULL};
  u64 acc = 0;
  scan_multi_latch(words, words + 4, &acc);
  // hits at pos=0 (0x10) and pos=2 (0x30): (0 + 16) + (2 + 48) = 66
  if (acc != 66) return 6;

  u32 buf[4] = {0, 0, 0, 0};
  MiniVec mv = {buf, 0, 4};
  for (u32 i = 0; i < 4; ++i) {
    if (!push_u32(&mv, 100 + i)) return 7;
  }
  if (push_u32(&mv, 999) != 0) return 8;
  if (mv.len != 4 || buf[0] != 100 || buf[3] != 103) return 9;
  return 0;
}
