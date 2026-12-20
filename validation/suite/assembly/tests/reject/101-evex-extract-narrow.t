declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vextractf64x4 xmm2,zmm3,1\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
