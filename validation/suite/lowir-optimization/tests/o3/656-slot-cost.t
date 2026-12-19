# Inlining exposes the local buffer to scalar replacement. A borrowed
# pointer gives no such evidence.
function @hash(%p : ptr, %seed : i64) -> i64 {
  block ^entry:
    %word0 = load i64 %p
    %xor0 = binary xor i64 %seed, %word0
    %mul0 = binary mul i64 %xor0, 131
    %hi0 = binary ushr i64 %mul0, 23
    %h0 = binary xor i64 %mul0, %hi0
    %ptr1 = index i64 %p, 1
    %word1 = load i64 %ptr1
    %xor1 = binary xor i64 %h0, %word1
    %mul1 = binary mul i64 %xor1, 131
    %hi1 = binary ushr i64 %mul1, 23
    %h1 = binary xor i64 %mul1, %hi1
    %ptr2 = index i64 %p, 2
    %word2 = load i64 %ptr2
    %xor2 = binary xor i64 %h1, %word2
    %mul2 = binary mul i64 %xor2, 131
    %hi2 = binary ushr i64 %mul2, 23
    %h2 = binary xor i64 %mul2, %hi2
    %ptr3 = index i64 %p, 3
    %word3 = load i64 %ptr3
    %xor3 = binary xor i64 %h2, %word3
    %mul3 = binary mul i64 %xor3, 131
    %hi3 = binary ushr i64 %mul3, 23
    %h3 = binary xor i64 %mul3, %hi3
    %ptr4 = index i64 %p, 4
    %word4 = load i64 %ptr4
    %xor4 = binary xor i64 %h3, %word4
    %mul4 = binary mul i64 %xor4, 131
    %hi4 = binary ushr i64 %mul4, 23
    %h4 = binary xor i64 %mul4, %hi4
    %ptr5 = index i64 %p, 5
    %word5 = load i64 %ptr5
    %xor5 = binary xor i64 %h4, %word5
    %mul5 = binary mul i64 %xor5, 131
    %hi5 = binary ushr i64 %mul5, 23
    %h5 = binary xor i64 %mul5, %hi5
    %ptr6 = index i64 %p, 6
    %word6 = load i64 %ptr6
    %xor6 = binary xor i64 %h5, %word6
    %mul6 = binary mul i64 %xor6, 131
    %hi6 = binary ushr i64 %mul6, 23
    %h6 = binary xor i64 %mul6, %hi6
    %ptr7 = index i64 %p, 7
    %word7 = load i64 %ptr7
    %xor7 = binary xor i64 %h6, %word7
    %mul7 = binary mul i64 %xor7, 131
    %hi7 = binary ushr i64 %mul7, 23
    %h7 = binary xor i64 %mul7, %hi7
    %ptr8 = index i64 %p, 8
    %word8 = load i64 %ptr8
    %xor8 = binary xor i64 %h7, %word8
    %mul8 = binary mul i64 %xor8, 131
    %hi8 = binary ushr i64 %mul8, 23
    %h8 = binary xor i64 %mul8, %hi8
    %ptr9 = index i64 %p, 9
    %word9 = load i64 %ptr9
    %xor9 = binary xor i64 %h8, %word9
    %mul9 = binary mul i64 %xor9, 131
    %hi9 = binary ushr i64 %mul9, 23
    %h9 = binary xor i64 %mul9, %hi9
    %ptr10 = index i64 %p, 10
    %word10 = load i64 %ptr10
    %xor10 = binary xor i64 %h9, %word10
    %mul10 = binary mul i64 %xor10, 131
    %hi10 = binary ushr i64 %mul10, 23
    %h10 = binary xor i64 %mul10, %hi10
    %ptr11 = index i64 %p, 11
    %word11 = load i64 %ptr11
    %xor11 = binary xor i64 %h10, %word11
    %mul11 = binary mul i64 %xor11, 131
    %hi11 = binary ushr i64 %mul11, 23
    %h11 = binary xor i64 %mul11, %hi11
    %ptr12 = index i64 %p, 12
    %word12 = load i64 %ptr12
    %xor12 = binary xor i64 %h11, %word12
    %mul12 = binary mul i64 %xor12, 131
    %hi12 = binary ushr i64 %mul12, 23
    %h12 = binary xor i64 %mul12, %hi12
    return i64 %h12
}

function @local(%a : i64, %b : i64, %seed : i64) -> i64 [no_inline=yes] {
  slot $buf : obj<104x8>
  block ^entry:
    %p = addr $buf
    store i64 %a, %p
    %ptr1 = index i64 %p, 1
    store i64 %b, %ptr1
    %ptr2 = index i64 %p, 2
    store i64 %a, %ptr2
    %ptr3 = index i64 %p, 3
    store i64 %b, %ptr3
    %ptr4 = index i64 %p, 4
    store i64 %a, %ptr4
    %ptr5 = index i64 %p, 5
    store i64 %b, %ptr5
    %ptr6 = index i64 %p, 6
    store i64 %a, %ptr6
    %ptr7 = index i64 %p, 7
    store i64 %b, %ptr7
    %ptr8 = index i64 %p, 8
    store i64 %a, %ptr8
    %ptr9 = index i64 %p, 9
    store i64 %b, %ptr9
    %ptr10 = index i64 %p, 10
    store i64 %a, %ptr10
    %ptr11 = index i64 %p, 11
    store i64 %b, %ptr11
    %ptr12 = index i64 %p, 12
    store i64 %a, %ptr12
    %r = call i64 @hash(%p, %seed)
    return i64 %r
}

function @borrowed(%p : ptr, %seed : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 @hash(%p, %seed)
    return i64 %r
}

function @main() -> i32 {
  block ^entry:
    %h = call i64 @local(5, 11, 7)
    %ok = cmp eq i64 %h, 5466821040694684852
    %status = select i32 %ok, 0, 1
    return i32 %status
}
