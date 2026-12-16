# Encode less as 1, equal as 0 and greater as 2. A greater pair
# already excludes equality and the opposite strict comparison.
function @order(%a : i16, %b : i16) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp lt i16 %a, %b
    %bit = convert trunc i1 i64 %less
    %lo = convert zext i32 i1 %bit
    branch %less, ^join, ^test
  block ^test:
    %same = cmp eq i16 %a, %b
    branch %same, ^join, ^check
  block ^check:
    %gt = cmp lt i16 %b, %a
    branch %gt, ^take, ^join
  block ^take:
    jump ^join
  block ^join:
    %high = phi i1 [^entry: 0, ^test: 0, ^check: 0, ^take: 1]
    %hi = convert zext i32 i1 %high
    %twice = binary mul i32 %hi, 2
    %code = binary add i32 %lo, %twice
    return i32 %code
}

# Signed less and unsigned greater can both hold. Retain both tests.
function @mixed(%a : i16, %b : i16) -> i1 [no_inline=yes] {
  block ^entry:
    %less = cmp lt i16 %a, %b
    branch %less, ^join, ^test
  block ^test:
    %greater = cmp ult i16 %b, %a
    %gt = select i1 %greater, 1, 0
    jump ^join
  block ^join:
    %out = phi i1 [^entry: 0, ^test: %gt]
    return i1 %out
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %lo = call i32 @order(-9, 7)
    %eq = call i32 @order(-1, -1)
    %hi = call i32 @order(9, -7)
    %x = call i1 @mixed(-1, 0)
    %y = call i1 @mixed(8, 0)
    %l = cmp eq i32 %lo, 1
    %e = cmp eq i32 %eq, 0
    %h = cmp eq i32 %hi, 2
    %no = cmp eq i1 %x, 0
    %a = binary and i1 %l, %e
    %b = binary and i1 %no, %y
    %c = binary and i1 %a, %b
    %ok = binary and i1 %c, %h
    %code = select i32 %ok, 0, 1
    return i32 %code
}
