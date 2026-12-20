# A hit updates a counter before testing the next field. The counter may
# alias a later field, so a test must see all earlier increments.
function @tally(%row : ptr, %counter : ptr) -> void [no_inline=yes] {
  block ^entry:
    %f = load u32 %row
    %first = cmp eq u32 %f, 1
    branch %first, ^hit1, ^second
  block ^hit1:
    %a = load u32 %counter
    %x = binary add u32 %a, 1
    store u32 %x, %counter
    jump ^second
  block ^second:
    %p = index u32 %row, 1
    %s = load u32 %p
    %middle = cmp eq u32 %s, 1
    branch %middle, ^hit2, ^third
  block ^hit2:
    %b = load u32 %counter
    %y = binary add u32 %b, 1
    store u32 %y, %counter
    jump ^third
  block ^third:
    %q = index u32 %row, 2
    %t = load u32 %q
    %last = cmp eq u32 %t, 1
    branch %last, ^hit3, ^done
  block ^hit3:
    %c = load u32 %counter
    %z = binary add u32 %c, 1
    store u32 %z, %counter
    jump ^done
  block ^done:
    return void
}

function @main() -> i32 {
  slot $row : obj<12x4>
  slot $n : u32
  block ^entry:
    %base = addr $row
    %p = index u32 %base, 1
    %q = index u32 %base, 2
    %n = addr $n
    store u32 1, %base
    store u32 0, %p
    store u32 1, %q
    store u32 0, %n
    call void @tally(%base, %n)
    %a = load u32 %n
    call void @tally(%base, %p)
    %b = load u32 %p
    store u32 0, %base
    call void @tally(%base, %q)
    %c = load u32 %q
    %one = cmp eq u32 %a, 2
    %two = cmp eq u32 %b, 3
    %three = cmp eq u32 %c, 2
    %ab = binary and i64 %one, %two
    %ok = binary and i64 %ab, %three
    %result = select i32 %ok, 0, 1
    return i32 %result
}
