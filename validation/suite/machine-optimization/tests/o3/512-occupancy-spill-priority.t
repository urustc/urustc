function @tight_loop_over_outer_reads(
  %arr : ptr, %n : i64, %a0 : i64, %a1 : i64, %a2 : i64, %a3 : i64
) -> i64 [no_inline=yes] {
  block ^entry:
    %k0 = binary add i64 %a0, 11
    %k1 = binary add i64 %a1, 22
    %k2 = binary add i64 %a2, 33
    %k3 = binary add i64 %a3, 44
    %k4 = binary xor i64 %k0, %k1
    %k5 = binary xor i64 %k2, %k3
    %k6 = binary add i64 %k0, %k2
    %k7 = binary add i64 %k1, %k3
    %zero = cmp eq i64 %n, 0
    branch %zero, ^after, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %s0 = phi i64 [^entry: 1, ^loop: %ns0]
    %s1 = phi i64 [^entry: 2, ^loop: %ns1]
    %s2 = phi i64 [^entry: 3, ^loop: %ns2]
    %s3 = phi i64 [^entry: 4, ^loop: %ns3]
    %s4 = phi i64 [^entry: 5, ^loop: %ns4]
    %s5 = phi i64 [^entry: 6, ^loop: %ns5]
    %s6 = phi i64 [^entry: 7, ^loop: %ns6]
    %s7 = phi i64 [^entry: 8, ^loop: %ns7]
    %p = index i64 %arr, %i
    %v = load i64 %p
    %ns0 = binary add i64 %s0, %v
    %ns1 = binary xor i64 %s1, %ns0
    %ns2 = binary add i64 %s2, %ns1
    %ns3 = binary xor i64 %s3, %ns2
    %ns4 = binary add i64 %s4, %ns3
    %ns5 = binary xor i64 %s5, %ns4
    %ns6 = binary add i64 %s6, %ns5
    %ns7 = binary xor i64 %s7, %ns6
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %n
    branch %more, ^loop, ^after
  block ^after:
    %r0 = phi i64 [^entry: 1, ^loop: %ns0]
    %r1 = phi i64 [^entry: 2, ^loop: %ns1]
    %r2 = phi i64 [^entry: 3, ^loop: %ns2]
    %r3 = phi i64 [^entry: 4, ^loop: %ns3]
    %r4 = phi i64 [^entry: 5, ^loop: %ns4]
    %r5 = phi i64 [^entry: 6, ^loop: %ns5]
    %r6 = phi i64 [^entry: 7, ^loop: %ns6]
    %r7 = phi i64 [^entry: 8, ^loop: %ns7]
    %t0 = binary add i64 %r0, %r1
    %t1 = binary add i64 %r2, %r3
    %t2 = binary add i64 %r4, %r5
    %t3 = binary add i64 %r6, %r7
    %t4 = binary add i64 %t0, %t1
    %t5 = binary add i64 %t2, %t3
    %t6 = binary add i64 %t4, %t5
    %m0 = binary add i64 %k0, %k1
    %m1 = binary xor i64 %m0, %k0
    %m2 = binary add i64 %m1, %k0
    %m3 = binary xor i64 %m2, %k0
    %m4 = binary add i64 %m3, %k0
    %m5 = binary xor i64 %m4, %k0
    %m6 = binary add i64 %m5, %k0
    %m7 = binary xor i64 %m6, %k0
    %m8 = binary add i64 %m7, %k0
    %m9 = binary xor i64 %m8, %k0
    %m10 = binary add i64 %m9, %k0
    %m11 = binary xor i64 %m10, %k0
    %m12 = binary add i64 %m11, %k0
    %m13 = binary xor i64 %m12, %k0
    %m14 = binary add i64 %m13, %k0
    %m15 = binary xor i64 %m14, %k0
    %n0 = binary add i64 %m15, %k1
    %n1 = binary xor i64 %n0, %k1
    %n2 = binary add i64 %n1, %k1
    %n3 = binary xor i64 %n2, %k1
    %n4 = binary add i64 %n3, %k1
    %n5 = binary xor i64 %n4, %k1
    %n6 = binary add i64 %n5, %k1
    %n7 = binary xor i64 %n6, %k1
    %n8 = binary add i64 %n7, %k1
    %n9 = binary xor i64 %n8, %k1
    %n10 = binary add i64 %n9, %k1
    %n11 = binary xor i64 %n10, %k1
    %n12 = binary add i64 %n11, %k1
    %n13 = binary xor i64 %n12, %k1
    %n14 = binary add i64 %n13, %k1
    %n15 = binary xor i64 %n14, %k1
    %p0 = binary add i64 %n15, %k2
    %p1 = binary xor i64 %p0, %k2
    %p2 = binary add i64 %p1, %k2
    %p3 = binary xor i64 %p2, %k2
    %p4 = binary add i64 %p3, %k2
    %p5 = binary xor i64 %p4, %k2
    %p6 = binary add i64 %p5, %k2
    %p7 = binary xor i64 %p6, %k2
    %p8 = binary add i64 %p7, %k2
    %p9 = binary xor i64 %p8, %k2
    %p10 = binary add i64 %p9, %k2
    %p11 = binary xor i64 %p10, %k2
    %p12 = binary add i64 %p11, %k2
    %p13 = binary xor i64 %p12, %k2
    %p14 = binary add i64 %p13, %k2
    %p15 = binary xor i64 %p14, %k2
    %q0 = binary add i64 %p15, %k3
    %q1 = binary xor i64 %q0, %k3
    %q2 = binary add i64 %q1, %k3
    %q3 = binary xor i64 %q2, %k3
    %q4 = binary add i64 %q3, %k3
    %q5 = binary xor i64 %q4, %k3
    %q6 = binary add i64 %q5, %k3
    %q7 = binary xor i64 %q6, %k3
    %q8 = binary add i64 %q7, %k3
    %q9 = binary xor i64 %q8, %k3
    %q10 = binary add i64 %q9, %k3
    %q11 = binary xor i64 %q10, %k3
    %q12 = binary add i64 %q11, %k3
    %q13 = binary xor i64 %q12, %k3
    %q14 = binary add i64 %q13, %k3
    %q15 = binary xor i64 %q14, %k3
    %u0 = binary add i64 %q15, %k4
    %u1 = binary add i64 %u0, %k5
    %u2 = binary add i64 %u1, %k6
    %u3 = binary add i64 %u2, %k7
    %ans = binary add i64 %t6, %u3
    return i64 %ans
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<32x8>
  block ^entry:
    %b = addr $buf
    store i64 5, %b
    %b8 = index i8 %b, 8
    store i64 7, %b8
    %b16 = index i8 %b, 16
    store i64 11, %b16
    %b24 = index i8 %b, 24
    store i64 13, %b24
    %res = call i64 @tight_loop_over_outer_reads(%b, 4, 1, 2, 3, 4)
    %zero = call i64 @tight_loop_over_outer_reads(%b, 0, 1, 2, 3, 4)
    %diff = binary sub i64 %res, %zero
    %bad = cmp ne i64 %diff, 1498
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
