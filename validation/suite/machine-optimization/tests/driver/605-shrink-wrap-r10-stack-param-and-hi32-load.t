// Exercise O3 shrink-wrapping with R10/R11 scratch spares on a 4-arg fast-return
// scan loop, incoming stack-parameter home reuse on 8-arg calls, and high-32-bit
// word load narrowing across a call.

typedef unsigned long long u64;
typedef unsigned int u32;

struct Entry {
  const void *pass;
  u32 version;
  unsigned char reported;
  unsigned char pad[3];
};

struct Context {
  const Entry *ptr;
  u64 len;
  u32 version;
  u32 pad;
};

static u64 g_slow_hits = 0;

extern "C" __attribute__((noinline)) u64 slow_record(
    const Context *ctx, const void *pass, const char *name, u64 name_len) {
  g_slow_hits += name_len + (ctx->version & 0xffU) + (pass != nullptr ? 1ULL : 0ULL);
  return name[0] ? 1ULL : 0ULL;
}

extern "C" __attribute__((noinline)) u64 scan_settled_4arg(
    const Context *ctx, const void *pass, const char *name, u64 name_len) {
  const Entry *cur = ctx->ptr;
  const Entry *end = cur + ctx->len;
  u32 ver = ctx->version;
  while (cur != end) {
    if (cur->pass == pass && cur->version == ver) {
      return cur->reported;
    }
    ++cur;
  }
  return slow_record(ctx, pass, name, name_len);
}

extern "C" __attribute__((noinline)) u64 barrier_fn(u64 x) {
  return x ^ 0x12345678ULL;
}

extern "C" __attribute__((noinline)) u64 sum_stack_hi32(
    u64 a0, u64 a1, u64 a2, u64 a3, u64 a4, u64 a5, u64 s6, u64 s7) {
  u64 k = barrier_fn(a0 + a1 + a2 + a3 + a4 + a5);
  u64 h6 = s6 >> 32;
  u64 h7 = s7 >> 32;
  return k + h6 + h7 + (s6 & 0xffffffffULL) + (s7 & 0xffffffffULL);
}

int main() {
  int tag1 = 1, tag2 = 2, tag3 = 3;
  Entry entries[2] = {
      {&tag1, 7U, 1, {0, 0, 0}},
      {&tag2, 7U, 0, {0, 0, 0}},
  };
  Context ctx = {entries, 2ULL, 7U, 0U};
  if (scan_settled_4arg(&ctx, &tag1, "alpha", 5ULL) != 1ULL) return 1;
  if (scan_settled_4arg(&ctx, &tag2, "beta", 4ULL) != 0ULL) return 2;
  if (g_slow_hits != 0ULL) return 3;
  if (scan_settled_4arg(&ctx, &tag3, "gamma", 5ULL) != 1ULL) return 4;
  if (g_slow_hits != 13ULL) return 5;

  u64 s6 = (0x00000012ULL << 32) | 0x00000034ULL;
  u64 s7 = (0x00000056ULL << 32) | 0x00000078ULL;
  u64 got = sum_stack_hi32(1, 2, 3, 4, 5, 6, s6, s7);
  u64 want = (21ULL ^ 0x12345678ULL) + 0x12ULL + 0x56ULL + 0x34ULL + 0x78ULL;
  if (got != want) return 6;
  return 0;
}
