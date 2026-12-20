declare function @packed_compare(%values : ptr, %threshold : ptr, %upper : ptr, %lanes : u32) -> u32
assembly @compare_body intel readwrite 1 0 0 0 {
 text "vmovups zmm19,[rdi]\nkmovw k2,ecx\nvcmpps k1{k2},zmm19,dword ptr [rsi]{1to16},1\nvextractf64x4 [rdx],zmm19,1\nkmovw eax,k1\nvzeroupper\nret"
}
assembly_function @packed_compare {
 block ^entry:
  asm @compare_body()
  unreachable
}

declare function @packed_half(%out : ptr, %word : u32) -> void
assembly @half_body intel readwrite 1 0 0 0 {
 text "vpbroadcastw zmm21,esi\nvaddph zmm22,zmm21,zmm21\nvmulph zmm23,zmm22,zmm21\nvminph zmm24,zmm21,zmm22\nvmaxph zmm25,zmm23,zmm24\nvmovdqu32 [rdi],zmm25\nvzeroupper\nret"
}
assembly_function @packed_half {
 block ^entry:
  asm @half_body()
  unreachable
}
