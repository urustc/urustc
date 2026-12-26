global @g : i128 = 0

function @update(%p : ptr, %keep : i64) -> i64 {
  slot $expected : i128

  block ^entry:
    %k1 = binary add i64 %keep, 1
    %k2 = binary add i64 %keep, 2
    %k3 = binary add i64 %keep, 3
    %k4 = binary add i64 %keep, 4
    %k5 = binary add i64 %keep, 5
    %k6 = binary add i64 %keep, 6
    %wide = convert sext i128 i64 %keep
    %shifted = binary shl i128 %wide, 64
    %full = binary add i128 %shifted, 18446744073709551615
    atomic_store i128 %full, %p, 3
    %sum = atomic_add_fetch i128 %p, 1, 5
    %carried = binary add i128 %shifted, 18446744073709551616
    %bad1 = cmp ne i128 %sum, %carried
    %old = atomic_exchange i128 %p, %full, 4
    %bad2 = cmp ne i128 %old, %carried
    store i128 %carried, $expected
    %swapped = atomic_compare_exchange i128 %p, $expected, 7, 5, 0
    %seen = load i128 $expected
    %bad3 = cmp ne i128 %seen, %full
    %again = atomic_compare_exchange i128 %p, $expected, 7, 5, 0
    %last = atomic_load i128 @g, 2
    %bad4 = cmp ne i128 %last, 7
    atomic_store i128 0, @g, 5
    %bad12 = binary or i1 %bad1, %bad2
    %bad34 = binary or i1 %bad3, %bad4
    %badall = binary or i1 %bad12, %bad34
    %missed = cmp eq i1 %again, 0
    %b5 = binary or i1 %swapped, %missed
    %failed = binary or i1 %badall, %b5
    branch %failed, ^wrong, ^right

  block ^wrong:
    return i64 0

  block ^right:
    %s1 = binary add i64 %k1, %k2
    %s2 = binary add i64 %k3, %k4
    %s3 = binary add i64 %k5, %k6
    %s4 = binary add i64 %s1, %s2
    %s5 = binary add i64 %s4, %s3
    return i64 %s5
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %address = addr @g
    %actual = call i64 @update(%address, 10)
    %wrong = cmp ne i64 %actual, 81
    %exit = convert trunc i32 i64 %wrong
    return i32 %exit
}
