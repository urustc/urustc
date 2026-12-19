// Exercise Batch 107: a call costs its site the same in a function of any
// length. A helper called at the end of a long straight-line function goes
// inline at -O3 as it does in a short one, and a settled function takes
// several call-containing copies outside its loops. The results must be
// what the calls would have computed.

typedef unsigned long long u64;

#define R4(x) x x x x
#define R16(x) R4(R4(x))
#define R64(x) R4(R16(x))
#define R256(x) R4(R64(x))

extern "C" __attribute__((noinline)) void sink(volatile u64 *p) { (void)*p; }

static u64 mix(const u64 *p, u64 n) {
  u64 a = p[0];
  a = a * 31 + p[1];
  a = a * 31 + p[2];
  a = a * 31 + p[3];
  a = a * 31 + p[4];
  a = a * 31 + p[5];
  a = a * 31 + p[6];
  a = a * 31 + p[7];
  a = a * 31 + p[8];
  a = a * 31 + p[9];
  a = a * 31 + p[10];
  a = a * 31 + p[11];
  a = a * 31 + p[12];
  a = a * 31 + p[13];
  a = a * 31 + p[14];
  a = a * 31 + p[15];
  a = a * 31 + p[16];
  a = a * 31 + p[17];
  a = a * 31 + p[18];
  a = a * 31 + p[19];
  a = a * 31 + p[20];
  return a ^ n;
}

static u64 wrap(u64 *p, u64 n) {
  u64 a = p[0];
  a = a * 31 + p[1];
  a = a * 31 + p[2];
  a = a * 31 + p[3];
  a = a * 31 + p[4];
  a = a * 31 + p[5];
  sink(p);
  return a ^ n;
}

extern "C" __attribute__((noinline)) u64 other(volatile u64 *p, u64 *q, u64 n) {
  return *p + mix(q, n) + mix(q + 32, n);
}

extern "C" __attribute__((noinline)) u64 long_caller(volatile u64 *p, u64 *q, u64 n) {
  u64 s = *p;
  R256(s += *p;)
  R256(s += *p;)
  R256(s += *p;)
  R16(s += *p;)
  R16(s += *p;)
  return s + mix(q, n);
}

extern "C" __attribute__((noinline)) u64 host(volatile u64 *p, u64 *q, u64 n) {
  u64 s = *p;
  R64(s += *p;)
  R64(s += *p;)
  R64(s += *p;)
  R4(s += *p;)
  R4(s += *p;)
  s += wrap(q, n);
  s += wrap(q + 32, n);
  s += wrap(q + 64, n);
  s += wrap(q + 96, n);
  s += wrap(q + 128, n);
  s += wrap(q + 160, n);
  s += wrap(q + 192, n);
  s += wrap(q + 224, n);
  s += wrap(q + 256, n);
  s += wrap(q + 288, n);
  return s;
}

// The same arithmetic with its loops and calls kept.
extern "C" __attribute__((noinline)) u64 slow_fold(const u64 *p, int fields, u64 n) {
  volatile u64 a = p[0];
  for (int i = 1; i <= fields; ++i) a = a * 31 + p[i];
  return a ^ n;
}

int main() {
  static u64 q[330];
  for (int i = 0; i != 330; ++i) q[i] = (u64)(i + 1) * 0x9e3779b97f4a7c15ULL;
  u64 p = 3;
  if (other(&p, q, 7) != 3 + slow_fold(q, 20, 7) + slow_fold(q + 32, 20, 7)) return 1;
  if (long_caller(&p, q, 5) != 3 * 801 + slow_fold(q, 20, 5)) return 2;
  u64 want = 3 * 201;
  for (int i = 0; i != 10; ++i) want += slow_fold(q + 32 * i, 5, 9);
  if (host(&p, q, 9) != want) return 3;
  p = 0xfffffffffffffff1ULL;
  if (long_caller(&p, q + 7, 11) != p * 801 + slow_fold(q + 7, 20, 11)) return 4;
  return 0;
}
