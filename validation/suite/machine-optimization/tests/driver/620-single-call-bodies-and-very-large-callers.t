// Exercise Batch 114. A private function with one call left moves into its
// caller in the closing inline wave whatever the two sizes are, unless the
// caller would pass twenty thousand instructions with it: `small` takes
// `lone_small`, and `large` keeps its call to `lone_large`. Either way the
// program must compute what its source says.

static volatile long cell = 3;

#define R4(x) x x x x
#define R16(x) R4(R4(x))
#define R64(x) R4(R16(x))
#define R256(x) R4(R64(x))
#define R1024(x) R4(R256(x))
#define R4096(x) R4(R1024(x))

static long lone_small(long s) {
  R1024(s += cell;)
  return s;
}

static long lone_large(long s) {
  R1024(s += cell;)
  return s;
}

__attribute__((noinline)) static long small(long s) {
  R1024(s += cell;)
  return lone_small(s) + 1;
}

__attribute__((noinline)) static long large(long s) {
  R4096(s += cell;)
  R4096(s += cell;)
  R1024(s += cell;)
  R1024(s += cell;)
  return lone_large(s) + 2;
}

int main() {
  if (small(5) != 5 + 3 * 2048 + 1)
    return 1;
  if (large(7) != 7 + 3 * (4096 + 4096 + 1024 + 1024 + 1024) + 2)
    return 2;
  return 0;
}
