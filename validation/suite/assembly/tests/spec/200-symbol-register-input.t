global @bytes : obj<8x8> [linkage=c, binding=strong] = {
  i64 11
}
global @sum : i64 [linkage=c, binding=strong] = 0
assembly @load intel read 1 0 1 2 {
  operand i64 -1 0 2 0 0 { alternative 1 0 -1 { group (rax:0) } }
  operand ptr 1 -1 1 0 0 { alternative 1 0 -1 { group (rsi:0) } }
  text "mov rax, qword ptr [rsi]"
}
assembly @increase intel read 1 0 1 3 {
  operand i64 -1 0 2 0 0 { alternative 1 0 -1 { group (rax:0) } }
  operand ptr 1 -1 1 0 0 { alternative 1 0 -1 { group (rsi:0) } }
  operand i64 2 -1 1 0 0 { alternative 1 0 -1 { group (rcx:0) } }
  text "mov rax, qword ptr [rsi]; add rax, rcx"
}
assembly @jump intel readwrite 1 0 1 2 {
  operand i64 -1 0 2 0 0 { alternative 1 0 -1 { group (rax:0) } }
  operand ptr 1 -1 1 0 0 { alternative 1 0 -1 { group (rdi:0) } }
  text "call rdi"
}
function @first() -> i64 [linkage=c, binding=strong] {
  slot $value : i64
  block ^entry:
    %out = addr $value
    asm @load(%out, @bytes)
    %result = load i64 $value
    return i64 %result
}
function @add(%more : i64) -> void [linkage=c, binding=strong] {
  block ^entry:
    asm @increase(@sum, @bytes, %more)
    return void
}
function @seven() -> i64 [binding=internal] {
  block ^entry:
    return i64 7
}
function @called() -> i64 [linkage=c, binding=strong] {
  slot $value : i64
  block ^entry:
    %out = addr $value
    asm @jump(%out, @seven)
    %result = load i64 $value
    return i64 %result
}
