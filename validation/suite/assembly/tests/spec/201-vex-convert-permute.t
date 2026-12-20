declare function @permute(%ints : ptr, %floats : ptr, %pairs : ptr, %out : ptr) -> void
assembly @permute_body intel readwrite 1 0 0 0 {
 text "vcvtdq2ps ymm9,[rdi]\nvpermilps ymm10,ymm9,27\nvmovups [rsi],ymm10\nvpermilpd ymm11,[rdx],5\nvmovupd [rcx],ymm11\nvzeroupper\nret"
}
assembly_function @permute {
 block ^entry:
  asm @permute_body()
  unreachable
}

declare function @widen(%halves : ptr, %floats : ptr) -> void
assembly @widen_body intel readwrite 1 0 0 0 {
 text "vcvtph2ps ymm4,xmmword ptr [rdi]\nvmovups [rsi],ymm4\nvcvtph2ps xmm5,qword ptr [rdi+8]\nvmovups [rsi+32],xmm5\nvzeroupper\nret"
}
assembly_function @widen {
 block ^entry:
  asm @widen_body()
  unreachable
}
