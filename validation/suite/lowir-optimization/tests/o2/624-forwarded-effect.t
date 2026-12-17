# The second parameter is only forwarded. Its argument still has an effect.
global @calls : u32 = 0

function @relay(%x : u32, %tag : u32) -> u32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = call u32 @leaf(%x, %tag)
    %sum = binary add u32 %v, 2
    return u32 %sum
}

function @leaf(%x : u32, %unused : u32) -> u32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = binary mul u32 %x, 3
    return u32 %v
}

function @tick() -> u32 [no_inline=yes] {
  block ^entry:
    %old = load u32 @calls
    %next = binary add u32 %old, 1
    store u32 %next, @calls
    return u32 %next
}

function @repeat(%n : u32) -> u32 [binding=internal, no_inline=yes] {
  block ^entry:
    %tag = call u32 @tick()
    %v = call u32 @relay(%n, %tag)
    branch %n, ^more, ^done
  block ^more:
    %k = binary sub u32 %n, 1
    %w = call u32 @repeat(%k)
    %total = binary add u32 %w, %v
    return u32 %total
  block ^done:
    return u32 %v
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %v = call u32 @repeat(2)
    %n = load u32 @calls
    %a = cmp eq u32 %v, 15
    %b = cmp eq u32 %n, 3
    %ok = binary and i1 %a, %b
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
