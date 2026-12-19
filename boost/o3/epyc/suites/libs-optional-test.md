# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.246084 | 1.461297 | 0.927610 | 0.001630 | 0.001745 | 0.001830 |
| optional_test_assign.test | RUN | 0.139548 | 0.323037 | 0.456369 | 0.001793 | 0.001893 | 0.001646 |
| optional_test_swap.test | RUN | 0.145910 | 0.391003 | 0.478772 | 0.001508 | 0.001665 | 0.001510 |
| optional_test_constexpr.test | COMPILE | 0.098649 | 0.217757 | 0.290196 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.148313 | 0.512107 | 0.438642 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.096618 | 0.216122 | 0.271486 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.155494 | 0.411061 | 0.521106 | 0.001679 | 0.001760 | 0.001719 |
| optional_test_constructors.test | RUN | 0.301222 | 1.492225 | 1.329942 | 0.001511 | 0.001512 | 0.001792 |
| optional_test_convert_from_T.test | RUN | 0.144319 | 0.333237 | 0.444612 | 0.001614 | 0.001882 | 0.001616 |
| optional_test_convert_assign.test | RUN | 0.146728 | 0.315085 | 0.465011 | 0.001674 | 0.001732 | 0.001770 |
| optional_test_empty_braces.test | RUN | 0.140163 | 0.335097 | 0.425364 | 0.001702 | 0.001746 | 0.001819 |
| optional_test_make_optional.test | RUN | 0.187633 | 0.500001 | 0.682284 | 0.001733 | 0.001784 | 0.001688 |
| optional_test_flat_map.test | RUN | 0.201563 | 0.590126 | 0.735349 | 0.001530 | 0.001679 | 0.001716 |
| optional_test_hash.test | RUN | 0.170256 | 0.456703 | 0.589389 | 0.001595 | 0.001744 | 0.001797 |
| optional_test_map.test | RUN | 0.204389 | 0.562838 | 0.802921 | 0.001559 | 0.001448 | 0.001668 |
| optional_test_tie.test | RUN | 0.148669 | 0.375511 | 0.452941 | 0.001560 | 0.001458 | 0.001657 |
| optional_test_ranges_find.test | RUN | 0.135422 | 0.307049 | 0.443270 | 0.001478 | 0.001732 | 0.001692 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.167482 | 0.908444 | 0.574534 | 0.001712 | 0.001372 | 0.001738 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.140054 | 0.390658 | 0.454839 | 0.001771 | 0.001823 | 0.001768 |
| optional_test_ref_assign_const_int.test | RUN | 0.144706 | 0.399387 | 0.499233 | 0.001651 | 0.001544 | 0.001571 |
| optional_test_ref_converting_ctor.test | RUN | 0.156246 | 0.554943 | 0.514372 | 0.001566 | 0.001754 | 0.001367 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.141840 | 0.373367 | 0.437024 | 0.001502 | 0.001510 | 0.001670 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.139476 | 0.347608 | 0.442746 | 0.001824 | 0.001540 | 0.001755 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.138414 | 0.331766 | 0.425856 | 0.001415 | 0.001457 | 0.001650 |
| optional_test_ref_portable_minimum.test | RUN | 0.495091 | 1.809075 | 1.529809 | 0.001539 | 0.001394 | 0.001721 |
| optional_test_ref_move.test | RUN | 0.143988 | 0.354537 | 0.443224 | 0.001755 | 0.001808 | 0.001691 |
| optional_test_ref_to_val.test | RUN | 0.173445 | 0.722178 | 0.624360 | 0.001666 | 0.001551 | 0.001534 |
| optional_test_inplace_factory.test | RUN | 0.179092 | 0.649266 | 0.568351 | 0.001683 | 0.001833 | 0.001632 |
| optional_test_io.test | RUN | 0.171865 | 0.713702 | 0.587422 | 0.001642 | 0.001590 | 0.001884 |
| optional_test_move.test | RUN | 0.156206 | 0.497641 | 0.503673 | 0.001634 | 0.001746 | 0.001714 |
| optional_test_noexcept_move.test | RUN | 0.096739 | 0.214880 | 0.256090 | 0.000601 | 0.000730 | 0.001387 |
| optional_test_cmp_none.test | RUN | 0.144478 | 0.349286 | 0.460532 | 0.001658 | 0.001912 | 0.001759 |
| optional_test_value_access.test | RUN | 0.164011 | 0.574947 | 0.614337 | 0.001786 | 0.001496 | 0.001604 |
| optional_test_emplace.test | RUN | 0.159027 | 0.568329 | 0.560829 | 0.001576 | 0.001682 | 0.001698 |
| optional_test_minimum_requirements.test | RUN | 0.150832 | 0.448961 | 0.523148 | 0.001623 | 0.001831 | 0.001853 |
| optional_test_msvc_bug_workaround.test | RUN | 0.136517 | 0.324160 | 0.424412 | 0.001385 | 0.001888 | 0.001734 |
| optional_test_member_T.test | RUN | 0.131660 | 0.315752 | 0.415357 | 0.001771 | 0.001480 | 0.001644 |
| optional_test_tc_base.test | RUN | 0.134514 | 0.319633 | 0.418978 | 0.001477 | 0.001494 | 0.001754 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.105626 | 0.228580 | 0.298455 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.098654 | 0.223373 | 0.268830 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.090498 | 0.197772 | 0.250444 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.123920 | 0.281882 | 0.401860 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.090199 | 0.199102 | 0.265211 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.091141 | 0.211195 | 0.271695 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.091120 | 0.199931 | 0.269876 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.092278 | 0.200080 | 0.270785 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.089550 | 0.201355 | 0.251982 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.090980 | 0.202489 | 0.266179 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.088985 | 0.203117 | 0.260892 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.144620 | 0.319113 | 0.438562 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.147674 | 0.323560 | 0.443357 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.089886 | 0.203086 | 0.263823 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.091065 | 0.207143 | 0.268682 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.089926 | 0.194504 | 0.249801 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.091764 | 0.197183 | 0.265090 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.090269 | 0.199777 | 0.256841 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.089583 | 0.202867 | 0.261526 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.092489 | 0.197403 | 0.252489 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.088329 | 0.200064 | 0.263516 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.089703 | 0.201760 | 0.267027 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.088928 | 0.205388 | 0.254309 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.123803 | 0.266349 | 0.384177 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.096946 | 0.226931 | 0.321821 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.092347 | 0.197721 | 0.277846 | — | — | — |
| optional_test_static_properties.test | RUN | 0.213786 | 0.460229 | 0.671424 | 0.001705 | 0.001684 | 0.001615 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.098131 | 0.219874 | 0.292931 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.098613 | 0.226274 | 0.281923 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.091926 | 0.214266 | 0.281406 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.111645 | 0.271905 | 0.374543 | 0.001644 | 0.001486 | 0.001462 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.110821 | 0.276335 | 0.344539 | 0.001185 | 0.001496 | 0.001520 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.110274 | 0.268207 | 0.369605 | 0.001344 | 0.001537 | 0.001324 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.111336 | 0.283811 | 0.357147 | 0.001350 | 0.001886 | 0.001733 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.088835 | 0.186614 | 0.249141 | 0.001226 | 0.001312 | 0.001156 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.061945 | 0.171575 | 0.233641 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.004×, 1.011× | 1.010× |
| clang | 1.017× | 1.017×, 1.017× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001054s | 0.001039s | 0.001049s | byte equality observed |
| optional_test_assign.test | 10 | 0.000968s | 0.000970s | 0.000980s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000973s | 0.000948s | 0.000977s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000980s | 0.000972s | 0.001022s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000968s | 0.000972s | 0.000962s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000946s | 0.001020s | 0.000939s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000973s | 0.000988s | 0.000954s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001008s | 0.000972s | 0.000988s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000981s | 0.000957s | 0.000971s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000965s | 0.000964s | 0.000974s | byte equality observed |
| optional_test_hash.test | 10 | 0.000981s | 0.000967s | 0.001016s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000962s | 0.001002s | 0.000984s | byte equality observed |
| optional_test_io.test | 10 | 0.000988s | 0.001009s | 0.000971s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000962s | 0.000953s | 0.000975s | byte equality observed |
| optional_test_map.test | 10 | 0.000968s | 0.000970s | 0.000977s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000955s | 0.000979s | 0.001016s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000977s | 0.000997s | 0.000994s | byte equality observed |
| optional_test_move.test | 10 | 0.000968s | 0.000955s | 0.000963s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000983s | 0.000960s | 0.000978s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000462s | 0.000469s | 0.000968s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000997s | 0.000976s | 0.000963s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000984s | 0.000996s | 0.000995s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000977s | 0.000995s | 0.000981s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000982s | 0.000971s | 0.000965s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000960s | 0.001001s | 0.001002s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000978s | 0.000973s | 0.001020s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000965s | 0.000961s | 0.000969s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000966s | 0.000980s | 0.000965s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000964s | 0.000970s | 0.001000s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001022s | 0.001012s | 0.001011s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000986s | 0.000988s | 0.000981s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000992s | 0.000988s | 0.000975s | byte equality observed |
| optional_test_swap.test | 10 | 0.000974s | 0.000982s | 0.000991s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000970s | 0.000952s | 0.001003s | byte equality observed |
| optional_test_tie.test | 10 | 0.000953s | 0.000990s | 0.000963s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001002s | 0.001023s | 0.000998s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000942s | 0.000966s | 0.000963s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000948s | 0.000938s | 0.000983s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000955s | 0.000950s | 0.000977s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
