# Batch 117: a block copy whose source is not read again is a move, and the
# two slots of a move are one slot.  Slot sharing kept the source and the
# destination of every copy apart, so a value handed from one slot to the
# next was copied each time.
#
# @chain makes a value, moves it to a second slot that is read, and on one
# path to a third that is changed and copied out: one slot, one copy.
# @either moves one of two values into the slot that is read: one slot and
# no copy.  A source that is read after the copy (@kept), a source that is
# made again while the copy is still read (@remade) and a destination that is
# read between the source being made and the copy (@between) keep two slots
# and their copy.

global @three : obj<8x8> [binding=internal] = {
  i64 3
}
global @five : obj<8x8> [binding=internal] = {
  i64 5
}
global @forty : obj<8x8> [binding=internal] = {
  i64 40
}
global @none : obj<8x8> [binding=internal] = {
  i64 0
}

function @make(%out : ptr, %seed : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %seed, %out
    %q = index i64 %out, 39
    %t = binary add i64 %seed, 39
    store i64 %t, %q
    return void
}

function @sum(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i64 %p, 39
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

function @chain(%seed : i64, %out : ptr) -> i64 [binding=internal, no_inline=yes] {
  slot $made : obj<320x8>
  slot $param : obj<320x8>
  slot $local : obj<320x8>
  block ^entry:
    %a = addr $made
    call void @make(%a, %seed)
    %b = addr $param
    copyobj 320x8 %a, %b
    %early = call i64 @sum(%b)
    %z = cmp eq i64 %seed, 0
    branch %z, ^none, ^some
  block ^none:
    return i64 %early
  block ^some:
    %c = addr $local
    copyobj 320x8 %b, %c
    store i64 7, %c
    %late = call i64 @sum(%c)
    copyobj 320x8 %c, %out
    return i64 %late
}

function @either(%seed : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $left : obj<320x8>
  slot $right : obj<320x8>
  slot $both : obj<320x8>
  block ^entry:
    %d = addr $both
    %z = cmp ult i64 %seed, 10
    branch %z, ^low, ^high
  block ^low:
    %a = addr $left
    call void @make(%a, %seed)
    copyobj 320x8 %a, %d
    jump ^join
  block ^high:
    %b = addr $right
    call void @make(%b, 77)
    copyobj 320x8 %b, %d
    jump ^join
  block ^join:
    %r = call i64 @sum(%d)
    return i64 %r
}

function @kept(%seed : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    store i64 1000, %b
    %x = call i64 @sum(%a)
    %y = call i64 @sum(%b)
    %r = binary mul i64 %x, %y
    return i64 %r
}

function @remade(%seed : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    call void @make(%a, 500)
    %y = call i64 @sum(%b)
    %x = call i64 @sum(%a)
    %r = binary mul i64 %x, %y
    return i64 %r
}

function @between(%seed : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %b = addr $second
    call void @make(%b, 9)
    %a = addr $first
    call void @make(%a, %seed)
    %x = call i64 @sum(%b)
    copyobj 320x8 %a, %b
    %y = call i64 @sum(%b)
    %r = binary mul i64 %x, %y
    return i64 %r
}

function @main() -> i32 [role=entry] {
  slot $o : obj<320x8>
  block ^entry:
    %three = load volatile i64 @three
    %five = load volatile i64 @five
    %forty = load volatile i64 @forty
    %none = load volatile i64 @none
    %po = addr $o
    call void @make(%po, 1)
    %r0 = call i64 @chain(%five, %po)
    %s0 = call i64 @sum(%po)
    %r1 = call i64 @chain(%none, %po)
    %s1 = call i64 @sum(%po)
    %r2 = call i64 @kept(%three)
    %r3 = call i64 @remade(%three)
    %r4 = call i64 @either(%five)
    %r5 = call i64 @either(%forty)
    %r6 = call i64 @between(%three)
    %e0 = binary xor i64 %r0, 51
    %e1 = binary xor i64 %s0, 51
    %e2 = binary xor i64 %r1, 39
    %e3 = binary xor i64 %s1, 51
    %e4 = binary xor i64 %r2, 46890
    %e5 = binary xor i64 %r3, 46755
    %e6 = binary xor i64 %r4, 49
    %e7 = binary xor i64 %r5, 193
    %e8 = binary xor i64 %r6, 2565
    %o1 = binary or i64 %e0, %e1
    %o2 = binary or i64 %o1, %e2
    %o3 = binary or i64 %o2, %e3
    %o4 = binary or i64 %o3, %e4
    %o5 = binary or i64 %o4, %e5
    %o6 = binary or i64 %o5, %e6
    %o7 = binary or i64 %o6, %e7
    %o8 = binary or i64 %o7, %e8
    %bad = cmp ne i64 %o8, 0
    %code = convert zext i32 i1 %bad
    return i32 %code
}
