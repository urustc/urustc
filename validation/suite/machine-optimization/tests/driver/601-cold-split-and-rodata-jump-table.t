// Exercise O3 cold block splitting into .text.unlikely, .rodata PC32 jump
// tables (including hot and cold targets), and contiguous loop layout.
extern "C" void abort();

extern "C" __attribute__((noinline, noreturn)) void fail_cold(int code) {
  (void)code;
  abort();
}

extern "C" __attribute__((noinline)) long long side_work(long long x) {
  return (x * 3) ^ 0x5a5aLL;
}

extern "C" __attribute__((noinline)) long long dispatch_table(unsigned op, long long x, long long y) {
  long long acc = x + y;
  switch (op) {
    case 0: return acc + 11;
    case 1: return acc - 13;
    case 2: return acc * 3 + y;
    case 3: return (acc ^ 29) + side_work(x);
    case 4: return side_work(acc) + 5;
    case 5: return (acc << 2) - x;
    case 6: return (acc | 7) + side_work(y);
    case 7: return (acc & 255) + 19;
    case 8: return (acc >> 1) ^ y;
    case 9: return acc * 5 - 3;
    default: fail_cold(static_cast<int>(op));
  }
}

extern "C" __attribute__((noinline)) long long probe_find(
    const unsigned *keys, unsigned mask, unsigned target, long long bias) {
  unsigned idx = (target * 2654435761U) & mask;
  unsigned steps = 0;
  for (;;) {
    unsigned k = keys[idx];
    if (k == target) {
      long long r = side_work(static_cast<long long>(idx)) + bias;
      if (r == 0x7fffffffLL) fail_cold(1);
      return r;
    }
    if (k == 0) {
      return -1;
    }
    idx = (idx + 1) & mask;
    if (++steps > mask + 1) {
      fail_cold(2);
    }
  }
}

int main() {
  volatile long long x = 10;
  volatile long long y = 4;
  long long sum = 0;
  for (unsigned op = 0; op < 10; ++op) {
    sum += dispatch_table(op, x, y);
  }
  long long expected =
      (14 + 11) + (14 - 13) + (14 * 3 + 4) + ((14 ^ 29) + ((10 * 3) ^ 0x5a5aLL)) +
      (((14 * 3) ^ 0x5a5aLL) + 5) + ((14 << 2) - 10) + ((14 | 7) + ((4 * 3) ^ 0x5a5aLL)) +
      ((14 & 255) + 19) + ((14 >> 1) ^ 4) + (14 * 5 - 3);
  if (sum != expected) return 1;

  unsigned keys[16] = {};
  unsigned mask = 15;
  unsigned vals[5] = {7, 23, 39, 55, 71};
  for (unsigned v : vals) {
    unsigned idx = (v * 2654435761U) & mask;
    while (keys[idx] != 0) idx = (idx + 1) & mask;
    keys[idx] = v;
  }
  for (unsigned v : vals) {
    long long r = probe_find(keys, mask, v, 100);
    if (r < 0) return 2;
  }
  if (probe_find(keys, mask, 999, 100) != -1) return 3;
  return 0;
}
