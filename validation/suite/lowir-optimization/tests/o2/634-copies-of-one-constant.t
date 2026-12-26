# A slot that only ever holds copies of one read-only table can be read where
# the table is. `once`, `again`, `twice` and `sum` allow no copy. `either`,
# `stored`, `passed` and `written` are controls.
global @table : obj<64x4> [storage=readonly, binding=internal] = {
  i32 3
  i32 1
  i32 4
  i32 1
  i32 5
  i32 9
  i32 2
  i32 6
  zero 32
}

global @other : obj<64x4> [storage=readonly, binding=internal] = {
  i32 2
  i32 7
  i32 1
  i32 8
  zero 48
}

global @changing : obj<64x4> [binding=internal] = {
  i32 10
  zero 60
}

# The copy names the table through a temporary.
function @once(%at : i64) -> i32 [no_inline=yes] {
  slot $home : obj<64x4>
  block ^entry:
    %from = addr @table
    copyobj 64x4 %from, $home
    %home = addr $home
    %low = binary and i64 %at, 7
    %word = index inbounds i32 %home, %low
    %value = load i32 %word
    return i32 %value
}

# Two copies fill two slots, the way two uses of a constant do.
function @again(%at : i64, %next : i64) -> i32 [no_inline=yes] {
  slot $first : obj<64x4>
  slot $second : obj<64x4>
  block ^entry:
    %from = addr @table
    copyobj 64x4 %from, $first
    %first = addr $first
    %low = binary and i64 %at, 7
    %word = index inbounds i32 %first, %low
    %left = load i32 %word
    copyobj 64x4 %from, $second
    %second = addr $second
    %high = binary and i64 %next, 7
    %place = index inbounds i32 %second, %high
    %right = load i32 %place
    %both = binary mul i32 %left, %right
    return i32 %both
}

# The same slot is filled twice, each time through its address.
function @twice(%at : i64, %next : i64) -> i32 [no_inline=yes] {
  slot $home : obj<64x4>
  block ^entry:
    %home = addr $home
    copyobj 64x4 @table, %home
    %low = binary and i64 %at, 7
    %word = index inbounds i32 %home, %low
    %left = load i32 %word
    %more = cmp ne i64 %next, 0
    branch %more, ^refill, ^done
  block ^refill:
    copyobj 64x4 @table, %home
    jump ^done
  block ^done:
    %high = binary and i64 %next, 7
    %place = index inbounds i32 %home, %high
    %right = load i32 %place
    %both = binary sub i32 %left, %right
    return i32 %both
}

# The loop would copy the whole table in every pass.
function @sum(%count : i64) -> i32 [no_inline=yes] {
  slot $home : obj<64x4>
  slot $at : i64
  slot $total : i32
  block ^entry:
    store i64 0, $at
    store i32 0, $total
    jump ^test
  block ^test:
    %at = load i64 $at
    %more = cmp ult i64 %at, %count
    branch %more, ^body, ^done
  block ^body:
    %from = addr @table
    copyobj 64x4 %from, $home
    %home = addr $home
    %low = binary and i64 %at, 7
    %word = index inbounds i32 %home, %low
    %value = load i32 %word
    %total = load i32 $total
    %tripled = binary mul i32 %total, 3
    %sum = binary add i32 %tripled, %value
    store i32 %sum, $total
    %next = binary add i64 %at, 1
    store i64 %next, $at
    jump ^test
  block ^done:
    %result = load i32 $total
    return i32 %result
}

# Which table the slot holds depends on the path.
function @either(%at : i64, %which : i64) -> i32 [no_inline=yes] {
  slot $home : obj<64x4>
  block ^entry:
    %home = addr $home
    copyobj 64x4 @table, %home
    %change = cmp ne i64 %which, 0
    branch %change, ^refill, ^done
  block ^refill:
    copyobj 64x4 @other, %home
    jump ^done
  block ^done:
    %low = binary and i64 %at, 7
    %word = index inbounds i32 %home, %low
    %value = load i32 %word
    return i32 %value
}

# A store changes one word of the slot, and the next copy restores it.
function @stored(%at : i64, %word : i64) -> i32 [no_inline=yes] {
  slot $home : obj<64x4>
  block ^entry:
    %from = addr @table
    %home = addr $home
    copyobj 64x4 %from, %home
    %low = binary and i64 %word, 7
    %changed = index inbounds i32 %home, %low
    store i32 100, %changed
    %high = binary and i64 %at, 7
    %place = index inbounds i32 %home, %high
    %left = load i32 %place
    copyobj 64x4 %from, %home
    %right = load i32 %place
    %both = binary sub i32 %left, %right
    return i32 %both
}

function @change(%words : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %old = load i32 %words
    %new = binary add i32 %old, 1
    store i32 %new, %words
    return i32 %new
}

# The callee writes through the pointer it is given.
function @passed() -> i32 [no_inline=yes] {
  slot $home : obj<64x4>
  block ^entry:
    %from = addr @table
    %home = addr $home
    copyobj 64x4 %from, %home
    %changed = call i32 @change(%home)
    %kept = load i32 %home
    %both = binary mul i32 %changed, %kept
    return i32 %both
}

# This global changes after it was copied.
function @written(%at : i64) -> i32 [no_inline=yes] {
  slot $home : obj<64x4>
  block ^entry:
    %from = addr @changing
    %home = addr $home
    copyobj 64x4 %from, %home
    %changed = call i32 @change(%from)
    %low = binary and i64 %at, 7
    %word = index inbounds i32 %home, %low
    %value = load i32 %word
    %both = binary sub i32 %changed, %value
    return i32 %both
}

function @main() -> i32 {
  block ^entry:
    %a = call i32 @once(4)
    %a1 = cmp ne i32 %a, 5
    %b = call i32 @again(5, 7)
    %b1 = cmp ne i32 %b, 54
    %c = call i32 @twice(5, 2)
    %c1 = cmp ne i32 %c, 5
    %d = call i32 @twice(4, 0)
    %d1 = cmp ne i32 %d, 2
    %e = call i32 @sum(3)
    %e1 = cmp ne i32 %e, 34
    %f = call i32 @either(3, 0)
    %f1 = cmp ne i32 %f, 1
    %g = call i32 @either(3, 1)
    %g1 = cmp ne i32 %g, 8
    %h = call i32 @stored(2, 2)
    %h1 = cmp ne i32 %h, 96
    %i = call i32 @passed()
    %i1 = cmp ne i32 %i, 16
    %j = call i32 @written(0)
    %j1 = cmp ne i32 %j, 1
    %a2 = select i32 %a1, 1, 0
    %b2 = select i32 %b1, 2, %a2
    %c2 = select i32 %c1, 3, %b2
    %d2 = select i32 %d1, 4, %c2
    %e2 = select i32 %e1, 5, %d2
    %f2 = select i32 %f1, 6, %e2
    %g2 = select i32 %g1, 7, %f2
    %h2 = select i32 %h1, 8, %g2
    %i2 = select i32 %i1, 9, %h2
    %j2 = select i32 %j1, 10, %i2
    return i32 %j2
}
