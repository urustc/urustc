function @classify_op(%op : u32) -> i32 [no_inline=yes] {
  block ^entry:
    switch %op, ^none, 0:^live, 1:^live, 4:^live, 7:^live, 12:^load, 15:^live, 18:^live, 25:^live, 30:^call, 35:^live, 40:^live, 44:^live, 50:^live, 53:^live
  block ^live:
    return i32 1
  block ^load:
    return i32 2
  block ^call:
    return i32 3
  block ^none:
    return i32 0
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r0 = call i32 @classify_op(0)
    %r1 = call i32 @classify_op(12)
    %r2 = call i32 @classify_op(30)
    %r3 = call i32 @classify_op(53)
    %r4 = call i32 @classify_op(20)
    %r5 = call i32 @classify_op(60)
    %s0 = binary add i32 %r0, %r1
    %s1 = binary add i32 %s0, %r2
    %s2 = binary add i32 %s1, %r3
    %s3 = binary add i32 %s2, %r4
    %s4 = binary add i32 %s3, %r5
    %ok = cmp eq i32 %s4, 7
    branch %ok, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
