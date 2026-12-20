# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.325859 | 2.037021 | 1.399700 | 0.002152 | 0.002088 | 0.002078 |
| optional_test_assign.test | RUN | 0.183029 | 0.441008 | 0.704987 | 0.001874 | 0.002086 | 0.001978 |
| optional_test_swap.test | RUN | 0.193484 | 0.552529 | 0.755393 | 0.001654 | 0.002032 | 0.001582 |
| optional_test_constexpr.test | COMPILE | 0.139489 | 0.300598 | 0.451460 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.191061 | 0.722166 | 0.726858 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.130396 | 0.306538 | 0.442023 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.212742 | 0.565754 | 0.849374 | 0.001955 | 0.002004 | 0.002076 |
| optional_test_constructors.test | RUN | 0.424326 | 2.099039 | 1.999646 | 0.002018 | 0.001933 | 0.002034 |
| optional_test_convert_from_T.test | RUN | 0.190637 | 0.486997 | 0.720383 | 0.002005 | 0.002039 | 0.001968 |
| optional_test_convert_assign.test | RUN | 0.185666 | 0.446074 | 0.701716 | 0.001873 | 0.001876 | 0.002054 |
| optional_test_empty_braces.test | RUN | 0.199189 | 0.459035 | 0.675856 | 0.001879 | 0.002078 | 0.001994 |
| optional_test_make_optional.test | RUN | 0.264856 | 0.683855 | 1.059679 | 0.002020 | 0.001936 | 0.001984 |
| optional_test_flat_map.test | RUN | 0.279621 | 0.808824 | 1.129402 | 0.001725 | 0.001660 | 0.002050 |
| optional_test_hash.test | RUN | 0.234450 | 0.626671 | 0.889680 | 0.001900 | 0.002238 | 0.001954 |
| optional_test_map.test | RUN | 0.280327 | 0.779875 | 1.210233 | 0.001399 | 0.001856 | 0.001736 |
| optional_test_tie.test | RUN | 0.209090 | 0.500133 | 0.680956 | 0.001941 | 0.001670 | 0.001860 |
| optional_test_ranges_find.test | RUN | 0.192181 | 0.434442 | 0.679495 | 0.001738 | 0.001817 | 0.001590 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.233098 | 1.269830 | 0.922264 | 0.001965 | 0.001909 | 0.001970 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.196282 | 0.541432 | 0.701674 | 0.001843 | 0.001928 | 0.001967 |
| optional_test_ref_assign_const_int.test | RUN | 0.198947 | 0.558355 | 0.752757 | 0.002057 | 0.001764 | 0.001796 |
| optional_test_ref_converting_ctor.test | RUN | 0.212367 | 0.793689 | 0.823408 | 0.002065 | 0.002056 | 0.002021 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.198099 | 0.508801 | 0.663720 | 0.001950 | 0.002082 | 0.002174 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.198378 | 0.483574 | 0.668965 | 0.001865 | 0.001738 | 0.001867 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.197270 | 0.470888 | 0.653634 | 0.001798 | 0.002088 | 0.001968 |
| optional_test_ref_portable_minimum.test | RUN | 0.690919 | 2.548749 | 2.383681 | 0.001782 | 0.002074 | 0.002014 |
| optional_test_ref_move.test | RUN | 0.200686 | 0.487768 | 0.726096 | 0.001894 | 0.002224 | 0.001804 |
| optional_test_ref_to_val.test | RUN | 0.245788 | 1.014599 | 1.001183 | 0.002005 | 0.001988 | 0.002016 |
| optional_test_inplace_factory.test | RUN | 0.256787 | 0.918987 | 0.901789 | 0.001733 | 0.001789 | 0.002028 |
| optional_test_io.test | RUN | 0.226481 | 0.988610 | 0.900427 | 0.002050 | 0.001952 | 0.002090 |
| optional_test_move.test | RUN | 0.223747 | 0.686511 | 0.781831 | 0.001721 | 0.002084 | 0.001924 |
| optional_test_noexcept_move.test | RUN | 0.131506 | 0.306656 | 0.425492 | 0.000743 | 0.000804 | 0.001819 |
| optional_test_cmp_none.test | RUN | 0.192345 | 0.469912 | 0.688890 | 0.001770 | 0.002101 | 0.002080 |
| optional_test_value_access.test | RUN | 0.227650 | 0.805131 | 0.876565 | 0.002027 | 0.001926 | 0.002050 |
| optional_test_emplace.test | RUN | 0.232839 | 0.778769 | 0.903148 | 0.001968 | 0.001836 | 0.001794 |
| optional_test_minimum_requirements.test | RUN | 0.213070 | 0.641378 | 0.796860 | 0.001844 | 0.002036 | 0.002142 |
| optional_test_msvc_bug_workaround.test | RUN | 0.181839 | 0.454769 | 0.629610 | 0.001891 | 0.001779 | 0.002048 |
| optional_test_member_T.test | RUN | 0.180315 | 0.441723 | 0.678302 | 0.001860 | 0.001777 | 0.001846 |
| optional_test_tc_base.test | RUN | 0.183812 | 0.443080 | 0.707754 | 0.001798 | 0.002104 | 0.001698 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.139291 | 0.318323 | 0.432184 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.139578 | 0.306319 | 0.437360 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.126675 | 0.280499 | 0.412372 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.172089 | 0.385855 | 0.611380 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.125099 | 0.293468 | 0.414428 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.124385 | 0.289991 | 0.416773 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.128707 | 0.281916 | 0.430241 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.125902 | 0.291080 | 0.408609 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.124027 | 0.280778 | 0.398004 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.125509 | 0.287525 | 0.417112 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.126513 | 0.276762 | 0.405830 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.215544 | 0.451092 | 0.690809 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.209455 | 0.441341 | 0.701700 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.130284 | 0.286332 | 0.419508 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.132525 | 0.292079 | 0.424742 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.123221 | 0.279812 | 0.392871 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.125978 | 0.278455 | 0.411591 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.124740 | 0.281385 | 0.397270 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.124421 | 0.292180 | 0.426060 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.125049 | 0.252820 | 0.411154 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.122629 | 0.254205 | 0.421555 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.125607 | 0.275097 | 0.409649 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.128274 | 0.291671 | 0.415982 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.175096 | 0.371918 | 0.601700 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.138022 | 0.310795 | 0.500909 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.130991 | 0.281359 | 0.437073 | — | — | — |
| optional_test_static_properties.test | RUN | 0.304170 | 0.642667 | 1.078575 | 0.002083 | 0.002125 | 0.002016 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.133516 | 0.315612 | 0.446548 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.134820 | 0.308570 | 0.468437 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.127089 | 0.296804 | 0.441199 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.153025 | 0.370102 | 0.577901 | 0.002030 | 0.001741 | 0.001718 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.151952 | 0.386064 | 0.537418 | 0.001752 | 0.002002 | 0.001787 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.150518 | 0.385047 | 0.587997 | 0.001804 | 0.001712 | 0.001641 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.151208 | 0.385226 | 0.550108 | 0.001547 | 0.001500 | 0.002158 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.122606 | 0.279668 | 0.360861 | 0.001354 | 0.001424 | 0.001315 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.094421 | 0.267156 | 0.354910 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.989×, 0.997× | 1.016× |
| clang | 0.998× | 1.004×, 0.992× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001304s | 0.001300s | 0.001311s | byte equality observed |
| optional_test_assign.test | 10 | 0.001300s | 0.001224s | 0.001262s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001241s | 0.001205s | 0.001187s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001289s | 0.001239s | 0.001226s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001190s | 0.001205s | 0.001157s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001223s | 0.001217s | 0.001217s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001227s | 0.001185s | 0.001261s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001298s | 0.001249s | 0.001293s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001217s | 0.001243s | 0.001218s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001211s | 0.001224s | 0.001224s | byte equality observed |
| optional_test_hash.test | 10 | 0.001238s | 0.001230s | 0.001287s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001220s | 0.001277s | 0.001229s | byte equality observed |
| optional_test_io.test | 10 | 0.001271s | 0.001289s | 0.001256s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001188s | 0.001217s | 0.001263s | byte equality observed |
| optional_test_map.test | 10 | 0.001205s | 0.001234s | 0.001219s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001211s | 0.001245s | 0.001237s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001248s | 0.001293s | 0.001251s | byte equality observed |
| optional_test_move.test | 10 | 0.001278s | 0.001258s | 0.001214s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001272s | 0.001231s | 0.001192s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000579s | 0.000580s | 0.001191s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001240s | 0.001190s | 0.001191s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001245s | 0.001238s | 0.001225s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001236s | 0.001220s | 0.001233s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001260s | 0.001213s | 0.001263s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001231s | 0.001238s | 0.001236s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001256s | 0.001216s | 0.001223s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001256s | 0.001208s | 0.001263s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001272s | 0.001286s | 0.001190s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001244s | 0.001218s | 0.001203s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001259s | 0.001239s | 0.001283s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001212s | 0.001227s | 0.001195s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001233s | 0.001206s | 0.001207s | byte equality observed |
| optional_test_swap.test | 10 | 0.001240s | 0.001146s | 0.001281s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001206s | 0.001171s | 0.001213s | byte equality observed |
| optional_test_tie.test | 10 | 0.001235s | 0.001184s | 0.001193s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001256s | 0.001267s | 0.001221s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001220s | 0.001188s | 0.001229s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001206s | 0.001187s | 0.001208s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001209s | 0.001192s | 0.001181s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
