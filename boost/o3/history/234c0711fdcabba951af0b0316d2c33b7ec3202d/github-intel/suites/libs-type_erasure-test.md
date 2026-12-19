# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.408668 | 1.817094 | 1.512382 | 0.002238 | 0.002380 | 0.002387 |
| test_increment.test | RUN | 0.404188 | 1.375130 | 1.298680 | 0.002032 | 0.002544 | 0.002199 |
| test_add.test | RUN | 0.499548 | 2.241478 | 1.934233 | 0.002268 | 0.002632 | 0.002296 |
| test_add_assign.test | RUN | 0.518767 | 2.373068 | 2.046623 | 0.002782 | 0.002419 | 0.002354 |
| test_callable.test | RUN | 0.873892 | 4.178904 | 4.522998 | 0.003268 | 0.003419 | 0.003522 |
| test_reference.test | RUN | 0.402064 | 1.659033 | 1.372121 | 0.002246 | 0.002574 | 0.002442 |
| test_construct.test | RUN | 1.891258 | 20.663732 | 13.717102 | 0.004362 | 0.004301 | 0.004311 |
| test_relaxed.test | RUN | 0.398671 | 1.171230 | 1.222881 | 0.002047 | 0.002502 | 0.002383 |
| test_assign.test | RUN | 4.808303 | 65.926142 | 49.576256 | 0.006326 | 0.004199 | 0.004682 |
| test_construct_ref.test | RUN | 0.507553 | 2.925346 | 1.971759 | 0.002729 | 0.002808 | 0.002625 |
| test_construct_cref.test | RUN | 0.576780 | 2.635506 | 2.565694 | 0.002898 | 0.003198 | 0.002981 |
| test_any_cast.test | RUN | 0.468088 | 2.816502 | 1.923326 | 0.002590 | 0.002691 | 0.002663 |
| test_binding_of.test | RUN | 0.370365 | 1.025538 | 1.142155 | 0.001959 | 0.002344 | 0.002232 |
| test_typeid_of.test | RUN | 0.414427 | 1.536357 | 1.337819 | 0.002252 | 0.002617 | 0.002493 |
| test_nested.test | RUN | 0.439985 | 1.542528 | 1.506665 | 0.002049 | 0.002554 | 0.002144 |
| test_less.test | RUN | 0.601787 | 3.004409 | 2.491964 | 0.002797 | 0.003184 | 0.002690 |
| test_equal.test | RUN | 0.527800 | 2.914489 | 2.065562 | 0.002366 | 0.003011 | 0.002703 |
| test_negate.test | RUN | 0.404269 | 1.120227 | 1.180588 | 0.002329 | 0.002298 | 0.002281 |
| test_dereference.test | RUN | 0.416045 | 1.495240 | 1.352138 | 0.002394 | 0.002866 | 0.002220 |
| test_subscript.test | RUN | 0.441521 | 1.640524 | 1.499634 | 0.002183 | 0.002684 | 0.002354 |
| test_forward_iterator.test | RUN | 0.544980 | 1.900831 | 1.655377 | 0.002498 | 0.002500 | 0.002467 |
| test_tuple.test | RUN | 0.448068 | 1.861792 | 1.565764 | 0.002157 | 0.002411 | 0.002311 |
| test_stream.test | RUN | 0.597869 | 3.176877 | 2.508540 | 0.002910 | 0.002982 | 0.003040 |
| test_deduced.test | RUN | 0.410147 | 1.107499 | 1.146729 | 0.002297 | 0.002512 | 0.002199 |
| test_same_type.test | RUN | 0.421346 | 1.512504 | 1.466464 | 0.002297 | 0.002466 | 0.002247 |
| test_member.test | RUN | 0.566267 | 2.996398 | 2.300205 | 0.003154 | 0.003136 | 0.003070 |
| test_null.test | RUN | 0.398686 | 1.408549 | 1.241562 | 0.002167 | 0.002497 | 0.002433 |
| test_free.test | RUN | 0.498745 | 2.520897 | 1.759271 | 0.002764 | 0.002628 | 0.002629 |
| test_is_empty.test | RUN | 0.374144 | 1.236230 | 1.171001 | 0.002124 | 0.002488 | 0.002250 |
| test_dynamic_any_cast.test | RUN | 0.707192 | 3.720493 | 3.500522 | 0.002970 | 0.003319 | 0.002983 |
| test_limits.test | RUN | 0.631997 | 2.537303 | 2.303667 | 0.002195 | 0.002528 | 0.002498 |
| test_param.test | COMPILE | 0.246476 | 0.687311 | 0.752630 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.245770 | 0.515175 | 0.681095 | — | — | — |
| test_sfinae.test | COMPILE | 0.246484 | 0.538285 | 0.686933 | — | — | — |
| test_interface_order.test | COMPILE | 0.238659 | 0.502573 | 0.650570 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.027946 | 0.050051 | 0.055073 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.228139 | 0.497668 | 0.606481 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.231706 | 0.498069 | 0.582707 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.231404 | 0.495467 | 0.602939 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.230990 | 0.506400 | 0.611008 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.225740 | 0.504459 | 0.573014 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.224691 | 0.489964 | 0.585718 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.232399 | 0.505073 | 0.574029 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.243316 | 0.515781 | 0.641102 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.227964 | 0.479810 | 0.592356 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.229899 | 0.492918 | 0.600538 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.232179 | 0.488386 | 0.605957 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.232473 | 0.482517 | 0.607891 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.231355 | 0.516099 | 0.598332 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.235010 | 0.534063 | 0.638699 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.234151 | 0.525506 | 0.632494 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.229462 | 0.502512 | 0.576166 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.229042 | 0.518770 | 0.637335 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.231567 | 0.508164 | 0.628315 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.235178 | 0.506242 | 0.611247 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.234270 | 0.509996 | 0.641275 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.232574 | 0.521140 | 0.636868 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.233114 | 0.514061 | 0.641757 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.199294 | 0.439500 | 0.636879 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.213545 | 0.438057 | 0.626770 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.969× | 0.974×, 0.964× | 1.003× |
| clang | 0.970× | 0.974×, 0.965× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 10 | 0.001406s | 0.001369s | 0.001366s | byte equality observed |
| test_add_assign.test | 10 | 0.001423s | 0.001378s | 0.001360s | byte equality observed |
| test_any_cast.test | 10 | 0.001496s | 0.001465s | 0.001481s | byte equality observed |
| test_assign.test | 5 | 0.004066s | 0.003406s | 0.004005s | byte equality observed |
| test_binding.test | 10 | 0.001275s | 0.001304s | 0.001258s | byte equality observed |
| test_binding_of.test | 10 | 0.001274s | 0.001226s | 0.001236s | byte equality observed |
| test_callable.test | 10 | 0.001796s | 0.001784s | 0.001739s | byte equality observed |
| test_construct.test | 8 | 0.002370s | 0.002238s | 0.002282s | byte equality observed |
| test_construct_cref.test | 10 | 0.001695s | 0.001673s | 0.001622s | byte equality observed |
| test_construct_ref.test | 10 | 0.001545s | 0.001530s | 0.001497s | byte equality observed |
| test_deduced.test | 10 | 0.001279s | 0.001251s | 0.001255s | byte equality observed |
| test_dereference.test | 10 | 0.001319s | 0.001274s | 0.001277s | byte equality observed |
| test_dynamic_any_cast.test | 10 | 0.001670s | 0.001651s | 0.001652s | byte equality observed |
| test_equal.test | 10 | 0.001491s | 0.001465s | 0.001434s | byte equality observed |
| test_forward_iterator.test | 10 | 0.001319s | 0.001301s | 0.001281s | byte equality observed |
| test_free.test | 10 | 0.001479s | 0.001463s | 0.001448s | byte equality observed |
| test_increment.test | 10 | 0.001292s | 0.001268s | 0.001262s | byte equality observed |
| test_is_empty.test | 10 | 0.001299s | 0.001245s | 0.001269s | byte equality observed |
| test_less.test | 10 | 0.001560s | 0.001521s | 0.001515s | byte equality observed |
| test_limits.test | 10 | 0.001379s | 0.001344s | 0.001352s | byte equality observed |
| test_member.test | 9 | 0.001724s | 0.001637s | 0.001669s | byte equality observed |
| test_negate.test | 10 | 0.001262s | 0.001243s | 0.001250s | byte equality observed |
| test_nested.test | 10 | 0.001292s | 0.001304s | 0.001268s | byte equality observed |
| test_null.test | 10 | 0.001290s | 0.001268s | 0.001287s | byte equality observed |
| test_reference.test | 10 | 0.001323s | 0.001302s | 0.001299s | byte equality observed |
| test_relaxed.test | 10 | 0.001279s | 0.001269s | 0.001255s | byte equality observed |
| test_same_type.test | 10 | 0.001315s | 0.001267s | 0.001288s | byte equality observed |
| test_stream.test | 10 | 0.001629s | 0.001585s | 0.001559s | byte equality observed |
| test_subscript.test | 10 | 0.001371s | 0.001302s | 0.001312s | byte equality observed |
| test_tuple.test | 10 | 0.001335s | 0.001259s | 0.001309s | byte equality observed |
| test_typeid_of.test | 10 | 0.001344s | 0.001294s | 0.001282s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
