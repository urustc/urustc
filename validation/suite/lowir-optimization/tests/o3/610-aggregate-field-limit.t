function @within(%input : ptr, %flag : i1) -> i64 [no_inline=yes] {
  slot $s : obj<512x8>
  block ^entry:
    %base = addr $s
    copyobj 512x8 %input, %base
    %last = index i8 %base, 504
    branch %flag, ^replace, ^read
  block ^replace:
    store i64 41, %last
    jump ^read
  block ^read:
    %a = load i64 %base
    %b = load i64 %last
    %sum = binary add i64 %a, %b
    return i64 %sum
}
function @beyond(%input : ptr, %flag : i1) -> i64 [no_inline=yes] {
  slot $s : obj<520x8>
  block ^entry:
    %base = addr $s
    copyobj 520x8 %input, %base
    %last = index i8 %base, 512
    branch %flag, ^replace, ^read
  block ^replace:
    store i64 41, %last
    jump ^read
  block ^read:
    %a = load i64 %base
    %b = load i64 %last
    %sum = binary add i64 %a, %b
    return i64 %sum
}
function @main() -> i32 [role=entry] {
  slot $src : obj<520x8>
  block ^entry:
    %p = addr $src
    zeroinit 520x8 %p
    store i64 1, %p
    %a = call i64 @within(%p, 1)
    %b = call i64 @beyond(%p, 0)
    %x = binary add i64 %a, %b
    %ok = cmp eq i64 %x, 43
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
