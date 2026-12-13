struct Opcode;

struct __attribute__((packed)) Payload {
  Opcode *source;
  long length;
};

struct __attribute__((packed)) Opcode {
  unsigned char tag;
  Payload payload;
};

__attribute__((noinline)) void overwrite(Opcode *source)
{
  source->payload.length = 200;
}

extern "C" __attribute__((noinline)) void dispatch(Opcode *source, long length, long *remaining, long *total,
    void (*step)(Opcode *, long, long *, long *))
{
  for (Opcode *pos = source, *end = source + length; pos < end; ++pos) {
    Opcode opcode = *pos;
    switch (opcode.tag) {
    case 0: *total += 1; break;
    case 1: *total += 2; break;
    case 2: {
      Payload payload = opcode.payload;
      while (*remaining > 0) {
        --*remaining;
        step(payload.source, payload.length, remaining, total);
      }
      break;
    }
    case 3: *total += 3; break;
    default: *total += 4; break;
    }
  }
}

extern "C" __attribute__((noinline)) long snapshot_before_write(Opcode *code)
{
  Opcode opcode = *code;
  switch (opcode.tag) {
  case 0: return 7;
  case 1: return 8;
  case 2: {
    overwrite(code);
    Payload payload = opcode.payload;
    return payload.length;
  }
  default: return 9;
  }
}

void accumulate(Opcode *source, long length, long *, long *total)
{
  overwrite(source);
  *total += length;
}

int main()
{
  Opcode code[] = { { 0, {} }, { 2, {} }, { 1, {} }, { 9, {} } };
  code[1].payload = { &code[1], 3 };
  long remaining = 2;
  long total = 0;
  dispatch(code, 4, &remaining, &total, accumulate);
  if (total != 13 || code[1].payload.length != 200) return 1;
  Opcode changed = { 2, { nullptr, 20 } };
  if (snapshot_before_write(&changed) != 20 || changed.payload.length != 200) return 2;
  return 0;
}
