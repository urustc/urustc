global @escaped : ptr = 0

function @mutate(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    store i64 9, %p
    return i64 %old
}

function @capture(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    store ptr %p, @escaped
    return i64 %old
}

function @alias(%out : ptr, %p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %old = load i64 %p
    store i64 9, %out
    return i64 %old
}

function @recursive(%p : ptr, %n : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    branch %n, ^again, ^done
  block ^again:
    %m = binary sub i64 %n, 1
    %y = call i64 @recursive(%p, %m)
    %z = binary sub i64 %x, %y
    return i64 %z
  block ^done:
    return i64 %x
}

function @indirect(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    return i64 %x
}

function @volatile(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load volatile i64 %p
    return i64 %x
}

function @conditional(%p : ptr, %take : i1) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    branch %take, ^more, ^done
  block ^more:
    %q = index i8 %p, 16
    %y = load i64 %q
    return i64 %y
  block ^done:
    return i64 %x
}

function @invoke(%f : ptr, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 %f(%p) as (%arg : ptr) -> i64
    return i64 %r
}

function @check(%take : i1, %n : i64) -> i64 [no_inline=yes] {
  slot $a : obj<24x8>
  slot $b : obj<24x8>
  slot $c : obj<24x8>
  slot $d : obj<24x8>
  slot $e : obj<24x8>
  slot $f : obj<24x8>
  slot $g : obj<24x8>
  slot $h : obj<24x8>
  block ^entry:
    %a = addr $a
    store i64 1, %a
    %v1 = call i64 @mutate(%a)
    %b = addr $b
    store i64 2, %b
    %v2 = call i64 @capture(%b)
    %c = addr $c
    store i64 3, %c
    %v3 = call i64 @alias(%c, %c)
    %d = addr $d
    store i64 4, %d
    %v4 = call i64 @recursive(%d, %n)
    %e = addr $e
    store i64 5, %e
    %v5 = call i64 @indirect(%e)
    %f = addr $f
    store i64 6, %f
    %v6 = call i64 @volatile(%f)
    %g = addr $g
    zeroinit 24x8 %g
    store i64 7, %g
    %v7 = call i64 @conditional(%g, %take)
    %h = addr $h
    store i64 8, %h
    %fn = addr @indirect
    %v8 = call i64 @invoke(%fn, %h)
    %s1 = binary add i64 %v1, %v2
    %s2 = binary add i64 %v3, %v4
    %s3 = binary add i64 %v5, %v6
    %s4 = binary add i64 %v7, %v8
    %s5 = binary add i64 %s1, %s2
    %s6 = binary add i64 %s3, %s4
    %sum = binary add i64 %s5, %s6
    return i64 %sum
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %x = call i64 @check(0, 1)
    %ok = cmp eq i64 %x, 32
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
