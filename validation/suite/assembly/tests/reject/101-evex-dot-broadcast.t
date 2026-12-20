declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vpdpbusd ymm1,ymm2,dword ptr [rdi]{1to16}\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
