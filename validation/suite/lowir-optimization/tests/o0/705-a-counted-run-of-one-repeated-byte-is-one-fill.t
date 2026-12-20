# A loop that stores one repeated byte at every step of a counted run is one
# fill of the run. The run is counted the way a loop's exit values are, so a
# loop left by an ordered test fills as one left by an equality does: from
# zero in @ordered, from a first index in @from (whose counter is read after
# the loop), with a signed bound and a byte that is a parameter in @signed,
# and with a pointer that steps beside a counter that starts at one in
# @stepped (whose pointer is read after the loop). A run that is not entered
# fills nothing. @mixed stores a word whose bytes differ and keeps its loop.
# @main fills parts of one buffer and checks every word of it and every value
# the loops return.
global @twenty : obj<8x8> [binding=internal] = {
  i64 20
}
global @five : obj<8x8> [binding=internal] = {
  i64 5
}
global @four : obj<8x8> [binding=internal] = {
  i64 4
}
global @three : obj<8x8> [binding=internal] = {
  i64 3
}
global @two : obj<8x8> [binding=internal] = {
  i64 2
}
global @one : obj<8x8> [binding=internal] = {
  i64 1
}
global @none : obj<8x8> [binding=internal] = {
  i64 0
}
global @below : obj<8x8> [binding=internal] = {
  i64 -3
}
function @ordered(%p : ptr, %n : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u8 %p, %i
    store u8 255, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
function @from(%p : ptr, %first : i64, %n : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: %first, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u32 %p, %i
    store u32 4294967295, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return i64 %i
}
function @signed(%p : ptr, %n : i64, %b : u8) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp lt i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u8 %p, %i
    store u8 %b, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
function @stepped(%p : ptr, %n : i64) -> ptr [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 1, ^body: %j]
    %q = phi ptr [^entry: %p, ^body: %r]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    store u16 0, %q
    %r = index u16 %q, 1
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return ptr %q
}
function @mixed(%p : ptr, %n : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u32 %p, %i
    store u32 1, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
function @main() -> i32 [binding=strong] {
  slot $buf : obj<64x8>
  block ^entry:
    %b = addr $buf
    %w1 = index i64 %b, 1
    %w2 = index i64 %b, 2
    %w3 = index i64 %b, 3
    %w4 = index i64 %b, 4
    %w5 = index i64 %b, 5
    %w6 = index i64 %b, 6
    %w7 = index i64 %b, 7
    store i64 0, %b
    store i64 0, %w1
    store i64 0, %w2
    store i64 0, %w3
    store i64 0, %w4
    store i64 0, %w5
    store i64 -1, %w6
    store i64 0, %w7
    %twenty = load volatile i64 @twenty
    %five = load volatile i64 @five
    %four = load volatile i64 @four
    %three = load volatile i64 @three
    %two = load volatile i64 @two
    %one = load volatile i64 @one
    %none = load volatile i64 @none
    %below = load volatile i64 @below
    call void @ordered(%b, %twenty)
    call void @ordered(%w5, %none)
    %r1 = call i64 @from(%w3, %one, %three)
    %r2 = call i64 @from(%w3, %five, %three)
    call void @signed(%w5, %below, 9)
    call void @signed(%w5, %four, 7)
    %q1 = call ptr @stepped(%w6, %four)
    %q2 = call ptr @stepped(%w7, %none)
    call void @mixed(%w7, %two)
    %v0 = load i64 %b
    %v1 = load i64 %w1
    %v2 = load i64 %w2
    %v3 = load i64 %w3
    %v4 = load i64 %w4
    %v5 = load i64 %w5
    %v6 = load i64 %w6
    %v7 = load i64 %w7
    %e0 = binary xor i64 %v0, -1
    %e1 = binary xor i64 %v1, -1
    %e2 = binary xor i64 %v2, 4294967295
    %e3 = binary xor i64 %v3, -4294967296
    %e4 = binary xor i64 %v4, 4294967295
    %e5 = binary xor i64 %v5, 117901063
    %e6 = binary xor i64 %v6, -281474976710656
    %e7 = binary xor i64 %v7, 4294967297
    %e8 = binary xor i64 %r1, 3
    %e9 = binary xor i64 %r2, 5
    %end1 = index u8 %b, 54
    %x1 = copy i64 %q1
    %y1 = copy i64 %end1
    %e10 = binary xor i64 %x1, %y1
    %x2 = copy i64 %q2
    %y2 = copy i64 %w7
    %e11 = binary xor i64 %x2, %y2
    %f0 = binary or i64 %e0, %e1
    %f1 = binary or i64 %e2, %e3
    %f2 = binary or i64 %e4, %e5
    %f3 = binary or i64 %e6, %e7
    %f4 = binary or i64 %e8, %e9
    %f5 = binary or i64 %e10, %e11
    %g0 = binary or i64 %f0, %f1
    %g1 = binary or i64 %f2, %f3
    %g2 = binary or i64 %f4, %f5
    %h = binary or i64 %g0, %g1
    %f = binary or i64 %h, %g2
    %bad = cmp ne i64 %f, 0
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
