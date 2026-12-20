# Batch 119: a join of literal tags tested in one byte is decided on each
# edge into it.
#
# @sized returns its outcome as a literal tag on every path, joined as a
# word and tested in one byte: the shape of a result returned in a word and
# read in the caller once the callee is inlined.  The join of the tags is
# split to that byte, so each edge into the join decides the test and
# neither the tag nor its test is left.  @mixed joins a tag that is not a
# literal on one edge; it is a control, checked by execution only.

function @sized(%n : i64, %each : i64, %out : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %big = cmp ugt i64 %n, 1000
    branch %big, ^join, ^fits

  block ^fits:
    %bytes = binary mul i64 %n, %each
    %none = cmp eq i64 %bytes, 0
    branch %none, ^join, ^made

  block ^made:
    jump ^join

  block ^join:
    %size = phi i64 [^entry: 0, ^fits: 0, ^made: %bytes]
    %align = phi i64 [^entry: 0, ^fits: 0, ^made: %each]
    %tag = phi i64 [^entry: 1, ^fits: 1, ^made: 0]
    %kind = convert trunc u8 i64 %tag
    %ok = cmp eq u8 %kind, 0
    branch %ok, ^use, ^fail

  block ^fail:
    store i64 %size, %out
    %q = index i64 %out, 1
    store i64 %align, %q
    return i64 1

  block ^use:
    %total = binary add i64 %size, %align
    store i64 %total, %out
    return i64 0
}

function @mixed(%n : i64, %code : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %big = cmp ugt i64 %n, 1000
    branch %big, ^join, ^fits

  block ^fits:
    %small = cmp ult i64 %n, 10
    branch %small, ^join, ^made

  block ^made:
    jump ^join

  block ^join:
    %tag = phi i64 [^entry: 1, ^fits: %code, ^made: 0]
    %kind = convert trunc u8 i64 %tag
    %ok = cmp eq u8 %kind, 0
    branch %ok, ^use, ^fail

  block ^fail:
    return i64 7

  block ^use:
    return i64 %n
}

function @main() -> i32 [role=entry] {
  slot $out : obj<16x8>

  block ^entry:
    %po = addr $out
    %pq = index i64 %po, 1
    %s0 = call i64 @sized(5, 8, %po)
    %v0 = load i64 %po
    %s1 = call i64 @sized(2000, 8, %po)
    %v1 = load i64 %po
    %w1 = load i64 %pq
    %s2 = call i64 @sized(0, 8, %po)
    %m0 = call i64 @mixed(2000, 0)
    %m1 = call i64 @mixed(5, 256)
    %m2 = call i64 @mixed(5, 3)
    %m3 = call i64 @mixed(50, 3)
    %e0 = binary xor i64 %s0, 0
    %e1 = binary xor i64 %v0, 48
    %e2 = binary xor i64 %s1, 1
    %e3 = binary or i64 %v1, %w1
    %e4 = binary xor i64 %s2, 1
    %e5 = binary xor i64 %m0, 7
    %e6 = binary xor i64 %m1, 5
    %e7 = binary xor i64 %m2, 7
    %e8 = binary xor i64 %m3, 50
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
