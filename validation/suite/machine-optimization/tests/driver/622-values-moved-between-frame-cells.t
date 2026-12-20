// Exercise Batch 115. A value that gets no register lives in a frame cell,
// and a move between two such values, on an edge into a phi mostly, is a
// load and a store. Two cells that are never live together are given one
// place and the move goes. `merge` joins twenty-four words from either of
// two records across a call. `rotate` turns twelve values one place each
// pass of a loop with a call in it, so each cell is another's source on the
// back edge. `keep` joins values that are read again after the join and so
// cannot share. Each must still compute what its source says.

typedef unsigned long U;

static volatile U seed = 3;
static U pauses = 0;

__attribute__((noinline)) static void pause() { pauses = pauses + seed; }

struct Record {
  U w[24];
};

__attribute__((noinline)) static void merge(const Record *a, const Record *b,
                                            Record *out, bool which) {
  U v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11;
  U v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23;
#define TAKE(r)                                                                \
  v0 = r->w[0], v1 = r->w[1], v2 = r->w[2], v3 = r->w[3], v4 = r->w[4],        \
  v5 = r->w[5], v6 = r->w[6], v7 = r->w[7], v8 = r->w[8], v9 = r->w[9],        \
  v10 = r->w[10], v11 = r->w[11], v12 = r->w[12], v13 = r->w[13],              \
  v14 = r->w[14], v15 = r->w[15], v16 = r->w[16], v17 = r->w[17],              \
  v18 = r->w[18], v19 = r->w[19], v20 = r->w[20], v21 = r->w[21],              \
  v22 = r->w[22], v23 = r->w[23]
  if (which)
    TAKE(a);
  else
    TAKE(b);
  pause();
  out->w[0] = v0, out->w[1] = v1, out->w[2] = v2, out->w[3] = v3;
  out->w[4] = v4, out->w[5] = v5, out->w[6] = v6, out->w[7] = v7;
  out->w[8] = v8, out->w[9] = v9, out->w[10] = v10, out->w[11] = v11;
  out->w[12] = v12, out->w[13] = v13, out->w[14] = v14, out->w[15] = v15;
  out->w[16] = v16, out->w[17] = v17, out->w[18] = v18, out->w[19] = v19;
  out->w[20] = v20, out->w[21] = v21, out->w[22] = v22, out->w[23] = v23;
}

__attribute__((noinline)) static U rotate(const U *in, U turns) {
  U a = in[0], b = in[1], c = in[2], d = in[3], e = in[4], f = in[5];
  U g = in[6], h = in[7], i = in[8], j = in[9], k = in[10], l = in[11];
  for (U n = 0; n < turns; ++n) {
    U first = a;
    a = b, b = c, c = d, d = e, e = f, f = g;
    g = h, h = i, i = j, j = k, k = l, l = first + n;
    pause();
  }
  return a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g + 8 * h + 9 * i +
         10 * j + 11 * k + 12 * l;
}

__attribute__((noinline)) static U keep(const Record *a, const Record *b,
                                        bool which) {
  U x0 = a->w[0], x1 = a->w[1], x2 = a->w[2], x3 = a->w[3], x4 = a->w[4];
  U x5 = a->w[5], x6 = a->w[6], x7 = a->w[7], x8 = a->w[8], x9 = a->w[9];
  U y0 = b->w[0], y1 = b->w[1], y2 = b->w[2], y3 = b->w[3], y4 = b->w[4];
  U y5 = b->w[5], y6 = b->w[6], y7 = b->w[7], y8 = b->w[8], y9 = b->w[9];
  pause();
  U p0 = which ? x0 : y0, p1 = which ? x1 : y1, p2 = which ? x2 : y2;
  U p3 = which ? x3 : y3, p4 = which ? x4 : y4, p5 = which ? x5 : y5;
  U p6 = which ? x6 : y6, p7 = which ? x7 : y7, p8 = which ? x8 : y8;
  U p9 = which ? x9 : y9;
  pause();
  return (p0 + p1 + p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9) * 1000003 +
         (x0 ^ x1 ^ x2 ^ x3 ^ x4 ^ x5 ^ x6 ^ x7 ^ x8 ^ x9) * 31 +
         (y0 + y1 + y2 + y3 + y4 + y5 + y6 + y7 + y8 + y9);
}

int main() {
  Record a, b, out;
  for (U n = 0; n < 24; ++n) {
    a.w[n] = 1000 + n * seed;
    b.w[n] = 5000 - n * seed;
    out.w[n] = 0;
  }
  merge(&a, &b, &out, true);
  for (U n = 0; n < 24; ++n)
    if (out.w[n] != 1000 + n * 3)
      return 1;
  merge(&a, &b, &out, false);
  for (U n = 0; n < 24; ++n)
    if (out.w[n] != 5000 - n * 3)
      return 2;

  U in[12];
  for (U n = 0; n < 12; ++n)
    in[n] = (n + 1) * seed;
  // No turn leaves the weighted sum of 3, 6, ..., 36.
  if (rotate(in, 0) != 3 * 650)
    return 3;
  // After a turn the first value, with the turn's number added, is last.
  U model[12];
  for (U n = 0; n < 12; ++n)
    model[n] = in[n];
  for (U turn = 0; turn < 17; ++turn) {
    U first = model[0];
    for (U n = 0; n < 11; ++n)
      model[n] = model[n + 1];
    model[11] = first + turn;
  }
  U want = 0;
  for (U n = 0; n < 12; ++n)
    want += (n + 1) * model[n];
  if (rotate(in, 17) != want)
    return 4;

  U xs = 0, ys = 0, as = 0, bs = 0;
  for (U n = 0; n < 10; ++n) {
    xs ^= a.w[n];
    ys += b.w[n];
    as += a.w[n];
    bs += b.w[n];
  }
  if (keep(&a, &b, true) != as * 1000003 + xs * 31 + ys)
    return 5;
  if (keep(&a, &b, false) != bs * 1000003 + xs * 31 + ys)
    return 6;
  // merge twice, rotate seventeen times, keep twice two.
  if (pauses != (2 + 17 + 4) * 3)
    return 7;
  return 0;
}
