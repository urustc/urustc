// Exercise Batch 108: a fixed copy of 257 to 3071 bytes runs as a loop of
// 64-byte steps above -O0, with the last bytes moved together with the
// sixteen that end the object. Every size around a step and around the two
// ends of the range must copy exactly its own bytes, leave both neighbours
// alone, survive copying an object onto itself, and keep the values that
// live in registers across the copy.

typedef unsigned long long u64;

template <int N> struct S {
  unsigned char b[N];
};

template <int N> struct Guarded {
  unsigned char pre[32];
  S<N> v;
  unsigned char post[32];
};

template <int N> __attribute__((noinline)) void fill(S<N> &s, unsigned seed) {
  for (int i = 0; i < N; i++) {
    seed = seed * 1103515245u + 12345u;
    s.b[i] = (unsigned char)(seed >> 16);
  }
}

template <int N> __attribute__((noinline)) unsigned sum(const S<N> &s) {
  unsigned h = 2166136261u;
  for (int i = 0; i < N; i++) h = (h ^ s.b[i]) * 16777619u;
  return h;
}

template <int N> __attribute__((noinline)) void copy(S<N> *d, const S<N> *s) { *d = *s; }

// The four integer arguments arrive in the registers the copy uses for its
// addresses and its count; all of them are read after it.
template <int N>
__attribute__((noinline)) u64 keep(S<N> *d, const S<N> *s, u64 x, u64 y, u64 z, u64 w) {
  *d = *s;
  return x + y * 3 + z * 5 + w * 7 + d->b[0] + s->b[N - 1];
}

// A comparison made before the copy and used after it.
template <int N> __attribute__((noinline)) int pick(S<N> *d, const S<N> *s, long a, long b) {
  bool less = a < b;
  *d = *s;
  return less ? d->b[N / 2] + 1000 : d->b[N / 2] + 2000;
}

template <int N> __attribute__((noinline)) int check(unsigned seed) {
  static Guarded<N> a, b;
  for (int i = 0; i < 32; i++) {
    a.pre[i] = b.pre[i] = 0xA5;
    a.post[i] = b.post[i] = 0x5A;
  }
  fill(a.v, seed);
  fill(b.v, seed + 7);
  copy(&b.v, &a.v);
  for (int i = 0; i < 32; i++)
    if (b.pre[i] != 0xA5 || b.post[i] != 0x5A || a.pre[i] != 0xA5 || a.post[i] != 0x5A) return 1;
  for (int i = 0; i < N; i++)
    if (b.v.b[i] != a.v.b[i]) return 2;
  unsigned want = sum(a.v);
  static S<N> c;
  c = b.v;
  copy(&c, &c);
  if (sum(c) != want) return 3;
  fill(b.v, seed + 11);
  if (keep(&b.v, &a.v, 3, 5, 7, 11) != 3 + 15 + 35 + 77 + (u64)a.v.b[0] + a.v.b[N - 1]) return 4;
  if (sum(b.v) != want) return 5;
  fill(b.v, seed + 13);
  if (pick(&b.v, &a.v, -2, 9) != a.v.b[N / 2] + 1000) return 6;
  if (pick(&b.v, &a.v, 9, -2) != a.v.b[N / 2] + 2000) return 7;
  if (sum(b.v) != want) return 8;
  return 0;
}

#define CHECK(N)                                                                                   \
  if (int r = check<N>(N##u)) return (N % 23) * 10 + r;

int main() {
  // Straight moves end at 256.
  CHECK(255) CHECK(256)
  // The first sizes of the loop, with every kind of remainder.
  CHECK(257) CHECK(263) CHECK(264) CHECK(271) CHECK(272) CHECK(273) CHECK(287) CHECK(288)
  CHECK(303) CHECK(304) CHECK(305) CHECK(319) CHECK(320) CHECK(321) CHECK(335) CHECK(336)
  CHECK(337) CHECK(383) CHECK(384) CHECK(385) CHECK(496) CHECK(511) CHECK(512) CHECK(513)
  CHECK(600) CHECK(1023) CHECK(1024) CHECK(1049) CHECK(2047) CHECK(2048) CHECK(2672)
  // The last sizes of the loop and the first of the string instruction.
  CHECK(3070) CHECK(3071) CHECK(3072) CHECK(3073) CHECK(4296)
  return 0;
}
