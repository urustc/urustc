# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.715771 | 2.970443 | 2.823287 | 0.003948 | 0.004529 | 0.004096 |
| test_increment.test | RUN | 0.684170 | 2.129555 | 2.387853 | 0.004037 | 0.004281 | 0.003293 |
| test_add.test | RUN | 0.911484 | 3.341429 | 3.591133 | 0.004411 | 0.004756 | 0.004052 |
| test_add_assign.test | RUN | 0.905109 | 3.592531 | 3.734019 | 0.004796 | 0.004527 | 0.004666 |
| test_callable.test | RUN | 1.433256 | 6.256944 | 7.805520 | 0.007302 | 0.008173 | 0.008573 |
| test_reference.test | RUN | 0.738704 | 2.589374 | 2.631689 | 0.004357 | 0.004650 | 0.004519 |
| test_construct.test | RUN | 2.989324 | 29.806870 | 21.934333 | 0.012977 | 0.009936 | 0.009235 |
| test_relaxed.test | RUN | 0.693956 | 1.830743 | 2.311210 | 0.003919 | 0.003776 | 0.003945 |
| test_assign.test | RUN | 7.674007 | 90.805737 | 70.296223 | 0.015869 | 0.008974 | 0.009245 |
| test_construct_ref.test | RUN | 0.878404 | 4.578633 | 3.725664 | 0.006217 | 0.006242 | 0.006060 |
| test_construct_cref.test | RUN | 1.002957 | 4.086558 | 4.560794 | 0.006456 | 0.006730 | 0.006625 |
| test_any_cast.test | RUN | 0.842812 | 4.217319 | 3.434754 | 0.005843 | 0.004848 | 0.005831 |
| test_binding_of.test | RUN | 0.685038 | 1.646762 | 2.155637 | 0.003987 | 0.003776 | 0.003538 |
| test_typeid_of.test | RUN | 0.713698 | 2.414388 | 2.484391 | 0.003914 | 0.004253 | 0.004089 |
| test_nested.test | RUN | 0.803135 | 2.203031 | 2.842473 | 0.003924 | 0.004270 | 0.004004 |
| test_less.test | RUN | 0.999393 | 4.464041 | 4.253571 | 0.006191 | 0.005858 | 0.006194 |
| test_equal.test | RUN | 0.946521 | 4.303087 | 3.763437 | 0.005555 | 0.005831 | 0.005338 |
| test_negate.test | RUN | 0.666835 | 1.725383 | 2.339202 | 0.003522 | 0.003561 | 0.003546 |
| test_dereference.test | RUN | 0.733312 | 2.177904 | 2.534987 | 0.004272 | 0.004050 | 0.004121 |
| test_subscript.test | RUN | 0.766952 | 2.468579 | 2.365172 | 0.004483 | 0.004737 | 0.004212 |
| test_forward_iterator.test | RUN | 0.901668 | 2.865105 | 3.260404 | 0.004308 | 0.004300 | 0.004458 |
| test_tuple.test | RUN | 0.777142 | 2.832555 | 2.944757 | 0.004188 | 0.004120 | 0.003946 |
| test_stream.test | RUN | 0.981455 | 4.313090 | 4.120989 | 0.006537 | 0.005397 | 0.006335 |
| test_deduced.test | RUN | 0.669903 | 1.618188 | 2.261813 | 0.003825 | 0.003548 | 0.003704 |
| test_same_type.test | RUN | 0.753251 | 2.212532 | 2.701872 | 0.004490 | 0.003846 | 0.004437 |
| test_member.test | RUN | 0.998179 | 4.395310 | 4.299363 | 0.007642 | 0.006831 | 0.006631 |
| test_null.test | RUN | 0.655323 | 2.243886 | 2.065964 | 0.004211 | 0.004311 | 0.003667 |
| test_free.test | RUN | 0.838099 | 3.814159 | 3.343468 | 0.004957 | 0.004893 | 0.005548 |
| test_is_empty.test | RUN | 0.661553 | 1.925381 | 2.025217 | 0.003722 | 0.004171 | 0.003778 |
| test_dynamic_any_cast.test | RUN | 1.238405 | 5.481752 | 5.775341 | 0.006752 | 0.007078 | 0.007160 |
| test_limits.test | RUN | 1.165157 | 3.529783 | 4.384493 | 0.005119 | 0.004122 | 0.003906 |
| test_param.test | COMPILE | 0.453359 | 1.112767 | 1.339937 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.431551 | 0.886369 | 1.169727 | — | — | — |
| test_sfinae.test | COMPILE | 0.426552 | 0.869088 | 1.315321 | — | — | — |
| test_interface_order.test | COMPILE | 0.415715 | 0.807975 | 1.235425 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.053897 | 0.080274 | 0.103167 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.415328 | 0.821363 | 1.153035 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.420028 | 0.798964 | 1.121926 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.416361 | 0.790400 | 1.207136 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.416886 | 0.808699 | 1.207419 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.413361 | 0.764847 | 1.099477 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.402486 | 0.808452 | 1.188394 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.424413 | 0.814037 | 1.230176 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.441894 | 0.739539 | 1.174173 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.405483 | 0.817359 | 1.166268 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.407416 | 0.845571 | 1.215144 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.414606 | 0.830337 | 1.084887 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.412307 | 0.788302 | 1.215601 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.406651 | 0.808848 | 1.274152 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.406988 | 0.891016 | 1.082801 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.413967 | 0.918332 | 1.278750 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.404961 | 0.818847 | 1.179840 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.416685 | 0.830952 | 1.101081 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.411079 | 0.863262 | 1.251949 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.425857 | 0.798428 | 1.283452 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.417484 | 0.838350 | 1.105990 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.419066 | 0.866835 | 1.274650 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.416861 | 0.821423 | 1.276222 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.394318 | 0.765377 | 1.180462 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.385920 | 0.655260 | 0.767673 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.969× | 0.960×, 0.977× | 1.003× |
| clang | 0.975× | 0.975×, 0.976× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 6 | 0.003129s | 0.003048s | 0.003042s | byte equality observed |
| test_add_assign.test | 6 | 0.003076s | 0.002932s | 0.002954s | byte equality observed |
| test_any_cast.test | 7 | 0.003652s | 0.003550s | 0.003582s | byte equality observed |
| test_assign.test | 3 | 0.011074s | 0.009430s | 0.010482s | byte equality observed |
| test_binding.test | 9 | 0.002828s | 0.002757s | 0.002776s | byte equality observed |
| test_binding_of.test | 8 | 0.002660s | 0.002589s | 0.002577s | byte equality observed |
| test_callable.test | 5 | 0.004886s | 0.004851s | 0.004764s | byte equality observed |
| test_construct.test | 4 | 0.006406s | 0.006413s | 0.006182s | byte equality observed |
| test_construct_cref.test | 6 | 0.004332s | 0.004253s | 0.004401s | byte equality observed |
| test_construct_ref.test | 6 | 0.003741s | 0.003789s | 0.003746s | byte equality observed |
| test_deduced.test | 9 | 0.002594s | 0.002604s | 0.002594s | byte equality observed |
| test_dereference.test | 8 | 0.002874s | 0.002777s | 0.002741s | byte equality observed |
| test_dynamic_any_cast.test | 5 | 0.004306s | 0.004214s | 0.004236s | byte equality observed |
| test_equal.test | 6 | 0.003535s | 0.003453s | 0.003421s | byte equality observed |
| test_forward_iterator.test | 8 | 0.002900s | 0.002867s | 0.002717s | byte equality observed |
| test_free.test | 7 | 0.003520s | 0.003450s | 0.003450s | byte equality observed |
| test_increment.test | 8 | 0.002756s | 0.002658s | 0.002641s | byte equality observed |
| test_is_empty.test | 8 | 0.002764s | 0.002672s | 0.002634s | byte equality observed |
| test_less.test | 6 | 0.003822s | 0.003784s | 0.003729s | byte equality observed |
| test_limits.test | 8 | 0.003011s | 0.003034s | 0.003001s | byte equality observed |
| test_member.test | 5 | 0.004513s | 0.004481s | 0.004378s | byte equality observed |
| test_negate.test | 9 | 0.002643s | 0.002567s | 0.002543s | byte equality observed |
| test_nested.test | 7 | 0.002779s | 0.002791s | 0.002656s | byte equality observed |
| test_null.test | 5 | 0.002929s | 0.002849s | 0.002810s | byte equality observed |
| test_reference.test | 8 | 0.003002s | 0.002993s | 0.002892s | byte equality observed |
| test_relaxed.test | 8 | 0.002681s | 0.002668s | 0.002641s | byte equality observed |
| test_same_type.test | 8 | 0.002856s | 0.002782s | 0.002757s | byte equality observed |
| test_stream.test | 6 | 0.004064s | 0.004040s | 0.004024s | byte equality observed |
| test_subscript.test | 8 | 0.003007s | 0.002946s | 0.002882s | byte equality observed |
| test_tuple.test | 8 | 0.003016s | 0.003012s | 0.002949s | byte equality observed |
| test_typeid_of.test | 8 | 0.002974s | 0.002949s | 0.002931s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
