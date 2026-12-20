// Exercise Batch 113. Functions that differ as written and are the same code
// once optimized are folded into one after optimization: a value read back
// through a pointer to a local against the value itself, and two functions
// that call themselves. A function with another constant stays, and two
// functions whose addresses are stored and compared stay two functions with
// two addresses although they are the same code. Either way the program must
// compute what its source says.

static volatile long seed = 7;

__attribute__((noinline)) static long through_pointer(long x) {
  long t = x;
  long *p = &t;
  return *p + 5;
}

__attribute__((noinline)) static long direct(long x) { return x + 5; }

__attribute__((noinline)) static long other(long x) { return x + 6; }

__attribute__((noinline)) static long count_through(long n, long step) {
  long t = n;
  long *p = &t;
  if (*p <= 0)
    return 0;
  return step + count_through(*p - step, step) * 2;
}

__attribute__((noinline)) static long count_direct(long n, long step) {
  if (n <= 0)
    return 0;
  return step + count_direct(n - step, step) * 2;
}

__attribute__((noinline)) static long seen_through(long x) {
  long t = x;
  long *p = &t;
  return *p - 3;
}

__attribute__((noinline)) static long seen_direct(long x) { return x - 3; }

static long (*volatile first)(long) = seen_through;
static long (*volatile second)(long) = seen_direct;

struct Sum {
  long a, b;
};

template <class T> __attribute__((noinline)) static long both(const T *p) {
  T copy = *p;
  return copy.a * 3 + copy.b;
}

struct Pair {
  long a, b;
};

int main() {
  long x = seed;
  if (through_pointer(x) != 12)
    return 1;
  if (direct(x) != 12)
    return 2;
  if (other(x) != 13)
    return 3;
  if (count_through(x, 2) != 30)
    return 4;
  if (count_direct(x, 2) != 30)
    return 5;
  long (*f)(long) = first;
  long (*g)(long) = second;
  if (f == g)
    return 6;
  if (f(x) != 4)
    return 7;
  if (g(x) != 4)
    return 8;
  Sum s = {x, 2};
  Pair q = {x, 3};
  if (both(&s) != 23)
    return 9;
  if (both(&q) != 24)
    return 10;
  return 0;
}
