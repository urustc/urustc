# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.328905 | 2.027270 | 1.405009 | 0.001978 | 0.002077 | 0.002246 |
| optional_test_assign.test | RUN | 0.183943 | 0.445943 | 0.682121 | 0.002025 | 0.002235 | 0.002126 |
| optional_test_swap.test | RUN | 0.200427 | 0.533136 | 0.765391 | 0.001702 | 0.001992 | 0.001963 |
| optional_test_constexpr.test | COMPILE | 0.134757 | 0.299505 | 0.454282 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.192969 | 0.719195 | 0.695783 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.131986 | 0.300396 | 0.432271 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.213678 | 0.561844 | 0.810510 | 0.001874 | 0.001970 | 0.002065 |
| optional_test_constructors.test | RUN | 0.437154 | 2.086071 | 2.038696 | 0.001679 | 0.001754 | 0.002010 |
| optional_test_convert_from_T.test | RUN | 0.194865 | 0.484849 | 0.723538 | 0.001784 | 0.002133 | 0.001896 |
| optional_test_convert_assign.test | RUN | 0.207715 | 0.439028 | 0.703092 | 0.001973 | 0.001926 | 0.002011 |
| optional_test_empty_braces.test | RUN | 0.185730 | 0.449705 | 0.718489 | 0.002055 | 0.001976 | 0.002120 |
| optional_test_make_optional.test | RUN | 0.265471 | 0.672628 | 1.077590 | 0.002092 | 0.001512 | 0.002245 |
| optional_test_flat_map.test | RUN | 0.293881 | 0.785961 | 1.217873 | 0.001796 | 0.001791 | 0.002066 |
| optional_test_hash.test | RUN | 0.233964 | 0.650382 | 0.801862 | 0.001956 | 0.001939 | 0.002082 |
| optional_test_map.test | RUN | 0.274861 | 0.775869 | 1.190502 | 0.001888 | 0.001779 | 0.001578 |
| optional_test_tie.test | RUN | 0.201365 | 0.511293 | 0.724026 | 0.001937 | 0.001813 | 0.001966 |
| optional_test_ranges_find.test | RUN | 0.186510 | 0.438470 | 0.656767 | 0.001920 | 0.001942 | 0.001932 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.224269 | 1.266438 | 0.975519 | 0.001798 | 0.001866 | 0.002030 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.203192 | 0.545260 | 0.689974 | 0.001930 | 0.001977 | 0.002126 |
| optional_test_ref_assign_const_int.test | RUN | 0.195350 | 0.554260 | 0.751630 | 0.001817 | 0.001748 | 0.002114 |
| optional_test_ref_converting_ctor.test | RUN | 0.208977 | 0.774028 | 0.820697 | 0.002036 | 0.002200 | 0.001831 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.203973 | 0.508023 | 0.657170 | 0.001930 | 0.001941 | 0.002001 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.180797 | 0.483021 | 0.659849 | 0.002080 | 0.001854 | 0.002026 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.193059 | 0.485796 | 0.658387 | 0.001880 | 0.002020 | 0.002224 |
| optional_test_ref_portable_minimum.test | RUN | 0.680428 | 2.494195 | 2.358461 | 0.002065 | 0.001974 | 0.001910 |
| optional_test_ref_move.test | RUN | 0.197078 | 0.497134 | 0.720132 | 0.001922 | 0.002039 | 0.002080 |
| optional_test_ref_to_val.test | RUN | 0.231575 | 0.999911 | 1.037398 | 0.002035 | 0.001948 | 0.001806 |
| optional_test_inplace_factory.test | RUN | 0.234577 | 0.907057 | 0.893891 | 0.001964 | 0.001872 | 0.001894 |
| optional_test_io.test | RUN | 0.236078 | 0.992735 | 0.889964 | 0.002102 | 0.002104 | 0.002154 |
| optional_test_move.test | RUN | 0.213786 | 0.676963 | 0.848268 | 0.001793 | 0.002058 | 0.002072 |
| optional_test_noexcept_move.test | RUN | 0.137657 | 0.307662 | 0.441083 | 0.000867 | 0.000820 | 0.002052 |
| optional_test_cmp_none.test | RUN | 0.191268 | 0.488221 | 0.720279 | 0.001872 | 0.002186 | 0.002101 |
| optional_test_value_access.test | RUN | 0.219091 | 0.807239 | 0.868138 | 0.002016 | 0.001942 | 0.002174 |
| optional_test_emplace.test | RUN | 0.227875 | 0.783062 | 0.907508 | 0.002030 | 0.001772 | 0.001980 |
| optional_test_minimum_requirements.test | RUN | 0.208860 | 0.616203 | 0.788121 | 0.001842 | 0.001856 | 0.002182 |
| optional_test_msvc_bug_workaround.test | RUN | 0.193889 | 0.454685 | 0.674571 | 0.001830 | 0.002197 | 0.002133 |
| optional_test_member_T.test | RUN | 0.189781 | 0.437294 | 0.694614 | 0.001740 | 0.001749 | 0.001618 |
| optional_test_tc_base.test | RUN | 0.189820 | 0.443801 | 0.625907 | 0.001876 | 0.001797 | 0.001952 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.141984 | 0.308682 | 0.445421 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.134905 | 0.310895 | 0.411213 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.120069 | 0.277336 | 0.423849 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.175493 | 0.393453 | 0.642770 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.127344 | 0.277985 | 0.410657 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.125246 | 0.292573 | 0.413659 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.127394 | 0.288697 | 0.421500 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.124898 | 0.277713 | 0.415439 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.125369 | 0.284713 | 0.402933 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.126008 | 0.273201 | 0.410557 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.126022 | 0.287276 | 0.417317 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.208163 | 0.448689 | 0.691101 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.206058 | 0.441541 | 0.714621 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.125025 | 0.288315 | 0.399253 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.126706 | 0.291700 | 0.421183 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.124326 | 0.276103 | 0.398297 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.126142 | 0.278275 | 0.416398 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.128757 | 0.285986 | 0.415038 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.128494 | 0.286354 | 0.412774 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.126090 | 0.273566 | 0.412266 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.124811 | 0.279128 | 0.412216 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.123865 | 0.288145 | 0.417603 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.120025 | 0.288986 | 0.413211 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.172712 | 0.362896 | 0.599986 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.136603 | 0.311704 | 0.500581 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.128434 | 0.293008 | 0.412690 | — | — | — |
| optional_test_static_properties.test | RUN | 0.296183 | 0.656567 | 1.099469 | 0.001921 | 0.001890 | 0.002027 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.132797 | 0.305247 | 0.459036 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.137415 | 0.318914 | 0.464552 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.133836 | 0.301195 | 0.432287 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.153041 | 0.371476 | 0.539369 | 0.001918 | 0.001576 | 0.001750 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.151516 | 0.352984 | 0.586915 | 0.001703 | 0.001664 | 0.001954 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.152559 | 0.345909 | 0.583019 | 0.001716 | 0.001990 | 0.001822 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.152120 | 0.389493 | 0.493240 | 0.001974 | 0.001485 | 0.002132 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.092728 | 0.241151 | 0.380005 | 0.001533 | 0.001339 | 0.001324 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.086625 | 0.231735 | 0.344201 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.992×, 1.000× | 1.010× |
| clang | 1.002× | 1.004×, 1.000× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001298s | 0.001253s | 0.001283s | byte equality observed |
| optional_test_assign.test | 10 | 0.001190s | 0.001156s | 0.001243s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001263s | 0.001188s | 0.001214s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001207s | 0.001243s | 0.001221s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001243s | 0.001187s | 0.001280s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001245s | 0.001211s | 0.001219s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001231s | 0.001247s | 0.001207s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001264s | 0.001250s | 0.001240s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001201s | 0.001226s | 0.001249s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001189s | 0.001227s | 0.001188s | byte equality observed |
| optional_test_hash.test | 10 | 0.001255s | 0.001230s | 0.001219s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001233s | 0.001200s | 0.001236s | byte equality observed |
| optional_test_io.test | 10 | 0.001260s | 0.001228s | 0.001189s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001224s | 0.001169s | 0.001218s | byte equality observed |
| optional_test_map.test | 9 | 0.001226s | 0.001180s | 0.001203s | byte equality observed |
| optional_test_member_T.test | 9 | 0.001299s | 0.001186s | 0.001215s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001238s | 0.001283s | 0.001251s | byte equality observed |
| optional_test_move.test | 10 | 0.001230s | 0.001205s | 0.001188s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001219s | 0.001236s | 0.001229s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000566s | 0.000586s | 0.001164s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001190s | 0.001237s | 0.001178s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001206s | 0.001245s | 0.001271s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001223s | 0.001269s | 0.001227s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001253s | 0.001256s | 0.001215s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 7 | 0.001223s | 0.001183s | 0.001250s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 9 | 0.001224s | 0.001267s | 0.001219s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001266s | 0.001211s | 0.001193s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001211s | 0.001198s | 0.001259s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001260s | 0.001225s | 0.001218s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001273s | 0.001265s | 0.001267s | byte equality observed |
| optional_test_ref_to_val.test | 9 | 0.001215s | 0.001206s | 0.001200s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001219s | 0.001219s | 0.001194s | byte equality observed |
| optional_test_swap.test | 10 | 0.001214s | 0.001220s | 0.001225s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001254s | 0.001268s | 0.001237s | byte equality observed |
| optional_test_tie.test | 10 | 0.001221s | 0.001223s | 0.001252s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001258s | 0.001241s | 0.001228s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001191s | 0.001145s | 0.001181s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001268s | 0.001171s | 0.001252s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001211s | 0.001221s | 0.001248s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
