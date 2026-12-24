declare function @memmove(%to : ptr, %from : ptr, %bytes : i64) -> ptr [unwind=no, linkage=c]

global @words : obj<1024x8> [binding=internal] = {
  zero 1024
}

# The object is copied out of a place, and into another one that is known
# only after a test. The two may overlap, so one memmove does the work.
function @direct(%base : ptr, %from : i64, %to : i64, %end : i64) -> i64 [no_inline=yes] {
  slot $object : obj<768x8>
  block ^entry:
    %source = index u8 %base, %from
    copyobj 768x8 %source, $object
    %last = binary add i64 %to, 768
    %fits = cmp ule i64 %last, %end
    branch %fits, ^write, ^outside
  block ^write:
    %place = index u8 %base, %to
    copyobj 768x8 $object, %place
    return i64 0
  block ^outside:
    return i64 1
}

# The slot is named by its address.
function @by_address(%base : ptr, %from : i64, %to : i64, %end : i64) -> i64 [no_inline=yes] {
  slot $object : obj<768x8>
  block ^entry:
    %source = index u8 %base, %from
    %slot = addr $object
    copyobj 768x8 %source, %slot
    %last = binary add i64 %to, 768
    %fits = cmp ule i64 %last, %end
    branch %fits, ^write, ^outside
  block ^write:
    %place = index u8 %base, %to
    copyobj 768x8 %slot, %place
    return i64 0
  block ^outside:
    return i64 1
}

# Two slots in a row.
function @two_slots(%base : ptr, %from : i64, %to : i64, %end : i64) -> i64 [no_inline=yes] {
  slot $object : obj<768x8>
  slot $second : obj<768x8>
  block ^entry:
    %source = index u8 %base, %from
    %slot = addr $object
    copyobj 768x8 %source, %slot
    %last = binary add i64 %to, 768
    %fits = cmp ule i64 %last, %end
    branch %fits, ^write, ^outside
  block ^write:
    %place = index u8 %base, %to
    copyobj 768x8 %slot, $second
    copyobj 768x8 $second, %place
    return i64 0
  block ^outside:
    return i64 1
}

# The source changes in between: the old contents are written.
function @changed(%base : ptr, %from : i64, %to : i64, %end : i64) -> i64 [no_inline=yes] {
  slot $object : obj<768x8>
  block ^entry:
    %source = index u8 %base, %from
    copyobj 768x8 %source, $object
    store volatile i64 77, %source
    %last = binary add i64 %to, 768
    %fits = cmp ule i64 %last, %end
    branch %fits, ^write, ^outside
  block ^write:
    %place = index u8 %base, %to
    copyobj 768x8 $object, %place
    return i64 0
  block ^outside:
    return i64 1
}

# The slot is read after the move, when the source may be overwritten.
function @read_after(%base : ptr, %from : i64, %to : i64, %end : i64) -> i64 [no_inline=yes] {
  slot $object : obj<768x8>
  block ^entry:
    %source = index u8 %base, %from
    %slot = addr $object
    copyobj 768x8 %source, %slot
    %last = binary add i64 %to, 768
    %fits = cmp ule i64 %last, %end
    branch %fits, ^write, ^outside
  block ^write:
    %place = index u8 %base, %to
    copyobj 768x8 %slot, %place
    %inside = index u8 %slot, %from
    %word = load i64 %inside
    return i64 %word
  block ^outside:
    return i64 1
}

# A small object is copied in place.
function @small(%base : ptr, %from : i64, %to : i64, %end : i64) -> i64 [no_inline=yes] {
  slot $object : obj<64x8>
  block ^entry:
    %source = index u8 %base, %from
    copyobj 64x8 %source, $object
    %last = binary add i64 %to, 64
    %fits = cmp ule i64 %last, %end
    branch %fits, ^write, ^outside
  block ^write:
    %place = index u8 %base, %to
    copyobj 64x8 $object, %place
    return i64 0
  block ^outside:
    return i64 1
}

function @sum(%base : ptr, %start : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi i64 [^entry: %start, ^loop: %more]
    %place = index i64 %base, %at
    %word = load i64 %place
    %scaled = binary mul i64 %sum, 31
    %more = binary add i64 %scaled, %word
    %next = binary add i64 %at, 1
    %again = cmp ult i64 %next, 128
    branch %again, ^loop, ^done
  block ^done:
    return i64 %more
}

function @fill(%base : ptr) -> void [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^loop: %next]
    %place = index i64 %base, %at
    %scaled = binary mul i64 %at, -7046029254386353131
    %word = binary add i64 %scaled, %at
    store i64 %word, %place
    %next = binary add i64 %at, 1
    %again = cmp ult i64 %next, 128
    branch %again, ^loop, ^done
  block ^done:
    return void
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %base = addr @words
    call void @fill(%base)
    %h0 = copy i64 0
    %r0 = call i64 @direct(%base, 0, 8, 1024)
    %s0 = binary mul i64 %h0, 31
    %a0 = binary add i64 %s0, %r0
    %h1 = call i64 @sum(%base, %a0)
    %r1 = call i64 @direct(%base, 200, 40, 1024)
    %s1 = binary mul i64 %h1, 31
    %a1 = binary add i64 %s1, %r1
    %h2 = call i64 @sum(%base, %a1)
    %r2 = call i64 @by_address(%base, 16, 0, 1024)
    %s2 = binary mul i64 %h2, 31
    %a2 = binary add i64 %s2, %r2
    %h3 = call i64 @sum(%base, %a2)
    %r3 = call i64 @by_address(%base, 8, 248, 1024)
    %s3 = binary mul i64 %h3, 31
    %a3 = binary add i64 %s3, %r3
    %h4 = call i64 @sum(%base, %a3)
    %r4 = call i64 @two_slots(%base, 0, 256, 1024)
    %s4 = binary mul i64 %h4, 31
    %a4 = binary add i64 %s4, %r4
    %h5 = call i64 @sum(%base, %a4)
    %r5 = call i64 @two_slots(%base, 256, 8, 1024)
    %s5 = binary mul i64 %h5, 31
    %a5 = binary add i64 %s5, %r5
    %h6 = call i64 @sum(%base, %a5)
    %r6 = call i64 @changed(%base, 0, 64, 1024)
    %s6 = binary mul i64 %h6, 31
    %a6 = binary add i64 %s6, %r6
    %h7 = call i64 @sum(%base, %a6)
    %r7 = call i64 @changed(%base, 128, 8, 1024)
    %s7 = binary mul i64 %h7, 31
    %a7 = binary add i64 %s7, %r7
    %h8 = call i64 @sum(%base, %a7)
    %r8 = call i64 @read_after(%base, 8, 16, 1024)
    %s8 = binary mul i64 %h8, 31
    %a8 = binary add i64 %s8, %r8
    %h9 = call i64 @sum(%base, %a8)
    %r9 = call i64 @small(%base, 8, 16, 1024)
    %s9 = binary mul i64 %h9, 31
    %a9 = binary add i64 %s9, %r9
    %h10 = call i64 @sum(%base, %a9)
    %r10 = call i64 @direct(%base, 0, 264, 1024)
    %s10 = binary mul i64 %h10, 31
    %a10 = binary add i64 %s10, %r10
    %h11 = call i64 @sum(%base, %a10)
    %r11 = call i64 @by_address(%base, 0, 264, 1024)
    %s11 = binary mul i64 %h11, 31
    %a11 = binary add i64 %s11, %r11
    %h12 = call i64 @sum(%base, %a11)
    %wrong = cmp ne i64 %h12, 5353523599714623142
    %code = convert zext i32 i1 %wrong
    return i32 %code
}
