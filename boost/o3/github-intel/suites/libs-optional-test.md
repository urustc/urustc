# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.299424 | 1.836286 | 1.043007 | 0.001772 | 0.001897 | 0.001795 |
| optional_test_assign.test | RUN | 0.154955 | 0.384858 | 0.466741 | 0.001632 | 0.001827 | 0.001555 |
| optional_test_swap.test | RUN | 0.171515 | 0.485319 | 0.505716 | 0.001546 | 0.001670 | 0.001438 |
| optional_test_constexpr.test | COMPILE | 0.110885 | 0.257870 | 0.293537 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.163142 | 0.630288 | 0.476666 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.109242 | 0.259265 | 0.283767 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.174734 | 0.497665 | 0.550479 | 0.001698 | 0.001842 | 0.001718 |
| optional_test_constructors.test | RUN | 0.353788 | 1.831361 | 1.494214 | 0.001544 | 0.001632 | 0.001694 |
| optional_test_convert_from_T.test | RUN | 0.172798 | 0.412664 | 0.502542 | 0.001702 | 0.001682 | 0.001530 |
| optional_test_convert_assign.test | RUN | 0.154362 | 0.378902 | 0.469378 | 0.001594 | 0.001432 | 0.001691 |
| optional_test_empty_braces.test | RUN | 0.160329 | 0.391789 | 0.471248 | 0.001606 | 0.001718 | 0.001738 |
| optional_test_make_optional.test | RUN | 0.224185 | 0.604691 | 0.757613 | 0.001687 | 0.001492 | 0.001645 |
| optional_test_flat_map.test | RUN | 0.237672 | 0.709386 | 0.850005 | 0.001478 | 0.001478 | 0.001675 |
| optional_test_hash.test | RUN | 0.195236 | 0.564267 | 0.636198 | 0.001550 | 0.001679 | 0.001514 |
| optional_test_map.test | RUN | 0.242547 | 0.681391 | 0.873238 | 0.001642 | 0.001548 | 0.001711 |
| optional_test_tie.test | RUN | 0.171745 | 0.439450 | 0.517655 | 0.001339 | 0.001529 | 0.001736 |
| optional_test_ranges_find.test | RUN | 0.152372 | 0.370995 | 0.450192 | 0.001752 | 0.001545 | 0.001534 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.208330 | 1.122888 | 0.665664 | 0.001754 | 0.001733 | 0.001646 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.165023 | 0.469740 | 0.506536 | 0.001640 | 0.001699 | 0.001554 |
| optional_test_ref_assign_const_int.test | RUN | 0.169274 | 0.486627 | 0.501332 | 0.001680 | 0.001811 | 0.001618 |
| optional_test_ref_converting_ctor.test | RUN | 0.198594 | 0.674483 | 0.561061 | 0.001496 | 0.001730 | 0.001673 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.162709 | 0.447826 | 0.507438 | 0.001598 | 0.001644 | 0.001708 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.156207 | 0.418939 | 0.472171 | 0.001707 | 0.001675 | 0.001539 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.155177 | 0.413030 | 0.467029 | 0.001824 | 0.001609 | 0.001634 |
| optional_test_ref_portable_minimum.test | RUN | 0.584508 | 2.248662 | 1.751433 | 0.001713 | 0.001802 | 0.001634 |
| optional_test_ref_move.test | RUN | 0.166892 | 0.429997 | 0.492740 | 0.001729 | 0.001758 | 0.001671 |
| optional_test_ref_to_val.test | RUN | 0.203868 | 0.898890 | 0.699630 | 0.001626 | 0.001478 | 0.001575 |
| optional_test_inplace_factory.test | RUN | 0.207940 | 0.804671 | 0.630865 | 0.001757 | 0.001546 | 0.001535 |
| optional_test_io.test | RUN | 0.202326 | 0.889804 | 0.662520 | 0.001698 | 0.001786 | 0.001715 |
| optional_test_move.test | RUN | 0.183925 | 0.600488 | 0.579510 | 0.001468 | 0.001757 | 0.001676 |
| optional_test_noexcept_move.test | RUN | 0.112172 | 0.257982 | 0.287379 | 0.000648 | 0.000671 | 0.001388 |
| optional_test_cmp_none.test | RUN | 0.161405 | 0.410804 | 0.472100 | 0.001772 | 0.001752 | 0.001609 |
| optional_test_value_access.test | RUN | 0.196123 | 0.717184 | 0.655201 | 0.001758 | 0.001559 | 0.001790 |
| optional_test_emplace.test | RUN | 0.195093 | 0.708068 | 0.659548 | 0.001852 | 0.001647 | 0.001505 |
| optional_test_minimum_requirements.test | RUN | 0.176580 | 0.556040 | 0.565055 | 0.001750 | 0.001755 | 0.001797 |
| optional_test_msvc_bug_workaround.test | RUN | 0.155978 | 0.387700 | 0.487243 | 0.001665 | 0.001498 | 0.001643 |
| optional_test_member_T.test | RUN | 0.152175 | 0.375407 | 0.454476 | 0.001680 | 0.001531 | 0.001747 |
| optional_test_tc_base.test | RUN | 0.156630 | 0.384228 | 0.471015 | 0.001604 | 0.001750 | 0.001491 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.117537 | 0.263478 | 0.310610 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.110302 | 0.261945 | 0.291751 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.101749 | 0.234550 | 0.268229 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.142633 | 0.329052 | 0.421518 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.100200 | 0.244300 | 0.275244 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.104901 | 0.241017 | 0.267851 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.106303 | 0.246964 | 0.275520 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.105722 | 0.234907 | 0.273506 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.100722 | 0.235720 | 0.268322 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.102277 | 0.237091 | 0.262777 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.102420 | 0.239789 | 0.265570 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.166726 | 0.375500 | 0.467799 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.169177 | 0.376606 | 0.465055 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.101619 | 0.235216 | 0.260715 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.106775 | 0.246053 | 0.275646 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.099808 | 0.233303 | 0.246400 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.103080 | 0.235021 | 0.274294 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.102492 | 0.236238 | 0.271940 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.103241 | 0.236025 | 0.268610 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.102115 | 0.234285 | 0.275180 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.100823 | 0.237305 | 0.277766 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.100741 | 0.243764 | 0.263160 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.101040 | 0.236592 | 0.276831 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.138637 | 0.317874 | 0.401460 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.111018 | 0.260839 | 0.336324 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.104507 | 0.243144 | 0.281404 | — | — | — |
| optional_test_static_properties.test | RUN | 0.237482 | 0.536835 | 0.709184 | 0.001718 | 0.001765 | 0.001682 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.107590 | 0.260577 | 0.297369 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.109706 | 0.262249 | 0.304864 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.105495 | 0.248812 | 0.287381 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.125675 | 0.323365 | 0.390018 | 0.001662 | 0.001669 | 0.001601 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.124055 | 0.316053 | 0.385332 | 0.001673 | 0.001563 | 0.001669 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.124650 | 0.308064 | 0.389241 | 0.001309 | 0.001555 | 0.001367 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.123557 | 0.328760 | 0.386532 | 0.001263 | 0.001794 | 0.001756 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.098714 | 0.202501 | 0.284660 | 0.001210 | 0.001250 | 0.001164 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.051624 | 0.199867 | 0.245506 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.984×, 1.002× | 1.010× |
| clang | 0.999× | 1.000×, 0.999× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001113s | 0.001085s | 0.001105s | byte equality observed |
| optional_test_assign.test | 10 | 0.001056s | 0.001051s | 0.001104s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001050s | 0.001045s | 0.001045s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001074s | 0.001105s | 0.001048s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001058s | 0.001025s | 0.001084s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001061s | 0.001043s | 0.001051s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001078s | 0.001063s | 0.001061s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001082s | 0.001106s | 0.001074s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001061s | 0.001045s | 0.001051s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001065s | 0.001007s | 0.001025s | byte equality observed |
| optional_test_hash.test | 10 | 0.001082s | 0.001057s | 0.001059s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001040s | 0.001080s | 0.001026s | byte equality observed |
| optional_test_io.test | 10 | 0.001076s | 0.001066s | 0.001086s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001040s | 0.001051s | 0.001029s | byte equality observed |
| optional_test_map.test | 10 | 0.001036s | 0.001056s | 0.001044s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001094s | 0.001060s | 0.001021s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001057s | 0.001062s | 0.001080s | byte equality observed |
| optional_test_move.test | 10 | 0.001081s | 0.001015s | 0.001058s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001052s | 0.001060s | 0.001014s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000492s | 0.000469s | 0.001007s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001052s | 0.001027s | 0.001036s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001068s | 0.001036s | 0.001040s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001045s | 0.001061s | 0.001069s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001063s | 0.001079s | 0.001027s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001038s | 0.001103s | 0.001050s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001043s | 0.001030s | 0.001026s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001042s | 0.001064s | 0.001008s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001046s | 0.001037s | 0.001020s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001086s | 0.001078s | 0.001062s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001125s | 0.001019s | 0.001063s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001070s | 0.001055s | 0.001023s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001041s | 0.001074s | 0.001025s | byte equality observed |
| optional_test_swap.test | 10 | 0.001102s | 0.001089s | 0.001020s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001067s | 0.001062s | 0.001079s | byte equality observed |
| optional_test_tie.test | 10 | 0.001041s | 0.001045s | 0.001069s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001100s | 0.001109s | 0.001084s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001034s | 0.000991s | 0.001008s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001030s | 0.001044s | 0.001058s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001036s | 0.001027s | 0.001015s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
