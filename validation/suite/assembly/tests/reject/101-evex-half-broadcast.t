declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vaddph zmm1,zmm2,word ptr [rdi]{1to16}\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
