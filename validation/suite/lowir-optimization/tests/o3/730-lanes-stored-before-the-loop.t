# The lanes of an array are stored before a loop, and the loop loads the array
# as a vector. By then the stores have reached the cache, and the load can be
# an operand of the instruction that uses it. Joining the lanes in the loop
# would only add work to each round (@shifted). Lanes stored in the same round
# as the load are joined there (@mixed).

# The sum of both lanes of each vector of @values, moved by %a and %b.
function @shifted(%values : ptr, %count : i64, %a : i64, %b : i64) -> i64 [no_inline=yes] {
  slot $moves : obj<16x16>

  block ^entry:
    %low = addr $moves
    %high = index i64 %low, 1
    store i64 %a, %low
    store i64 %b, %high
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %after]
    %total = phi i64 [^entry: 0, ^next: %sum]
    %at = index i64 %values, %i
    %both = load v128 %at
    %odd = binary and i64 %i, 2
    %skip = cmp ne i64 %odd, 0
    branch %skip, ^next, ^move

  block ^move:
    %moves = load v128 %low
    %moved = vector paddq %both, %moves
    call void @note(%i)
    jump ^next

  block ^next:
    %all = phi v128 [^loop: %both, ^move: %moved]
    %swapped = vector pshufd %all, 78
    %pair = vector paddq %all, %swapped
    %one = vector toi64 %pair
    %sum = binary add i64 %total, %one
    %after = binary add i64 %i, 2
    %more = cmp ult i64 %after, %count
    branch %more, ^loop, ^done

  block ^done:
    return i64 %sum
}

# The lanes change from round to round.
function @mixed(%values : ptr, %count : i64, %a : i64) -> i64 [no_inline=yes] {
  slot $moves : obj<16x16>

  block ^entry:
    %low = addr $moves
    %high = index i64 %low, 1
    store i64 %a, %low
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %after]
    %total = phi i64 [^entry: 0, ^loop: %sum]
    %at = index i64 %values, %i
    %both = load v128 %at
    store i64 %total, %high
    %moves = load v128 %low
    %moved = vector paddq %both, %moves
    %swapped = vector pshufd %moved, 78
    %pair = vector paddq %moved, %swapped
    %one = vector toi64 %pair
    %sum = binary add i64 %total, %one
    call void @note(%i)
    %after = binary add i64 %i, 2
    %more = cmp ult i64 %after, %count
    branch %more, ^loop, ^done

  block ^done:
    return i64 %sum
}

global @noted : i64 [binding=internal] = zero

function @note(%value : i64) -> void [no_inline=yes] {
  block ^entry:
    %before = load i64 @noted
    %after = binary add i64 %before, %value
    store i64 %after, @noted
    return void
}

global @values : obj<48x8> [binding=internal] = {
  i64 1
  i64 20
  i64 300
  i64 4000
  i64 50000
  i64 600000
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %values = addr @values
    %shifted = call i64 @shifted(%values, 6, 7, -2)
    %mixed = call i64 @mixed(%values, 6, 5)
    %a0 = cmp eq i64 %shifted, 654331
    %a1 = cmp eq i64 %mixed, 658719
    %good = binary and i1 %a0, %a1
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
