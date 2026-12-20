declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vcmpps zmm1,zmm2,zmm3,4\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
