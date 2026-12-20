# Batch 109: a function that runs seldom was left out of every loop pass
# that copies code, the plain rotation among them, so each of its loops
# kept its test at the top and closed with a jump.  A cold function's loops
# still run when it does: it takes the same copy of a short test as any
# other function, and none of the larger copies.

function @sum_hot(%base : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %i = phi i64 [^entry: 0, ^body: %next]
    %sum = phi i64 [^entry: 0, ^body: %acc]
    %more = cmp ult i64 %i, %n
    branch %more, ^body, ^exit
  block ^body:
    %p = index u8 %base, %i
    %v = load volatile u8 %p
    %w = convert zext i64 u8 %v
    %acc = binary add i64 %sum, %w
    %next = binary add i64 %i, 1
    jump ^header
  block ^exit:
    return i64 %sum
}

function @sum_cold(%base : ptr, %n : i64) -> i64 [no_inline=yes, cold=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %i = phi i64 [^entry: 0, ^body: %next]
    %sum = phi i64 [^entry: 0, ^body: %acc]
    %more = cmp ult i64 %i, %n
    branch %more, ^body, ^exit
  block ^body:
    %p = index u8 %base, %i
    %v = load volatile u8 %p
    %w = convert zext i64 u8 %v
    %acc = binary add i64 %sum, %w
    %next = binary add i64 %i, 1
    jump ^header
  block ^exit:
    return i64 %sum
}

# A cold walk to an end marker, with a count of the steps it took.
function @find_cold(%base : ptr, %stop : u8, %steps : ptr) -> i64 [no_inline=yes, cold=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %i = phi i64 [^entry: 0, ^step: %next]
    %p = index u8 %base, %i
    %v = load volatile u8 %p
    %hit = cmp eq u8 %v, %stop
    branch %hit, ^exit, ^step
  block ^step:
    %next = binary add i64 %i, 1
    jump ^header
  block ^exit:
    store i64 %i, %steps
    %r = binary mul i64 %i, 3
    return i64 %r
}

function @main() -> i32 {
  slot $bytes : obj<8x1>
  slot $steps : i64
  block ^entry:
    %bp = addr $bytes
    %sp = addr $steps
    %b1 = index u8 %bp, 1
    %b2 = index u8 %bp, 2
    %b3 = index u8 %bp, 3
    %b4 = index u8 %bp, 4
    zeroinit 8x1 %bp
    store u8 3, %bp
    store u8 5, %b1
    store u8 250, %b2
    store u8 7, %b3
    store u8 9, %b4
    %h = call i64 @sum_hot(%bp, 5)
    %k1 = cmp ne i64 %h, 274
    branch %k1, ^bad1, ^n1
  block ^n1:
    %c = call i64 @sum_cold(%bp, 5)
    %k2 = cmp ne i64 %c, 274
    branch %k2, ^bad2, ^n2
  block ^n2:
    %c0 = call i64 @sum_cold(%bp, 0)
    %h0 = call i64 @sum_hot(%bp, 0)
    %z = binary or i64 %c0, %h0
    %k3 = cmp ne i64 %z, 0
    branch %k3, ^bad3, ^n3
  block ^n3:
    %c1 = call i64 @sum_cold(%b2, 1)
    %k4 = cmp ne i64 %c1, 250
    branch %k4, ^bad4, ^n4
  block ^n4:
    %f = call i64 @find_cold(%bp, 7, %sp)
    %s = load i64 %sp
    %k5 = cmp ne i64 %f, 9
    %k6 = cmp ne i64 %s, 3
    %k56 = binary or i1 %k5, %k6
    branch %k56, ^bad5, ^n5
  block ^n5:
    %f0 = call i64 @find_cold(%bp, 3, %sp)
    %s0 = load i64 %sp
    %fs = binary or i64 %f0, %s0
    %k7 = cmp ne i64 %fs, 0
    branch %k7, ^bad6, ^ok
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
  block ^ok:
    return i32 0
}
