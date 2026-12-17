# Select a word of the original record. Both private copies can go
# away. The write to the source happens after the last read.
function @pick(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $stage : obj<32x8>
  slot $saved : obj<32x8>
  block ^entry:
    %a = addr $stage
    copyobj 32x8 %p, %a
    %b = addr $saved
    copyobj 32x8 %a, %b
    %inside = cmp ult i64 %n, 4
    branch %inside, ^yes, ^no
  block ^yes:
    %at = index i64 %b, %n
    %word = load i64 %at
    store i64 77, %p
    return i64 %word
  block ^no:
    return i64 -1
}

# The last word is needed only on the longest path. Preserve the
# original value even when that path immediately overwrites it.
function @tail(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %at = index u8 %p, 24
    %x = load i64 %at
    branch %n, ^some, ^empty
  block ^empty:
    return i64 -1
  block ^some:
    %last = cmp eq i64 %n, 4
    branch %last, ^full, ^short
  block ^short:
    return i64 0
  block ^full:
    store volatile i64 99, %at
    return i64 %x
}

# A write on the backedge reaches the next iteration's read. That
# read must still see the old record.
function @repeat(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $old : obj<32x8>
  block ^entry:
    %b = addr $old
    copyobj 32x8 %p, %b
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^next: %inc]
    %at = index i64 %b, %i
    %word = load i64 %at
    %done = cmp eq i64 %i, %n
    branch %done, ^exit, ^next
  block ^next:
    %inc = binary add i64 %i, 1
    %q = index i64 %p, %inc
    store i64 88, %q
    jump ^loop
  block ^exit:
    return i64 %word
}

function @main() -> i32 [role=entry] {
  slot $data : obj<32x8>
  block ^entry:
    %p = addr $data
    %b = index i64 %p, 1
    %c = index i64 %p, 2
    %d = index i64 %p, 3
    store i64 10, %p
    store i64 20, %b
    store i64 30, %c
    store i64 40, %d
    %a0 = call i64 @pick(%p, 4)
    %a1 = call i64 @pick(%p, 0)
    %a2 = call i64 @pick(%p, 2)
    %a3 = call i64 @tail(%p, 0)
    %a4 = call i64 @tail(%p, 1)
    %a5 = call i64 @tail(%p, 4)
    %a6 = call i64 @repeat(%p, 2)
    %a7 = load i64 %c
    %a8 = load i64 %d
    %x0 = cmp eq i64 %a0, -1
    %x1 = cmp eq i64 %a1, 10
    %x2 = cmp eq i64 %a2, 30
    %x3 = cmp eq i64 %a3, -1
    %x4 = cmp eq i64 %a4, 0
    %x5 = cmp eq i64 %a5, 40
    %x6 = cmp eq i64 %a6, 30
    %x7 = cmp eq i64 %a7, 88
    %x8 = cmp eq i64 %a8, 99
    %r1 = binary and i64 %x0, %x1
    %r2 = binary and i64 %r1, %x2
    %r3 = binary and i64 %r2, %x3
    %r4 = binary and i64 %r3, %x4
    %r5 = binary and i64 %r4, %x5
    %r6 = binary and i64 %r5, %x6
    %r7 = binary and i64 %r6, %x7
    %ok = binary and i64 %r7, %x8
    branch %ok, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
