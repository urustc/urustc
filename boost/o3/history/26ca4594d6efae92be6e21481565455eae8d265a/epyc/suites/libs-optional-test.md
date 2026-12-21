# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.356837 | 2.044190 | 1.429740 | 0.002232 | 0.002320 | 0.002267 |
| optional_test_assign.test | RUN | 0.186445 | 0.443218 | 0.693542 | 0.002084 | 0.002178 | 0.001715 |
| optional_test_swap.test | RUN | 0.199459 | 0.539027 | 0.746856 | 0.001782 | 0.002158 | 0.001649 |
| optional_test_constexpr.test | COMPILE | 0.136476 | 0.302587 | 0.458149 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.205851 | 0.723041 | 0.727468 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.131339 | 0.302731 | 0.451231 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.214513 | 0.564002 | 0.838212 | 0.002462 | 0.002194 | 0.001840 |
| optional_test_constructors.test | RUN | 0.446619 | 2.082138 | 2.057291 | 0.002088 | 0.001705 | 0.002118 |
| optional_test_convert_from_T.test | RUN | 0.192425 | 0.466635 | 0.735271 | 0.002006 | 0.002091 | 0.001951 |
| optional_test_convert_assign.test | RUN | 0.207966 | 0.441791 | 0.717932 | 0.001882 | 0.002028 | 0.002056 |
| optional_test_empty_braces.test | RUN | 0.193681 | 0.455095 | 0.674508 | 0.002115 | 0.002213 | 0.002118 |
| optional_test_make_optional.test | RUN | 0.262608 | 0.692730 | 1.052850 | 0.002150 | 0.001878 | 0.002110 |
| optional_test_flat_map.test | RUN | 0.294299 | 0.778982 | 1.143817 | 0.001941 | 0.001912 | 0.002136 |
| optional_test_hash.test | RUN | 0.245042 | 0.642450 | 0.858806 | 0.001818 | 0.002203 | 0.002078 |
| optional_test_map.test | RUN | 0.289883 | 0.768320 | 1.200471 | 0.002065 | 0.001958 | 0.001934 |
| optional_test_tie.test | RUN | 0.209110 | 0.496775 | 0.701702 | 0.002102 | 0.002005 | 0.002050 |
| optional_test_ranges_find.test | RUN | 0.191829 | 0.434635 | 0.693941 | 0.002048 | 0.001924 | 0.002090 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.252737 | 1.282614 | 0.894306 | 0.001875 | 0.001916 | 0.001986 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.204406 | 0.550375 | 0.673924 | 0.001944 | 0.002132 | 0.002058 |
| optional_test_ref_assign_const_int.test | RUN | 0.214420 | 0.568659 | 0.762623 | 0.001569 | 0.001943 | 0.002116 |
| optional_test_ref_converting_ctor.test | RUN | 0.231202 | 0.793288 | 0.846961 | 0.002034 | 0.002198 | 0.001922 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.194003 | 0.508200 | 0.697997 | 0.001920 | 0.002189 | 0.002046 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.196202 | 0.485489 | 0.649112 | 0.001908 | 0.001823 | 0.001796 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.197253 | 0.494324 | 0.640431 | 0.002004 | 0.001990 | 0.002156 |
| optional_test_ref_portable_minimum.test | RUN | 0.683336 | 2.531180 | 2.444695 | 0.001803 | 0.002185 | 0.002188 |
| optional_test_ref_move.test | RUN | 0.205952 | 0.512365 | 0.755866 | 0.002085 | 0.002072 | 0.002050 |
| optional_test_ref_to_val.test | RUN | 0.246496 | 1.004221 | 0.976279 | 0.001914 | 0.001830 | 0.001920 |
| optional_test_inplace_factory.test | RUN | 0.258895 | 0.924778 | 0.887620 | 0.001882 | 0.001762 | 0.002130 |
| optional_test_io.test | RUN | 0.243614 | 0.997418 | 0.898817 | 0.001872 | 0.001966 | 0.002038 |
| optional_test_move.test | RUN | 0.227143 | 0.710292 | 0.804841 | 0.001916 | 0.002256 | 0.001701 |
| optional_test_noexcept_move.test | RUN | 0.136592 | 0.319470 | 0.473860 | 0.000698 | 0.000781 | 0.001451 |
| optional_test_cmp_none.test | RUN | 0.197895 | 0.487525 | 0.657044 | 0.001926 | 0.002174 | 0.002065 |
| optional_test_value_access.test | RUN | 0.240999 | 0.806299 | 0.887971 | 0.002020 | 0.001923 | 0.001945 |
| optional_test_emplace.test | RUN | 0.226105 | 0.807228 | 0.918957 | 0.002187 | 0.001782 | 0.001647 |
| optional_test_minimum_requirements.test | RUN | 0.220994 | 0.640559 | 0.813104 | 0.001885 | 0.001944 | 0.001868 |
| optional_test_msvc_bug_workaround.test | RUN | 0.199131 | 0.462178 | 0.685945 | 0.001909 | 0.002126 | 0.002082 |
| optional_test_member_T.test | RUN | 0.191768 | 0.450487 | 0.653020 | 0.002054 | 0.001902 | 0.001925 |
| optional_test_tc_base.test | RUN | 0.198658 | 0.458836 | 0.698529 | 0.001881 | 0.002164 | 0.001840 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.148635 | 0.324855 | 0.479933 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.138343 | 0.311574 | 0.440038 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.120065 | 0.284426 | 0.382246 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.172612 | 0.398864 | 0.634300 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.125774 | 0.289374 | 0.428494 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.125898 | 0.288557 | 0.423417 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.128919 | 0.303583 | 0.432336 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.128940 | 0.285835 | 0.414655 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.125274 | 0.293224 | 0.412154 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.127285 | 0.281533 | 0.418233 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.123286 | 0.295530 | 0.417691 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.209066 | 0.442744 | 0.695450 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.202080 | 0.453363 | 0.699998 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.121137 | 0.280765 | 0.418304 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.133331 | 0.301051 | 0.428311 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.123349 | 0.276591 | 0.382582 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.126189 | 0.280017 | 0.414003 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.124572 | 0.284486 | 0.419780 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.125701 | 0.295587 | 0.410498 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.125649 | 0.279196 | 0.411008 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.123469 | 0.276150 | 0.413274 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.123129 | 0.288716 | 0.411701 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.122641 | 0.284905 | 0.411610 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.169724 | 0.382375 | 0.602979 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.137490 | 0.319211 | 0.503272 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.128010 | 0.292805 | 0.432573 | — | — | — |
| optional_test_static_properties.test | RUN | 0.298019 | 0.676348 | 1.074044 | 0.001832 | 0.002270 | 0.002125 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.132214 | 0.317563 | 0.454788 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.138084 | 0.320203 | 0.453856 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.128409 | 0.310287 | 0.445115 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.151265 | 0.382221 | 0.585606 | 0.001692 | 0.002132 | 0.001812 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.149634 | 0.388719 | 0.592059 | 0.001566 | 0.001984 | 0.001754 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.154072 | 0.405483 | 0.550546 | 0.001699 | 0.001888 | 0.001828 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.156253 | 0.400560 | 0.542221 | 0.001967 | 0.002356 | 0.001994 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.110620 | 0.264890 | 0.360238 | 0.001390 | 0.001612 | 0.001355 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.064378 | 0.252821 | 0.381054 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.980×, 0.998× | 0.984× |
| clang | 1.010× | 1.018×, 1.002× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001282s | 0.001305s | 0.001301s | byte equality observed |
| optional_test_assign.test | 10 | 0.001200s | 0.001260s | 0.001219s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001229s | 0.001208s | 0.001252s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001259s | 0.001215s | 0.001224s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001221s | 0.001243s | 0.001254s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001226s | 0.001214s | 0.001217s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001289s | 0.001195s | 0.001259s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001286s | 0.001248s | 0.001274s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001224s | 0.001245s | 0.001205s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001277s | 0.001258s | 0.001256s | byte equality observed |
| optional_test_hash.test | 10 | 0.001229s | 0.001231s | 0.001197s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001253s | 0.001225s | 0.001230s | byte equality observed |
| optional_test_io.test | 10 | 0.001246s | 0.001281s | 0.001251s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001231s | 0.001212s | 0.001213s | byte equality observed |
| optional_test_map.test | 10 | 0.001211s | 0.001198s | 0.001238s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001256s | 0.001175s | 0.001210s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001269s | 0.001239s | 0.001236s | byte equality observed |
| optional_test_move.test | 10 | 0.001238s | 0.001234s | 0.001270s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001230s | 0.001238s | 0.001216s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000588s | 0.000589s | 0.001182s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001217s | 0.001225s | 0.001216s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001243s | 0.001276s | 0.001205s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001250s | 0.001244s | 0.001205s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001251s | 0.001234s | 0.001262s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001251s | 0.001227s | 0.001219s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001235s | 0.001267s | 0.001255s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001232s | 0.001218s | 0.001225s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001278s | 0.001227s | 0.001210s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001227s | 0.001245s | 0.001252s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001252s | 0.001241s | 0.001300s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001265s | 0.001224s | 0.001250s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001214s | 0.001229s | 0.001231s | byte equality observed |
| optional_test_swap.test | 10 | 0.001242s | 0.001178s | 0.001238s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001262s | 0.001175s | 0.001236s | byte equality observed |
| optional_test_tie.test | 10 | 0.001265s | 0.001232s | 0.001270s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001273s | 0.001254s | 0.001246s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001201s | 0.001190s | 0.001161s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001205s | 0.001212s | 0.001233s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001205s | 0.001192s | 0.001214s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
