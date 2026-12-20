// Exercise Batch 112. A local object whose address is only indexed by a
// value stays out of reach of pointers that were not made from that address:
// an array iterator that keeps its position beside the bytes it hands out
// becomes a counted loop, and the bytes it copies become one store. Stores of
// the parts of one value to neighbouring places become one store too. And a
// value returned from a local object is read from memory when a store through
// a pointer into that object lies between the write and the return: the
// return used to be forwarded past such a store. Either way the program must
// compute what its source says.

typedef unsigned long long u64;
typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;

struct Bytes {
  u8 *ptr;
  u64 len;
};

struct Iter {
  u64 start, end;
  u8 data[8];
};

struct Pair {
  u64 a, b;
};

static u8 *held;

extern "C" __attribute__((noinline)) void keep(u8 *p) { held = p; }

// The iterator's position lives in the object the bytes are read from, and
// each byte is stored through a pointer loaded from memory.
extern "C" __attribute__((noinline)) void push_word(Bytes *out, u32 value) {
  Iter it;
  it.start = 0;
  it.end = 4;
  __builtin_memcpy(it.data, &value, 4);
  while (it.start != it.end) {
    u64 i = it.start;
    it.start = i + 1;
    out->ptr[out->len++] = it.data[i];
  }
}

// The same with eight bytes.
extern "C" __attribute__((noinline)) void push_wide(Bytes *out, u64 value) {
  Iter it;
  it.start = 0;
  it.end = 8;
  __builtin_memcpy(it.data, &value, 8);
  while (it.start != it.end) {
    u64 i = it.start;
    it.start = i + 1;
    out->ptr[out->len++] = it.data[i];
  }
}

// The parts of a value, low byte first, at an index that moves by one.
extern "C" __attribute__((noinline)) u64 put_low_first(u8 *out, u64 n, u32 v) {
  out[n] = u8(v);
  out[n + 1] = u8(v >> 8);
  out[n + 2] = u8(v >> 16);
  out[n + 3] = u8(v >> 24);
  return n + 4;
}

// High byte first is not the value as it lies in memory.
extern "C" __attribute__((noinline)) u64 put_high_first(u8 *out, u64 n, u32 v) {
  out[n] = u8(v >> 24);
  out[n + 1] = u8(v >> 16);
  out[n + 2] = u8(v >> 8);
  out[n + 3] = u8(v);
  return n + 4;
}

// Bits 16 to 47 of a wider value, and literal parts.
extern "C" __attribute__((noinline)) void put_middle(u8 *out, u64 v) {
  out[0] = u8(v >> 16);
  out[1] = u8(v >> 24);
  out[2] = u8(v >> 32);
  out[3] = u8(v >> 40);
  out[4] = 1;
  out[5] = 2;
  out[6] = 3;
  out[7] = 4;
}

// A read between the parts sees the first of them when the places overlap.
extern "C" __attribute__((noinline)) u8 put_around(u8 *out, const u8 *other, u32 v) {
  out[0] = u8(v);
  u8 seen = *other;
  out[1] = u8(v >> 8);
  return seen;
}

// A store through the indexed pointer writes the object.
extern "C" __attribute__((noinline)) u64 written(u64 i, u64 v) {
  Pair s;
  s.a = v;
  s.b = 7;
  ((u8 *)&s)[i] = 1;
  return s.a;
}

// A store through a pointer that is the object's or the caller's.
extern "C" __attribute__((noinline)) u64 joined(u8 *out, u64 i, u64 v, u64 c) {
  Pair s;
  s.a = v;
  s.b = 7;
  u8 *q = c ? (u8 *)&s + i : out;
  *q = 1;
  return s.a;
}

// A store through a pointer a function kept.
extern "C" __attribute__((noinline)) u64 handed(u64 i, u64 v) {
  Pair s;
  s.a = v;
  s.b = 7;
  keep((u8 *)&s + i);
  *held = 9;
  return s.a;
}

// The object is only indexed: the store through the caller's pointer leaves
// the count known.
extern "C" __attribute__((noinline)) u64 kept(u8 **out, u64 i, u64 v) {
  Pair s;
  s.a = v;
  s.b = 0x0807060504030201ull;
  **out = ((u8 *)&s.b)[i];
  return s.a;
}

int main() {
  u8 buf[64];
  for (u64 i = 0; i < 64; ++i) buf[i] = 0xee;
  Bytes out = {buf, 2};
  push_word(&out, 0x11223344);
  push_wide(&out, 0x0102030405060708ull);
  push_word(&out, 0xa1b2c3d4);
  if (out.len != 18) return 1;
  static const u8 want[18] = {0xee, 0xee, 0x44, 0x33, 0x22, 0x11, 0x08, 0x07, 0x06,
                              0x05, 0x04, 0x03, 0x02, 0x01, 0xd4, 0xc3, 0xb2, 0xa1};
  for (u64 i = 0; i < 18; ++i)
    if (buf[i] != want[i]) return 2;
  if (buf[18] != 0xee) return 3;
  if (put_low_first(buf, 20, 0xa1b2c3d4) != 24) return 4;
  if (buf[20] != 0xd4 || buf[21] != 0xc3 || buf[22] != 0xb2 || buf[23] != 0xa1 || buf[24] != 0xee)
    return 5;
  if (put_high_first(buf, 24, 0xa1b2c3d4) != 28) return 6;
  if (buf[24] != 0xa1 || buf[25] != 0xb2 || buf[26] != 0xc3 || buf[27] != 0xd4 || buf[28] != 0xee)
    return 7;
  put_middle(buf + 32, 0x1122334455667788ull);
  static const u8 middle[8] = {0x66, 0x55, 0x44, 0x33, 1, 2, 3, 4};
  for (u64 i = 0; i < 8; ++i)
    if (buf[32 + i] != middle[i]) return 8;
  if (buf[40] != 0xee) return 9;
  if (put_around(buf + 44, buf + 44, 0xbbaa) != 0xaa) return 10;
  if (buf[44] != 0xaa || buf[45] != 0xbb) return 11;
  if (put_around(buf + 46, buf + 47, 0xbbaa) != 0xee) return 12;
  for (u64 i = 0; i < 8; ++i) {
    if (written(i, 0) != (1ull << (8 * i))) return 13;
    if (joined(buf + 50, i, 0, 1) != (1ull << (8 * i))) return 14;
    if (handed(i, 0) != (9ull << (8 * i))) return 15;
  }
  if (joined(buf + 50, 3, 5, 0) != 5 || buf[50] != 1) return 16;
  u8 *p = buf + 52;
  for (u64 i = 0; i < 8; ++i) {
    if (kept(&p, i, 41 + i) != 41 + i) return 17;
    if (buf[52] != i + 1) return 18;
  }
  return 0;
}
