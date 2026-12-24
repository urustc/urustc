# A loop copies the first number of each record. The step of %left sets the
# flags that tell whether it is zero, but the step of %at behind it sets them
# too. Do the step of %left last, and it needs no test.
function @copied(%first : ptr, %count : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %from = phi ptr [^entry: %first, ^loop: %from_next]
    %left = phi i64 [^entry: %count, ^loop: %left_next]
    %at = phi i64 [^entry: 0, ^loop: %at_next]
    %value = load i64 %from
    %place = index i64 %to, %at
    store i64 %value, %place
    %left_next = binary sub i64 %left, 1
    %from_next = index u8 %from, 24
    %at_next = binary add i64 %at, 1
    %more = cmp ne i64 %left_next, 0
    branch %more, ^loop, ^done
  block ^done:
    return i64 %at_next
}

# The new number is stored in the middle, so its step has to come first.
function @shown(%first : ptr, %count : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %from = phi ptr [^entry: %first, ^loop: %from_next]
    %left = phi i64 [^entry: %count, ^loop: %left_next]
    %at = phi i64 [^entry: 0, ^loop: %at_next]
    %value = load i64 %from
    %place = index i64 %to, %at
    store i64 %value, %place
    %left_next = binary sub i64 %left, 1
    store volatile i64 %left_next, %place
    %from_next = index u8 %from, 24
    %at_next = binary add i64 %at, 1
    %more = cmp ne i64 %left_next, 0
    branch %more, ^loop, ^done
  block ^done:
    return i64 %at_next
}

# From the least number the step passes to the greatest. The flags of the step
# then say something else than the sign of the result.
function @ordered(%first : ptr, %count : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %from = phi ptr [^entry: %first, ^loop: %from_next]
    %left = phi i64 [^entry: %count, ^loop: %left_next]
    %at = phi i64 [^entry: 0, ^loop: %at_next]
    %value = load i64 %from
    %place = index i64 %to, %at
    store i64 %value, %place
    %left_next = binary sub i64 %left, 1
    %from_next = index u8 %from, 24
    %at_next = binary add i64 %at, 1
    %more = cmp gt i64 %left_next, 0
    branch %more, ^loop, ^done
  block ^done:
    return i64 %at_next
}

global @records : obj<72x8> [binding=internal] = {
  i64 5
  zero 16
  i64 6
  zero 16
  i64 7
  zero 16
}

function @main() -> i32 [role=entry] {
  slot $out : obj<32x8>
  block ^entry:
    %out = addr $out
    %records = addr @records
    %third = index i64 %out, 2
    %fourth = index i64 %out, 3
    store i64 -1, %fourth
    %n1 = call i64 @copied(%records, 3, %out)
    %v1 = load i64 %third
    %w1 = load i64 %fourth
    %n2 = call i64 @shown(%records, 3, %out)
    %v2 = load i64 %third
    %u2 = load i64 %out
    %n3 = call i64 @ordered(%records, 3, %out)
    %n4 = call i64 @ordered(%records, -9223372036854775807, %out)
    %a1 = cmp eq i64 %n1, 3
    %a2 = cmp eq i64 %v1, 7
    %a3 = cmp eq i64 %w1, -1
    %a4 = cmp eq i64 %n2, 3
    %a5 = cmp eq i64 %v2, 0
    %a6 = cmp eq i64 %u2, 2
    %a7 = cmp eq i64 %n3, 3
    %a8 = cmp eq i64 %n4, 1
    %b1 = binary and i1 %a1, %a2
    %b2 = binary and i1 %a3, %a4
    %b3 = binary and i1 %a5, %a6
    %b4 = binary and i1 %a7, %a8
    %c1 = binary and i1 %b1, %b2
    %c2 = binary and i1 %b3, %b4
    %good = binary and i1 %c1, %c2
    branch %good, ^good, ^bad
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
