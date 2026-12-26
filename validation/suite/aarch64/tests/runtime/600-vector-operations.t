function @psllw(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psllw %a, %b
    %r1 = vector psllw %r0, %b
    %r2 = vector psllw %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pslld(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pslld %a, %b
    %r1 = vector pslld %r0, %b
    %r2 = vector pslld %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @psllq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psllq %a, %b
    %r1 = vector psllq %r0, %b
    %r2 = vector psllq %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @psrlw(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psrlw %a, %b
    %r1 = vector psrlw %r0, %b
    %r2 = vector psrlw %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @psrld(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psrld %a, %b
    %r1 = vector psrld %r0, %b
    %r2 = vector psrld %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @psrlq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psrlq %a, %b
    %r1 = vector psrlq %r0, %b
    %r2 = vector psrlq %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @psraw(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psraw %a, %b
    %r1 = vector psraw %r0, %b
    %r2 = vector psraw %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @psrad(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psrad %a, %b
    %r1 = vector psrad %r0, %b
    %r2 = vector psrad %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @movss(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector movss %a, %b
    %r1 = vector movss %r0, %b
    %r2 = vector movss %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @movsd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector movsd %a, %b
    %r1 = vector movsd %r0, %b
    %r2 = vector movsd %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmuludq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmuludq %a, %b
    %r1 = vector pmuludq %r0, %b
    %r2 = vector pmuludq %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pshufb(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pshufb %a, %b
    %r1 = vector pshufb %r0, %b
    %r2 = vector pshufb %a, %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @cmpps(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector cmpps %a, %b, 0
    %r1 = vector cmpps %r0, %b, 1
    %r2 = vector cmpps %a, %r1, 2
    %r3 = vector cmpps %r2, %b, 3
    %r4 = vector cmpps %a, %r3, 4
    %r5 = vector cmpps %r4, %b, 5
    %r6 = vector cmpps %a, %r5, 6
    %r7 = vector cmpps %r6, %b, 7
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    %o4 = index i8 %o, 64
    store v128 %r4, %o4
    %o5 = index i8 %o, 80
    store v128 %r5, %o5
    %o6 = index i8 %o, 96
    store v128 %r6, %o6
    %o7 = index i8 %o, 112
    store v128 %r7, %o7
    return void
}
function @cmppd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector cmppd %a, %b, 0
    %r1 = vector cmppd %r0, %b, 1
    %r2 = vector cmppd %a, %r1, 2
    %r3 = vector cmppd %r2, %b, 3
    %r4 = vector cmppd %a, %r3, 4
    %r5 = vector cmppd %r4, %b, 5
    %r6 = vector cmppd %a, %r5, 6
    %r7 = vector cmppd %r6, %b, 7
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    %o4 = index i8 %o, 64
    store v128 %r4, %o4
    %o5 = index i8 %o, 80
    store v128 %r5, %o5
    %o6 = index i8 %o, 96
    store v128 %r6, %o6
    %o7 = index i8 %o, 112
    store v128 %r7, %o7
    return void
}
function @shufps(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector shufps %a, %b, 27
    %r1 = vector shufps %r0, %b, 136
    %r2 = vector shufps %a, %r1, 221
    %r3 = vector shufps %r2, %b, 68
    %r4 = vector shufps %a, %r3, 238
    %r5 = vector shufps %r4, %b, 228
    %r6 = vector shufps %a, %r5, 78
    %r7 = vector shufps %r6, %b, 57
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    %o4 = index i8 %o, 64
    store v128 %r4, %o4
    %o5 = index i8 %o, 80
    store v128 %r5, %o5
    %o6 = index i8 %o, 96
    store v128 %r6, %o6
    %o7 = index i8 %o, 112
    store v128 %r7, %o7
    return void
}
function @shufpd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector shufpd %a, %b, 0
    %r1 = vector shufpd %r0, %b, 1
    %r2 = vector shufpd %a, %r1, 2
    %r3 = vector shufpd %r2, %b, 3
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    return void
}
function @blendps(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector blendps %a, %b, 2
    %r1 = vector blendps %r0, %b, 9
    %r2 = vector blendps %a, %r1, 14
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @blendpd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector blendpd %a, %b, 1
    %r1 = vector blendpd %r0, %b, 2
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    return void
}
function @pblendw(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pblendw %a, %b, 1
    %r1 = vector pblendw %r0, %b, 15
    %r2 = vector pblendw %a, %r1, 60
    %r3 = vector pblendw %r2, %b, 170
    %r4 = vector pblendw %a, %r3, 254
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    %o4 = index i8 %o, 64
    store v128 %r4, %o4
    return void
}
function @palignr(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector palignr %a, %b, 0
    %r1 = vector palignr %r0, %b, 5
    %r2 = vector palignr %a, %r1, 16
    %r3 = vector palignr %r2, %b, 21
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    return void
}
function @pabsb(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pabsb %a
    %r1 = vector pabsb %b
    %r2 = vector pabsb %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pabsw(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pabsw %a
    %r1 = vector pabsw %b
    %r2 = vector pabsw %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pabsd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pabsd %a
    %r1 = vector pabsd %b
    %r2 = vector pabsd %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovsxbw(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovsxbw %a
    %r1 = vector pmovsxbw %b
    %r2 = vector pmovsxbw %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovsxbd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovsxbd %a
    %r1 = vector pmovsxbd %b
    %r2 = vector pmovsxbd %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovsxbq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovsxbq %a
    %r1 = vector pmovsxbq %b
    %r2 = vector pmovsxbq %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovsxwd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovsxwd %a
    %r1 = vector pmovsxwd %b
    %r2 = vector pmovsxwd %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovsxwq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovsxwq %a
    %r1 = vector pmovsxwq %b
    %r2 = vector pmovsxwq %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovsxdq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovsxdq %a
    %r1 = vector pmovsxdq %b
    %r2 = vector pmovsxdq %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovzxbw(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovzxbw %a
    %r1 = vector pmovzxbw %b
    %r2 = vector pmovzxbw %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovzxbd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovzxbd %a
    %r1 = vector pmovzxbd %b
    %r2 = vector pmovzxbd %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovzxbq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovzxbq %a
    %r1 = vector pmovzxbq %b
    %r2 = vector pmovzxbq %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovzxwd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovzxwd %a
    %r1 = vector pmovzxwd %b
    %r2 = vector pmovzxwd %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovzxwq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovzxwq %a
    %r1 = vector pmovzxwq %b
    %r2 = vector pmovzxwq %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pmovzxdq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pmovzxdq %a
    %r1 = vector pmovzxdq %b
    %r2 = vector pmovzxdq %r1
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @pslldq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector pslldq %a, 3
    %r1 = vector pslldq %b, 8
    %r2 = vector pslldq %r1, 16
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @psrldq(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector psrldq %a, 1
    %r1 = vector psrldq %b, 12
    %r2 = vector psrldq %r1, 16
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    return void
}
function @roundps(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector roundps %a, 0
    %r1 = vector roundps %b, 1
    %r2 = vector roundps %r1, 2
    %r3 = vector roundps %b, 3
    %r4 = vector roundps %r3, 4
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    %o4 = index i8 %o, 64
    store v128 %r4, %o4
    return void
}
function @roundpd(%o : ptr, %p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %b = load v128 %q
    %r0 = vector roundpd %a, 0
    %r1 = vector roundpd %b, 1
    %r2 = vector roundpd %r1, 2
    %r3 = vector roundpd %b, 3
    %r4 = vector roundpd %r3, 4
    store v128 %r0, %o
    %o1 = index i8 %o, 16
    store v128 %r1, %o1
    %o2 = index i8 %o, 32
    store v128 %r2, %o2
    %o3 = index i8 %o, 48
    store v128 %r3, %o3
    %o4 = index i8 %o, 64
    store v128 %r4, %o4
    return void
}
function @movmskps(%p : ptr) -> i32 [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector movmskps %a
    return i32 %r
}
function @movmskpd(%p : ptr) -> i32 [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector movmskpd %a
    return i32 %r
}
function @pmovmskb(%p : ptr) -> i32 [linkage=c, binding=strong] {
  block ^entry:
    %a = load v128 %p
    %r = vector pmovmskb %a
    return i32 %r
}
