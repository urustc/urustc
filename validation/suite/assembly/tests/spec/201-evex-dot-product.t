declare function @dot_bytes(%out : ptr, %lhs : ptr, %rhs : ptr, %lanes : u32) -> void
assembly @dot_body intel readwrite 1 0 0 0 {
 text "vmovdqu32 zmm31,[rdi]\nvmovdqu32 zmm16,[rsi]\nvmovdqu32 zmm17,[rdx]\nkmovw k3,ecx\nvpdpbusd zmm31{k3},zmm16,zmm17\nvmovdqu32 [rdi],zmm31\nvpdpbusd zmm31{k3}{z},zmm16,dword ptr [rdx+4]{1to16}\nvmovdqu32 [rdi+64],zmm31\nvzeroupper\nret"
}
assembly_function @dot_bytes {
 block ^entry:
  asm @dot_body()
  unreachable
}
