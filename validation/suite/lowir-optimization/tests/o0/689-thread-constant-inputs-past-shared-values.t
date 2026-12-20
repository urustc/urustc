# Batch 102: a constant input of a merged tag threads to its arm even when
# the values merged beside it are read in both arms and after them, and a
# one-bit flag is threaded the same way as a compared word.

function @pick(%x : u32, %a : i64, %b : i64, %t : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = cmp ult u32 %x, 10
    branch %c, ^left, ^mid
  block ^mid:
    %d = cmp ult u32 %x, 20
    branch %d, ^right, ^other
  block ^left:
    %l = binary add i64 %a, 1
    jump ^join
  block ^right:
    %r = binary mul i64 %b, 3
    jump ^join
  block ^other:
    %o = binary xor i64 %a, %b
    jump ^join
  block ^join:
    %payload = phi i64 [^left: %l, ^right: %r, ^other: %o]
    %tag = phi i64 [^left: 0, ^right: 1, ^other: %t]
    %ok = cmp eq i64 %tag, 0
    branch %ok, ^yes, ^no
  block ^yes:
    %y = binary udiv i64 %payload, 5
    jump ^finish
  block ^no:
    %n = binary udiv i64 %payload, 7
    jump ^finish
  block ^finish:
    %answer = phi i64 [^yes: %y, ^no: %n]
    %both = binary xor i64 %answer, %payload
    return i64 %both
}

function @flag(%x : u32, %a : i64, %b : i64, %t : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %c = cmp ult u32 %x, 10
    branch %c, ^left, ^mid
  block ^mid:
    %d = cmp ult u32 %x, 20
    branch %d, ^right, ^other
  block ^left:
    %l = binary add i64 %a, 1
    jump ^join
  block ^right:
    %r = binary mul i64 %b, 3
    jump ^join
  block ^other:
    %o = binary xor i64 %a, %b
    %w = cmp ult i64 %t, 9
    %u = convert trunc i1 i64 %w
    jump ^join
  block ^join:
    %payload = phi i64 [^left: %l, ^right: %r, ^other: %o]
    %set = phi i1 [^left: 0, ^right: 1, ^other: %u]
    branch %set, ^yes, ^no
  block ^yes:
    %y = binary udiv i64 %payload, 5
    jump ^finish
  block ^no:
    %n = binary udiv i64 %payload, 7
    jump ^finish
  block ^finish:
    %answer = phi i64 [^yes: %y, ^no: %n]
    %both = binary xor i64 %answer, %payload
    return i64 %both
}

function @main() -> i32 {
  block ^entry:
    %p0 = call i64 @pick(5, 99, 0, 0)
    %p1 = call i64 @pick(15, 0, 7, 0)
    %p2 = call i64 @pick(25, 40, 5, 0)
    %p3 = call i64 @pick(25, 40, 5, 1)
    %f0 = call i64 @flag(5, 99, 0, 0)
    %f1 = call i64 @flag(15, 0, 7, 0)
    %f2 = call i64 @flag(25, 40, 5, 3)
    %f3 = call i64 @flag(25, 40, 5, 20)
    %e0 = cmp ne i64 %p0, 112
    %e1 = cmp ne i64 %p1, 22
    %e2 = cmp ne i64 %p2, 36
    %e3 = cmp ne i64 %p3, 43
    %e4 = cmp ne i64 %f0, 106
    %e5 = cmp ne i64 %f1, 17
    %e6 = cmp ne i64 %f2, 36
    %e7 = cmp ne i64 %f3, 43
    %o0 = binary or i64 %e0, %e1
    %o1 = binary or i64 %e2, %e3
    %o2 = binary or i64 %e4, %e5
    %o3 = binary or i64 %e6, %e7
    %o4 = binary or i64 %o0, %o1
    %o5 = binary or i64 %o2, %o3
    %err = binary or i64 %o4, %o5
    %rc = convert trunc i32 i64 %err
    return i32 %rc
}
