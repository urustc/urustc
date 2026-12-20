declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vcvtph2ps xmm1,xmmword ptr [rdi]\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
