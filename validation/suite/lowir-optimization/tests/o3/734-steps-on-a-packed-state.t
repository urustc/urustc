# One function does eight kinds of steps on a state of two words, which it takes
# and returns packed in an integer. It is too large to go inline as a whole,
# but a call that names the kind needs one case only, and the packing around
# the step goes once both sides are in one body (@mix). A call with a kind that
# is not known stays a call (@any).

function @step(%kind : i64, %state : i64, %word : u32) -> i64 [binding=internal] {
  block ^entry:
    %a = convert trunc u32 i64 %state
    %high = binary ushr i64 %state, 32
    %b = convert trunc u32 i64 %high
    switch %kind, ^case7, 0:^case0, 1:^case1, 2:^case2, 3:^case3, 4:^case4, 5:^case5, 6:^case6

  block ^case0:
    %c0_0w = binary add u32 %a, %word
    %c0_0i = binary add u32 %c0_0w, 0
    %c0_0m = binary mul u32 %word, 3
    %c0_0x = binary xor u32 %b, %c0_0m
    %c0_0o = binary or u32 %c0_0x, 1
    %c0_0a = binary add u32 %b, %c0_0i
    %c0_0b = binary mul u32 %a, %c0_0o
    %c0_1w = binary add u32 %c0_0a, %word
    %c0_1i = binary add u32 %c0_1w, 1
    %c0_1m = binary mul u32 %word, 5
    %c0_1x = binary xor u32 %c0_0b, %c0_1m
    %c0_1o = binary or u32 %c0_1x, 1
    %c0_1a = binary add u32 %c0_0b, %c0_1i
    %c0_1b = binary mul u32 %c0_0a, %c0_1o
    %c0_2w = binary add u32 %c0_1a, %word
    %c0_2i = binary add u32 %c0_2w, 2
    %c0_2m = binary mul u32 %word, 7
    %c0_2x = binary xor u32 %c0_1b, %c0_2m
    %c0_2o = binary or u32 %c0_2x, 1
    %c0_2a = binary add u32 %c0_1b, %c0_2i
    %c0_2b = binary mul u32 %c0_1a, %c0_2o
    %c0_3w = binary add u32 %c0_2a, %word
    %c0_3i = binary add u32 %c0_3w, 3
    %c0_3m = binary mul u32 %word, 9
    %c0_3x = binary xor u32 %c0_2b, %c0_3m
    %c0_3o = binary or u32 %c0_3x, 1
    %c0_3a = binary add u32 %c0_2b, %c0_3i
    %c0_3b = binary mul u32 %c0_2a, %c0_3o
    %c0_4w = binary add u32 %c0_3a, %word
    %c0_4i = binary add u32 %c0_4w, 4
    %c0_4m = binary mul u32 %word, 11
    %c0_4x = binary xor u32 %c0_3b, %c0_4m
    %c0_4o = binary or u32 %c0_4x, 1
    %c0_4a = binary add u32 %c0_3b, %c0_4i
    %c0_4b = binary mul u32 %c0_3a, %c0_4o
    %c0_5w = binary add u32 %c0_4a, %word
    %c0_5i = binary add u32 %c0_5w, 5
    %c0_5m = binary mul u32 %word, 13
    %c0_5x = binary xor u32 %c0_4b, %c0_5m
    %c0_5o = binary or u32 %c0_5x, 1
    %c0_5a = binary add u32 %c0_4b, %c0_5i
    %c0_5b = binary mul u32 %c0_4a, %c0_5o
    jump ^done

  block ^case1:
    %c1_0w = binary add u32 %a, %word
    %c1_0i = binary add u32 %c1_0w, 0
    %c1_0m = binary mul u32 %word, 3
    %c1_0x = binary xor u32 %b, %c1_0m
    %c1_0o = binary or u32 %c1_0x, 1
    %c1_0a = binary xor u32 %b, %c1_0i
    %c1_0b = binary add u32 %a, %c1_0o
    %c1_1w = binary add u32 %c1_0a, %word
    %c1_1i = binary add u32 %c1_1w, 1
    %c1_1m = binary mul u32 %word, 5
    %c1_1x = binary xor u32 %c1_0b, %c1_1m
    %c1_1o = binary or u32 %c1_1x, 1
    %c1_1a = binary xor u32 %c1_0b, %c1_1i
    %c1_1b = binary add u32 %c1_0a, %c1_1o
    %c1_2w = binary add u32 %c1_1a, %word
    %c1_2i = binary add u32 %c1_2w, 2
    %c1_2m = binary mul u32 %word, 7
    %c1_2x = binary xor u32 %c1_1b, %c1_2m
    %c1_2o = binary or u32 %c1_2x, 1
    %c1_2a = binary xor u32 %c1_1b, %c1_2i
    %c1_2b = binary add u32 %c1_1a, %c1_2o
    %c1_3w = binary add u32 %c1_2a, %word
    %c1_3i = binary add u32 %c1_3w, 3
    %c1_3m = binary mul u32 %word, 9
    %c1_3x = binary xor u32 %c1_2b, %c1_3m
    %c1_3o = binary or u32 %c1_3x, 1
    %c1_3a = binary xor u32 %c1_2b, %c1_3i
    %c1_3b = binary add u32 %c1_2a, %c1_3o
    %c1_4w = binary add u32 %c1_3a, %word
    %c1_4i = binary add u32 %c1_4w, 4
    %c1_4m = binary mul u32 %word, 11
    %c1_4x = binary xor u32 %c1_3b, %c1_4m
    %c1_4o = binary or u32 %c1_4x, 1
    %c1_4a = binary xor u32 %c1_3b, %c1_4i
    %c1_4b = binary add u32 %c1_3a, %c1_4o
    %c1_5w = binary add u32 %c1_4a, %word
    %c1_5i = binary add u32 %c1_5w, 5
    %c1_5m = binary mul u32 %word, 13
    %c1_5x = binary xor u32 %c1_4b, %c1_5m
    %c1_5o = binary or u32 %c1_5x, 1
    %c1_5a = binary xor u32 %c1_4b, %c1_5i
    %c1_5b = binary add u32 %c1_4a, %c1_5o
    jump ^done

  block ^case2:
    %c2_0w = binary add u32 %a, %word
    %c2_0i = binary add u32 %c2_0w, 0
    %c2_0m = binary mul u32 %word, 3
    %c2_0x = binary xor u32 %b, %c2_0m
    %c2_0o = binary or u32 %c2_0x, 1
    %c2_0a = binary sub u32 %b, %c2_0i
    %c2_0b = binary xor u32 %a, %c2_0o
    %c2_1w = binary add u32 %c2_0a, %word
    %c2_1i = binary add u32 %c2_1w, 1
    %c2_1m = binary mul u32 %word, 5
    %c2_1x = binary xor u32 %c2_0b, %c2_1m
    %c2_1o = binary or u32 %c2_1x, 1
    %c2_1a = binary sub u32 %c2_0b, %c2_1i
    %c2_1b = binary xor u32 %c2_0a, %c2_1o
    %c2_2w = binary add u32 %c2_1a, %word
    %c2_2i = binary add u32 %c2_2w, 2
    %c2_2m = binary mul u32 %word, 7
    %c2_2x = binary xor u32 %c2_1b, %c2_2m
    %c2_2o = binary or u32 %c2_2x, 1
    %c2_2a = binary sub u32 %c2_1b, %c2_2i
    %c2_2b = binary xor u32 %c2_1a, %c2_2o
    %c2_3w = binary add u32 %c2_2a, %word
    %c2_3i = binary add u32 %c2_3w, 3
    %c2_3m = binary mul u32 %word, 9
    %c2_3x = binary xor u32 %c2_2b, %c2_3m
    %c2_3o = binary or u32 %c2_3x, 1
    %c2_3a = binary sub u32 %c2_2b, %c2_3i
    %c2_3b = binary xor u32 %c2_2a, %c2_3o
    %c2_4w = binary add u32 %c2_3a, %word
    %c2_4i = binary add u32 %c2_4w, 4
    %c2_4m = binary mul u32 %word, 11
    %c2_4x = binary xor u32 %c2_3b, %c2_4m
    %c2_4o = binary or u32 %c2_4x, 1
    %c2_4a = binary sub u32 %c2_3b, %c2_4i
    %c2_4b = binary xor u32 %c2_3a, %c2_4o
    %c2_5w = binary add u32 %c2_4a, %word
    %c2_5i = binary add u32 %c2_5w, 5
    %c2_5m = binary mul u32 %word, 13
    %c2_5x = binary xor u32 %c2_4b, %c2_5m
    %c2_5o = binary or u32 %c2_5x, 1
    %c2_5a = binary sub u32 %c2_4b, %c2_5i
    %c2_5b = binary xor u32 %c2_4a, %c2_5o
    jump ^done

  block ^case3:
    %c3_0w = binary add u32 %a, %word
    %c3_0i = binary add u32 %c3_0w, 0
    %c3_0m = binary mul u32 %word, 3
    %c3_0x = binary xor u32 %b, %c3_0m
    %c3_0o = binary or u32 %c3_0x, 1
    %c3_0a = binary mul u32 %b, %c3_0i
    %c3_0b = binary sub u32 %a, %c3_0o
    %c3_1w = binary add u32 %c3_0a, %word
    %c3_1i = binary add u32 %c3_1w, 1
    %c3_1m = binary mul u32 %word, 5
    %c3_1x = binary xor u32 %c3_0b, %c3_1m
    %c3_1o = binary or u32 %c3_1x, 1
    %c3_1a = binary mul u32 %c3_0b, %c3_1i
    %c3_1b = binary sub u32 %c3_0a, %c3_1o
    %c3_2w = binary add u32 %c3_1a, %word
    %c3_2i = binary add u32 %c3_2w, 2
    %c3_2m = binary mul u32 %word, 7
    %c3_2x = binary xor u32 %c3_1b, %c3_2m
    %c3_2o = binary or u32 %c3_2x, 1
    %c3_2a = binary mul u32 %c3_1b, %c3_2i
    %c3_2b = binary sub u32 %c3_1a, %c3_2o
    %c3_3w = binary add u32 %c3_2a, %word
    %c3_3i = binary add u32 %c3_3w, 3
    %c3_3m = binary mul u32 %word, 9
    %c3_3x = binary xor u32 %c3_2b, %c3_3m
    %c3_3o = binary or u32 %c3_3x, 1
    %c3_3a = binary mul u32 %c3_2b, %c3_3i
    %c3_3b = binary sub u32 %c3_2a, %c3_3o
    %c3_4w = binary add u32 %c3_3a, %word
    %c3_4i = binary add u32 %c3_4w, 4
    %c3_4m = binary mul u32 %word, 11
    %c3_4x = binary xor u32 %c3_3b, %c3_4m
    %c3_4o = binary or u32 %c3_4x, 1
    %c3_4a = binary mul u32 %c3_3b, %c3_4i
    %c3_4b = binary sub u32 %c3_3a, %c3_4o
    %c3_5w = binary add u32 %c3_4a, %word
    %c3_5i = binary add u32 %c3_5w, 5
    %c3_5m = binary mul u32 %word, 13
    %c3_5x = binary xor u32 %c3_4b, %c3_5m
    %c3_5o = binary or u32 %c3_5x, 1
    %c3_5a = binary mul u32 %c3_4b, %c3_5i
    %c3_5b = binary sub u32 %c3_4a, %c3_5o
    jump ^done

  block ^case4:
    %c4_0w = binary add u32 %a, %word
    %c4_0i = binary add u32 %c4_0w, 0
    %c4_0m = binary mul u32 %word, 3
    %c4_0x = binary xor u32 %b, %c4_0m
    %c4_0o = binary or u32 %c4_0x, 1
    %c4_0a = binary add u32 %b, %c4_0i
    %c4_0b = binary xor u32 %a, %c4_0o
    %c4_1w = binary add u32 %c4_0a, %word
    %c4_1i = binary add u32 %c4_1w, 1
    %c4_1m = binary mul u32 %word, 5
    %c4_1x = binary xor u32 %c4_0b, %c4_1m
    %c4_1o = binary or u32 %c4_1x, 1
    %c4_1a = binary add u32 %c4_0b, %c4_1i
    %c4_1b = binary xor u32 %c4_0a, %c4_1o
    %c4_2w = binary add u32 %c4_1a, %word
    %c4_2i = binary add u32 %c4_2w, 2
    %c4_2m = binary mul u32 %word, 7
    %c4_2x = binary xor u32 %c4_1b, %c4_2m
    %c4_2o = binary or u32 %c4_2x, 1
    %c4_2a = binary add u32 %c4_1b, %c4_2i
    %c4_2b = binary xor u32 %c4_1a, %c4_2o
    %c4_3w = binary add u32 %c4_2a, %word
    %c4_3i = binary add u32 %c4_3w, 3
    %c4_3m = binary mul u32 %word, 9
    %c4_3x = binary xor u32 %c4_2b, %c4_3m
    %c4_3o = binary or u32 %c4_3x, 1
    %c4_3a = binary add u32 %c4_2b, %c4_3i
    %c4_3b = binary xor u32 %c4_2a, %c4_3o
    %c4_4w = binary add u32 %c4_3a, %word
    %c4_4i = binary add u32 %c4_4w, 4
    %c4_4m = binary mul u32 %word, 11
    %c4_4x = binary xor u32 %c4_3b, %c4_4m
    %c4_4o = binary or u32 %c4_4x, 1
    %c4_4a = binary add u32 %c4_3b, %c4_4i
    %c4_4b = binary xor u32 %c4_3a, %c4_4o
    %c4_5w = binary add u32 %c4_4a, %word
    %c4_5i = binary add u32 %c4_5w, 5
    %c4_5m = binary mul u32 %word, 13
    %c4_5x = binary xor u32 %c4_4b, %c4_5m
    %c4_5o = binary or u32 %c4_5x, 1
    %c4_5a = binary add u32 %c4_4b, %c4_5i
    %c4_5b = binary xor u32 %c4_4a, %c4_5o
    jump ^done

  block ^case5:
    %c5_0w = binary add u32 %a, %word
    %c5_0i = binary add u32 %c5_0w, 0
    %c5_0m = binary mul u32 %word, 3
    %c5_0x = binary xor u32 %b, %c5_0m
    %c5_0o = binary or u32 %c5_0x, 1
    %c5_0a = binary sub u32 %b, %c5_0i
    %c5_0b = binary add u32 %a, %c5_0o
    %c5_1w = binary add u32 %c5_0a, %word
    %c5_1i = binary add u32 %c5_1w, 1
    %c5_1m = binary mul u32 %word, 5
    %c5_1x = binary xor u32 %c5_0b, %c5_1m
    %c5_1o = binary or u32 %c5_1x, 1
    %c5_1a = binary sub u32 %c5_0b, %c5_1i
    %c5_1b = binary add u32 %c5_0a, %c5_1o
    %c5_2w = binary add u32 %c5_1a, %word
    %c5_2i = binary add u32 %c5_2w, 2
    %c5_2m = binary mul u32 %word, 7
    %c5_2x = binary xor u32 %c5_1b, %c5_2m
    %c5_2o = binary or u32 %c5_2x, 1
    %c5_2a = binary sub u32 %c5_1b, %c5_2i
    %c5_2b = binary add u32 %c5_1a, %c5_2o
    %c5_3w = binary add u32 %c5_2a, %word
    %c5_3i = binary add u32 %c5_3w, 3
    %c5_3m = binary mul u32 %word, 9
    %c5_3x = binary xor u32 %c5_2b, %c5_3m
    %c5_3o = binary or u32 %c5_3x, 1
    %c5_3a = binary sub u32 %c5_2b, %c5_3i
    %c5_3b = binary add u32 %c5_2a, %c5_3o
    %c5_4w = binary add u32 %c5_3a, %word
    %c5_4i = binary add u32 %c5_4w, 4
    %c5_4m = binary mul u32 %word, 11
    %c5_4x = binary xor u32 %c5_3b, %c5_4m
    %c5_4o = binary or u32 %c5_4x, 1
    %c5_4a = binary sub u32 %c5_3b, %c5_4i
    %c5_4b = binary add u32 %c5_3a, %c5_4o
    %c5_5w = binary add u32 %c5_4a, %word
    %c5_5i = binary add u32 %c5_5w, 5
    %c5_5m = binary mul u32 %word, 13
    %c5_5x = binary xor u32 %c5_4b, %c5_5m
    %c5_5o = binary or u32 %c5_5x, 1
    %c5_5a = binary sub u32 %c5_4b, %c5_5i
    %c5_5b = binary add u32 %c5_4a, %c5_5o
    jump ^done

  block ^case6:
    %c6_0w = binary add u32 %a, %word
    %c6_0i = binary add u32 %c6_0w, 0
    %c6_0m = binary mul u32 %word, 3
    %c6_0x = binary xor u32 %b, %c6_0m
    %c6_0o = binary or u32 %c6_0x, 1
    %c6_0a = binary xor u32 %b, %c6_0i
    %c6_0b = binary mul u32 %a, %c6_0o
    %c6_1w = binary add u32 %c6_0a, %word
    %c6_1i = binary add u32 %c6_1w, 1
    %c6_1m = binary mul u32 %word, 5
    %c6_1x = binary xor u32 %c6_0b, %c6_1m
    %c6_1o = binary or u32 %c6_1x, 1
    %c6_1a = binary xor u32 %c6_0b, %c6_1i
    %c6_1b = binary mul u32 %c6_0a, %c6_1o
    %c6_2w = binary add u32 %c6_1a, %word
    %c6_2i = binary add u32 %c6_2w, 2
    %c6_2m = binary mul u32 %word, 7
    %c6_2x = binary xor u32 %c6_1b, %c6_2m
    %c6_2o = binary or u32 %c6_2x, 1
    %c6_2a = binary xor u32 %c6_1b, %c6_2i
    %c6_2b = binary mul u32 %c6_1a, %c6_2o
    %c6_3w = binary add u32 %c6_2a, %word
    %c6_3i = binary add u32 %c6_3w, 3
    %c6_3m = binary mul u32 %word, 9
    %c6_3x = binary xor u32 %c6_2b, %c6_3m
    %c6_3o = binary or u32 %c6_3x, 1
    %c6_3a = binary xor u32 %c6_2b, %c6_3i
    %c6_3b = binary mul u32 %c6_2a, %c6_3o
    %c6_4w = binary add u32 %c6_3a, %word
    %c6_4i = binary add u32 %c6_4w, 4
    %c6_4m = binary mul u32 %word, 11
    %c6_4x = binary xor u32 %c6_3b, %c6_4m
    %c6_4o = binary or u32 %c6_4x, 1
    %c6_4a = binary xor u32 %c6_3b, %c6_4i
    %c6_4b = binary mul u32 %c6_3a, %c6_4o
    %c6_5w = binary add u32 %c6_4a, %word
    %c6_5i = binary add u32 %c6_5w, 5
    %c6_5m = binary mul u32 %word, 13
    %c6_5x = binary xor u32 %c6_4b, %c6_5m
    %c6_5o = binary or u32 %c6_5x, 1
    %c6_5a = binary xor u32 %c6_4b, %c6_5i
    %c6_5b = binary mul u32 %c6_4a, %c6_5o
    jump ^done

  block ^case7:
    %c7_0w = binary add u32 %a, %word
    %c7_0i = binary add u32 %c7_0w, 0
    %c7_0m = binary mul u32 %word, 3
    %c7_0x = binary xor u32 %b, %c7_0m
    %c7_0o = binary or u32 %c7_0x, 1
    %c7_0a = binary mul u32 %b, %c7_0i
    %c7_0b = binary add u32 %a, %c7_0o
    %c7_1w = binary add u32 %c7_0a, %word
    %c7_1i = binary add u32 %c7_1w, 1
    %c7_1m = binary mul u32 %word, 5
    %c7_1x = binary xor u32 %c7_0b, %c7_1m
    %c7_1o = binary or u32 %c7_1x, 1
    %c7_1a = binary mul u32 %c7_0b, %c7_1i
    %c7_1b = binary add u32 %c7_0a, %c7_1o
    %c7_2w = binary add u32 %c7_1a, %word
    %c7_2i = binary add u32 %c7_2w, 2
    %c7_2m = binary mul u32 %word, 7
    %c7_2x = binary xor u32 %c7_1b, %c7_2m
    %c7_2o = binary or u32 %c7_2x, 1
    %c7_2a = binary mul u32 %c7_1b, %c7_2i
    %c7_2b = binary add u32 %c7_1a, %c7_2o
    %c7_3w = binary add u32 %c7_2a, %word
    %c7_3i = binary add u32 %c7_3w, 3
    %c7_3m = binary mul u32 %word, 9
    %c7_3x = binary xor u32 %c7_2b, %c7_3m
    %c7_3o = binary or u32 %c7_3x, 1
    %c7_3a = binary mul u32 %c7_2b, %c7_3i
    %c7_3b = binary add u32 %c7_2a, %c7_3o
    %c7_4w = binary add u32 %c7_3a, %word
    %c7_4i = binary add u32 %c7_4w, 4
    %c7_4m = binary mul u32 %word, 11
    %c7_4x = binary xor u32 %c7_3b, %c7_4m
    %c7_4o = binary or u32 %c7_4x, 1
    %c7_4a = binary mul u32 %c7_3b, %c7_4i
    %c7_4b = binary add u32 %c7_3a, %c7_4o
    %c7_5w = binary add u32 %c7_4a, %word
    %c7_5i = binary add u32 %c7_5w, 5
    %c7_5m = binary mul u32 %word, 13
    %c7_5x = binary xor u32 %c7_4b, %c7_5m
    %c7_5o = binary or u32 %c7_5x, 1
    %c7_5a = binary mul u32 %c7_4b, %c7_5i
    %c7_5b = binary add u32 %c7_4a, %c7_5o
    jump ^done

  block ^done:
    %ra = phi u32 [^case0: %c0_5a, ^case1: %c1_5a, ^case2: %c2_5a, ^case3: %c3_5a, ^case4: %c4_5a, ^case5: %c5_5a, ^case6: %c6_5a, ^case7: %c7_5a]
    %rb = phi u32 [^case0: %c0_5b, ^case1: %c1_5b, ^case2: %c2_5b, ^case3: %c3_5b, ^case4: %c4_5b, ^case5: %c5_5b, ^case6: %c6_5b, ^case7: %c7_5b]
    %la = convert zext i64 u32 %ra
    %lb = convert zext i64 u32 %rb
    %up = binary shl i64 %lb, 32
    %r = binary or i64 %la, %up
    return i64 %r
}

function @mix(%first : u32, %second : u32, %word : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %l0 = convert zext i64 u32 %first
    %h0 = convert zext i64 u32 %second
    %u0 = binary shl i64 %h0, 32
    %p0 = binary or i64 %l0, %u0
    %w0 = binary add u32 %word, 0
    %s0 = call i64 @step(0, %p0, %w0)
    %a1 = convert trunc u32 i64 %s0
    %t0 = binary ushr i64 %s0, 32
    %b1 = convert trunc u32 i64 %t0
    %l1 = convert zext i64 u32 %a1
    %h1 = convert zext i64 u32 %b1
    %u1 = binary shl i64 %h1, 32
    %p1 = binary or i64 %l1, %u1
    %w1 = binary add u32 %word, 1
    %s1 = call i64 @step(1, %p1, %w1)
    %a2 = convert trunc u32 i64 %s1
    %t1 = binary ushr i64 %s1, 32
    %b2 = convert trunc u32 i64 %t1
    %l2 = convert zext i64 u32 %a2
    %h2 = convert zext i64 u32 %b2
    %u2 = binary shl i64 %h2, 32
    %p2 = binary or i64 %l2, %u2
    %w2 = binary add u32 %word, 2
    %s2 = call i64 @step(2, %p2, %w2)
    %a3 = convert trunc u32 i64 %s2
    %t2 = binary ushr i64 %s2, 32
    %b3 = convert trunc u32 i64 %t2
    %l3 = convert zext i64 u32 %a3
    %h3 = convert zext i64 u32 %b3
    %u3 = binary shl i64 %h3, 32
    %p3 = binary or i64 %l3, %u3
    %w3 = binary add u32 %word, 3
    %s3 = call i64 @step(3, %p3, %w3)
    %a4 = convert trunc u32 i64 %s3
    %t3 = binary ushr i64 %s3, 32
    %b4 = convert trunc u32 i64 %t3
    %low = convert zext i64 u32 %a4
    %high = convert zext i64 u32 %b4
    %up = binary shl i64 %high, 32
    %r = binary or i64 %low, %up
    return i64 %r
}

function @any(%kind : i64, %state : i64, %word : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %once = call i64 @step(%kind, %state, %word)
    %twice = call i64 @step(%kind, %once, %word)
    %thrice = call i64 @step(%kind, %twice, %word)
    return i64 %thrice
}

function @main() -> i32 {
  block ^entry:
    %m = call i64 @mix(2309737967, 19088743, 1540483477)
    %good_m = cmp eq i64 %m, -8038082229562291528
    branch %good_m, ^other, ^bad

  block ^other:
    %n = call i64 @any(2, 81985529216486895, 1540483477)
    %good_n = cmp eq i64 %n, -467368036109169411
    branch %good_n, ^third, ^bad

  block ^third:
    %o = call i64 @any(5, 81985529216486895, 1540483477)
    %good_o = cmp eq i64 %o, 4499302044834872885
    branch %good_o, ^ok, ^bad

  block ^ok:
    return i32 0

  block ^bad:
    return i32 1
}
