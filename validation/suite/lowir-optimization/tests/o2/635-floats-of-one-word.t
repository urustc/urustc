# Two or three floats that travel together are often loaded as one word.
# - `difference` and `both_doubles` read each float by itself instead of
#   shifting it out of the word.
# - `moved` needs the word as a whole, `changed` as it was before a store,
#   `observed` is one volatile access.
function @difference(%p : ptr, %q : ptr) -> f32 [no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %b = load i64 %q
    %a_bits = convert trunc u32 i64 %a
    %a_low = copy f32 %a_bits
    %b_bits = convert trunc u32 i64 %b
    %b_low = copy f32 %b_bits
    %low = binary sub f32 %a_low, %b_low
    %a_shift = binary ushr i64 %a, 32
    %a_top = convert trunc u32 i64 %a_shift
    %a_high = copy f32 %a_top
    %b_shift = binary ushr i64 %b, 32
    %b_top = convert trunc u32 i64 %b_shift
    %b_high = copy f32 %b_top
    %high = binary sub f32 %a_high, %b_high
    %result = binary mul f32 %low, %high
    return f32 %result
}
function @both_doubles(%p : ptr) -> f64 [no_inline=yes] {
  block ^entry:
    %word = load i128 %p
    %low_bits = convert trunc i64 i128 %word
    %low = copy f64 %low_bits
    %shift = binary ushr i128 %word, 64
    %high_bits = convert trunc i64 i128 %shift
    %high = copy f64 %high_bits
    %result = binary sub f64 %high, %low
    return f64 %result
}
function @moved(%p : ptr, %to : ptr) -> f32 [no_inline=yes] {
  block ^entry:
    %word = load i64 %p
    store i64 %word, %to
    %low_bits = convert trunc u32 i64 %word
    %low = copy f32 %low_bits
    %shift = binary ushr i64 %word, 32
    %high_bits = convert trunc u32 i64 %shift
    %high = copy f32 %high_bits
    %result = binary sub f32 %low, %high
    return f32 %result
}
function @changed(%p : ptr) -> f32 [no_inline=yes] {
  block ^entry:
    %word = load i64 %p
    %low_bits = convert trunc u32 i64 %word
    %low = copy f32 %low_bits
    store i64 0, %p
    %shift = binary ushr i64 %word, 32
    %high_bits = convert trunc u32 i64 %shift
    %high = copy f32 %high_bits
    %result = binary sub f32 %low, %high
    return f32 %result
}
function @observed(%p : ptr) -> f32 [no_inline=yes] {
  block ^entry:
    %word = load volatile i64 %p
    %low_bits = convert trunc u32 i64 %word
    %low = copy f32 %low_bits
    %shift = binary ushr i64 %word, 32
    %high_bits = convert trunc u32 i64 %shift
    %high = copy f32 %high_bits
    %result = binary sub f32 %low, %high
    return f32 %result
}
function @main() -> i32 [role=entry] {
  slot $first : obj<16x16>
  slot $second : obj<16x16>
  block ^entry:
    %p = addr $first
    %q = addr $second
    # 6.5 and 2.0, then 1.5 and 4.0.
    store i64 0x4000000040d00000, %p
    store i64 0x408000003fc00000, %q
    %product = call f32 @difference(%p, %q)
    %a = cmp eq f32 %product, -10f
    %alone = call f32 @moved(%p, %q)
    %b = cmp eq f32 %alone, 4.5f
    %copied = load i64 %q
    %c = cmp eq i64 %copied, 0x4000000040d00000
    %seen = call f32 @observed(%p)
    %d = cmp eq f32 %seen, 4.5f
    %before = call f32 @changed(%p)
    %e = cmp eq f32 %before, 4.5f
    %after = load i64 %p
    %f = cmp eq i64 %after, 0
    # 1.25 and 3.0.
    store i128 0x40080000000000003ff4000000000000, %q
    %doubles = call f64 @both_doubles(%q)
    %g = cmp eq f64 %doubles, 1.75
    %ab = binary and i64 %a, %b
    %cd = binary and i64 %c, %d
    %ef = binary and i64 %e, %f
    %abcd = binary and i64 %ab, %cd
    %efg = binary and i64 %ef, %g
    %all = binary and i64 %abcd, %efg
    branch %all, ^passed, ^failed
  block ^passed:
    return i32 0
  block ^failed:
    return i32 1
}
