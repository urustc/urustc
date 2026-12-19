// Exercise Batch 106: a result that is a tag word and two payload words is
// merged with a cached result, tested, perhaps recomputed, merged again and
// tested again, with the tag read as the pointer it holds; and a walk to the
// root of a chain is followed by a test whether the walk moved at all. At O3
// the first test of the tag decides the later ones on each path, and the
// copy of the walk's first test in front of its loop leaves without the
// later compare.

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned char u8;

struct Result {
  u64 tag;
  u64 a;
  u64 b;
};

struct Table {
  u64 key;
  u64 cached_b;
  u64 a;
  u64 b;
};

struct Entry {
  u8 linked;
  u32 parent;
};

struct Chains {
  Entry *entries;
  u64 unused;
  u64 len;
  u32 last;
};

static u64 g_words[4] = {11, 22, 33, 44};

// The tag word holds a pointer, and is tested as one.
static inline bool missing(u64 tag) { return reinterpret_cast<const u64 *>(tag) == nullptr; }

static inline u64 word(u64 i) { return reinterpret_cast<u64>(&g_words[i]); }

extern "C" __attribute__((noinline)) void fill(Result *r, const Table *t) {
  r->tag = t->key ? word(t->key & 3) : 0;
  r->a = t->a;
  r->b = t->b;
}

extern "C" __attribute__((noinline)) void lookup(Result *out, const Table *t, u32 sel) {
  Result r;
  u64 tag = 0;
  u64 a;
  u64 b;
  if (sel != 0) {
    a = t->key;
    b = t->cached_b;
  } else {
    fill(&r, t);
    tag = r.tag;
    a = r.a;
    b = r.b;
  }
  if (missing(tag)) {
    u64 w = a + b;
    if (w >= 100) {
      out->tag = word(3);
      out->a = 7;
      out->b = 0;
      return;
    }
    a = w;
    b = 0;
  }
  if (missing(tag)) {
    out->tag = 0;
    out->a = a * 3;
    out->b = b;
    return;
  }
  out->tag = tag;
  out->a = a;
  out->b = b;
}

extern "C" __attribute__((noinline)) void note(Chains *c, u32 root) { c->last = root; }

extern "C" __attribute__((noinline)) u32 find(Chains *c, u32 x) {
  u32 cur = x;
  while ((cur & 0x80000000u) == 0) {
    if (cur >= c->len) __builtin_trap();
    const Entry *e = &c->entries[cur];
    if (e->linked != 1) break;
    cur = e->parent;
  }
  if (cur != x) note(c, cur);
  return cur;
}

int main() {
  Table t = {5, 30, 11, 22};
  Result out = {0, 0, 0};
  lookup(&out, &t, 0);
  if (out.tag != word(1) || out.a != 11 || out.b != 22) return 1;
  lookup(&out, &t, 1);
  if (out.tag != 0 || out.a != 105 || out.b != 0) return 2;
  t.key = 0;
  lookup(&out, &t, 0);
  if (out.tag != 0 || out.a != 99 || out.b != 0) return 3;
  t.a = 90;
  lookup(&out, &t, 0);
  if (out.tag != word(3) || out.a != 7) return 4;

  Entry entries[4] = {{1, 1}, {1, 2}, {0, 0}, {1, 0x80000007u}};
  Chains c = {entries, 0, 4, 0};
  if (find(&c, 2) != 2 || c.last != 0) return 5;
  if (find(&c, 0) != 2 || c.last != 2) return 6;
  c.last = 0;
  if (find(&c, 0x80000003u) != 0x80000003u || c.last != 0) return 7;
  if (find(&c, 3) != 0x80000007u || c.last != 0x80000007u) return 8;
  return 0;
}
