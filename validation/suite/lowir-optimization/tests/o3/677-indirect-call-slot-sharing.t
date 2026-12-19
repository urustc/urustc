function @read_first(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    return i64 %v
}

function @bump_escaped(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    %n = binary add i64 %v, 7
    store i64 %n, %p
    return i64 %n
}

function @indirect_slot_caller(%fn_slot : ptr, %flag : i32, %x : i64) -> i64 [no_inline=yes] {
  slot $a : obj<32x8>
  slot $b : obj<32x8>
  slot $esc : obj<32x8>
  block ^entry:
    %pa = addr $a
    %pb = addr $b
    %pe = addr $esc
    %t1 = binary add i64 %x, 1
    %t2 = binary add i64 %t1, 2
    %t3 = binary add i64 %t2, 3
    %t4 = binary add i64 %t3, 4
    %t5 = binary add i64 %t4, 5
    %t6 = binary add i64 %t5, 6
    %fp = load ptr %fn_slot
    store i64 %t6, %pe
    %r0 = call i64 %fp(%pe) as (%p : ptr) -> i64
    %c = cmp ne i32 %flag, 0
    branch %c, ^first, ^second
  block ^first:
    store i64 %r0, %pa
    %r1 = call i64 @read_first(%pa)
    %s1 = binary add i64 %r0, %r1
    return i64 %s1
  block ^second:
    %v2 = binary add i64 %r0, 3
    store i64 %v2, %pb
    %r2 = call i64 @read_first(%pb)
    %s2 = binary add i64 %r0, %r2
    return i64 %s2
}

function @main() -> i32 [role=entry] {
  slot $fn_ptr : ptr
  block ^entry:
    %fp_addr = addr $fn_ptr
    store ptr @bump_escaped, %fp_addr
    %a = call i64 @indirect_slot_caller(%fp_addr, 1, 10)
    %ok0 = cmp eq i64 %a, 76
    branch %ok0, ^next, ^fail
  block ^next:
    %b = call i64 @indirect_slot_caller(%fp_addr, 0, 10)
    %ok1 = cmp eq i64 %b, 79
    branch %ok1, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
