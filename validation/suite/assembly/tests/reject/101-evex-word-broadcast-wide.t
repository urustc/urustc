declare function @bad() -> void
assembly @code intel readwrite 1 0 0 0 { text "vpbroadcastw zmm4,rax\nret" }
assembly_function @bad {
 block ^entry:
  asm @code()
  unreachable
}
