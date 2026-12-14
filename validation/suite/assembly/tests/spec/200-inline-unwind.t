declare function @assembly_thrower(%which : i32) -> i32
declare function @assembly_cleanup() -> void [unwind=no]

assembly @invoke_asm intel readwrite 21 0 1 4 {
  operand ptr 0 -1 1 0 0 { alternative 8 0 -1 {} }
  operand i32 1 -1 1 0 0 { alternative 1 0 -1 { group (edi:0) } }
  operand i32 -1 2 2 0 0 { alternative 1 0 -1 { group (eax:0) } }
  operand ptr 3 -1 1 0 0 { alternative 1 0 -1 { group (rdx:0) } }
  text "mov dword ptr [rdx], 77\nsub rsp, 32\ncall "
  use 0 1 0 0
  text "\nadd rsp, 32"
}

function @invoke_assembly(%which : i32, %out : ptr, %effect : ptr) -> void {
  block ^entry:
    eh_cleanup ^cleanup
    asm @invoke_asm(@assembly_thrower, %which, %out, %effect)
    eh_end
    return void
  block ^cleanup:
    call void @assembly_cleanup()
    resume
}
