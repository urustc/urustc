# Batch 106: unrolling a vector loop whose final index starts a second loop
# makes a block that merges the index of the unrolled copy with the index of
# the remainder.  The second loop is sized in the same run, when that block
# has no place in the dominator tree yet; asking the tree about it read past
# the end of its table.

function @copy_words(%dst : ptr, %src : ptr, %n : i64, %wn : i64, %seen : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^wide
  block ^wide:
    %i = phi i64 [^entry: 0, ^wide: %i2]
    %sp = index u8 %src, %i
    %v = load v128 %sp
    %dp = index u8 %dst, %i
    store v128 %v, %dp
    %i2 = binary add i64 %i, 16
    %c = cmp ult i64 %i2, %wn
    branch %c, ^wide, ^mid
  block ^mid:
    store i64 %wn, %seen
    jump ^tail
  block ^tail:
    %j = phi i64 [^mid: %i2, ^tail: %j1]
    %g = phi u8 [^mid: 3, ^tail: %g2]
    %tp = index u8 %src, %j
    %b = load u8 %tp
    %g1 = binary mul u8 %g, 33
    %g2 = binary add u8 %g1, %b
    %up = index u8 %dst, %j
    store u8 %g2, %up
    %j1 = binary add i64 %j, 1
    %c2 = cmp ult i64 %j1, %n
    branch %c2, ^tail, ^exit
  block ^exit:
    return i64 %j1
}

function @run(%wn : i64, %n : i64) -> i64 [no_inline=yes] {
  slot $src : obj<256x16>
  slot $dst : obj<256x16>
  slot $seen : i64
  block ^entry:
    %sp = addr $src
    %dp = addr $dst
    %np = addr $seen
    zeroinit 256x16 %dp
    jump ^fill
  block ^fill:
    %k = phi i64 [^entry: 0, ^fill: %k1]
    %kb = convert trunc u8 i64 %k
    %kv = binary mul u8 %kb, 7
    %kw = binary add u8 %kv, 1
    %kp = index u8 %sp, %k
    store u8 %kw, %kp
    %k1 = binary add i64 %k, 1
    %more = cmp ult i64 %k1, 256
    branch %more, ^fill, ^call
  block ^call:
    %end = call i64 @copy_words(%dp, %sp, %n, %wn, %np)
    %seen = load i64 %np
    %bad = cmp ne i64 %seen, %wn
    branch %bad, ^fail, ^sum
  block ^sum:
    %m = phi i64 [^call: 0, ^sum: %m1]
    %acc = phi i64 [^call: %end, ^sum: %acc2]
    %mp = index u8 %dp, %m
    %mb = load u8 %mp
    %mw = convert zext i64 u8 %mb
    %acc1 = binary mul i64 %acc, 131
    %acc2 = binary add i64 %acc1, %mw
    %m1 = binary add i64 %m, 1
    %again = cmp ult i64 %m1, 256
    branch %again, ^sum, ^done
  block ^done:
    return i64 %acc2
  block ^fail:
    return i64 0
}

function @main() -> i32 {
  block ^entry:
    %a = call i64 @run(16, 40)
    %b = call i64 @run(64, 70)
    %c = call i64 @run(144, 150)
    %d = call i64 @run(208, 256)
    %e = call i64 @run(16, 5)
    %ka = cmp ne i64 %a, 4415853470807164852
    branch %ka, ^bad1, ^n1
  block ^n1:
    %kb = cmp ne i64 %b, -4824382378215752836
    branch %kb, ^bad2, ^n2
  block ^n2:
    %kc = cmp ne i64 %c, 6308526681247168020
    branch %kc, ^bad3, ^n3
  block ^n3:
    %kd = cmp ne i64 %d, 1536699674774714304
    branch %kd, ^bad4, ^n4
  block ^n4:
    %ke = cmp ne i64 %e, 2693304349205167813
    branch %ke, ^bad5, ^ok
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
  block ^ok:
    return i32 0
}
