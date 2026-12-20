# Functions that differ as written and are the same code once optimized are
# folded after optimization: @one and @two (an added zero), and @wide_one and
# @wide_two (a slot that is promoted away). @other adds a different literal
# and stays. @seen_one and @seen_two are the same code too, but each has its
# address stored, so both stay and their addresses differ.
global @seed : obj<8x8> [binding=internal] = {
  i64 7
}

global @first : obj<8x8> [binding=internal] = {
  ptr addr @seen_one
}

global @second : obj<8x8> [binding=internal] = {
  ptr addr @seen_two
}

function @one(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary add i64 %x, 5
    %b = binary add i64 %a, 0
    return i64 %b
}

function @two(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary add i64 %x, 5
    return i64 %a
}

function @other(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary add i64 %x, 6
    return i64 %a
}

function @wide_one(%p : ptr, %x : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $s : obj<8x8>

  block ^entry:
    %at = addr $s
    store i64 %x, %at
    %v = load i64 %at
    %w = load i64 %p
    %r = binary mul i64 %v, %w
    return i64 %r
}

function @wide_two(%p : ptr, %x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %w = load i64 %p
    %r = binary mul i64 %x, %w
    return i64 %r
}

function @seen_one(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary sub i64 %x, 3
    %b = binary or i64 %a, 0
    return i64 %b
}

function @seen_two(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary sub i64 %x, 3
    return i64 %a
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %x = load volatile i64 @seed
    %r0 = call i64 @one(%x)
    %r1 = call i64 @two(%x)
    %r2 = call i64 @other(%x)
    %r3 = call i64 @wide_one(@seed, %x)
    %r4 = call i64 @wide_two(@seed, %x)
    %f0 = load volatile ptr @first
    %f1 = load volatile ptr @second
    %r5 = call i64 %f0(%x) as (%x : i64) -> i64
    %r6 = call i64 %f1(%x) as (%x : i64) -> i64
    %e0 = cmp ne i64 %r0, 12
    %e1 = cmp ne i64 %r1, 12
    %e2 = cmp ne i64 %r2, 13
    %e3 = cmp ne i64 %r3, 49
    %e4 = cmp ne i64 %r4, 49
    %e5 = cmp ne i64 %r5, 4
    %e6 = cmp ne i64 %r6, 4
    %e7 = cmp eq ptr %f0, %f1
    %a0 = binary or i64 %e0, %e1
    %a1 = binary or i64 %e2, %e3
    %a2 = binary or i64 %e4, %e5
    %a3 = binary or i64 %e6, %e7
    %c0 = binary or i64 %a0, %a1
    %c1 = binary or i64 %a2, %a3
    %bad = binary or i64 %c0, %c1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
