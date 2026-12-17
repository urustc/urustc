# Four incoming edges supply two different payloads to each arm.
# The low byte identifies the arm even if the high byte is unknown.
function @route(%mode : u32, %x : u8, %y : u8) -> u32 [no_inline=yes] {
  block ^entry:
    %a = cmp eq u32 %mode, 0
    branch %a, ^join, ^next
  block ^next:
    %b = cmp eq u32 %mode, 1
    branch %b, ^join, ^pack
  block ^pack:
    %xw = convert zext u16 u8 %x
    %good = binary shl u16 %xw, 8
    %c = cmp eq u32 %mode, 2
    branch %c, ^join, ^bad
  block ^bad:
    %yw = convert zext u16 u8 %y
    %hi = binary shl u16 %yw, 8
    %error = binary or u16 %hi, 1
    jump ^join
  block ^join:
    %word = phi u16 [^entry: 256, ^next: 1793, ^pack: %good, ^bad: %error]
    %tag = convert trunc u8 u16 %word
    %ok = cmp eq u8 %tag, 0
    branch %ok, ^yes, ^no
  block ^yes:
    %a1 = binary ushr u16 %word, 8
    %a2 = convert zext u32 u16 %a1
    %a3 = binary add u32 %a2, 1
    return u32 %a3
  block ^no:
    %b1 = binary ushr u16 %word, 8
    %b2 = convert zext u32 u16 %b1
    %b3 = binary add u32 %b2, 256
    return u32 %b3
}

# Both success values put their data above the outer tag.
function @outer(%x : u32, %y : u32, %err : u8) -> u32 [no_inline=yes] {
  block ^entry:
    branch %err, ^fail, ^test
  block ^fail:
    %w = convert zext i64 u8 %err
    %high = binary shl i64 %w, 8
    %failure = binary or i64 %high, 1
    jump ^join
  block ^test:
    %bit = binary and u32 %x, %y
    branch %bit, ^left, ^right
  block ^left:
    %sum = binary add u32 %x, %y
    %l = convert zext i64 u32 %sum
    %lv = binary shl i64 %l, 32
    jump ^success
  block ^right:
    %diff = binary sub u32 %x, %y
    %r = convert zext i64 u32 %diff
    %rv = binary shl i64 %r, 32
    jump ^success
  block ^success:
    %value = phi i64 [^left: %lv, ^right: %rv]
    jump ^join
  block ^join:
    %word = phi i64 [^success: %value, ^fail: %failure]
    %tag = convert trunc u8 i64 %word
    %ok = cmp eq u8 %tag, 0
    branch %ok, ^yes, ^no
  block ^yes:
    %z = binary ushr i64 %word, 32
    %out = convert trunc u32 i64 %z
    return u32 %out
  block ^no:
    %extra = binary ushr i64 %word, 8
    %code = convert trunc u32 i64 %extra
    %bad = binary add u32 %code, 256
    return u32 %bad
}

# The two arms return independently. Each uses its own payload.
function @separate(%x : u32, %y : u32) -> u32 [no_inline=yes] {
  block ^entry:
    branch %x, ^a, ^b
  block ^a:
    %left = binary add u32 %x, 1
    jump ^join
  block ^b:
    %right = binary sub u32 %y, 1
    jump ^join
  block ^join:
    %first = phi u32 [^a: %left, ^b: 0]
    %last = phi u32 [^a: 0, ^b: %right]
    %tag = phi u8 [^a: 1, ^b: 0]
    %yes = cmp eq u8 %tag, 1
    branch %yes, ^good, ^bad
  block ^good:
    %out = binary mul u32 %first, 3
    return u32 %out
  block ^bad:
    %err = binary xor u32 %last, 3
    return u32 %err
}

# A shift by seven leaves a payload bit in the tag. The original
# word is also read after the branches meet. Preserve both stores.
function @live(%x : u8, %mode : u32, %p : ptr) -> u16 [no_inline=yes] {
  block ^entry:
    branch %mode, ^pack, ^join
  block ^pack:
    %w = convert zext u16 u8 %x
    %v = binary shl u16 %w, 7
    jump ^join
  block ^join:
    %word = phi u16 [^entry: 1, ^pack: %v]
    %tag = convert trunc u8 u16 %word
    %ok = cmp eq u8 %tag, 0
    branch %ok, ^yes, ^no
  block ^yes:
    %a = binary add u16 %word, 5
    store volatile u16 %a, %p
    jump ^end
  block ^no:
    %b = binary add u16 %word, 7
    store volatile u16 %b, %p
    jump ^end
  block ^end:
    %saved = load volatile u16 %p
    %res = binary add u16 %saved, %word
    return u16 %res
}

function @main() -> i32 [role=entry] {
  slot $cell : obj<2x2>
  block ^entry:
    %p = addr $cell
    %a = call u32 @route(0, 31, 15)
    %b = call u32 @route(1, 31, 15)
    %c = call u32 @route(2, 255, 15)
    %d = call u32 @route(3, 31, 15)
    %e = call u32 @outer(7, 3, 0)
    %f = call u32 @outer(8, 3, 0)
    %g = call u32 @outer(8, 3, 255)
    %h = call u16 @live(2, 1, %p)
    %i = call u16 @live(3, 1, %p)
    %j = call u16 @live(3, 0, %p)
    %k = call u32 @separate(3, 4)
    %l = call u32 @separate(0, 8)
    %kk = cmp eq u32 %k, 12
    %ll = cmp eq u32 %l, 4
    %kl = binary and i64 %kk, %ll
    %aa = cmp eq u32 %a, 2
    %bb = cmp eq u32 %b, 263
    %cc = cmp eq u32 %c, 256
    %dd = cmp eq u32 %d, 271
    %ee = cmp eq u32 %e, 10
    %ff = cmp eq u32 %f, 5
    %gg = cmp eq u32 %g, 511
    %hh = cmp eq u16 %h, 517
    %ii = cmp eq u16 %i, 775
    %jj = cmp eq u16 %j, 9
    %ab = binary and i64 %aa, %bb
    %cd = binary and i64 %cc, %dd
    %ef = binary and i64 %ee, %ff
    %gh = binary and i64 %gg, %hh
    %ij = binary and i64 %ii, %jj
    %abcd = binary and i64 %ab, %cd
    %efgh = binary and i64 %ef, %gh
    %all = binary and i64 %abcd, %efgh
    %last = binary and i64 %ij, %kl
    %ok = binary and i64 %all, %last
    branch %ok, ^yes, ^no
  block ^yes:
    return i32 0
  block ^no:
    return i32 1
}
