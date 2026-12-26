target wasm32 1

# The upper and the lower half of a float are compared on their own, first with
# a branch between the tests and then without one. Together they are one test of
# all 64 bits. Its operand has to be those bits, and not the float.

function @branches(%x : f64) -> i32 {
  slot $bits : i64
  block ^entry:
    store f64 %x, $bits
    %word = load i64 $bits
    %shifted = binary ushr i64 %word, 32
    %high = convert trunc i32 i64 %shifted
    %low = convert trunc u32 i64 %word
    %first = cmp eq i32 %high, 1072693248
    branch %first, ^more, ^no
  block ^more:
    %second = cmp eq u32 %low, 0
    branch %second, ^yes, ^no
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}

function @together(%x : f64) -> i32 {
  slot $bits : i64
  block ^entry:
    store f64 %x, $bits
    %word = load i64 $bits
    %shifted = binary ushr i64 %word, 32
    %high = convert trunc i32 i64 %shifted
    %low = convert trunc u32 i64 %word
    %first = cmp eq i32 %high, 1072693248
    %second = cmp eq u32 %low, 0
    %both = binary and i64 %first, %second
    %answer = convert trunc i32 i64 %both
    return i32 %answer
}
