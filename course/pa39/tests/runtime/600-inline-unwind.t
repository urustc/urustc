declare function @assembly_thrower(%which : i32) -> i32
declare function @assembly_cleanup() -> void [unwind=no]

assembly @invoke_asm aarch64 readwrite 21 0 1 5 {
  operand ptr 0 -1 1 0 0 { alternative 8 0 -1 {} }
  operand i32 1 -1 1 0 0 { alternative 1 0 -1 { group (rax:0) } }
  operand i32 -1 2 2 0 0 { alternative 1 0 -1 { group (rax:0) } }
  operand ptr 3 -1 1 0 0 { alternative 1 0 -1 { group (rdx:0) } }
  operand ptr 4 -1 1 0 0 { alternative 1 0 -1 { group (r12:0) } }
  text "mov w8, #77\nstr w8, [x2]\ncmp w0, #2\nb.eq 1f\nstp x19, x20, [sp, #-32]!\nbl "
  use 0 1 0 0
  text "\nldp x19, x20, [sp], #32\nb 2f\n1:\nsub sp, sp, #16\nblr x12\nadd sp, sp, #16\n2:"
}

function @invoke_assembly(%which : i32, %out : ptr, %effect : ptr, %thrower : ptr) -> void {
  block ^entry:
    eh_cleanup ^cleanup
    asm @invoke_asm(@assembly_thrower, %which, %out, %effect, %thrower)
    eh_end
    return void
  block ^cleanup:
    call void @assembly_cleanup()
    resume
}
