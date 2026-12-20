// Check that a short leaf between two tiny functions fits in one fetch window.
using Word = unsigned long long;
extern "C" Word first(Word x) { return x + 1; }
extern "C" __attribute__((noinline)) Word layout(Word count, Word stride) {
  Word offset = (count * stride + 15) & ~15ULL;
  return offset ^ (offset + count + 16);
}
extern "C" Word last(Word x) { return x - 1; }

int main() {
  volatile Word n = 19;
  return first(6) != 7 || layout(n, 1) != 99 || last(3) != 2;
}
