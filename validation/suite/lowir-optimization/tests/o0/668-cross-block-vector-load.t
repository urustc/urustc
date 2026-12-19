function @touch(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %z = vector pzero
    %c = vector fromi64 42
    %v = vector paddq %z, %c
    store v128 %v, %p
    return void
}

function @forward_vec(%dst : ptr, %a : i64, %b : i64, %cond : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %t = cmp ne i64 %cond, 0
    branch %t, ^left, ^right
  block ^left:
    %va = vector fromi64 %a
    %pa = vector pshufd %va, 68
    store v128 %pa, %dst
    jump ^join
  block ^right:
    %vb = vector fromi64 %b
    %pb = vector pshufd %vb, 68
    store v128 %pb, %dst
    jump ^join
  block ^join:
    %ld = load v128 %dst
    %out = vector toi64 %ld
    return i64 %out
}

function @clobbered_vec(%dst : ptr, %a : i64, %cond : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %t = cmp ne i64 %cond, 0
    branch %t, ^left, ^right
  block ^left:
    %va = vector fromi64 %a
    %pa = vector pshufd %va, 68
    store v128 %pa, %dst
    jump ^join
  block ^right:
    call void @touch(%dst)
    jump ^join
  block ^join:
    %ld = load v128 %dst
    %out = vector toi64 %ld
    return i64 %out
}

function @volatile_vec(%dst : ptr, %a : i64, %b : i64, %cond : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %t = cmp ne i64 %cond, 0
    branch %t, ^left, ^right
  block ^left:
    %va = vector fromi64 %a
    %pa = vector pshufd %va, 68
    store v128 %pa, %dst
    jump ^join
  block ^right:
    %vb = vector fromi64 %b
    %pb = vector pshufd %vb, 68
    store v128 %pb, %dst
    jump ^join
  block ^join:
    %ld = load volatile v128 %dst
    %out = vector toi64 %ld
    return i64 %out
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<16x16>
  block ^entry:
    %p = addr $buf
    %r0 = call i64 @forward_vec(%p, 11, 22, 1)
    %r1 = call i64 @forward_vec(%p, 11, 22, 0)
    %r2 = call i64 @clobbered_vec(%p, 11, 0)
    %r3 = call i64 @volatile_vec(%p, 11, 22, 1)
    %e0 = cmp ne i64 %r0, 11
    %e1 = cmp ne i64 %r1, 22
    %e2 = cmp ne i64 %r2, 42
    %e3 = cmp ne i64 %r3, 11
    %a0 = binary or i64 %e0, %e1
    %a1 = binary or i64 %e2, %e3
    %bad = binary or i64 %a0, %a1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
