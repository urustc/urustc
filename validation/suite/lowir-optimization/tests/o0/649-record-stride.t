# Copy both words before testing a byte of the local record. The callback
# must receive the copy. A byte offset can also serve as the loop counter.
function @scan(%rows : ptr, %visit : ptr) -> i64 [no_inline=yes] {
  slot $copy : obj<16x8>
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %total = phi i64 [^entry: 0, ^latch: %sum]
    %offset = binary mul i64 %i, 16
    %row = index u8 %rows, %offset
    %a = load i64 %row
    %high = index u8 %row, 8
    %b = load i64 %high
    %p = addr $copy
    store i64 %a, %p
    %q = index u8 %p, 8
    store i64 %b, %q
    %field = index u8 %p, 12
    %tag = load u8 %field
    %hit = cmp eq u8 %tag, 7
    branch %hit, ^take, ^latch
  block ^take:
    %result = call i64 %visit(%p) as (%arg : ptr) -> i64
    %more = binary add i64 %total, %result
    jump ^latch
  block ^latch:
    %sum = phi i64 [^loop: %total, ^take: %more]
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, 32
    branch %again, ^loop, ^exit
  block ^exit:
    return i64 %sum
}

# If dst == src + 8 the second load reads the first store.
function @slide(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = load i64 %src
    store i64 %a, %dst
    %p = index u8 %src, 8
    %b = load i64 %p
    %q = index u8 %dst, 8
    store i64 %b, %q
    return void
}

# The offsets wrap after four iterations. Scaling the comparison would
# end the loop after only two iterations and change the sum.
function @wrap() -> i32 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i32 [^entry: 0, ^loop: %next]
    %acc = phi i32 [^entry: 0, ^loop: %sum]
    %offset = binary mul i32 %i, 1073741824
    %sum = binary add i32 %acc, %offset
    %next = binary add i32 %i, 1
    %again = cmp ult i32 %next, 6
    branch %again, ^loop, ^exit
  block ^exit:
    return i32 %sum
}

function @visit(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    store volatile i64 99, %p
    return i64 %v
}

function @main() -> i32 [role=entry] {
  slot $rows : obj<512x8>
  block ^entry:
    %p = addr $rows
    jump ^fill
  block ^fill:
    %i = phi i64 [^entry: 0, ^fill: %next]
    %offset = binary mul i64 %i, 16
    %row = index u8 %p, %offset
    store i64 %i, %row
    %q = index u8 %row, 8
    store i64 0, %q
    %next = binary add i64 %i, 1
    %again = cmp ult i64 %next, 32
    branch %again, ^fill, ^test
  block ^test:
    %last = index u8 %p, 496
    %tag = index u8 %last, 12
    store u8 7, %tag
    %callback = addr @visit
    %sum = call i64 @scan(%p, %callback)
    %value = load i64 %last
    %a = cmp eq i64 %sum, 31
    %b = cmp eq i64 %value, 31
    %dst = index u8 %p, 8
    store i64 17, %p
    call void @slide(%dst, %p)
    %end = index u8 %p, 16
    %word = load i64 %end
    %c = cmp eq i64 %word, 17
    %ab = binary and i64 %a, %b
    %wrapped = call i32 @wrap()
    %d = cmp eq i32 %wrapped, -1073741824
    %cd = binary and i64 %c, %d
    %ok = binary and i64 %ab, %cd
    %exit = select i32 %ok, 0, 1
    return i32 %exit
}
