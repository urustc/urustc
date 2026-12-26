# Two halves of an aligned aggregate pass through a copy-only slot.
# Keep the complete vector transfers and observe data in both halves.
function @stage(%left : ptr, %right : ptr, %out : ptr) -> void [no_inline=yes] {
  slot $pair : obj<64x32>
  block ^entry:
    %first = addr $pair
    %second = index u8 %first, 32
    copyobj 32x1 %left, %first
    copyobj 32x1 %right, %second
    store volatile i64 0, %right
    %other = index u8 %out, 32
    copyobj 32x1 %second, %other
    copyobj 32x1 %first, %out
    return void
}

function @main() -> i32 [role=entry] {
  slot $in : obj<64x32>
  slot $out : obj<64x32>
  block ^entry:
    %p = addr $in
    %q = index u8 %p, 32
    %last = index u8 %q, 24
    %dst = addr $out
    zeroinit 64x32 %p
    store i64 11, %p
    store i64 24, %last
    call void @stage(%q, %p, %dst)
    %a = index u8 %dst, 24
    %b = index u8 %dst, 32
    %x = load i64 %a
    %y = load i64 %b
    %sum = binary add i64 %x, %y
    %bad = cmp ne i64 %sum, 35
    return i32 %bad
}
