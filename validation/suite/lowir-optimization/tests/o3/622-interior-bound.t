# Stop after three bytes, at a terminator, or when the input runs out.
global @bytes : obj<7x1> = {
  u8 129
  u8 130
  u8 3
  u8 255
  u8 129
  u8 16
  u8 0
}

function @scan(%p : ptr, %n : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i32 [^entry: 0, ^step: %next]
    %left = phi i32 [^entry: %n, ^step: %rest]
    %pos = phi ptr [^entry: %p, ^step: %after]
    %more = cmp ugt i32 %left, 0
    branch %more, ^read, ^short
  block ^read:
    %rest = binary sub i32 %left, 1
    %byte = load u8 %pos
    %limit = cmp eq i32 %i, 2
    branch %limit, ^last, ^check
  block ^check:
    %term = cmp ult u8 %byte, 128
    branch %term, ^done, ^step
  block ^step:
    %next = binary add i32 %i, 1
    %after = index u8 %pos, 1
    jump ^head
  block ^last:
    %bad = cmp ugt u8 %byte, 15
    branch %bad, ^invalid, ^done
  block ^done:
    %value = convert zext i32 u8 %byte
    jump ^end
  block ^invalid:
    jump ^error
  block ^short:
    jump ^error
  block ^error:
    %unused = phi i32 [^short: %left, ^invalid: %rest]
    %code = phi i32 [^short: 100, ^invalid: 200]
    jump ^end
  block ^end:
    %result = phi i32 [^done: %value, ^error: %code]
    %remaining = phi i32 [^done: %rest, ^error: %unused]
    %used = binary sub i32 %n, %remaining
    %total = binary add i32 %result, %used
    return i32 %total
}

# At i == 2 the check can be skipped. Its constant cannot bound this loop.
function @skip(%p : ptr, %n : i32) -> i32 [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i32 [^entry: 0, ^step: %next]
    %more = cmp ult i32 %i, %n
    branch %more, ^read, ^out
  block ^read:
    %at = index u8 %p, %i
    %b = load u8 %at
    %low = cmp ult u8 %b, 128
    branch %low, ^step, ^check
  block ^check:
    %limit = cmp eq i32 %i, 2
    branch %limit, ^out, ^step
  block ^step:
    %next = binary add i32 %i, 1
    jump ^head
  block ^out:
    return i32 %i
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %p = addr @bytes
    %q = index u8 %p, 2
    %a = call i32 @scan(%p, 4)
    %b = call i32 @scan(%p, 2)
    %c = call i32 @scan(%q, 2)
    %d = call i32 @scan(0, 0)
    %r = index u8 %p, 3
    %e = call i32 @scan(%r, 4)
    %f = call i32 @skip(%p, 5)
    %x = cmp eq i32 %a, 6
    %y = cmp eq i32 %b, 102
    %z = cmp eq i32 %c, 4
    %w = cmp eq i32 %d, 100
    %xy = binary and i1 %x, %y
    %zw = binary and i1 %z, %w
    %u = cmp eq i32 %e, 203
    %v = cmp eq i32 %f, 5
    %uv = binary and i1 %u, %v
    %both = binary and i1 %xy, %zw
    %ok = binary and i1 %both, %uv
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
