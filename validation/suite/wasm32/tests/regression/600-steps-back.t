target wasm32 1

# An address has 32 bits and its arithmetic wraps, so a step of 4294967280
# bytes is a step of 16 bytes back. A frontend may write either number.

# The step is computed as `0 - 16` in u32. The copied bytes are those of $from.
function @computed(%x : i64) -> i64 {
  slot $from : obj<16x8>
  slot $to : obj<16x8>
  block ^entry:
    zeroinit 16x8 $to
    store i64 %x, $from
    %start = addr $from
    %end = index u8 %start, 16
    %back = binary sub u32 0, 16
    %last = index inbounds u8 %end, %back
    %target = addr $to
    copyobj 16x8 %last, %target
    %copied = load i64 $to
    return i64 %copied
}

# An access cannot hold the step in its own offset, which does not wrap.
function @previous(%next : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %at = index inbounds i32 %next, 1073741823
    %value = load i32 %at
    return i32 %value
}

# The slot that is written last is the one that is read.
function @popped(%x : i32) -> i32 {
  slot $stack : obj<12x4>
  block ^entry:
    %base = addr $stack
    %second = index i32 %base, 1
    %end = index i32 %base, 3
    store i32 %x, %base
    store i32 11, %second
    %top = index inbounds u8 %end, 4294967288
    store i32 %x, %top
    %read = load i32 %second
    %again = call i32 @previous(%second)
    %sum = binary add i32 %read, %again
    return i32 %sum
}
