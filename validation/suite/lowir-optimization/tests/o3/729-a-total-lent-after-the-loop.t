# A loop adds up what a list of indexes selects, and checks each index. Only
# after the loop does the address of the total go to another function. Memory
# forwarding can carry the total from round to round, and then the loop only
# stores it. One store before the address is taken is enough (@total), also if
# a cleanup of the loop reads the total: a phi has it (@total_or_note). Where
# each round lends the total, each round has to store it (@total_shown).

global @table : obj<32x8> [binding=internal] = {
  i64 10
  i64 200
  i64 3000
  i64 40000
}
global @indexes : obj<40x8> [binding=internal] = {
  i64 3
  i64 0
  i64 1
  i64 0
  i64 9
}

declare function @abort() -> void [return=noreturn, linkage=c, binding=strong, object=abort]

function @twice(%total : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %value = load i64 %total
    %sum = binary add i64 %value, %value
    return i64 %sum
}

function @total(%rows : ptr, %indexes : ptr, %count : i64) -> i64 [no_inline=yes] {
  slot $total : i64
  block ^entry:
    store i64 0, $total
    %empty = cmp eq i64 %count, 0
    branch %empty, ^exit, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^valid: %next]
    %at = index i64 %indexes, %i
    %index = load i64 %at
    eh_cleanup ^drop
    %valid = cmp ult i64 %index, 4
    branch %valid, ^valid, ^fail
  block ^fail:
    call void @abort()
    unreachable
  block ^valid:
    %row = index i64 %rows, %index
    %item = load i64 %row
    eh_end
    %old = load i64 $total
    %sum = binary add i64 %old, %item
    store i64 %sum, $total
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %count
    branch %more, ^loop, ^exit
  block ^exit:
    %lent = addr $total
    %twice = call i64 @twice(%lent)
    return i64 %twice
  block ^drop:
    resume
}

global @noted : i64 [binding=internal] = zero

function @total_or_note(%rows : ptr, %indexes : ptr, %count : i64) -> i64 [no_inline=yes] {
  slot $total : i64
  block ^entry:
    store i64 0, $total
    %empty = cmp eq i64 %count, 0
    branch %empty, ^exit, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^valid: %next]
    %at = index i64 %indexes, %i
    %index = load i64 %at
    eh_cleanup ^note
    %valid = cmp ult i64 %index, 4
    branch %valid, ^valid, ^fail
  block ^fail:
    call void @abort()
    unreachable
  block ^valid:
    %row = index i64 %rows, %index
    %item = load i64 %row
    eh_end
    %old = load i64 $total
    %sum = binary add i64 %old, %item
    store i64 %sum, $total
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %count
    branch %more, ^loop, ^exit
  block ^exit:
    %lent = addr $total
    %twice = call i64 @twice(%lent)
    return i64 %twice
  block ^note:
    %reached = load i64 $total
    store i64 %reached, @noted
    resume
}

function @total_shown(%rows : ptr, %count : i64) -> i64 [no_inline=yes] {
  slot $total : i64
  block ^entry:
    store i64 0, $total
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %shown = phi i64 [^entry: 0, ^loop: %all]
    %row = index i64 %rows, %i
    %item = load i64 %row
    %old = load i64 $total
    %sum = binary add i64 %old, %item
    store i64 %sum, $total
    %lent = addr $total
    %twice = call i64 @twice(%lent)
    %all = binary add i64 %shown, %twice
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %count
    branch %more, ^loop, ^exit
  block ^exit:
    return i64 %all
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %table = addr @table
    %indexes = addr @indexes
    %four = call i64 @total(%table, %indexes, 4)
    %none = call i64 @total(%table, %indexes, 0)
    %two = call i64 @total_or_note(%table, %indexes, 2)
    %shown = call i64 @total_shown(%table, 3)
    %a0 = cmp eq i64 %four, 80440
    %a1 = cmp eq i64 %none, 0
    %a2 = cmp eq i64 %two, 80020
    %b0 = binary and i1 %a0, %a1
    %a3 = cmp eq i64 %shown, 6860
    %b1 = binary and i1 %a2, %a3
    %good = binary and i1 %b0, %b1
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
