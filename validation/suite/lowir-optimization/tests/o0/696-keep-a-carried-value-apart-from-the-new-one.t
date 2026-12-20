# Batch 106: a search for two equal neighbours carries the element it read
# last around the loop in a phi and compares it with the next one.  On the
# back edge the phi's input and the other operand have one name, but the
# input is what the last pass through the block read and the operand is what
# this pass reads.  Evaluating the block for that edge took them for one
# value and sent the back edge to the "found" arm, so any range whose first
# two elements differ reported a pair.

function @any_dup(%p : ptr, %n : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %short = cmp ult i64 %n, 2
    branch %short, ^no, ^pre
  block ^pre:
    %first = load u32 %p
    jump ^head
  block ^head:
    %prev = phi u32 [^pre: %first, ^latch: %next]
    %q = phi ptr [^latch: %q1, ^pre: %p]
    %left = phi i64 [^latch: %left1, ^pre: %n]
    %np = index obj<8x4> %q, 1
    %next = load u32 %np
    %same = cmp eq u32 %prev, %next
    branch %same, ^yes, ^latch
  block ^latch:
    %left1 = binary sub i64 %left, 1
    %done = cmp ult i64 %left1, 2
    %q1 = index u8 %q, 8
    branch %done, ^no, ^head
  block ^yes:
    return u32 1
  block ^no:
    return u32 0
}

# Two inputs that are one value on an edge still decide the test there.
function @same_inputs(%a : u32, %b : u32, %c : u32, %out : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    branch %c, ^left, ^right
  block ^left:
    store u32 1, %out
    jump ^join
  block ^right:
    store u32 2, %out
    jump ^join
  block ^join:
    %x = phi u32 [^left: %a, ^right: %a]
    %y = phi u32 [^left: %a, ^right: %b]
    %same = cmp eq u32 %x, %y
    branch %same, ^yes, ^no
  block ^yes:
    return u32 7
  block ^no:
    return u32 9
}

function @main() -> i32 {
  slot $v : obj<32x4>
  slot $cell : u32
  block ^entry:
    %vp = addr $v
    %cp = addr $cell
    %v1 = index u8 %vp, 8
    %v2 = index u8 %vp, 16
    %v3 = index u8 %vp, 24
    zeroinit 32x4 %vp
    store u32 1, %vp
    store u32 2, %v1
    store u32 3, %v2
    store u32 4, %v3
    %r0 = call u32 @any_dup(%vp, 4)
    branch %r0, ^bad1, ^n1
  block ^n1:
    store u32 2, %v2
    %r1 = call u32 @any_dup(%vp, 4)
    %k1 = cmp ne u32 %r1, 1
    branch %k1, ^bad2, ^n2
  block ^n2:
    store u32 3, %v2
    store u32 3, %v3
    %r2 = call u32 @any_dup(%vp, 4)
    %k2 = cmp ne u32 %r2, 1
    branch %k2, ^bad3, ^n3
  block ^n3:
    %r3 = call u32 @any_dup(%vp, 3)
    branch %r3, ^bad4, ^n4
  block ^n4:
    store u32 1, %v2
    store u32 2, %v3
    %r4 = call u32 @any_dup(%vp, 4)
    branch %r4, ^bad5, ^n5
  block ^n5:
    %r5 = call u32 @any_dup(%vp, 1)
    %r6 = call u32 @any_dup(%v2, 0)
    %r56 = binary or u32 %r5, %r6
    branch %r56, ^bad6, ^n6
  block ^n6:
    store u32 1, %v1
    %r7 = call u32 @any_dup(%vp, 2)
    %k7 = cmp ne u32 %r7, 1
    branch %k7, ^bad7, ^n7
  block ^n7:
    %s0 = call u32 @same_inputs(5, 6, 1, %cp)
    %c0 = load u32 %cp
    %k8 = cmp ne u32 %s0, 7
    %k9 = cmp ne u32 %c0, 1
    %k89 = binary or i1 %k8, %k9
    branch %k89, ^bad8, ^n8
  block ^n8:
    %s1 = call u32 @same_inputs(5, 6, 0, %cp)
    %c1 = load u32 %cp
    %k10 = cmp ne u32 %s1, 9
    %k11 = cmp ne u32 %c1, 2
    %k1011 = binary or i1 %k10, %k11
    branch %k1011, ^bad9, ^n9
  block ^n9:
    %s2 = call u32 @same_inputs(6, 6, 0, %cp)
    %k12 = cmp ne u32 %s2, 7
    branch %k12, ^bad10, ^ok
  block ^bad1:
    return i32 1
  block ^bad2:
    return i32 2
  block ^bad3:
    return i32 3
  block ^bad4:
    return i32 4
  block ^bad5:
    return i32 5
  block ^bad6:
    return i32 6
  block ^bad7:
    return i32 7
  block ^bad8:
    return i32 8
  block ^bad9:
    return i32 9
  block ^bad10:
    return i32 10
  block ^ok:
    return i32 0
}
