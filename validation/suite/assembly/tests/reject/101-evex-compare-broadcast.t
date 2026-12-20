declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vcmpps k3,ymm2,dword ptr [rdi]{1to16},1\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
