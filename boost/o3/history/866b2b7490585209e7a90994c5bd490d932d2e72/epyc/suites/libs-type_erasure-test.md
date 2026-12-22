# libs/type_erasure/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_binding.test | RUN | 0.708848 | 2.768224 | 2.771184 | 0.003969 | 0.004364 | 0.004353 |
| test_increment.test | RUN | 0.692007 | 2.022208 | 2.384889 | 0.003951 | 0.003972 | 0.003893 |
| test_add.test | RUN | 0.907206 | 3.216731 | 3.503287 | 0.004490 | 0.003989 | 0.003895 |
| test_add_assign.test | RUN | 0.897456 | 3.464716 | 3.575162 | 0.003767 | 0.004734 | 0.004624 |
| test_callable.test | RUN | 1.466122 | 5.855232 | 7.639586 | 0.007385 | 0.008306 | 0.008084 |
| test_reference.test | RUN | 0.735680 | 2.458290 | 2.497640 | 0.004177 | 0.004486 | 0.004325 |
| test_construct.test | RUN | 3.080525 | 27.778694 | 21.334576 | 0.010297 | 0.009030 | 0.010759 |
| test_relaxed.test | RUN | 0.727516 | 1.767153 | 2.222667 | 0.003775 | 0.003612 | 0.003800 |
| test_assign.test | RUN | 7.607472 | 85.500825 | 69.622990 | 0.015693 | 0.008544 | 0.009255 |
| test_construct_ref.test | RUN | 0.862680 | 4.224762 | 3.509400 | 0.007258 | 0.005726 | 0.006022 |
| test_construct_cref.test | RUN | 0.954789 | 3.933429 | 4.356704 | 0.007435 | 0.006288 | 0.007115 |
| test_any_cast.test | RUN | 0.803109 | 4.144468 | 3.504287 | 0.005225 | 0.005232 | 0.005522 |
| test_binding_of.test | RUN | 0.698820 | 1.693356 | 2.128064 | 0.003368 | 0.003565 | 0.003653 |
| test_typeid_of.test | RUN | 0.697994 | 2.187180 | 2.378547 | 0.004555 | 0.004220 | 0.004243 |
| test_nested.test | RUN | 0.761789 | 2.300051 | 2.590488 | 0.003673 | 0.004139 | 0.003914 |
| test_less.test | RUN | 0.981020 | 4.451558 | 4.317757 | 0.005256 | 0.005547 | 0.005780 |
| test_equal.test | RUN | 0.884127 | 4.282338 | 3.713020 | 0.004498 | 0.004880 | 0.005433 |
| test_negate.test | RUN | 0.653758 | 1.730029 | 2.112284 | 0.003830 | 0.003655 | 0.003705 |
| test_dereference.test | RUN | 0.726147 | 2.175790 | 2.430842 | 0.004011 | 0.003882 | 0.003515 |
| test_subscript.test | RUN | 0.742318 | 2.421755 | 2.596822 | 0.004234 | 0.004288 | 0.004438 |
| test_forward_iterator.test | RUN | 0.887384 | 2.728693 | 2.896808 | 0.004237 | 0.003898 | 0.004140 |
| test_tuple.test | RUN | 0.794429 | 2.727322 | 2.846168 | 0.004277 | 0.004003 | 0.004112 |
| test_stream.test | RUN | 0.969873 | 4.420617 | 4.434729 | 0.006221 | 0.005770 | 0.006053 |
| test_deduced.test | RUN | 0.652670 | 1.538503 | 2.232531 | 0.003835 | 0.003479 | 0.003507 |
| test_same_type.test | RUN | 0.730209 | 2.187400 | 2.382367 | 0.004199 | 0.003933 | 0.003689 |
| test_member.test | RUN | 0.914724 | 4.376605 | 4.204852 | 0.006229 | 0.006920 | 0.007461 |
| test_null.test | RUN | 0.659770 | 2.173452 | 2.403239 | 0.004333 | 0.003778 | 0.004123 |
| test_free.test | RUN | 0.818859 | 3.614931 | 2.868540 | 0.005636 | 0.005024 | 0.005252 |
| test_is_empty.test | RUN | 0.644237 | 1.794614 | 2.124222 | 0.004186 | 0.003567 | 0.003979 |
| test_dynamic_any_cast.test | RUN | 1.210599 | 5.137353 | 5.373191 | 0.006656 | 0.005875 | 0.006682 |
| test_limits.test | RUN | 1.116407 | 3.654911 | 4.239597 | 0.004305 | 0.004075 | 0.004251 |
| test_param.test | COMPILE | 0.476743 | 0.994377 | 1.431843 | — | — | — |
| test_is_subconcept.test | COMPILE | 0.442347 | 0.802902 | 1.273263 | — | — | — |
| test_sfinae.test | COMPILE | 0.419817 | 0.832743 | 1.245432 | — | — | — |
| test_interface_order.test | COMPILE | 0.433046 | 0.780680 | 1.273990 | — | — | — |
| test_is_placeholder.test | COMPILE | 0.052479 | 0.078576 | 0.082789 | — | — | — |
| fail_default_construct.test | COMPILE_FAIL | 0.407399 | 0.783709 | 1.090294 | — | — | — |
| fail_construct_mismatch.test | COMPILE_FAIL | 0.413295 | 0.820415 | 1.174335 | — | — | — |
| fail_construct_mismatch_ref.test | COMPILE_FAIL | 0.418109 | 0.792160 | 1.194906 | — | — | — |
| fail_construct_mismatch_cref.test | COMPILE_FAIL | 0.429470 | 0.738836 | 1.040898 | — | — | — |
| fail_construct_mismatch_rref.test | COMPILE_FAIL | 0.404941 | 0.819194 | 1.215224 | — | — | — |
| fail_binding_convert_no_mapping.test | COMPILE_FAIL | 0.392673 | 0.775549 | 1.170235 | — | — | — |
| fail_increment_discard_const.test | COMPILE_FAIL | 0.410964 | 0.746686 | 1.085753 | — | — | — |
| fail_not_incrementable.test | COMPILE_FAIL | 0.434158 | 0.836778 | 1.203133 | — | — | — |
| fail_ref_assign.test | COMPILE_FAIL | 0.408892 | 0.767168 | 1.118316 | — | — | — |
| fail_cref_assign.test | COMPILE_FAIL | 0.407021 | 0.767493 | 1.123198 | — | — | — |
| fail_rref_assign.test | COMPILE_FAIL | 0.403517 | 0.799088 | 1.156105 | — | — | — |
| fail_ref_discard_const.test | COMPILE_FAIL | 0.406882 | 0.798655 | 1.121412 | — | — | — |
| fail_ref_discard_const_convert.test | COMPILE_FAIL | 0.410300 | 0.805448 | 1.178284 | — | — | — |
| fail_ref_discard_const_convert_ref.test | COMPILE_FAIL | 0.408011 | 0.854853 | 1.228812 | — | — | — |
| fail_ref_discard_const_convert_cref.test | COMPILE_FAIL | 0.411842 | 0.843469 | 1.221771 | — | — | — |
| fail_ref_discard_const_init.test | COMPILE_FAIL | 0.413943 | 0.746275 | 1.023005 | — | — | — |
| fail_any_cast_discard_const1.test | COMPILE_FAIL | 0.412983 | 0.837608 | 1.225176 | — | — | — |
| fail_any_cast_discard_const2.test | COMPILE_FAIL | 0.411144 | 0.814289 | 1.086398 | — | — | — |
| fail_any_cast_discard_const3.test | COMPILE_FAIL | 0.417396 | 0.753289 | 1.256573 | — | — | — |
| fail_any_cast_discard_const4.test | COMPILE_FAIL | 0.421118 | 0.831034 | 1.234031 | — | — | — |
| fail_any_cast_discard_const5.test | COMPILE_FAIL | 0.416236 | 0.803030 | 1.056275 | — | — | — |
| fail_any_cast_discard_const6.test | COMPILE_FAIL | 0.404416 | 0.798675 | 1.242357 | — | — | — |
| fail_any_cast_pointer_to_ref.test | COMPILE_FAIL | 0.352964 | 0.720762 | 0.936263 | — | — | — |
| fail_any_cast_pointer_to_val.test | COMPILE_FAIL | 0.312959 | 0.600952 | 1.022630 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.964× | 0.975×, 0.953× | 1.013× |
| clang | 0.972× | 0.972×, 0.971× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| test_add.test | 8 | 0.003075s | 0.002997s | 0.003004s | byte equality observed |
| test_add_assign.test | 7 | 0.002981s | 0.003001s | 0.002999s | byte equality observed |
| test_any_cast.test | 7 | 0.003579s | 0.003467s | 0.003522s | byte equality observed |
| test_assign.test | 3 | 0.011177s | 0.009496s | 0.010116s | byte equality observed |
| test_binding.test | 9 | 0.002828s | 0.002762s | 0.002774s | byte equality observed |
| test_binding_of.test | 8 | 0.002636s | 0.002549s | 0.002581s | byte equality observed |
| test_callable.test | 5 | 0.004883s | 0.004879s | 0.004816s | byte equality observed |
| test_construct.test | 4 | 0.006236s | 0.006199s | 0.006158s | byte equality observed |
| test_construct_cref.test | 6 | 0.004311s | 0.004292s | 0.004186s | byte equality observed |
| test_construct_ref.test | 6 | 0.003764s | 0.003622s | 0.003686s | byte equality observed |
| test_deduced.test | 7 | 0.002653s | 0.002555s | 0.002517s | byte equality observed |
| test_dereference.test | 7 | 0.002857s | 0.002757s | 0.002757s | byte equality observed |
| test_dynamic_any_cast.test | 4 | 0.004297s | 0.004115s | 0.004239s | byte equality observed |
| test_equal.test | 6 | 0.003501s | 0.003446s | 0.003376s | byte equality observed |
| test_forward_iterator.test | 7 | 0.002853s | 0.002785s | 0.002807s | byte equality observed |
| test_free.test | 7 | 0.003513s | 0.003457s | 0.003454s | byte equality observed |
| test_increment.test | 8 | 0.002751s | 0.002651s | 0.002661s | byte equality observed |
| test_is_empty.test | 8 | 0.002761s | 0.002650s | 0.002634s | byte equality observed |
| test_less.test | 6 | 0.003833s | 0.003703s | 0.003768s | byte equality observed |
| test_limits.test | 7 | 0.002959s | 0.002994s | 0.002932s | byte equality observed |
| test_member.test | 5 | 0.004401s | 0.004419s | 0.004359s | byte equality observed |
| test_negate.test | 8 | 0.002617s | 0.002561s | 0.002596s | byte equality observed |
| test_nested.test | 7 | 0.002689s | 0.002593s | 0.002635s | byte equality observed |
| test_null.test | 7 | 0.002806s | 0.002815s | 0.002669s | byte equality observed |
| test_reference.test | 7 | 0.002974s | 0.002939s | 0.002839s | byte equality observed |
| test_relaxed.test | 8 | 0.002658s | 0.002572s | 0.002578s | byte equality observed |
| test_same_type.test | 8 | 0.002816s | 0.002795s | 0.002807s | byte equality observed |
| test_stream.test | 6 | 0.004130s | 0.003997s | 0.004017s | byte equality observed |
| test_subscript.test | 8 | 0.002944s | 0.002832s | 0.002983s | byte equality observed |
| test_tuple.test | 8 | 0.003015s | 0.002854s | 0.002912s | byte equality observed |
| test_typeid_of.test | 7 | 0.002951s | 0.002858s | 0.002885s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
