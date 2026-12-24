# Each round changes four numbers in two arrays. The loop over the four becomes
# two vector operations of each kind, and what a round stores in the arrays is
# what the next one loads. The arrays can stay in registers until the last
# round is over (@orbits). Where another function sees an array in each round,
# it has to be in memory (@shown).

function @orbits(%starts : ptr, %step : f64, %count : i64) -> f64 [no_inline=yes] {
  slot $starts : obj<32x16>
  slot $reals : obj<32x16>
  slot $others : obj<32x16>

  block ^entry:
    %s = addr $starts
    %r = addr $reals
    %o = addr $others
    jump ^first

  block ^first:
    %f = phi i64 [^entry: 0, ^first: %f_next]
    %from = index f64 %starts, %f
    %start = load typed f64 %from
    %twice = binary add f64 %start, %start
    %place = binary sub f64 %twice, 1.0
    %s_at = index f64 %s, %f
    store typed f64 %place, %s_at
    %r_at = index f64 %r, %f
    store typed f64 %place, %r_at
    %o_at = index f64 %o, %f
    store typed f64 %step, %o_at
    %f_next = binary add i64 %f, 1
    %f_more = cmp ult i64 %f_next, 4
    branch %f_more, ^first, ^rounds

  block ^rounds:
    %i = phi i64 [^first: 0, ^round_end: %i_next]
    jump ^lanes

  block ^lanes:
    %k = phi i64 [^rounds: 0, ^lanes: %k_next]
    %real_at = index f64 %r, %k
    %real = load typed f64 %real_at
    %other_at = index f64 %o, %k
    %other = load typed f64 %other_at
    %base_at = index f64 %s, %k
    %base = load typed f64 %base_at
    %real2 = binary mul f64 %real, %real
    %other2 = binary mul f64 %other, %other
    %apart = binary sub f64 %real2, %other2
    %next = binary add f64 %apart, %base
    %both = binary mul f64 %real, %other
    %double = binary add f64 %both, %both
    %turned = binary add f64 %double, %step
    store typed f64 %turned, %other_at
    store typed f64 %next, %real_at
    %k_next = binary add i64 %k, 1
    %k_more = cmp ult i64 %k_next, 4
    branch %k_more, ^lanes, ^round_end

  block ^round_end:
    %i_next = binary add i64 %i, 1
    %i_more = cmp ult i64 %i_next, %count
    branch %i_more, ^rounds, ^done

  block ^done:
    %a = load typed f64 %r
    %b_at = index f64 %o, 1
    %b = load typed f64 %b_at
    %c_at = index f64 %r, 2
    %c = load typed f64 %c_at
    %d_at = index f64 %o, 3
    %d = load typed f64 %d_at
    %ab = binary add f64 %a, %b
    %cd = binary sub f64 %c, %d
    %all = binary add f64 %ab, %cd
    return f64 %all
}

function @shown(%steps : ptr, %count : i64) -> f64 [no_inline=yes] {
  slot $sums : obj<32x16>

  block ^entry:
    %s = addr $sums
    zeroinit 32x8 %s
    jump ^rounds

  block ^rounds:
    %i = phi i64 [^entry: 0, ^round_end: %i_next]
    %total = phi f64 [^entry: 0.0, ^round_end: %total_next]
    jump ^lanes

  block ^lanes:
    %k = phi i64 [^rounds: 0, ^lanes: %k_next]
    %sum_at = index f64 %s, %k
    %sum = load typed f64 %sum_at
    %step_at = index f64 %steps, %k
    %step = load typed f64 %step_at
    %next = binary add f64 %sum, %step
    store typed f64 %next, %sum_at
    %k_next = binary add i64 %k, 1
    %k_more = cmp ult i64 %k_next, 4
    branch %k_more, ^lanes, ^round_end

  block ^round_end:
    %seen = call f64 @last(%s)
    %total_next = binary add f64 %total, %seen
    %i_next = binary add i64 %i, 1
    %i_more = cmp ult i64 %i_next, %count
    branch %i_more, ^rounds, ^done

  block ^done:
    return f64 %total_next
}

function @last(%sums : ptr) -> f64 [no_inline=yes] {
  block ^entry:
    %at = index f64 %sums, 3
    %last = load f64 %at
    return f64 %last
}

global @starts : obj<32x8> [binding=internal] = {
  f64 0.25
  f64 0.5
  f64 0.125
  f64 0.375
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %starts = addr @starts
    %one = call f64 @orbits(%starts, 0.25, 1)
    %three = call f64 @orbits(%starts, 0.25, 3)
    %shown = call f64 @shown(%starts, 3)
    %a0 = cmp eq f64 %one, -0.4375
    %a1 = cmp eq f64 %three, -0.7033538818359375
    %a2 = cmp eq f64 %shown, 2.25
    %b0 = binary and i1 %a0, %a1
    %good = binary and i1 %b0, %a2
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
