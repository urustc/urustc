assembly @_cppgm_asm.1 intel none 1 0 0 0 {
  text "pause"
}

function @read(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load u8 %p
    %q = index i8 %p, 24
    %b = load i64 %q
    %x = convert zext i64 u8 %a
    %sum = binary add i64 %x, %b
    return i64 %sum
}

function @run(%lo : u8, %hi : i64) -> i32 [no_inline=yes] {
  slot $s : obj<32x8>
  block ^entry:
    %base = addr $s
    store u8 %lo, %base
    %tail = index i8 %base, 24
    store i64 %hi, %tail
    %result = call i64 @read(%base)
    %ok = cmp eq i64 %result, 42
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %rc = call i32 @run(2, 40)
    return i32 %rc
}
