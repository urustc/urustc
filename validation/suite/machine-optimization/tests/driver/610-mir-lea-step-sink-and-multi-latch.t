// Exercise Batch 101 O3 MIR LEA step sinking (intra-block single-block loops
// and cross-Jcc sinking across multi-latch filtered loops with both dead- and
// live-on-target stepped temporaries) and 32-bit zero-extending step sinking.

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;

struct Entry {
  u8 kind;
  u8 flags;
  u16 pad;
  u32 value;
};

struct State {
  u64 sum;
  u64 hits;
  u64 last_idx;
};

extern "C" __attribute__((noinline)) void on_kind1(
    u64 idx, const Entry *e, State *st) {
  st->sum += idx * 3 + e->value;
  st->hits += 1;
  st->last_idx = idx;
}

extern "C" __attribute__((noinline)) void on_kind2(
    u64 idx, const Entry *e, State *st) {
  st->sum += (idx + 1) * 5 + e->value;
  st->hits += 1;
  st->last_idx = idx;
}

extern "C" __attribute__((noinline)) void on_kind3(
    u64 idx, const Entry *e, State *st) {
  st->sum += (idx + 2) * 7 + e->value;
  st->hits += 1;
  st->last_idx = idx;
}

extern "C" __attribute__((noinline)) void on_kind4(
    u64 idx, const Entry *e, State *st) {
  st->sum += (idx + 3) * 11 + e->value;
  st->hits += 1;
  st->last_idx = idx;
}

extern "C" __attribute__((noinline)) void on_kind5(
    u64 idx, const Entry *e, State *st) {
  st->sum += (idx + 4) * 13 + e->value;
  st->hits += 1;
  st->last_idx = idx;
}

// 5-latch filtered scan loop (`build_call_graph` / `for_each_operand` shape):
// fast path skips kind == 0; five rare arms branch out and rejoin the header.
extern "C" __attribute__((noinline)) void scan_five_latches(
    const Entry *p, const Entry *end, State *st) {
  u64 idx = 0;
  while (p != end) {
    const Entry *cur = p;
    u64 cur_idx = idx;
    p += 1;
    idx += 1;
    u8 k = cur->kind;
    if (k == 0) {
      continue;
    }
    if (k == 1) {
      on_kind1(cur_idx, cur, st);
    } else if (k == 2) {
      on_kind2(cur_idx, cur, st);
    } else if (k == 3) {
      on_kind3(cur_idx, cur, st);
    } else if (k == 4) {
      on_kind4(cur_idx, cur, st);
    } else {
      on_kind5(cur_idx, cur, st);
    }
  }
}

// Single-block loop with pre-incremented pointer + byte store (`build_cfg_light` shape).
extern "C" __attribute__((noinline)) void fill_pattern(
    u8 *p, u8 *end, u8 seed) {
  while (p != end) {
    u8 *cur = p;
    p += 1;
    *cur = seed;
    seed = static_cast<u8>(seed * 3u + 1u);
  }
}

// Filtered scan using a 32-bit wrapping counter alongside a pointer step.
extern "C" __attribute__((noinline)) u64 scan_u32_index(
    const Entry *p, const Entry *end, u32 start_idx) {
  u32 idx = start_idx;
  u64 acc = 0;
  while (p != end) {
    const Entry *cur = p;
    u32 cur_idx = idx;
    p += 1;
    idx += 1u;
    if (cur->kind != 0) {
      acc += static_cast<u64>(cur_idx) + static_cast<u64>(cur->value);
    }
  }
  return acc;
}

int main() {
  Entry entries[8] = {
      {0, 0, 0, 10}, {1, 0, 0, 20}, {0, 0, 0, 30}, {2, 0, 0, 40},
      {3, 0, 0, 50}, {0, 0, 0, 60}, {4, 0, 0, 70}, {5, 0, 0, 80},
  };
  State st = {0, 0, 0};
  scan_five_latches(entries, entries + 8, &st);
  // idx 1 (k=1): 1*3 + 20 = 23
  // idx 3 (k=2): 4*5 + 40 = 60
  // idx 4 (k=3): 6*7 + 50 = 92
  // idx 6 (k=4): 9*11 + 70 = 169
  // idx 7 (k=5): 11*13 + 80 = 223
  // total = 567, hits = 5, last_idx = 7
  if (st.sum != 567 || st.hits != 5 || st.last_idx != 7) return 1;

  u8 buf[6] = {};
  fill_pattern(buf, buf + 6, 5);
  // 5, 16, 49, 148, 189, 56 -> wait: (148*3+1)&255 = 445&255 = 189; (189*3+1)&255 = 568&255 = 56
  if (buf[0] != 5 || buf[1] != 16 || buf[2] != 49 || buf[3] != 148 ||
      buf[4] != 189 || buf[5] != 56) {
    return 2;
  }

  // Wrap u32 counter across 0xffff_fffe -> 0xffff_ffff -> 0 -> 1 -> ...
  u64 wrapped = scan_u32_index(entries, entries + 8, 0xfffffffeu);
  // hits at offsets 1 (0xffffffff), 3 (1), 4 (2), 6 (4), 7 (5)
  // values: 20, 40, 50, 70, 80 -> sum = 260
  // indices: 4294967295 + 1 + 2 + 4 + 5 = 4294967307
  u64 expected = 4294967307ULL + 260ULL;
  if (wrapped != expected) return 3;

  return 0;
}
