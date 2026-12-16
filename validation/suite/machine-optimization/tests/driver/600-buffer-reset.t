// Adjacent buffer resets can share a zero register across integer stores.
using Word = unsigned long long;
struct Buffer { Word capacity, length, start; };

extern "C" __attribute__((noinline)) void reset(Buffer *out, Word start) {
  out[0] = {0, 0, start};
  out[1] = {0, 0, 8};
  out[2] = {0, 0, 16};
  out[3] = {0, 0, start};
}

// The copy may overwrite the register. The join needs a fresh zero.
extern "C" __attribute__((noinline)) void copy(Buffer *out, const Buffer *in) {
  __builtin_memcpy(out, in, sizeof(Buffer));
}

extern "C" __attribute__((noinline)) void split(Buffer *out, const Buffer *in, bool skip) {
  out[0] = {0, 0, 1};
  if (!skip) copy(out + 1, in);
  out[2] = {0, 0, 2};
}

int main() {
  Buffer b = {21, 22, 23};
  Buffer a[] = {b, b, b, b};
  volatile Word start = 17;
  reset(a, start);
  for (int i = 0; i < 4; ++i)
    if (a[i].capacity || a[i].length || a[i].start != (i == 1 ? 8 : i == 2 ? 16 : 17))
      return 1;
  split(a, &b, true);
  if (a[1].start != 8) return 2;
  a[2] = b;
  split(a, &b, false);
  if (a[1].capacity != 21 || a[1].length != 22 || a[1].start != 23) return 3;
  return a[0].capacity || a[0].length || a[0].start != 1 ||
         a[2].capacity || a[2].length || a[2].start != 2;
}
