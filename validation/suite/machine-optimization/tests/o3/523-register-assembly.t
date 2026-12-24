# Every operand of these assembly blocks is a value in a register. It goes
# straight to the register that its constraint names, and a result straight to
# its place, without a copy in the frame on the way.
assembly @multiply intel none 1 0 0 4 {
  operand i64 0 1 3 0 0 { alternative 1 1 -1 { group (rax:0) } }
  operand i64 2 3 3 0 0 { alternative 1 1 -1 { group (r8:0) } }
  text "imul rax, r8; lea r8, [rax + 1]"
}
assembly @exchange intel none 1 0 0 4 {
  operand i64 0 1 3 0 0 { alternative 1 1 -1 { group (rsi:0) } }
  operand i64 2 3 3 0 0 { alternative 1 1 -1 { group (rdi:0) } }
  text "not rsi; neg rdi"
}
function @product(%left : i64, %right : i64, %first : ptr, %second : ptr) -> void [no_inline=yes] {
  block ^entry:
    asm @multiply(%left, %first, %right, %second)
    return void
}
function @crossed(%left : i64, %right : i64, %first : ptr, %second : ptr) -> void [no_inline=yes] {
  block ^entry:
    asm @exchange(%left, %first, %right, %second)
    return void
}
function @main() -> i64 {
  slot $pair : obj<16x8>
  block ^entry:
    %first = addr $pair
    %second = index i64 %first, 1
    call void @product(6, 7, %first, %second)
    %a = load i64 %first
    %b = load i64 %second
    %start = binary sub i64 %a, 42
    %next = binary sub i64 %b, 43
    call void @crossed(100, 200, %first, %second)
    %c = load i64 %first
    %d = load i64 %second
    %left = binary add i64 %c, 101
    %right = binary add i64 %d, 200
    %one = binary or i64 %start, %next
    %two = binary or i64 %left, %right
    %all = binary or i64 %one, %two
    return i64 %all
}
