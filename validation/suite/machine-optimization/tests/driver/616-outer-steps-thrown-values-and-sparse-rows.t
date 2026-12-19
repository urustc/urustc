// Exercise Batch 110: a step of an outer loop stays outside the inner loop
// even when the inner loop's way out is the outer loop's way back; a
// function that only throws is not taken for cold, so it can join the try
// block that catches what it throws; and an inner loop whose length the
// outer loop loads is unrolled like any other. Wherever the steps, the throw
// and the copies of the row loop end up, pairs of records, values thrown
// through one and two frames, and rows of every short length must each
// compute what their source says.

typedef unsigned long long u64;
typedef long long i64;

struct Body {
  double x, y, z, pad, vx, vy, vz, mass, a, b, c, d;
};

// Each of five records with every later one: the outer loop carries the
// offsets of its own record, the inner loop those of the other.
extern "C" __attribute__((noinline)) void advance(Body *bodies, const double *scale) {
  for (u64 i = 0; i < 5; ++i)
    for (u64 j = i + 1; j < 5; ++j) {
      double s = scale[i * 5 + j];
      bodies[i].vx -= s * bodies[j].mass;
      bodies[i].vy -= s * bodies[j].x;
      bodies[i].vz -= s * bodies[j].y;
      bodies[j].vx += s * bodies[i].mass;
      bodies[j].vy += s * bodies[i].x;
      bodies[j].vz += s * bodies[i].y;
    }
}

// The same with a count that is not known, and a third value of the outer
// loop read after the inner one.
extern "C" __attribute__((noinline)) u64 pairs(const u64 *weights, u64 *sums, u64 n) {
  u64 total = 0;
  for (u64 i = 0; i < n; ++i) {
    for (u64 j = i + 1; j < n; ++j) {
      sums[i * 3] += weights[i * 7 + j];
      sums[j * 3 + 1] += weights[j * 7 + i] * 2;
    }
    total += sums[i * 3] + i * 11;
  }
  return total;
}

struct Low {
  u64 n;
};
struct High {
  u64 n;
};

static u64 g_low, g_high, g_passes;

// Never returns: every path throws.
void blowup(u64 n) {
  g_passes += 1;
  if (n & 1) throw Low{n};
  throw High{n};
}

void low_side(u64 n) {
  try {
    blowup(n);
  } catch (Low &e) {
    g_low += e.n;
  }
}

void high_side(u64 n) {
  try {
    low_side(n);
  } catch (High &e) {
    g_high += e.n;
  }
}

extern "C" __attribute__((noinline)) void thrown(u64 from, u64 to) {
  for (u64 n = from; n < to; ++n) high_side(n);
}

// y = A x, each row with its own length, values and columns.
extern "C" __attribute__((noinline)) void sparse_rows(const double *const *vals, const u64 *const *cols,
                                                      const u64 *counts, const double *x, double *y, u64 n) {
  for (u64 i = 0; i < n; ++i) {
    double sum = 0.0;
    const double *row = vals[i];
    const u64 *col = cols[i];
    u64 len = counts[i];
    for (u64 j = 0; j < len; ++j) sum += row[j] * x[col[j]];
    y[i] = sum;
  }
}

// Rows between two offsets of one array, counted into their columns.
extern "C" __attribute__((noinline)) u64 row_counts(const unsigned *offsets, const unsigned *edges, unsigned *counts,
                                                    u64 n) {
  u64 seen = 0;
  for (u64 b = 0; b < n; ++b) {
    for (u64 k = offsets[b]; k < offsets[b + 1]; ++k) {
      counts[edges[k]] += 1;
      seen += edges[k];
    }
  }
  return seen;
}

int main() {
  // Whole numbers throughout, so every sum is exact.
  Body bodies[5];
  i64 vx[5], vy[5], vz[5], mass[5], px[5], py[5];
  double scale[25];
  for (int i = 0; i < 5; ++i) {
    mass[i] = 3 + i;
    px[i] = 10 + 2 * i;
    py[i] = 7 - i;
    vx[i] = vy[i] = vz[i] = 0;
    bodies[i] = Body{double(px[i]), double(py[i]), 1.0, 0.0, 0.0, 0.0, 0.0, double(mass[i]), 0.0, 0.0, 0.0, 0.0};
    for (int j = 0; j < 5; ++j) scale[i * 5 + j] = double(1 + i * 5 + j);
  }
  advance(bodies, scale);
  for (int i = 0; i < 5; ++i)
    for (int j = i + 1; j < 5; ++j) {
      i64 s = 1 + i * 5 + j;
      vx[i] -= s * mass[j];
      vy[i] -= s * px[j];
      vz[i] -= s * py[j];
      vx[j] += s * mass[i];
      vy[j] += s * px[i];
      vz[j] += s * py[i];
    }
  for (int i = 0; i < 5; ++i) {
    if (bodies[i].vx != double(vx[i])) return 1 + i;
    if (bodies[i].vy != double(vy[i])) return 6 + i;
    if (bodies[i].vz != double(vz[i])) return 11 + i;
    if (bodies[i].x != double(px[i]) || bodies[i].mass != double(mass[i]) || bodies[i].d != 0.0) return 16 + i;
  }

  u64 weights[49], sums[21], want[21];
  for (u64 n = 0; n <= 7; ++n) {
    for (int k = 0; k < 49; ++k) weights[k] = 5 + k * 3;
    for (int k = 0; k < 21; ++k) sums[k] = want[k] = 100 + k;
    u64 total = 0;
    for (u64 i = 0; i < n; ++i) {
      for (u64 j = i + 1; j < n; ++j) {
        want[i * 3] += weights[i * 7 + j];
        want[j * 3 + 1] += weights[j * 7 + i] * 2;
      }
      total += want[i * 3] + i * 11;
    }
    if (pairs(weights, sums, n) != total) return 21 + int(n);
    for (int k = 0; k < 21; ++k)
      if (sums[k] != want[k]) return 29 + int(n);
  }

  thrown(1, 9);
  // Odd numbers are caught one frame up, even ones two.
  if (g_low != 1 + 3 + 5 + 7) return 37;
  if (g_high != 2 + 4 + 6 + 8) return 38;
  if (g_passes != 8) return 39;
  thrown(9, 9);
  if (g_passes != 8) return 40;

  // Rows of 0 to 11 entries: every remainder of an unrolled pass.
  double store[78], x[16], y[13];
  u64 column[78], counts[12];
  const double *vals[12];
  const u64 *cols[12];
  for (int k = 0; k < 16; ++k) x[k] = double(2 + k);
  u64 at = 0;
  for (u64 r = 0; r < 12; ++r) {
    vals[r] = store + at;
    cols[r] = column + at;
    counts[r] = r;
    for (u64 j = 0; j < r; ++j, ++at) {
      store[at] = double(1 + (r * 3 + j) % 9);
      column[at] = (r * 5 + j * 7) % 16;
    }
  }
  for (int k = 0; k < 13; ++k) y[k] = -1.0;
  sparse_rows(vals, cols, counts, x, y, 12);
  for (u64 r = 0; r < 12; ++r) {
    u64 sum = 0;
    for (u64 j = 0; j < r; ++j) sum += (1 + (r * 3 + j) % 9) * (2 + (r * 5 + j * 7) % 16);
    if (y[r] != double(sum)) return 41 + int(r);
  }
  if (y[12] != -1.0) return 53;
  sparse_rows(vals, cols, counts, x, y, 0);

  unsigned offsets[11], edges[45], degree[8], expect[8];
  unsigned filled = 0;
  u64 seen = 0;
  for (int k = 0; k < 8; ++k) degree[k] = expect[k] = 0;
  for (unsigned b = 0; b < 10; ++b) {
    offsets[b] = filled;
    for (unsigned k = 0; k < b; ++k) {
      unsigned to = (b * 3 + k * 5) % 8;
      edges[filled++] = to;
      expect[to] += 1;
      seen += to;
    }
  }
  offsets[10] = filled;
  if (row_counts(offsets, edges, degree, 10) != seen) return 54;
  for (int k = 0; k < 8; ++k)
    if (degree[k] != expect[k]) return 55 + k;
  if (row_counts(offsets, edges, degree, 0) != 0) return 63;
  return 0;
}
