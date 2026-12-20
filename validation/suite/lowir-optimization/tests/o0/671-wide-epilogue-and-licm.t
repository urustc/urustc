global @vals : obj<40x16> [storage=readonly, binding=internal] = {
  u32 1
  u32 2
  u32 3
  u32 4
  u32 5
  u32 6
  u32 7
  u32 8
  u32 9
  u32 10
}

function @epilogue_no_revect(%p : ptr, %n : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %bytes = binary mul i64 %n, 4
    %empty = cmp eq i64 %bytes, 0
    branch %empty, ^done, ^guard
  block ^guard:
    %end = index u8 %p, %bytes
    %ok = cmp uge i64 %bytes, 32
    branch %ok, ^wide_pre, ^ep_pre
  block ^wide_pre:
    %limit = index i8 %end, -32
    %z = vector pzero
    jump ^wide_loop
  block ^wide_loop:
    %acc = phi v128 [^wide_pre: %z, ^wide_loop: %s1]
    %cur = phi ptr [^wide_pre: %p, ^wide_loop: %next]
    %v0 = load v128 %cur
    %s0 = vector paddd %acc, %v0
    %cur1 = index i8 %cur, 16
    %v1 = load v128 %cur1
    %s1 = vector paddd %s0, %v1
    %next = index i8 %cur, 32
    %more = cmp ule ptr %next, %limit
    branch %more, ^wide_loop, ^wide_exit
  block ^wide_exit:
    %sh0 = vector pshufd %s1, 78
    %h0 = vector paddd %s1, %sh0
    %sh1 = vector pshufd %h0, 177
    %h1 = vector paddd %h0, %sh1
    %red = vector toi32 %h1
    %red_u = copy u32 %red
    %rem = cmp ult ptr %next, %end
    branch %rem, ^ep_pre, ^done
  block ^ep_pre:
    %ep_sum0 = phi u32 [^guard: 0, ^wide_exit: %red_u]
    %ep_ptr0 = phi ptr [^guard: %p, ^wide_exit: %next]
    jump ^ep_body
  block ^ep_body:
    %ep_ptr = phi ptr [^ep_pre: %ep_ptr0, ^ep_body: %ep_next]
    %ep_sum = phi u32 [^ep_pre: %ep_sum0, ^ep_body: %ep_sum1]
    %el = load u32 %ep_ptr
    %ep_sum1 = binary add u32 %ep_sum, %el
    %ep_next = index u8 %ep_ptr, 4
    %at_end = cmp eq ptr %end, %ep_next
    branch %at_end, ^done, ^ep_body
  block ^done:
    %ans = phi u32 [^entry: 0, ^wide_exit: %red_u, ^ep_body: %ep_sum1]
    return u32 %ans
}

function @rare_extract_licm(%p : ptr, %n : i64, %tag : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %ok = cmp gt i64 %n, 0
    branch %ok, ^loop, ^miss
  block ^loop:
    %i = phi i64 [^entry: 0, ^cont: %i1]
    %q = index u32 %p, %i
    %v = load u32 %q
    %vw = convert zext i64 u32 %v
    %low = binary and i64 %tag, 255
    %hit = cmp eq i64 %vw, %low
    branch %hit, ^maybe_hit, ^cont
  block ^maybe_hit:
    %hi = binary ushr i64 %tag, 32
    %next_idx = binary add i64 %i, 1
    %q2 = index u32 %p, %next_idx
    %v2 = load u32 %q2
    %v2w = convert zext i64 u32 %v2
    %full = cmp eq i64 %v2w, %hi
    branch %full, ^found, ^cont
  block ^found:
    return i64 %i
  block ^cont:
    %i1 = binary add nowrap i64 %i, 1
    %more = cmp lt i64 %i1, %n
    branch %more, ^loop, ^miss
  block ^miss:
    return i64 -1
}

function @hot_extract_licm(%p : ptr, %n : i64, %tag : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %ok = cmp gt i64 %n, 0
    branch %ok, ^loop, ^done
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %i1]
    %sum = phi i64 [^entry: 0, ^loop: %sum1]
    %q = index u32 %p, %i
    %v = load u32 %q
    %vw = convert zext i64 u32 %v
    %hi = binary ushr i64 %tag, 32
    %x = binary xor i64 %vw, %hi
    %sum1 = binary add i64 %sum, %x
    %i1 = binary add nowrap i64 %i, 1
    %more = cmp lt i64 %i1, %n
    branch %more, ^loop, ^done
  block ^done:
    %ans = phi i64 [^entry: 0, ^loop: %sum1]
    return i64 %ans
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r0 = call u32 @epilogue_no_revect(@vals, 10)
    %r1 = call i64 @rare_extract_licm(@vals, 9, 34359738375)
    %r2 = call i64 @hot_extract_licm(@vals, 4, 8589934592)
    %e0 = cmp ne u32 %r0, 55
    %e1 = cmp ne i64 %r1, 6
    %e2 = cmp ne i64 %r2, 10
    %a0 = binary or i64 %e0, %e1
    %bad = binary or i64 %a0, %e2
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
