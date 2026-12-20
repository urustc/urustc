declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vcmpps k2{k3}{z},zmm2,zmm3,4\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
