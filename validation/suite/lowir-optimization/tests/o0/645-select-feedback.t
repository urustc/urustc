# The same address reaches the next load on both edges. The conditional
# increment of the count need not delay the next load.
function @count(%start : ptr, %end : ptr, %limit : u8) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %n = phi u32 [^entry: 0, ^valid: %n, ^keep: %plus, ^compare: %n]
    %p = phi ptr [^entry: %start, ^keep: %next, ^valid: %next, ^compare: %next]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^read
  block ^read:
    %v = load u8 %p
    %next = index u8 %p, 1
    %error = cmp eq u8 %v, 255
    branch %error, ^fail, ^valid
  block ^fail:
    return u32 99
  block ^valid:
    %zero = cmp eq u8 %v, 0
    branch %zero, ^head, ^compare
  block ^compare:
    %take = cmp ult u8 %v, %limit
    branch %take, ^keep, ^head
  block ^keep:
    %plus = binary add u32 %n, 1
    jump ^head
  block ^exit:
    return u32 %n
}

# The comparison now determines the address for the next iteration.
function @walk(%start : ptr, %end : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %n = phi u32 [^entry: 0, ^read: %inc, ^skip: %inc]
    %p = phi ptr [^entry: %start, ^skip: %far, ^read: %next]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^read
  block ^read:
    %v = load u8 %p
    %next = index u8 %p, 1
    %inc = binary add u32 %n, 1
    %take = cmp eq u8 %v, 0
    branch %take, ^skip, ^head
  block ^skip:
    %far = index u8 %p, 2
    jump ^head
  block ^exit:
    return u32 %n
}

function @main() -> i32 {
  slot $data : obj<4x4>
  block ^entry:
    %start = addr $data
    %end = index u8 %start, 4
    store u32 67305984, %start
    %all = call u32 @count(%start, %end, 5)
    %few = call u32 @count(%start, %end, 3)
    %empty = call u32 @count(%end, %end, 7)
    %visits = call u32 @walk(%start, %end)
    store u8 255, %start
    %error = call u32 @count(%start, %end, 5)
    %bad = binary xor u32 %error, 99
    %a = binary xor u32 %all, 3
    %b = binary xor u32 %few, 1
    %c = binary xor u32 %visits, 3
    %ab = binary or u32 %a, %b
    %cd = binary or u32 %c, %empty
    %results = binary or u32 %ab, %cd
    %fail = binary or u32 %results, %bad
    %status = copy i32 %fail
    return i32 %status
}
