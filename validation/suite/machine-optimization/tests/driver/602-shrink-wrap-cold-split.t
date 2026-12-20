// Exercise O3 shrink-wrapped cold block splitting into .text.unlikely (both
// frameless-entry cold prologues and framed cold tails) and nested-loop
// outer-continuation contiguity.
extern "C" void abort();

extern "C" __attribute__((noinline, noreturn)) void cold_fail(int code) {
  (void)code;
  abort();
}

extern "C" __attribute__((noinline)) long long helper_mix(long long a, long long b) {
  return (a * 17) ^ (b + 31);
}

// Fast frameless early return + framed nested-loop probe + cold panic tails.
extern "C" __attribute__((noinline)) long long shrink_nested_probe(
    const unsigned *groups, unsigned n_groups, unsigned target) {
  if (n_groups == 0) {
    return 0;
  }
  unsigned mask = n_groups - 1;
  unsigned idx = (target * 2654435761U) & mask;
  if (idx >= n_groups) {
    cold_fail(1);
  }
  unsigned steps = 0;
  for (;;) {
    unsigned base = idx * 4;
    unsigned bits = groups[base];
    for (unsigned slot = 0; slot < 3; ++slot) {
      if ((bits & (1U << slot)) == 0) continue;
      unsigned val = groups[base + 1 + slot];
      if (val == target) {
        long long res = helper_mix(static_cast<long long>(idx), static_cast<long long>(slot));
        if (res == 0x7fffffffLL) cold_fail(2);
        return res;
      }
    }
    if ((bits & 8U) != 0) {
      return -1;
    }
    idx = (idx + 1) & mask;
    if (++steps > n_groups) {
      cold_fail(3);
    }
  }
}

int main() {
  if (shrink_nested_probe(nullptr, 0, 5) != 0) return 1;
  // 4 groups x 4 words = 16 words. bit 3 = has_empty.
  // Hash probes start at (target * 2654435761U) & 3:
  //   10 -> 2, 50 -> 2, 70 -> 2 (fills group 2, spills to group 3),
  //   21 -> 1 (group 1), 999 -> 3 (empty in group 3 -> -1).
  unsigned groups[16] = {
      8U,           0,  0,  0,
      1U | 8U,     21,  0,  0,
      1U | 2U | 4U, 10, 50, 70,
      1U | 8U,     90,  0,  0,
  };
  long long r1 = shrink_nested_probe(groups, 4, 10);
  long long r2 = shrink_nested_probe(groups, 4, 50);
  long long r3 = shrink_nested_probe(groups, 4, 70);
  long long r4 = shrink_nested_probe(groups, 4, 21);
  long long r5 = shrink_nested_probe(groups, 4, 90);
  long long r6 = shrink_nested_probe(groups, 4, 999);
  if (r1 < 0 || r2 < 0 || r3 < 0 || r4 < 0 || r5 < 0 || r6 != -1) return 2;
  return 0;
}
