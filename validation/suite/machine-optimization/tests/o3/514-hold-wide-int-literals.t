function @hold_wide_pair(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %k0 = copy i64 9187201950435737471
    %k1 = copy i64 -9187201950435737472
    %a = binary and i64 %x, %k0
    %b = binary add i64 %a, %k0
    %c = binary and i64 %b, %k1
    %d = binary xor i64 %c, %k1
    return i64 %d
}

function @small_imm_still_folded(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %k = copy i64 42
    %a = binary add i64 %x, %k
    %b = binary xor i64 %a, %k
    return i64 %b
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r0 = call i64 @hold_wide_pair(0)
    %ok0 = cmp eq i64 %r0, -9187201950435737472
    branch %ok0, ^t1, ^fail
  block ^t1:
    %r1 = call i64 @small_imm_still_folded(10)
    %ok1 = cmp eq i64 %r1, 30
    branch %ok1, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
