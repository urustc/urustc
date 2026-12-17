# One row begins at a dynamic offset. Its three byte fields are adjacent.
function @visit(%rows : ptr, %offset : i64, %count : ptr) -> void [no_inline=yes] {
  block ^entry:
    %record = index u8 %rows, %offset
    %begin = index u8 %record, 1
    %end = index u8 %record, 4
    jump ^test
  block ^test:
    %p = phi ptr [^entry: %begin, ^read: %next, ^increment: %next]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^read
  block ^read:
    %next = index u8 %p, 1
    %tag = load u8 %p
    %hit = cmp eq u8 %tag, 1
    branch %hit, ^increment, ^test
  block ^increment:
    %n = load u32 %count
    %plus = binary add u32 %n, 1
    store u32 %plus, %count
    jump ^test
  block ^exit:
    return void
}

# Distinct variable subscripts do not prove a constant distance.
function @span(%rows : ptr, %first : i64, %last : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %a = index u8 %rows, %first
    %b = index u8 %rows, %last
    %begin = index u8 %a, 1
    %end = index u8 %b, 4
    jump ^test
  block ^test:
    %p = phi ptr [^entry: %begin, ^read: %next]
    %n = phi u32 [^entry: 0, ^read: %plus]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^read
  block ^read:
    %next = index u8 %p, 1
    %tag = load volatile u8 %p
    %wide = convert zext u32 u8 %tag
    %plus = binary add u32 %n, %wide
    jump ^test
  block ^exit:
    return u32 %n
}

function @main() -> i32 {
  slot $rows : obj<8x8>
  slot $count : u32
  block ^entry:
    %base = addr $rows
    %out = addr $count
    store i64 0, %base
    %a = index u8 %base, 1
    %b = index u8 %base, 5
    %c = index u8 %base, 7
    store u8 3, %a
    store u8 1, %b
    store u8 1, %c
    store u32 9, %out
    call void @visit(%base, 4, %out)
    %n = load u32 %out
    %all = call u32 @span(%base, 0, 4)
    %ok = cmp eq u32 %n, 11
    %wide = cmp eq u32 %all, 5
    %both = binary and i64 %ok, %wide
    %exit = select i32 %both, 0, 1
    return i32 %exit
}
