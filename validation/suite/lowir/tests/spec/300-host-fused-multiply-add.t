function @lanes(%a : v128, %b : v128, %c : v128) -> v128 {
  block ^entry:
    %singles = vector fmaddps %a, %b, %c
    %doubles = vector fmaddpd %singles, %singles, 0
    return v128 %doubles
}

function @scalars(%a : f32, %b : f64) -> f64 {
  block ^entry:
    %single = fma f32 %a, %a, %a
    %wide = convert fpext f64 f32 %single
    %double = fma f64 %b, %wide, %b
    return f64 %double
}
