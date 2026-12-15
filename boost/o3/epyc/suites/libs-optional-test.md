# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.244842 | 1.449850 | 0.947999 | 0.001928 | 0.001716 | 0.001894 |
| optional_test_assign.test | RUN | 0.135368 | 0.321277 | 0.455260 | 0.001459 | 0.001794 | 0.001550 |
| optional_test_swap.test | RUN | 0.141916 | 0.387612 | 0.491722 | 0.001683 | 0.001628 | 0.001411 |
| optional_test_constexpr.test | COMPILE | 0.100029 | 0.215676 | 0.288716 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.139964 | 0.508121 | 0.481855 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.096747 | 0.217052 | 0.285172 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.152612 | 0.403738 | 0.569522 | 0.001808 | 0.001830 | 0.001613 |
| optional_test_constructors.test | RUN | 0.309087 | 1.480102 | 1.330111 | 0.001579 | 0.001658 | 0.001808 |
| optional_test_convert_from_T.test | RUN | 0.148702 | 0.335982 | 0.468605 | 0.001648 | 0.001786 | 0.001786 |
| optional_test_convert_assign.test | RUN | 0.136192 | 0.330093 | 0.458307 | 0.001608 | 0.001664 | 0.001723 |
| optional_test_empty_braces.test | RUN | 0.137592 | 0.329892 | 0.427656 | 0.001770 | 0.001740 | 0.001779 |
| optional_test_make_optional.test | RUN | 0.184342 | 0.495561 | 0.728381 | 0.001738 | 0.001824 | 0.001718 |
| optional_test_flat_map.test | RUN | 0.206243 | 0.578491 | 0.754703 | 0.001517 | 0.001498 | 0.001772 |
| optional_test_hash.test | RUN | 0.172218 | 0.454680 | 0.570494 | 0.001528 | 0.001701 | 0.001794 |
| optional_test_map.test | RUN | 0.207089 | 0.551476 | 0.801604 | 0.001792 | 0.001635 | 0.001526 |
| optional_test_tie.test | RUN | 0.150569 | 0.356286 | 0.486746 | 0.001770 | 0.001531 | 0.001672 |
| optional_test_ranges_find.test | RUN | 0.137133 | 0.313382 | 0.437295 | 0.001562 | 0.001802 | 0.001359 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.168024 | 0.908156 | 0.601684 | 0.001519 | 0.001584 | 0.001842 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.142062 | 0.391012 | 0.487084 | 0.001648 | 0.001530 | 0.001629 |
| optional_test_ref_assign_const_int.test | RUN | 0.142673 | 0.400161 | 0.492794 | 0.001736 | 0.001519 | 0.001774 |
| optional_test_ref_converting_ctor.test | RUN | 0.158224 | 0.548625 | 0.513106 | 0.001694 | 0.001800 | 0.001735 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.143051 | 0.374352 | 0.465867 | 0.001490 | 0.001829 | 0.001784 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.136467 | 0.337688 | 0.460073 | 0.001688 | 0.001473 | 0.001644 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.138765 | 0.342116 | 0.456287 | 0.001681 | 0.001554 | 0.001782 |
| optional_test_ref_portable_minimum.test | RUN | 0.495479 | 1.807948 | 1.554270 | 0.001581 | 0.001656 | 0.001510 |
| optional_test_ref_move.test | RUN | 0.145948 | 0.346624 | 0.492238 | 0.001794 | 0.001752 | 0.001720 |
| optional_test_ref_to_val.test | RUN | 0.178507 | 0.719000 | 0.665058 | 0.001691 | 0.001731 | 0.001692 |
| optional_test_inplace_factory.test | RUN | 0.176357 | 0.646616 | 0.615171 | 0.001702 | 0.001740 | 0.001266 |
| optional_test_io.test | RUN | 0.171576 | 0.702031 | 0.571585 | 0.001581 | 0.001806 | 0.001676 |
| optional_test_move.test | RUN | 0.161730 | 0.493443 | 0.529910 | 0.001854 | 0.001674 | 0.001664 |
| optional_test_noexcept_move.test | RUN | 0.103309 | 0.218459 | 0.299337 | 0.000695 | 0.000641 | 0.001737 |
| optional_test_cmp_none.test | RUN | 0.146248 | 0.337906 | 0.460068 | 0.001782 | 0.001788 | 0.001726 |
| optional_test_value_access.test | RUN | 0.167267 | 0.573541 | 0.583680 | 0.001812 | 0.001784 | 0.001680 |
| optional_test_emplace.test | RUN | 0.163950 | 0.564104 | 0.591337 | 0.001635 | 0.001613 | 0.001582 |
| optional_test_minimum_requirements.test | RUN | 0.149661 | 0.450172 | 0.519471 | 0.001768 | 0.001547 | 0.001698 |
| optional_test_msvc_bug_workaround.test | RUN | 0.141805 | 0.322473 | 0.435550 | 0.001626 | 0.001585 | 0.001675 |
| optional_test_member_T.test | RUN | 0.138442 | 0.310319 | 0.427387 | 0.001755 | 0.001694 | 0.001741 |
| optional_test_tc_base.test | RUN | 0.141712 | 0.319052 | 0.443791 | 0.001689 | 0.001567 | 0.001517 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.108705 | 0.226663 | 0.296944 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.099062 | 0.216886 | 0.264905 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.095901 | 0.196969 | 0.234074 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.129986 | 0.276144 | 0.400908 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.091810 | 0.203705 | 0.272226 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.093023 | 0.208749 | 0.258904 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.094684 | 0.199200 | 0.267192 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.091996 | 0.197229 | 0.269171 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.089066 | 0.200219 | 0.247923 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.093453 | 0.204028 | 0.267592 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.093369 | 0.191112 | 0.252440 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.152034 | 0.316678 | 0.459023 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.153657 | 0.313412 | 0.454937 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.088902 | 0.200264 | 0.248677 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.095340 | 0.204487 | 0.261285 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.090862 | 0.195746 | 0.232393 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.089902 | 0.194696 | 0.256913 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.093078 | 0.201585 | 0.273526 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.093595 | 0.203240 | 0.271994 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.092929 | 0.194379 | 0.255650 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.093118 | 0.197044 | 0.253105 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.093439 | 0.204396 | 0.268484 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.092666 | 0.198088 | 0.267642 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.129545 | 0.258821 | 0.379312 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.103179 | 0.220517 | 0.312630 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.095884 | 0.205293 | 0.272784 | — | — | — |
| optional_test_static_properties.test | RUN | 0.219062 | 0.450940 | 0.681111 | 0.001784 | 0.001882 | 0.001724 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.096005 | 0.223724 | 0.274153 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.101156 | 0.223055 | 0.286495 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.097031 | 0.209480 | 0.279843 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.112520 | 0.265236 | 0.365805 | 0.001602 | 0.001351 | 0.001431 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.114090 | 0.267960 | 0.339228 | 0.001442 | 0.001721 | 0.001608 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.112036 | 0.264122 | 0.357374 | 0.001503 | 0.001300 | 0.001479 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.111531 | 0.273279 | 0.321737 | 0.001353 | 0.001841 | 0.001714 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.096492 | 0.196927 | 0.279813 | 0.001253 | 0.001247 | 0.001170 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.071388 | 0.172078 | 0.230284 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 0.996×, 1.002× | 1.000× |
| clang | 1.006× | 0.999×, 1.012× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001057s | 0.001065s | 0.001094s | byte equality observed |
| optional_test_assign.test | 10 | 0.000965s | 0.000978s | 0.000985s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000991s | 0.000975s | 0.000985s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000984s | 0.000986s | 0.000991s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001016s | 0.000966s | 0.000992s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000979s | 0.000966s | 0.000988s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000978s | 0.000994s | 0.000967s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000992s | 0.001043s | 0.000997s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000994s | 0.000975s | 0.000955s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000986s | 0.000974s | 0.000971s | byte equality observed |
| optional_test_hash.test | 10 | 0.001014s | 0.000999s | 0.000978s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001005s | 0.000971s | 0.000981s | byte equality observed |
| optional_test_io.test | 10 | 0.001011s | 0.000999s | 0.000991s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000969s | 0.000983s | 0.000976s | byte equality observed |
| optional_test_map.test | 10 | 0.000986s | 0.000971s | 0.001014s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000974s | 0.001011s | 0.000966s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001016s | 0.001014s | 0.001015s | byte equality observed |
| optional_test_move.test | 10 | 0.000994s | 0.000993s | 0.000972s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000992s | 0.000960s | 0.000992s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000469s | 0.000468s | 0.000980s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000982s | 0.001000s | 0.000968s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000988s | 0.000982s | 0.000968s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000992s | 0.001022s | 0.000989s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000977s | 0.000994s | 0.000976s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000975s | 0.000967s | 0.000995s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000972s | 0.000975s | 0.000995s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001010s | 0.001000s | 0.000981s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000986s | 0.000988s | 0.000989s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000986s | 0.000998s | 0.000996s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001040s | 0.001047s | 0.000999s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000992s | 0.000965s | 0.000979s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000979s | 0.000962s | 0.000989s | byte equality observed |
| optional_test_swap.test | 10 | 0.000990s | 0.000958s | 0.000981s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000999s | 0.001002s | 0.001042s | byte equality observed |
| optional_test_tie.test | 10 | 0.000984s | 0.000971s | 0.000975s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001009s | 0.001018s | 0.001006s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000978s | 0.000956s | 0.000956s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000963s | 0.000965s | 0.000980s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000984s | 0.000975s | 0.000968s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
