# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.314212 | 1.863466 | 1.201254 | 0.002235 | 0.001972 | 0.002074 |
| optional_test_assign.test | RUN | 0.172515 | 0.402733 | 0.589308 | 0.002084 | 0.002152 | 0.002091 |
| optional_test_swap.test | RUN | 0.188425 | 0.497403 | 0.614751 | 0.001980 | 0.002078 | 0.001972 |
| optional_test_constexpr.test | COMPILE | 0.124866 | 0.271408 | 0.375376 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.182100 | 0.652378 | 0.576248 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.120221 | 0.276919 | 0.355729 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.196705 | 0.519906 | 0.671279 | 0.001835 | 0.002056 | 0.002167 |
| optional_test_constructors.test | RUN | 0.389931 | 1.894543 | 1.713259 | 0.001924 | 0.001852 | 0.002264 |
| optional_test_convert_from_T.test | RUN | 0.190409 | 0.433048 | 0.609314 | 0.002068 | 0.002123 | 0.001734 |
| optional_test_convert_assign.test | RUN | 0.171942 | 0.410685 | 0.584863 | 0.001729 | 0.001896 | 0.001870 |
| optional_test_empty_braces.test | RUN | 0.173310 | 0.422619 | 0.608155 | 0.002202 | 0.002062 | 0.002072 |
| optional_test_make_optional.test | RUN | 0.238903 | 0.632767 | 0.914682 | 0.002058 | 0.002066 | 0.002154 |
| optional_test_flat_map.test | RUN | 0.255185 | 0.744048 | 0.990280 | 0.001924 | 0.001895 | 0.001728 |
| optional_test_hash.test | RUN | 0.219950 | 0.582582 | 0.717718 | 0.001832 | 0.002015 | 0.001908 |
| optional_test_map.test | RUN | 0.262825 | 0.718451 | 1.038586 | 0.002005 | 0.001925 | 0.001980 |
| optional_test_tie.test | RUN | 0.192584 | 0.465393 | 0.640940 | 0.001936 | 0.002146 | 0.001979 |
| optional_test_ranges_find.test | RUN | 0.167321 | 0.420153 | 0.545486 | 0.001857 | 0.001800 | 0.001740 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.225355 | 1.165742 | 0.783809 | 0.001840 | 0.001895 | 0.002060 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.184792 | 0.495266 | 0.625119 | 0.001933 | 0.002017 | 0.001767 |
| optional_test_ref_assign_const_int.test | RUN | 0.186199 | 0.507766 | 0.587164 | 0.002076 | 0.001835 | 0.002015 |
| optional_test_ref_converting_ctor.test | RUN | 0.217084 | 0.708594 | 0.686725 | 0.001893 | 0.001972 | 0.001889 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.185102 | 0.472350 | 0.591804 | 0.001798 | 0.001809 | 0.002096 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.176471 | 0.439082 | 0.580936 | 0.002190 | 0.001943 | 0.002023 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.181515 | 0.423272 | 0.533063 | 0.002114 | 0.001879 | 0.001732 |
| optional_test_ref_portable_minimum.test | RUN | 0.618312 | 2.309937 | 2.016555 | 0.002070 | 0.002022 | 0.002092 |
| optional_test_ref_move.test | RUN | 0.184821 | 0.454519 | 0.575162 | 0.002059 | 0.002073 | 0.001999 |
| optional_test_ref_to_val.test | RUN | 0.230277 | 0.911781 | 0.817715 | 0.001898 | 0.001746 | 0.001810 |
| optional_test_inplace_factory.test | RUN | 0.231580 | 0.835912 | 0.742672 | 0.001936 | 0.002036 | 0.002018 |
| optional_test_io.test | RUN | 0.217170 | 0.920798 | 0.784194 | 0.002078 | 0.001974 | 0.001946 |
| optional_test_move.test | RUN | 0.203250 | 0.629385 | 0.689497 | 0.001980 | 0.002164 | 0.002161 |
| optional_test_noexcept_move.test | RUN | 0.125292 | 0.281385 | 0.388669 | 0.000785 | 0.000930 | 0.002052 |
| optional_test_cmp_none.test | RUN | 0.174217 | 0.443207 | 0.587786 | 0.001834 | 0.002110 | 0.001998 |
| optional_test_value_access.test | RUN | 0.211981 | 0.738418 | 0.749138 | 0.002384 | 0.001944 | 0.002230 |
| optional_test_emplace.test | RUN | 0.213411 | 0.745635 | 0.771316 | 0.001860 | 0.002003 | 0.001718 |
| optional_test_minimum_requirements.test | RUN | 0.186779 | 0.563936 | 0.695353 | 0.002124 | 0.001952 | 0.002133 |
| optional_test_msvc_bug_workaround.test | RUN | 0.172695 | 0.414844 | 0.565245 | 0.001641 | 0.001816 | 0.002148 |
| optional_test_member_T.test | RUN | 0.170146 | 0.398132 | 0.569369 | 0.002064 | 0.001878 | 0.002152 |
| optional_test_tc_base.test | RUN | 0.172256 | 0.404330 | 0.515577 | 0.001930 | 0.001800 | 0.001688 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.129879 | 0.290375 | 0.387047 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.123292 | 0.285381 | 0.353673 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.114919 | 0.251594 | 0.340293 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.154338 | 0.352084 | 0.528708 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.113038 | 0.254883 | 0.347230 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.117563 | 0.266708 | 0.355647 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.117058 | 0.254513 | 0.348388 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.114720 | 0.253979 | 0.356292 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.113965 | 0.253997 | 0.357670 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.115275 | 0.255881 | 0.337245 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.114664 | 0.250297 | 0.349153 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.187501 | 0.403958 | 0.587113 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.186370 | 0.402801 | 0.582579 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.116073 | 0.253593 | 0.347557 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.119108 | 0.263516 | 0.348853 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.114841 | 0.249814 | 0.328821 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.117366 | 0.257529 | 0.332385 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.116338 | 0.249378 | 0.352546 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.116658 | 0.259569 | 0.356274 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.116639 | 0.251781 | 0.340411 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.112160 | 0.252523 | 0.334516 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.115451 | 0.258982 | 0.350135 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.111879 | 0.260839 | 0.351107 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.153396 | 0.339038 | 0.490727 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.123091 | 0.275626 | 0.425532 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.117075 | 0.264605 | 0.348477 | — | — | — |
| optional_test_static_properties.test | RUN | 0.270255 | 0.580700 | 0.888280 | 0.002004 | 0.002156 | 0.002092 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.122205 | 0.285432 | 0.355527 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.124449 | 0.281090 | 0.396171 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.119770 | 0.263707 | 0.348813 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.142417 | 0.343465 | 0.477127 | 0.001899 | 0.001904 | 0.001880 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.139590 | 0.338606 | 0.453691 | 0.001924 | 0.001860 | 0.001765 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.146283 | 0.345476 | 0.471586 | 0.001838 | 0.001656 | 0.001744 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.140844 | 0.349127 | 0.460595 | 0.002122 | 0.002197 | 0.001621 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.101915 | 0.230348 | 0.354049 | 0.001472 | 0.001591 | 0.001422 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.082696 | 0.223692 | 0.318783 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.982×, 0.995× | 1.009× |
| clang | 1.011× | 1.009×, 1.013× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001354s | 0.001378s | 0.001416s | byte equality observed |
| optional_test_assign.test | 10 | 0.001236s | 0.001237s | 0.001293s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001261s | 0.001290s | 0.001278s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001269s | 0.001265s | 0.001259s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001275s | 0.001278s | 0.001297s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001260s | 0.001272s | 0.001294s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001264s | 0.001277s | 0.001274s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001276s | 0.001298s | 0.001296s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001292s | 0.001255s | 0.001299s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001263s | 0.001279s | 0.001291s | byte equality observed |
| optional_test_hash.test | 10 | 0.001282s | 0.001265s | 0.001257s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001283s | 0.001306s | 0.001317s | byte equality observed |
| optional_test_io.test | 10 | 0.001289s | 0.001273s | 0.001269s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001264s | 0.001295s | 0.001249s | byte equality observed |
| optional_test_map.test | 10 | 0.001305s | 0.001250s | 0.001288s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001271s | 0.001255s | 0.001271s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001312s | 0.001300s | 0.001346s | byte equality observed |
| optional_test_move.test | 10 | 0.001301s | 0.001299s | 0.001290s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001271s | 0.001281s | 0.001258s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000614s | 0.000610s | 0.001263s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001264s | 0.001282s | 0.001237s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001273s | 0.001257s | 0.001243s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001280s | 0.001253s | 0.001273s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001324s | 0.001253s | 0.001287s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001261s | 0.001220s | 0.001268s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001287s | 0.001252s | 0.001274s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001295s | 0.001262s | 0.001302s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001312s | 0.001245s | 0.001259s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001309s | 0.001265s | 0.001298s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001318s | 0.001325s | 0.001315s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001278s | 0.001286s | 0.001252s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001280s | 0.001264s | 0.001261s | byte equality observed |
| optional_test_swap.test | 10 | 0.001304s | 0.001242s | 0.001258s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001284s | 0.001232s | 0.001257s | byte equality observed |
| optional_test_tie.test | 10 | 0.001308s | 0.001287s | 0.001265s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001336s | 0.001300s | 0.001339s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001266s | 0.001286s | 0.001220s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001250s | 0.001233s | 0.001281s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001249s | 0.001227s | 0.001280s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
