declare function @seed(%value : f80) -> f80

assembly @x87_scratch intel none 1 0 2 0 {
  clobber st
  clobber st1
  clobber st(2)
  clobber st(3)
  clobber st(4)
  clobber st(5)
  clobber st(6)
  clobber st(7)
  text "fld1\nfstp st(0)"
}

assembly @mmx_scratch intel none 1 0 2 0 {
  clobber mm0
  clobber mm7
  text "emms"
}

assembly @tile_discard intel none 1 0 0 0 {
  clobber tmm0
  clobber tmm7
  text "nop"
}

function @around_clobbers(%value : f80) -> f80 {
  block ^entry:
    %live = call f80 @seed(%value)
    asm @x87_scratch()
    asm @mmx_scratch()
    asm @tile_discard()
    %result = binary add f80 %live, 0.25L
    return f80 %result
}
