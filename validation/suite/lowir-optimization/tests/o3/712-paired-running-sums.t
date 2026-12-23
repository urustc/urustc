# Two copies of the lanes' addition take one round of the wide loop. Adding
# both to one register makes each wait for the other. A second running sum
# lets them overlap, and the sums meet once after the loop.

global @narrow : obj<80x4> [storage=readonly, binding=internal] = {
  i32 1
  i32 -2
  i32 3
  i32 4
  i32 2147483647
  i32 6
  i32 7
  i32 8
  i32 9
  i32 10
  i32 11
  i32 12
  i32 13
  i32 14
  i32 15
  i32 16
  i32 17
  i32 18
  i32 19
  i32 20
}
global @wide : obj<72x8> [storage=readonly, binding=internal] = {
  i64 1
  i64 4294967295
  i64 3
  i64 -4
  i64 5
  i64 6
  i64 7
  i64 8
  i64 9223372036854775807
}

function @sum_narrow(%data : ptr, %len : i64, %seed : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i32 [^entry: %seed, ^loop: %added]
    %at = index i32 %data, %i
    %item = load typed i32 %at
    %added = binary add i32 %sum, %item
    %next = binary add i64 %i, 1
    %more = cmp lt i64 %next, %len
    branch %more, ^loop, ^done
  block ^done:
    return i32 %added
}

function @sum_wide(%data : ptr, %len : i64, %seed : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i64 [^entry: %seed, ^loop: %added]
    %at = index i64 %data, %i
    %item = load typed i64 %at
    %added = binary add i64 %sum, %item
    %next = binary add i64 %i, 1
    %more = cmp lt i64 %next, %len
    branch %more, ^loop, ^done
  block ^done:
    return i64 %added
}

function @main() -> i32 {
  block ^entry:
    %n = addr @narrow
    %w = addr @wide
    # Lengths that leave none, one and several passes to the scalar loop.
    %a = call i32 @sum_narrow(%n, 16, 100)
    %b = call i32 @sum_narrow(%n, 20, 0)
    %c = call i32 @sum_narrow(%n, 1, 7)
    %d = call i64 @sum_wide(%w, 8, 1000)
    %e = call i64 @sum_wide(%w, 9, -1)
    %a_ok = cmp eq i32 %a, -2147483421
    %b_ok = cmp eq i32 %b, -2147483447
    %c_ok = cmp eq i32 %c, 8
    %d_ok = cmp eq i64 %d, 4294968321
    %e_ok = cmp eq i64 %e, -9223372032559808489
    %a_bit = select i32 %a_ok, 1, 0
    %b_bit = select i32 %b_ok, 2, 0
    %c_bit = select i32 %c_ok, 4, 0
    %d_bit = select i32 %d_ok, 8, 0
    %e_bit = select i32 %e_ok, 16, 0
    %ab = binary or i32 %a_bit, %b_bit
    %cd = binary or i32 %c_bit, %d_bit
    %abcd = binary or i32 %ab, %cd
    %all = binary or i32 %abcd, %e_bit
    %left = binary sub i32 31, %all
    return i32 %left
}
