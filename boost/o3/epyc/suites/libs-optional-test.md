# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.357712 | 2.082293 | 1.432279 | 0.002316 | 0.002100 | 0.002348 |
| optional_test_assign.test | RUN | 0.198111 | 0.459030 | 0.712820 | 0.001992 | 0.001652 | 0.002160 |
| optional_test_swap.test | RUN | 0.205321 | 0.566250 | 0.712391 | 0.001783 | 0.002164 | 0.001727 |
| optional_test_constexpr.test | COMPILE | 0.142016 | 0.311616 | 0.426834 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.210294 | 0.735838 | 0.705792 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.135978 | 0.314515 | 0.433391 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.221908 | 0.582778 | 0.795789 | 0.001982 | 0.001966 | 0.002181 |
| optional_test_constructors.test | RUN | 0.446028 | 2.150870 | 2.075876 | 0.002164 | 0.002084 | 0.001949 |
| optional_test_convert_from_T.test | RUN | 0.216241 | 0.491857 | 0.738984 | 0.001944 | 0.002060 | 0.002130 |
| optional_test_convert_assign.test | RUN | 0.189082 | 0.462072 | 0.666382 | 0.001898 | 0.001949 | 0.002002 |
| optional_test_empty_braces.test | RUN | 0.198511 | 0.477538 | 0.706445 | 0.002234 | 0.002134 | 0.002146 |
| optional_test_make_optional.test | RUN | 0.287234 | 0.693487 | 1.058015 | 0.001998 | 0.002036 | 0.002116 |
| optional_test_flat_map.test | RUN | 0.290266 | 0.840805 | 1.154726 | 0.001693 | 0.001824 | 0.001943 |
| optional_test_hash.test | RUN | 0.259097 | 0.672754 | 0.912052 | 0.002263 | 0.002050 | 0.002124 |
| optional_test_map.test | RUN | 0.287979 | 0.802693 | 1.199657 | 0.002070 | 0.001856 | 0.002158 |
| optional_test_tie.test | RUN | 0.214326 | 0.537870 | 0.732272 | 0.002045 | 0.001769 | 0.002061 |
| optional_test_ranges_find.test | RUN | 0.193255 | 0.444555 | 0.678307 | 0.001865 | 0.002197 | 0.002114 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.237009 | 1.300726 | 0.904829 | 0.002184 | 0.002138 | 0.002162 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.209729 | 0.557135 | 0.731737 | 0.001955 | 0.001970 | 0.002038 |
| optional_test_ref_assign_const_int.test | RUN | 0.205643 | 0.570805 | 0.723708 | 0.001847 | 0.001866 | 0.002010 |
| optional_test_ref_converting_ctor.test | RUN | 0.218103 | 0.786173 | 0.799981 | 0.001961 | 0.002326 | 0.002148 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.196308 | 0.528735 | 0.730184 | 0.002061 | 0.001600 | 0.002120 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.197099 | 0.480636 | 0.659080 | 0.001879 | 0.001889 | 0.002160 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.191649 | 0.493422 | 0.689815 | 0.001964 | 0.001904 | 0.002212 |
| optional_test_ref_portable_minimum.test | RUN | 0.716659 | 2.575581 | 2.421239 | 0.002065 | 0.002098 | 0.002252 |
| optional_test_ref_move.test | RUN | 0.210660 | 0.513202 | 0.729115 | 0.002061 | 0.002006 | 0.002144 |
| optional_test_ref_to_val.test | RUN | 0.243811 | 1.033503 | 1.010876 | 0.002229 | 0.001990 | 0.001773 |
| optional_test_inplace_factory.test | RUN | 0.249725 | 0.935936 | 0.888279 | 0.002110 | 0.002099 | 0.001972 |
| optional_test_io.test | RUN | 0.241866 | 1.021024 | 0.929525 | 0.002186 | 0.002128 | 0.001737 |
| optional_test_move.test | RUN | 0.229463 | 0.705490 | 0.764807 | 0.001812 | 0.001802 | 0.001975 |
| optional_test_noexcept_move.test | RUN | 0.138581 | 0.309966 | 0.427410 | 0.000799 | 0.000982 | 0.001772 |
| optional_test_cmp_none.test | RUN | 0.199561 | 0.498595 | 0.651182 | 0.001992 | 0.002216 | 0.002261 |
| optional_test_value_access.test | RUN | 0.231223 | 0.816992 | 0.917357 | 0.002088 | 0.001837 | 0.001922 |
| optional_test_emplace.test | RUN | 0.237517 | 0.793950 | 0.947447 | 0.002002 | 0.001979 | 0.001990 |
| optional_test_minimum_requirements.test | RUN | 0.216893 | 0.629329 | 0.806158 | 0.001896 | 0.002002 | 0.002281 |
| optional_test_msvc_bug_workaround.test | RUN | 0.198315 | 0.451504 | 0.693159 | 0.001988 | 0.002214 | 0.002053 |
| optional_test_member_T.test | RUN | 0.192089 | 0.444002 | 0.678816 | 0.001923 | 0.002057 | 0.002096 |
| optional_test_tc_base.test | RUN | 0.200588 | 0.453624 | 0.682845 | 0.001714 | 0.001854 | 0.001989 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.150252 | 0.324837 | 0.448429 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.142494 | 0.319892 | 0.418424 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.126269 | 0.286907 | 0.381104 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.177791 | 0.396887 | 0.631809 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.129055 | 0.289125 | 0.431082 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.129047 | 0.301433 | 0.414943 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.136264 | 0.293593 | 0.429944 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.132734 | 0.289052 | 0.409351 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.131080 | 0.289837 | 0.413275 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.132097 | 0.286758 | 0.421239 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.133541 | 0.289681 | 0.411841 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.218075 | 0.461529 | 0.679424 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.208886 | 0.459064 | 0.713480 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.128164 | 0.283068 | 0.424475 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.140512 | 0.303243 | 0.431939 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.127301 | 0.290290 | 0.396526 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.130769 | 0.294075 | 0.427514 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.132475 | 0.292320 | 0.433855 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.133730 | 0.294376 | 0.416988 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.135705 | 0.300048 | 0.411843 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.128097 | 0.263886 | 0.424811 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.127625 | 0.264602 | 0.414463 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.132403 | 0.286940 | 0.426983 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.174912 | 0.388576 | 0.606070 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.139443 | 0.322485 | 0.505963 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.135423 | 0.293725 | 0.439163 | — | — | — |
| optional_test_static_properties.test | RUN | 0.312244 | 0.667082 | 1.099083 | 0.002100 | 0.002216 | 0.002104 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.135797 | 0.312322 | 0.448296 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.144373 | 0.332077 | 0.475462 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.133434 | 0.311228 | 0.444439 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.160678 | 0.390608 | 0.586680 | 0.002146 | 0.001974 | 0.001427 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.157999 | 0.397966 | 0.559956 | 0.002016 | 0.002044 | 0.001709 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.160153 | 0.381650 | 0.575062 | 0.001692 | 0.001816 | 0.001807 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.158639 | 0.386360 | 0.548823 | 0.001602 | 0.002292 | 0.002179 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.131351 | 0.255592 | 0.377353 | 0.001501 | 0.001687 | 0.001390 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.100148 | 0.266444 | 0.347751 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 1.001×, 0.998× | 0.991× |
| clang | 1.013× | 1.010×, 1.016× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001308s | 0.001326s | 0.001319s | byte equality observed |
| optional_test_assign.test | 10 | 0.001212s | 0.001217s | 0.001276s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001244s | 0.001269s | 0.001248s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001282s | 0.001263s | 0.001304s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001285s | 0.001251s | 0.001236s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001257s | 0.001216s | 0.001206s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001232s | 0.001249s | 0.001192s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001256s | 0.001286s | 0.001293s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001248s | 0.001237s | 0.001260s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001275s | 0.001272s | 0.001261s | byte equality observed |
| optional_test_hash.test | 10 | 0.001247s | 0.001212s | 0.001251s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001227s | 0.001242s | 0.001271s | byte equality observed |
| optional_test_io.test | 10 | 0.001305s | 0.001313s | 0.001255s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001273s | 0.001230s | 0.001239s | byte equality observed |
| optional_test_map.test | 10 | 0.001235s | 0.001264s | 0.001234s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001268s | 0.001224s | 0.001266s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001295s | 0.001285s | 0.001268s | byte equality observed |
| optional_test_move.test | 10 | 0.001233s | 0.001234s | 0.001269s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001255s | 0.001232s | 0.001239s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000597s | 0.000598s | 0.001221s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001218s | 0.001230s | 0.001217s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001201s | 0.001251s | 0.001240s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001228s | 0.001288s | 0.001215s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001269s | 0.001228s | 0.001255s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001255s | 0.001254s | 0.001252s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001263s | 0.001298s | 0.001262s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001289s | 0.001239s | 0.001235s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001264s | 0.001249s | 0.001195s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001267s | 0.001241s | 0.001222s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001295s | 0.001261s | 0.001297s | byte equality observed |
| optional_test_ref_to_val.test | 9 | 0.001241s | 0.001255s | 0.001201s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001252s | 0.001230s | 0.001228s | byte equality observed |
| optional_test_swap.test | 10 | 0.001282s | 0.001253s | 0.001230s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001239s | 0.001238s | 0.001288s | byte equality observed |
| optional_test_tie.test | 10 | 0.001252s | 0.001310s | 0.001248s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001281s | 0.001295s | 0.001239s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001197s | 0.001229s | 0.001226s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001203s | 0.001223s | 0.001259s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001203s | 0.001195s | 0.001233s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
