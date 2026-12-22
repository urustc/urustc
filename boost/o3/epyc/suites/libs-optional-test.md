# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.263318 | 1.486321 | 0.924306 | 0.004241 | 0.002038 | 0.001874 |
| optional_test_assign.test | RUN | 0.137921 | 0.319340 | 0.462494 | 0.001664 | 0.001954 | 0.001763 |
| optional_test_swap.test | RUN | 0.147856 | 0.405117 | 0.496510 | 0.001409 | 0.001896 | 0.001609 |
| optional_test_constexpr.test | COMPILE | 0.099632 | 0.219154 | 0.295703 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.150702 | 0.516356 | 0.458780 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.118137 | 0.221297 | 0.297162 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.186347 | 0.415839 | 0.543772 | 0.001596 | 0.001706 | 0.001803 |
| optional_test_constructors.test | RUN | 0.337351 | 1.524987 | 1.365474 | 0.001618 | 0.001634 | 0.001807 |
| optional_test_convert_from_T.test | RUN | 0.142588 | 0.336492 | 0.497842 | 0.001730 | 0.001872 | 0.001859 |
| optional_test_convert_assign.test | RUN | 0.149315 | 0.335196 | 0.426395 | 0.001549 | 0.001793 | 0.001592 |
| optional_test_empty_braces.test | RUN | 0.138135 | 0.322831 | 0.430258 | 0.001801 | 0.001856 | 0.001782 |
| optional_test_make_optional.test | RUN | 0.194540 | 0.500616 | 0.684293 | 0.001795 | 0.001736 | 0.001846 |
| optional_test_flat_map.test | RUN | 0.204381 | 0.583485 | 0.777759 | 0.001562 | 0.001540 | 0.001586 |
| optional_test_hash.test | RUN | 0.174657 | 0.469777 | 0.589467 | 0.001530 | 0.001804 | 0.002248 |
| optional_test_map.test | RUN | 0.212932 | 0.558740 | 0.793697 | 0.001792 | 0.001489 | 0.001456 |
| optional_test_tie.test | RUN | 0.150632 | 0.372582 | 0.517252 | 0.001732 | 0.001479 | 0.001395 |
| optional_test_ranges_find.test | RUN | 0.135643 | 0.325764 | 0.437525 | 0.001589 | 0.001768 | 0.001301 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.177512 | 0.919752 | 0.610248 | 0.001604 | 0.001566 | 0.001796 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.153430 | 0.394446 | 0.473648 | 0.001689 | 0.001804 | 0.001882 |
| optional_test_ref_assign_const_int.test | RUN | 0.149290 | 0.399342 | 0.506313 | 0.001745 | 0.001558 | 0.001416 |
| optional_test_ref_converting_ctor.test | RUN | 0.172229 | 0.556720 | 0.521463 | 0.001773 | 0.002018 | 0.001652 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.146381 | 0.384687 | 0.464284 | 0.001469 | 0.001497 | 0.001924 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.138078 | 0.353106 | 0.468288 | 0.001667 | 0.001730 | 0.001703 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.148262 | 0.353053 | 0.420152 | 0.001807 | 0.001546 | 0.001794 |
| optional_test_ref_portable_minimum.test | RUN | 0.491902 | 1.843226 | 1.598668 | 0.001616 | 0.001656 | 0.001839 |
| optional_test_ref_move.test | RUN | 0.149415 | 0.360138 | 0.453823 | 0.001814 | 0.001727 | 0.001760 |
| optional_test_ref_to_val.test | RUN | 0.183697 | 0.730979 | 0.637222 | 0.001781 | 0.001780 | 0.001588 |
| optional_test_inplace_factory.test | RUN | 0.182131 | 0.657512 | 0.585635 | 0.001451 | 0.001768 | 0.001615 |
| optional_test_io.test | RUN | 0.175735 | 0.725325 | 0.605523 | 0.001822 | 0.001661 | 0.001705 |
| optional_test_move.test | RUN | 0.165365 | 0.503629 | 0.526957 | 0.001592 | 0.001562 | 0.001788 |
| optional_test_noexcept_move.test | RUN | 0.101616 | 0.225952 | 0.270548 | 0.000738 | 0.000739 | 0.001749 |
| optional_test_cmp_none.test | RUN | 0.140637 | 0.346567 | 0.443577 | 0.001554 | 0.001855 | 0.001806 |
| optional_test_value_access.test | RUN | 0.173267 | 0.578283 | 0.593491 | 0.001854 | 0.001707 | 0.001858 |
| optional_test_emplace.test | RUN | 0.171062 | 0.575170 | 0.640013 | 0.001556 | 0.001770 | 0.001654 |
| optional_test_minimum_requirements.test | RUN | 0.148117 | 0.472645 | 0.487813 | 0.001828 | 0.001577 | 0.001718 |
| optional_test_msvc_bug_workaround.test | RUN | 0.139364 | 0.329017 | 0.445082 | 0.001504 | 0.001910 | 0.001389 |
| optional_test_member_T.test | RUN | 0.135931 | 0.319091 | 0.417744 | 0.001762 | 0.001622 | 0.001805 |
| optional_test_tc_base.test | RUN | 0.139475 | 0.321374 | 0.421484 | 0.001564 | 0.001510 | 0.001920 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.102539 | 0.232621 | 0.282532 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.100501 | 0.224263 | 0.288679 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.093703 | 0.200423 | 0.235985 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.127625 | 0.285381 | 0.411864 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.090920 | 0.200601 | 0.266322 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.094161 | 0.211928 | 0.279085 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.096424 | 0.205838 | 0.286223 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.092699 | 0.201660 | 0.270819 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.091434 | 0.197196 | 0.269412 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.094691 | 0.204580 | 0.274311 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.093235 | 0.205767 | 0.277745 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.151046 | 0.321143 | 0.458075 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.149614 | 0.322987 | 0.459438 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.090343 | 0.207012 | 0.276719 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.094468 | 0.212642 | 0.280980 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.089866 | 0.198362 | 0.263653 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.092626 | 0.201170 | 0.264731 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.091361 | 0.208579 | 0.267942 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.095435 | 0.204108 | 0.273011 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.092403 | 0.207237 | 0.273992 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.091448 | 0.207589 | 0.264250 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.088599 | 0.210104 | 0.271151 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.092534 | 0.211979 | 0.269872 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.125035 | 0.276697 | 0.391913 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.100169 | 0.229822 | 0.324144 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.094414 | 0.214852 | 0.285123 | — | — | — |
| optional_test_static_properties.test | RUN | 0.217998 | 0.472293 | 0.706645 | 0.001768 | 0.001686 | 0.001742 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.097414 | 0.223406 | 0.293621 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.099240 | 0.230067 | 0.309076 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.097289 | 0.217429 | 0.287298 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.113899 | 0.277016 | 0.353570 | 0.001621 | 0.001667 | 0.001828 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.116191 | 0.284143 | 0.395489 | 0.001508 | 0.001510 | 0.001610 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.116718 | 0.271579 | 0.394336 | 0.001561 | 0.001561 | 0.001478 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.109632 | 0.281865 | 0.359436 | 0.001856 | 0.001809 | 0.001929 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.081264 | 0.184556 | 0.262502 | 0.001362 | 0.001362 | 0.001330 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.069914 | 0.164389 | 0.226088 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.958× | 0.939×, 0.978× | 1.002× |
| clang | 1.017×† | 1.035×, 0.998× | 1.055× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001153s | 0.001074s | 0.001116s | byte equality observed |
| optional_test_assign.test | 10 | 0.001028s | 0.001015s | 0.001114s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001121s | 0.001009s | 0.001067s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001112s | 0.000993s | 0.001023s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001049s | 0.001006s | 0.001053s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001081s | 0.001010s | 0.001056s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001117s | 0.001053s | 0.001103s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001118s | 0.001018s | 0.001070s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001097s | 0.001023s | 0.001116s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001063s | 0.001066s | 0.001066s | byte equality observed |
| optional_test_hash.test | 10 | 0.001116s | 0.001061s | 0.001108s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001123s | 0.001045s | 0.001096s | byte equality observed |
| optional_test_io.test | 10 | 0.001129s | 0.001118s | 0.001104s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001139s | 0.001032s | 0.001038s | byte equality observed |
| optional_test_map.test | 10 | 0.001134s | 0.000977s | 0.001050s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001112s | 0.000981s | 0.001034s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001178s | 0.001046s | 0.001032s | byte equality observed |
| optional_test_move.test | 10 | 0.001112s | 0.001062s | 0.001045s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001118s | 0.001007s | 0.001023s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000529s | 0.000492s | 0.001066s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001135s | 0.001073s | 0.001067s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001126s | 0.001044s | 0.001093s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001121s | 0.001042s | 0.001078s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001132s | 0.001083s | 0.001062s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001107s | 0.001040s | 0.001106s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001119s | 0.001036s | 0.001076s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001118s | 0.001076s | 0.001141s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001118s | 0.001034s | 0.001138s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001143s | 0.001054s | 0.001095s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001157s | 0.001071s | 0.001104s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001117s | 0.001036s | 0.001090s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001124s | 0.001009s | 0.001080s | byte equality observed |
| optional_test_swap.test | 10 | 0.001122s | 0.001038s | 0.001091s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001118s | 0.001034s | 0.001121s | byte equality observed |
| optional_test_tie.test | 10 | 0.001108s | 0.001068s | 0.001139s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001172s | 0.001122s | 0.001169s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001080s | 0.001064s | 0.001107s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001107s | 0.001071s | 0.001118s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001088s | 0.001096s | 0.001112s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
