# No caller or callee. Local simplification must still run.
function @isolated(%x : i32) -> i32 {
  block ^entry:
    %zero = binary xor i32 %x, %x
    %value = binary add i32 %x, %zero
    return i32 %value
}

# This leaf is used only as a function pointer.
function @bump(%x : i32) -> i32 [binding=internal, unwind=no] {
  block ^entry:
    %next = binary add i32 %x, 1
    return i32 %next
}

function @dispatch(%f : ptr, %v : i32) -> i32 {
  block ^entry:
    %value = call i32 %f(%v) as (%x : i32) -> i32 [unwind=no]
    return i32 %value
}

function @main() -> i32 {
  block ^entry:
    %target = addr @bump
    %answer = call i32 @dispatch(%target, 41)
    %status = binary xor i32 %answer, 42
    return i32 %status
}
