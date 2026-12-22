# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.223670 | 1.324067 | 0.755201 | 0.001371 | 0.001398 | 0.001171 |
| optional_test_assign.test | RUN | 0.111953 | 0.274204 | 0.331027 | 0.001382 | 0.001314 | 0.001084 |
| optional_test_swap.test | RUN | 0.122678 | 0.341504 | 0.366514 | 0.001233 | 0.001255 | 0.001139 |
| optional_test_constexpr.test | COMPILE | 0.081030 | 0.183756 | 0.215386 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.122133 | 0.450740 | 0.349720 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.078840 | 0.179956 | 0.209028 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.128047 | 0.351620 | 0.414439 | 0.001266 | 0.001339 | 0.001096 |
| optional_test_constructors.test | RUN | 0.265913 | 1.315293 | 1.073789 | 0.001379 | 0.001287 | 0.001160 |
| optional_test_convert_from_T.test | RUN | 0.119872 | 0.284634 | 0.357683 | 0.001246 | 0.001230 | 0.001116 |
| optional_test_convert_assign.test | RUN | 0.116145 | 0.269295 | 0.355167 | 0.001250 | 0.001258 | 0.001110 |
| optional_test_empty_braces.test | RUN | 0.113203 | 0.275563 | 0.335707 | 0.001382 | 0.001313 | 0.001108 |
| optional_test_make_optional.test | RUN | 0.160254 | 0.431812 | 0.545825 | 0.001526 | 0.001167 | 0.001076 |
| optional_test_flat_map.test | RUN | 0.175982 | 0.504904 | 0.619423 | 0.001116 | 0.001302 | 0.001113 |
| optional_test_hash.test | RUN | 0.141489 | 0.408240 | 0.449536 | 0.001344 | 0.001165 | 0.001173 |
| optional_test_map.test | RUN | 0.180162 | 0.488701 | 0.643479 | 0.001073 | 0.001221 | 0.001359 |
| optional_test_tie.test | RUN | 0.127297 | 0.314632 | 0.355712 | 0.001181 | 0.001168 | 0.001180 |
| optional_test_ranges_find.test | RUN | 0.109923 | 0.264385 | 0.333541 | 0.001358 | 0.001224 | 0.001053 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.150757 | 0.799016 | 0.477427 | 0.001200 | 0.001116 | 0.001064 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.122035 | 0.329291 | 0.359033 | 0.001106 | 0.001233 | 0.001122 |
| optional_test_ref_assign_const_int.test | RUN | 0.124458 | 0.339631 | 0.372176 | 0.001306 | 0.001222 | 0.001094 |
| optional_test_ref_converting_ctor.test | RUN | 0.140513 | 0.485869 | 0.399276 | 0.001239 | 0.001374 | 0.001068 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.116980 | 0.318732 | 0.360023 | 0.001227 | 0.001239 | 0.001101 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.113314 | 0.292843 | 0.328109 | 0.001327 | 0.001418 | 0.001147 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.111447 | 0.287493 | 0.339696 | 0.001360 | 0.001185 | 0.001183 |
| optional_test_ref_portable_minimum.test | RUN | 0.430941 | 1.625610 | 1.242195 | 0.001410 | 0.001262 | 0.001118 |
| optional_test_ref_move.test | RUN | 0.123622 | 0.306387 | 0.355478 | 0.001242 | 0.001294 | 0.001204 |
| optional_test_ref_to_val.test | RUN | 0.158193 | 0.626400 | 0.503299 | 0.001352 | 0.001101 | 0.001232 |
| optional_test_inplace_factory.test | RUN | 0.149107 | 0.583196 | 0.453756 | 0.001416 | 0.001058 | 0.001068 |
| optional_test_io.test | RUN | 0.149868 | 0.639420 | 0.475450 | 0.001278 | 0.001278 | 0.001152 |
| optional_test_move.test | RUN | 0.135750 | 0.427101 | 0.418379 | 0.001430 | 0.001277 | 0.001085 |
| optional_test_noexcept_move.test | RUN | 0.079971 | 0.183927 | 0.207381 | 0.000565 | 0.000549 | 0.001028 |
| optional_test_cmp_none.test | RUN | 0.114949 | 0.299210 | 0.337318 | 0.001166 | 0.001341 | 0.001156 |
| optional_test_value_access.test | RUN | 0.145322 | 0.511240 | 0.468097 | 0.001454 | 0.001308 | 0.001260 |
| optional_test_emplace.test | RUN | 0.141298 | 0.499689 | 0.454197 | 0.001397 | 0.000860 | 0.001066 |
| optional_test_minimum_requirements.test | RUN | 0.129471 | 0.399670 | 0.415508 | 0.001320 | 0.001237 | 0.001107 |
| optional_test_msvc_bug_workaround.test | RUN | 0.112621 | 0.268951 | 0.339489 | 0.001327 | 0.001305 | 0.001078 |
| optional_test_member_T.test | RUN | 0.113592 | 0.273875 | 0.331181 | 0.001229 | 0.001221 | 0.001211 |
| optional_test_tc_base.test | RUN | 0.110662 | 0.272530 | 0.328425 | 0.001349 | 0.001323 | 0.001101 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.082863 | 0.186119 | 0.223352 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.080450 | 0.179315 | 0.207901 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.070796 | 0.168825 | 0.191940 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.102882 | 0.231964 | 0.305653 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.073237 | 0.169709 | 0.193994 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.074584 | 0.167635 | 0.198012 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.074802 | 0.168927 | 0.202181 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.073259 | 0.166830 | 0.198126 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.071973 | 0.166274 | 0.192277 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.073827 | 0.168456 | 0.196879 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.072814 | 0.168453 | 0.195043 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.120112 | 0.262794 | 0.341335 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.120875 | 0.260915 | 0.336517 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.072674 | 0.166927 | 0.194222 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.075278 | 0.168130 | 0.200437 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.072982 | 0.167305 | 0.202443 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.073520 | 0.166652 | 0.206854 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.073413 | 0.162190 | 0.197757 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.071462 | 0.160243 | 0.193974 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.074210 | 0.165270 | 0.199427 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.073045 | 0.170069 | 0.195691 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.072613 | 0.163527 | 0.191290 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.071374 | 0.163653 | 0.192840 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.099954 | 0.223305 | 0.289436 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.079975 | 0.187245 | 0.240839 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.073900 | 0.168191 | 0.200732 | — | — | — |
| optional_test_static_properties.test | RUN | 0.174346 | 0.386281 | 0.499326 | 0.001561 | 0.001128 | 0.001111 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.079025 | 0.182530 | 0.214310 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.080919 | 0.186361 | 0.220028 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.077540 | 0.175881 | 0.205698 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.093511 | 0.232878 | 0.285778 | 0.001291 | 0.001247 | 0.001202 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.090565 | 0.233584 | 0.282225 | 0.001218 | 0.001085 | 0.001079 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.090536 | 0.229377 | 0.279212 | 0.001089 | 0.001166 | 0.001110 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.093822 | 0.238424 | 0.282580 | 0.000921 | 0.001120 | 0.001307 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.065889 | 0.144826 | 0.187463 | 0.000999 | 0.000896 | 0.000877 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.053993 | 0.129695 | 0.179111 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.992×, 0.997× | 0.985× |
| clang | 1.018× | 1.024×, 1.013× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000859s | 0.000863s | 0.000856s | byte equality observed |
| optional_test_assign.test | 10 | 0.000788s | 0.000810s | 0.000784s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000794s | 0.000818s | 0.000798s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000809s | 0.000802s | 0.000839s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000805s | 0.000780s | 0.000830s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000798s | 0.000796s | 0.000825s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000816s | 0.000764s | 0.000811s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000811s | 0.000792s | 0.000820s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000815s | 0.000795s | 0.000844s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000804s | 0.000789s | 0.000822s | byte equality observed |
| optional_test_hash.test | 10 | 0.000812s | 0.000789s | 0.000824s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000831s | 0.000811s | 0.000838s | byte equality observed |
| optional_test_io.test | 10 | 0.000812s | 0.000811s | 0.000807s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000798s | 0.000784s | 0.000817s | byte equality observed |
| optional_test_map.test | 10 | 0.000810s | 0.000801s | 0.000826s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000814s | 0.000760s | 0.000832s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000833s | 0.000795s | 0.000829s | byte equality observed |
| optional_test_move.test | 10 | 0.000807s | 0.000764s | 0.000809s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000797s | 0.000794s | 0.000783s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000376s | 0.000365s | 0.000800s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000801s | 0.000807s | 0.000795s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000792s | 0.000799s | 0.000814s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000775s | 0.000808s | 0.000792s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000821s | 0.000814s | 0.000778s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000803s | 0.000821s | 0.000800s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000798s | 0.000832s | 0.000862s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000814s | 0.000818s | 0.000836s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000806s | 0.000805s | 0.000812s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000806s | 0.000817s | 0.000807s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000848s | 0.000827s | 0.000849s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000813s | 0.000813s | 0.000830s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000815s | 0.000804s | 0.000831s | byte equality observed |
| optional_test_swap.test | 10 | 0.000789s | 0.000805s | 0.000831s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000799s | 0.000781s | 0.000836s | byte equality observed |
| optional_test_tie.test | 10 | 0.000811s | 0.000801s | 0.000827s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000853s | 0.000845s | 0.000818s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000769s | 0.000753s | 0.000782s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000792s | 0.000784s | 0.000789s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000797s | 0.000787s | 0.000800s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
