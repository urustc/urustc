# Search a nonempty sorted slice. The length shrinks independently of
# the key. Each loaded value chooses whether the new base is the midpoint.
function @search(%rows : ptr, %n : i64, %key : u32) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^step
  block ^step:
    %len = phi i64 [^entry: %n, ^join: %next]
    %base = phi i64 [^entry: 0, ^join: %chosen]
    %half = binary udiv i64 %len, 2
    %mid = binary add i64 %base, %half
    %p = index u32 %rows, %mid
    %row = load u32 %p
    %take = cmp ule u32 %row, %key
    branch %take, ^join, ^keep
  block ^keep:
    jump ^join
  block ^join:
    %chosen = phi i64 [^step: %mid, ^keep: %base]
    %next = binary sub i64 %len, %half
    %again = cmp ugt i64 %next, 1
    branch %again, ^step, ^exit
  block ^exit:
    return i64 %chosen
}

# A predictable stride update also feeds the next load. Keep the branch
# when the step stays fixed and the loop counts down by one.
function @walk(%rows : ptr, %n : i64, %key : u32) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^step
  block ^step:
    %len = phi i64 [^entry: %n, ^join: %next]
    %base = phi i64 [^entry: 0, ^join: %chosen]
    %mid = binary add i64 %base, 1
    %p = index u32 %rows, %mid
    %row = load u32 %p
    %take = cmp ule u32 %row, %key
    branch %take, ^join, ^keep
  block ^keep:
    jump ^join
  block ^join:
    %chosen = phi i64 [^step: %mid, ^keep: %base]
    %next = binary sub i64 %len, 1
    %again = cmp ugt i64 %next, 1
    branch %again, ^step, ^exit
  block ^exit:
    return i64 %chosen
}

function @main() -> i32 [role=entry] {
  slot $data : obj<20x4>
  block ^entry:
    %a = addr $data
    %b = index u32 %a, 1
    %c = index u32 %a, 2
    %d = index u32 %a, 3
    %e = index u32 %a, 4
    store u32 0, %a
    store u32 2, %b
    store u32 2, %c
    store u32 4, %d
    store u32 7, %e
    %x = call i64 @search(%a, 5, 2)
    %y = call i64 @search(%a, 5, 1)
    %z = call i64 @search(%a, 5, 9)
    %w = call i64 @walk(%a, 5, 4)
    %left = cmp eq i64 %x, 2
    %first = cmp eq i64 %y, 0
    %last = cmp eq i64 %z, 4
    %linear = cmp eq i64 %w, 3
    %u = binary and i1 %left, %first
    %v = binary and i1 %last, %linear
    %ok = binary and i1 %u, %v
    %code = select i32 %ok, 0, 1
    return i32 %code
}
