// Exercise Batch 114. A callee that is given constants by a wrapper is folded
// with them and goes inline, in whichever inline wave the constants reach the
// call. `fill` is sixty operations on two numbers, one of which `wrap` fixes;
// in `user` both are known. `try_allocate` is the shape of a vector's first
// allocation: a multiplication checked for overflow, a size limit and a choice
// of allocator by alignment, all decided by the element layout that
// `with_capacity` hands it. Either way the program must compute what its
// source says.

typedef unsigned long U;

static volatile U seed = 7;
static volatile U four = 4;

// Two allocators over one static arena, so the test needs no library.
alignas(64) static unsigned char arena[4096];
static U arena_used = 0;

__attribute__((noinline)) static void *take(U align, U bytes, bool zero) {
  U at = (arena_used + align - 1) & ~(align - 1);
  if (bytes > sizeof(arena) || at > sizeof(arena) - bytes)
    return 0;
  arena_used = at + bytes;
  if (zero)
    for (U i = 0; i < bytes; ++i)
      arena[at + i] = 0;
  else
    for (U i = 0; i < bytes; ++i)
      arena[at + i] = 0xa5;
  return arena + at;
}

__attribute__((noinline)) static void *word_alloc(U bytes, bool zero) {
  return take(16, bytes, zero);
}

__attribute__((noinline)) static void *aligned_take(U align, U bytes) {
  return take(align, bytes, false);
}

__attribute__((noinline)) static void give_back(void *p) {
  if (p)
    arena_used = (U)((unsigned char *)p - arena);
}

#define STEP(a, b, c)                                                          \
  x = (x + kind) + a;                                                          \
  x = (x ^ count) + b;                                                         \
  x = (x * kind) + c;

static U fill(U count, U kind) {
  U v = seed;
  U x = count * kind;
  STEP(8, 15, 22) STEP(29, 36, 43) STEP(50, 57, 64) STEP(71, 78, 85)
  STEP(92, 99, 106) STEP(113, 120, 127) STEP(134, 141, 148) STEP(155, 162, 169)
  STEP(176, 183, 190) STEP(197, 204, 211) STEP(218, 225, 232) STEP(239, 246, 253)
  STEP(260, 267, 274) STEP(281, 288, 295) STEP(302, 309, 316) STEP(323, 330, 337)
  STEP(344, 351, 358) STEP(365, 372, 379) STEP(386, 393, 400) STEP(407, 414, 421)
  return v + x;
}

static U wrap(U count) { return fill(count, 8); }

__attribute__((noinline)) static U user() { return wrap(4); }
__attribute__((noinline)) static U other(U n) { return wrap(n); }
__attribute__((noinline)) static U third(U n) { return wrap(n + 1); }

struct Buffer {
  void *data;
  U capacity;
  U error;
};

static void try_allocate(Buffer *out, U count, bool zeroed, U size, U align) {
  unsigned __int128 wide = (unsigned __int128)count * size;
  out->data = 0;
  out->capacity = 0;
  if (wide >> 64) {
    out->error = 1;
    return;
  }
  U bytes = (U)wide;
  if (bytes > 0x8000000000000000UL - align) {
    out->error = 2;
    return;
  }
  if (bytes == 0) {
    out->data = (void *)align;
    out->error = 0;
    return;
  }
  void *p;
  if (align <= 16 && align <= bytes) {
    p = word_alloc(bytes, zeroed);
  } else {
    p = aligned_take(align > 8 ? align : 8, bytes);
    if (p && zeroed)
      for (U i = 0; i < bytes; ++i)
        ((unsigned char *)p)[i] = 0;
  }
  if (!p) {
    out->error = 3;
    return;
  }
  out->data = p;
  out->capacity = count;
  out->error = 0;
}

template <class T> static Buffer with_capacity(U count) {
  Buffer b;
  try_allocate(&b, count, false, sizeof(T), alignof(T));
  return b;
}

template <class T> static Buffer zeroed(U count) {
  Buffer b;
  try_allocate(&b, count, true, sizeof(T), alignof(T));
  return b;
}

struct Pair {
  U a, b;
};
struct alignas(64) Line {
  unsigned char bytes[64];
};

__attribute__((noinline)) static U bytes_of_four_words() {
  Buffer b = with_capacity<U>(4);
  if (b.error || b.capacity != 4)
    return 1;
  U *p = (U *)b.data;
  for (U i = 0; i < 4; ++i)
    p[i] = i + seed;
  U s = p[0] + p[1] + p[2] + p[3];
  give_back(b.data);
  return s;
}

__attribute__((noinline)) static U pairs(U n) {
  Buffer b = zeroed<Pair>(n);
  if (b.error)
    return 100 + b.error;
  Pair *p = (Pair *)b.data;
  U s = 0;
  for (U i = 0; i < b.capacity; ++i)
    s += p[i].a + p[i].b + 1;
  if (b.capacity)
    give_back(b.data);
  return s;
}

__attribute__((noinline)) static U lines(U n) {
  Buffer b = with_capacity<Line>(n);
  if (b.error)
    return 200 + b.error;
  U low = (U)b.data & 63;
  if (b.capacity)
    give_back(b.data);
  return low + b.capacity;
}

// An element of no size: nothing is allocated and the pointer is the
// alignment.
__attribute__((noinline)) static U empties(U n) {
  Buffer b;
  try_allocate(&b, n, false, 0, 1);
  return b.error * 10 + b.capacity + (U)b.data;
}

int main() {
  U n = four;
  if (user() != other(n))
    return 1;
  if (user() != third(n - 1))
    return 2;
  if (bytes_of_four_words() != 4 * 7 + 6)
    return 3;
  if (pairs(n) != 4)
    return 4;
  if (pairs(0) != 0)
    return 5;
  if (pairs(~0UL / 8) != 101)
    return 6;
  if (pairs(0x0fffffffffffffffUL) != 102)
    return 7;
  if (lines(n) != 4)
    return 8;
  if (lines(0) != 0)
    return 9;
  if (empties(n) != 1)
    return 10;
  return 0;
}
