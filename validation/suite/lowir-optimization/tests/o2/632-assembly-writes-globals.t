# Assembly is the only writer of three globals, and it writes a fourth after
# a store. The fifth has no writer at all, so its load is the constant.
declare function @set_operand(%value : i64) -> void
declare function @set_stored(%value : i64) -> void
declare function @set_named(%value : i64) -> void
declare function @set_inside(%value : i64) -> void

global @operand : i64 [binding=internal] = zero
global @named : i64 [binding=internal, object=named_word, object_root=yes] = zero
global @inside : i64 [binding=internal] = zero
global @stored : i64 [binding=internal] = zero
global @untouched : i64 [binding=internal] = 23

assembly @operand_text intel none 1 0 0 2 {
  operand ptr 0 -1 1 0 0 { alternative 8 0 -1 {} }
  operand ptr 1 -1 1 0 0 { alternative 8 0 -1 {} }
  text ".text\n.globl set_operand\nset_operand:\nmov qword ptr [rip + "
  use 0 1 0 0
  text "], rdi\nret\n.globl set_stored\nset_stored:\nmov qword ptr [rip + "
  use 1 1 0 0
  text "], rdi\nret\n"
}
assembly_global @operand_text(@operand, @stored)

assembly @named_text intel none 1 0 0 0 {
  text ".text\n.globl set_named\nset_named:\nmov qword ptr [rip + named_word], rdi\nret\n"
}
assembly_global @named_text()

assembly @inside_text intel readwrite 1 0 0 1 {
  operand ptr 0 -1 1 0 0 { alternative 8 0 -1 {} }
  text "mov qword ptr [rip + "
  use 0 1 0 0
  text "], rdi\nret"
}
assembly_function @set_inside {
  block ^entry:
    asm @inside_text(@inside)
    unreachable
}

function @main() -> i32 [role=entry] {
  block ^entry:
    store i64 8, @stored
    call void @set_operand(1)
    call void @set_named(2)
    call void @set_inside(4)
    call void @set_stored(16)
    %a = load i64 @operand
    %b = load i64 @named
    %c = load i64 @inside
    %d = load i64 @untouched
    %ab = binary or i64 %a, %b
    %abc = binary or i64 %ab, %c
    %e = load i64 @stored
    %all = binary or i64 %abc, %e
    %same = cmp eq i64 %all, %d
    %rc = select i32 %same, 0, 1
    return i32 %rc
}
