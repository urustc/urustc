# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.215024 | 1.313587 | 0.744283 | 0.001194 | 0.001305 | 0.001200 |
| optional_test_assign.test | RUN | 0.105520 | 0.270087 | 0.329609 | 0.001230 | 0.001398 | 0.001035 |
| optional_test_swap.test | RUN | 0.114710 | 0.336306 | 0.366029 | 0.001228 | 0.000900 | 0.001051 |
| optional_test_constexpr.test | COMPILE | 0.075720 | 0.180951 | 0.209076 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.111596 | 0.451438 | 0.338688 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.073016 | 0.177743 | 0.199035 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.118370 | 0.348663 | 0.400161 | 0.001190 | 0.001325 | 0.001060 |
| optional_test_constructors.test | RUN | 0.244528 | 1.307575 | 1.054960 | 0.001122 | 0.001341 | 0.001058 |
| optional_test_convert_from_T.test | RUN | 0.114478 | 0.285553 | 0.346967 | 0.001234 | 0.001187 | 0.001044 |
| optional_test_convert_assign.test | RUN | 0.106976 | 0.279546 | 0.345080 | 0.001182 | 0.001190 | 0.001008 |
| optional_test_empty_braces.test | RUN | 0.100423 | 0.269621 | 0.337397 | 0.001246 | 0.001252 | 0.001022 |
| optional_test_make_optional.test | RUN | 0.147998 | 0.429691 | 0.527872 | 0.001354 | 0.001134 | 0.001060 |
| optional_test_flat_map.test | RUN | 0.167840 | 0.497976 | 0.600247 | 0.001005 | 0.001076 | 0.001087 |
| optional_test_hash.test | RUN | 0.129507 | 0.394211 | 0.449160 | 0.001211 | 0.001221 | 0.001023 |
| optional_test_map.test | RUN | 0.168839 | 0.476042 | 0.638568 | 0.001264 | 0.001201 | 0.001067 |
| optional_test_tie.test | RUN | 0.113374 | 0.305463 | 0.355797 | 0.001110 | 0.001130 | 0.001088 |
| optional_test_ranges_find.test | RUN | 0.104755 | 0.261357 | 0.314708 | 0.001152 | 0.001180 | 0.001122 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.147971 | 0.801851 | 0.481875 | 0.001228 | 0.001091 | 0.001125 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.112390 | 0.334994 | 0.353486 | 0.001221 | 0.001366 | 0.001022 |
| optional_test_ref_assign_const_int.test | RUN | 0.115293 | 0.347345 | 0.362948 | 0.001223 | 0.001168 | 0.001065 |
| optional_test_ref_converting_ctor.test | RUN | 0.132668 | 0.483130 | 0.400485 | 0.000921 | 0.001212 | 0.001024 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.109208 | 0.321807 | 0.353252 | 0.001186 | 0.001218 | 0.001071 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.097649 | 0.292946 | 0.335123 | 0.001301 | 0.001188 | 0.001042 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.103509 | 0.286432 | 0.329294 | 0.001216 | 0.001028 | 0.001054 |
| optional_test_ref_portable_minimum.test | RUN | 0.422120 | 1.600116 | 1.233895 | 0.001194 | 0.001288 | 0.001065 |
| optional_test_ref_move.test | RUN | 0.119058 | 0.303720 | 0.360270 | 0.001182 | 0.001428 | 0.001013 |
| optional_test_ref_to_val.test | RUN | 0.147327 | 0.630525 | 0.496005 | 0.001158 | 0.001148 | 0.001022 |
| optional_test_inplace_factory.test | RUN | 0.145961 | 0.574363 | 0.454599 | 0.001208 | 0.001229 | 0.001037 |
| optional_test_io.test | RUN | 0.132994 | 0.639992 | 0.462506 | 0.001093 | 0.001162 | 0.001102 |
| optional_test_move.test | RUN | 0.124248 | 0.427975 | 0.407561 | 0.001226 | 0.001115 | 0.001000 |
| optional_test_noexcept_move.test | RUN | 0.076558 | 0.180682 | 0.211199 | 0.000474 | 0.000517 | 0.000974 |
| optional_test_cmp_none.test | RUN | 0.105615 | 0.292859 | 0.339261 | 0.001167 | 0.001211 | 0.001077 |
| optional_test_value_access.test | RUN | 0.133471 | 0.507706 | 0.454545 | 0.001302 | 0.001505 | 0.001185 |
| optional_test_emplace.test | RUN | 0.136762 | 0.490567 | 0.458210 | 0.001369 | 0.001304 | 0.000913 |
| optional_test_minimum_requirements.test | RUN | 0.122978 | 0.394232 | 0.403180 | 0.001294 | 0.001141 | 0.001080 |
| optional_test_msvc_bug_workaround.test | RUN | 0.103102 | 0.273749 | 0.332849 | 0.001082 | 0.001096 | 0.001041 |
| optional_test_member_T.test | RUN | 0.106196 | 0.265354 | 0.324997 | 0.001079 | 0.001372 | 0.001006 |
| optional_test_tc_base.test | RUN | 0.108319 | 0.275308 | 0.330055 | 0.001232 | 0.001187 | 0.001017 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.077874 | 0.184087 | 0.217009 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.073780 | 0.179114 | 0.208814 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.070193 | 0.165792 | 0.191689 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.094359 | 0.232805 | 0.294590 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.067901 | 0.162219 | 0.190777 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.069252 | 0.168571 | 0.194386 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.071221 | 0.162028 | 0.195404 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.069571 | 0.165690 | 0.191499 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.068092 | 0.161244 | 0.188099 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.068938 | 0.164221 | 0.193449 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.068776 | 0.159966 | 0.193037 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.114457 | 0.261832 | 0.331542 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.112145 | 0.263895 | 0.331290 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.068651 | 0.166822 | 0.187671 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.070782 | 0.170247 | 0.192461 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.066960 | 0.161671 | 0.184745 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.068600 | 0.161629 | 0.186446 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.070484 | 0.167689 | 0.187402 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.070212 | 0.165644 | 0.188926 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.069409 | 0.160344 | 0.191325 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.068591 | 0.158888 | 0.184672 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.069453 | 0.166258 | 0.188649 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.067422 | 0.167076 | 0.186817 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.095117 | 0.209385 | 0.277610 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.076727 | 0.184741 | 0.228217 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.072444 | 0.168850 | 0.194099 | — | — | — |
| optional_test_static_properties.test | RUN | 0.163285 | 0.381111 | 0.487738 | 0.001256 | 0.001301 | 0.001098 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.074567 | 0.183257 | 0.207314 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.075393 | 0.183242 | 0.212472 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.072605 | 0.174864 | 0.198547 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.085022 | 0.225920 | 0.266584 | 0.001126 | 0.000993 | 0.001047 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.083826 | 0.220842 | 0.276751 | 0.001045 | 0.001112 | 0.001025 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.082740 | 0.216027 | 0.275978 | 0.001258 | 0.001062 | 0.000919 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.083908 | 0.232924 | 0.268005 | 0.000833 | 0.001205 | 0.001050 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.071409 | 0.148475 | 0.219978 | 0.000782 | 0.000834 | 0.000726 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.052170 | 0.145650 | 0.158753 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 0.998×, 1.017× | 0.998× |
| clang | 1.013× | 1.008×, 1.019× | 0.986× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000822s | 0.000806s | 0.000831s | byte equality observed |
| optional_test_assign.test | 10 | 0.000802s | 0.000833s | 0.000794s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000779s | 0.000777s | 0.000799s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000799s | 0.000783s | 0.000793s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000784s | 0.000787s | 0.000801s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000790s | 0.000790s | 0.000802s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000785s | 0.000813s | 0.000787s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000806s | 0.000792s | 0.000820s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000789s | 0.000788s | 0.000791s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000775s | 0.000789s | 0.000766s | byte equality observed |
| optional_test_hash.test | 10 | 0.000782s | 0.000813s | 0.000767s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000801s | 0.000791s | 0.000803s | byte equality observed |
| optional_test_io.test | 10 | 0.000796s | 0.000803s | 0.000799s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000800s | 0.000772s | 0.000806s | byte equality observed |
| optional_test_map.test | 10 | 0.000813s | 0.000796s | 0.000792s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000794s | 0.000804s | 0.000797s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000813s | 0.000813s | 0.000802s | byte equality observed |
| optional_test_move.test | 10 | 0.000810s | 0.000779s | 0.000793s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000781s | 0.000788s | 0.000789s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000353s | 0.000369s | 0.000798s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000794s | 0.000793s | 0.000790s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000789s | 0.000800s | 0.000800s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000781s | 0.000795s | 0.000787s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000789s | 0.000805s | 0.000807s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000800s | 0.000806s | 0.000801s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000793s | 0.000778s | 0.000798s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000802s | 0.000785s | 0.000777s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000806s | 0.000784s | 0.000776s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000814s | 0.000820s | 0.000803s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000821s | 0.000821s | 0.000829s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000806s | 0.000810s | 0.000821s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000809s | 0.000822s | 0.000760s | byte equality observed |
| optional_test_swap.test | 10 | 0.000799s | 0.000806s | 0.000803s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000793s | 0.000802s | 0.000753s | byte equality observed |
| optional_test_tie.test | 10 | 0.000794s | 0.000815s | 0.000783s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000837s | 0.000823s | 0.000820s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000759s | 0.000787s | 0.000797s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000774s | 0.000783s | 0.000775s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000778s | 0.000788s | 0.000791s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
