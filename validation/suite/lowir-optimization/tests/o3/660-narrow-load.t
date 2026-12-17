function @touch(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %q = index i8 %p, 4
    store volatile u32 99, %q
    return void
}

function @same_offset(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %wide = load i64 %p
    %low = load u32 %p
    %hi = binary ushr i64 %wide, 32
    %ext = convert zext i64 u32 %low
    %sum = binary add i64 %hi, %ext
    return i64 %sum
}

function @high_literal(%p : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    store i64 1311768467463790320, %p
    %q = index i8 %p, 4
    %hi = load u32 %q
    return u32 %hi
}

function @private_high(%v : i64) -> u32 [no_inline=yes] {
  slot $s : obj<8x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %q = index i8 %p, 4
    %hi = load u32 %q
    return u32 %hi
}

function @escaped_high(%v : i64) -> u32 [no_inline=yes] {
  slot $s : obj<8x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %q = index i8 %p, 4
    %hi = load u32 %q
    call void @touch(%p)
    return u32 %hi
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<8x8>
  block ^entry:
    %p = addr $buf
    store i64 21474836487, %p
    %a = call i64 @same_offset(%p)
    %b = call u32 @high_literal(%p)
    %c = call u32 @private_high(42949672963)
    %d = call u32 @escaped_high(51539607559)
    %e0 = cmp ne i64 %a, 12
    %e1 = cmp ne u32 %b, 305419896
    %e2 = cmp ne u32 %c, 10
    %e3 = cmp ne u32 %d, 12
    %o0 = binary or i1 %e0, %e1
    %o1 = binary or i1 %e2, %e3
    %bad = binary or i1 %o0, %o1
    %code = select i32 %bad, 1, 0
    return i32 %code
}
