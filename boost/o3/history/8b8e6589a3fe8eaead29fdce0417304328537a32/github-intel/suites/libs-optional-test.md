# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.210677 | 1.326660 | 0.747626 | 0.001241 | 0.001309 | 0.001136 |
| optional_test_assign.test | RUN | 0.105095 | 0.273733 | 0.335854 | 0.001474 | 0.001408 | 0.001225 |
| optional_test_swap.test | RUN | 0.111211 | 0.339675 | 0.367052 | 0.001152 | 0.001276 | 0.001020 |
| optional_test_constexpr.test | COMPILE | 0.075580 | 0.181202 | 0.213430 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.111416 | 0.457087 | 0.362599 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.068886 | 0.176299 | 0.206905 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.118745 | 0.352897 | 0.407746 | 0.001206 | 0.001402 | 0.001015 |
| optional_test_constructors.test | RUN | 0.253499 | 1.313059 | 1.058751 | 0.001167 | 0.001446 | 0.001060 |
| optional_test_convert_from_T.test | RUN | 0.105722 | 0.288675 | 0.348880 | 0.001156 | 0.001264 | 0.001044 |
| optional_test_convert_assign.test | RUN | 0.108425 | 0.275856 | 0.345336 | 0.001095 | 0.001376 | 0.001014 |
| optional_test_empty_braces.test | RUN | 0.104884 | 0.278359 | 0.329594 | 0.001175 | 0.001369 | 0.001053 |
| optional_test_make_optional.test | RUN | 0.155751 | 0.433667 | 0.529333 | 0.001274 | 0.001360 | 0.001090 |
| optional_test_flat_map.test | RUN | 0.160657 | 0.504747 | 0.602469 | 0.001119 | 0.001140 | 0.001038 |
| optional_test_hash.test | RUN | 0.134486 | 0.409778 | 0.437583 | 0.001234 | 0.001147 | 0.001048 |
| optional_test_map.test | RUN | 0.162877 | 0.485046 | 0.628040 | 0.001294 | 0.001193 | 0.001081 |
| optional_test_tie.test | RUN | 0.112246 | 0.318561 | 0.356417 | 0.001146 | 0.001308 | 0.001039 |
| optional_test_ranges_find.test | RUN | 0.106572 | 0.267827 | 0.313189 | 0.001109 | 0.001126 | 0.001084 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.149013 | 0.801392 | 0.487743 | 0.001141 | 0.001172 | 0.001077 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.111936 | 0.336308 | 0.349638 | 0.001131 | 0.001184 | 0.001054 |
| optional_test_ref_assign_const_int.test | RUN | 0.112599 | 0.351616 | 0.370287 | 0.001320 | 0.001109 | 0.001045 |
| optional_test_ref_converting_ctor.test | RUN | 0.135851 | 0.494637 | 0.402664 | 0.001309 | 0.001401 | 0.001021 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.105211 | 0.319621 | 0.352385 | 0.001107 | 0.001218 | 0.001021 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.100071 | 0.294390 | 0.335303 | 0.001250 | 0.001564 | 0.000991 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.104489 | 0.291726 | 0.327208 | 0.001204 | 0.001157 | 0.001010 |
| optional_test_ref_portable_minimum.test | RUN | 0.352729 | 1.617213 | 1.222358 | 0.001217 | 0.001230 | 0.001016 |
| optional_test_ref_move.test | RUN | 0.118173 | 0.313542 | 0.347008 | 0.001290 | 0.001367 | 0.001032 |
| optional_test_ref_to_val.test | RUN | 0.142421 | 0.634584 | 0.494609 | 0.001279 | 0.001081 | 0.001060 |
| optional_test_inplace_factory.test | RUN | 0.146490 | 0.578064 | 0.455435 | 0.001103 | 0.001297 | 0.000998 |
| optional_test_io.test | RUN | 0.140930 | 0.642717 | 0.480143 | 0.001300 | 0.001216 | 0.001019 |
| optional_test_move.test | RUN | 0.124326 | 0.422690 | 0.412756 | 0.001163 | 0.001236 | 0.001005 |
| optional_test_noexcept_move.test | RUN | 0.075112 | 0.179088 | 0.202296 | 0.000471 | 0.000522 | 0.000965 |
| optional_test_cmp_none.test | RUN | 0.107351 | 0.300364 | 0.334461 | 0.001173 | 0.001223 | 0.001013 |
| optional_test_value_access.test | RUN | 0.137512 | 0.507931 | 0.454437 | 0.001260 | 0.001243 | 0.001101 |
| optional_test_emplace.test | RUN | 0.133735 | 0.505913 | 0.453714 | 0.001374 | 0.001278 | 0.001043 |
| optional_test_minimum_requirements.test | RUN | 0.120913 | 0.393410 | 0.402939 | 0.001169 | 0.001176 | 0.001018 |
| optional_test_msvc_bug_workaround.test | RUN | 0.103683 | 0.274880 | 0.323975 | 0.001068 | 0.001209 | 0.001020 |
| optional_test_member_T.test | RUN | 0.105452 | 0.268287 | 0.325075 | 0.001153 | 0.001284 | 0.001027 |
| optional_test_tc_base.test | RUN | 0.105142 | 0.273674 | 0.323852 | 0.001269 | 0.001211 | 0.001032 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.080160 | 0.186798 | 0.217318 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.075083 | 0.183230 | 0.197379 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.067995 | 0.166903 | 0.184038 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.096871 | 0.234026 | 0.293660 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.067749 | 0.165793 | 0.189579 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.068280 | 0.170197 | 0.195592 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.072310 | 0.167920 | 0.196756 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.069447 | 0.167136 | 0.195181 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.068177 | 0.166627 | 0.189391 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.067166 | 0.161441 | 0.191093 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.066219 | 0.164718 | 0.189675 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.113033 | 0.266105 | 0.330566 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.112432 | 0.265026 | 0.334303 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.066039 | 0.168260 | 0.188945 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.068909 | 0.171560 | 0.197168 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.066174 | 0.167105 | 0.185887 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.067072 | 0.165294 | 0.187997 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.068869 | 0.167698 | 0.181248 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.065956 | 0.165772 | 0.187287 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.064558 | 0.166247 | 0.190012 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.066678 | 0.167439 | 0.185867 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.065341 | 0.166399 | 0.186766 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.065068 | 0.169492 | 0.184972 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.092239 | 0.222533 | 0.279442 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.072255 | 0.189016 | 0.230166 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.070962 | 0.169581 | 0.192912 | — | — | — |
| optional_test_static_properties.test | RUN | 0.164289 | 0.381684 | 0.490683 | 0.001271 | 0.001128 | 0.001073 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.073471 | 0.184402 | 0.210567 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.074649 | 0.187824 | 0.215019 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.071921 | 0.175371 | 0.200057 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.087915 | 0.231163 | 0.277450 | 0.000983 | 0.001149 | 0.001084 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.085472 | 0.233424 | 0.267791 | 0.001052 | 0.001014 | 0.001062 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.083822 | 0.229679 | 0.273454 | 0.001123 | 0.001427 | 0.000964 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.086812 | 0.236140 | 0.264434 | 0.001072 | 0.000975 | 0.001075 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.066416 | 0.137639 | 0.174817 | 0.000797 | 0.000919 | 0.000723 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.035818 | 0.131980 | 0.198838 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.003×, 1.000× | 0.995× |
| clang | 1.013× | 1.001×, 1.025× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000847s | 0.000834s | 0.000823s | byte equality observed |
| optional_test_assign.test | 10 | 0.000797s | 0.000754s | 0.000789s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000783s | 0.000801s | 0.000794s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000799s | 0.000772s | 0.000811s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000774s | 0.000775s | 0.000817s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000776s | 0.000774s | 0.000786s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000771s | 0.000765s | 0.000770s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000793s | 0.000801s | 0.000793s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000778s | 0.000794s | 0.000801s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000792s | 0.000799s | 0.000786s | byte equality observed |
| optional_test_hash.test | 10 | 0.000798s | 0.000805s | 0.000810s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000788s | 0.000807s | 0.000773s | byte equality observed |
| optional_test_io.test | 10 | 0.000816s | 0.000824s | 0.000791s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000781s | 0.000774s | 0.000823s | byte equality observed |
| optional_test_map.test | 10 | 0.000798s | 0.000784s | 0.000806s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000810s | 0.000785s | 0.000835s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000812s | 0.000824s | 0.000833s | byte equality observed |
| optional_test_move.test | 10 | 0.000771s | 0.000789s | 0.000789s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000781s | 0.000779s | 0.000754s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000356s | 0.000360s | 0.000793s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000772s | 0.000784s | 0.000775s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000767s | 0.000774s | 0.000819s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000789s | 0.000818s | 0.000820s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000773s | 0.000825s | 0.000773s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000791s | 0.000785s | 0.000789s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000792s | 0.000794s | 0.000788s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000795s | 0.000773s | 0.000802s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000813s | 0.000790s | 0.000787s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000788s | 0.000794s | 0.000777s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000826s | 0.000807s | 0.000837s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000797s | 0.000785s | 0.000797s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000789s | 0.000787s | 0.000811s | byte equality observed |
| optional_test_swap.test | 10 | 0.000794s | 0.000802s | 0.000818s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000800s | 0.000806s | 0.000793s | byte equality observed |
| optional_test_tie.test | 10 | 0.000807s | 0.000772s | 0.000826s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000821s | 0.000801s | 0.000819s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000762s | 0.000758s | 0.000761s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000787s | 0.000781s | 0.000791s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000789s | 0.000786s | 0.000799s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
