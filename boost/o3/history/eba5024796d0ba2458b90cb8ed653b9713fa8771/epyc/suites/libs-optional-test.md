# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.349510 | 2.008192 | 1.398523 | 0.002140 | 0.002181 | 0.002068 |
| optional_test_assign.test | RUN | 0.188944 | 0.438837 | 0.676100 | 0.001944 | 0.002063 | 0.001914 |
| optional_test_swap.test | RUN | 0.202799 | 0.536521 | 0.734948 | 0.001745 | 0.002076 | 0.001840 |
| optional_test_constexpr.test | COMPILE | 0.136432 | 0.296628 | 0.430216 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.208091 | 0.701402 | 0.680938 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.130383 | 0.297326 | 0.424064 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.223837 | 0.550963 | 0.774505 | 0.001734 | 0.002088 | 0.002010 |
| optional_test_constructors.test | RUN | 0.424948 | 2.052434 | 2.008089 | 0.001986 | 0.001755 | 0.002047 |
| optional_test_convert_from_T.test | RUN | 0.204417 | 0.460497 | 0.746402 | 0.002008 | 0.001998 | 0.002052 |
| optional_test_convert_assign.test | RUN | 0.202489 | 0.467493 | 0.655547 | 0.001688 | 0.001934 | 0.001828 |
| optional_test_empty_braces.test | RUN | 0.195981 | 0.433254 | 0.668430 | 0.002042 | 0.001940 | 0.001985 |
| optional_test_make_optional.test | RUN | 0.266768 | 0.679057 | 1.027644 | 0.002044 | 0.001894 | 0.001956 |
| optional_test_flat_map.test | RUN | 0.293634 | 0.795603 | 1.117842 | 0.001862 | 0.001661 | 0.001687 |
| optional_test_hash.test | RUN | 0.247104 | 0.618957 | 0.855236 | 0.002100 | 0.001886 | 0.002108 |
| optional_test_map.test | RUN | 0.282406 | 0.755918 | 1.211179 | 0.002052 | 0.001860 | 0.001980 |
| optional_test_tie.test | RUN | 0.210879 | 0.492404 | 0.762856 | 0.001946 | 0.001772 | 0.001856 |
| optional_test_ranges_find.test | RUN | 0.192828 | 0.432694 | 0.654555 | 0.001711 | 0.001892 | 0.001571 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.240450 | 1.258988 | 0.914850 | 0.001818 | 0.001763 | 0.002082 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.208111 | 0.531873 | 0.747396 | 0.001848 | 0.001830 | 0.001606 |
| optional_test_ref_assign_const_int.test | RUN | 0.212560 | 0.548156 | 0.755739 | 0.002092 | 0.001730 | 0.001583 |
| optional_test_ref_converting_ctor.test | RUN | 0.230994 | 0.746415 | 0.803260 | 0.001701 | 0.002067 | 0.002030 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.201182 | 0.514611 | 0.747100 | 0.001886 | 0.001697 | 0.001996 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.187641 | 0.460230 | 0.669954 | 0.002108 | 0.002013 | 0.001946 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.194762 | 0.472178 | 0.652121 | 0.001923 | 0.001794 | 0.001864 |
| optional_test_ref_portable_minimum.test | RUN | 0.684718 | 2.448744 | 2.393548 | 0.001840 | 0.002031 | 0.001576 |
| optional_test_ref_move.test | RUN | 0.198118 | 0.485584 | 0.700212 | 0.002084 | 0.001970 | 0.001981 |
| optional_test_ref_to_val.test | RUN | 0.246514 | 0.982208 | 0.982612 | 0.001840 | 0.001848 | 0.001776 |
| optional_test_inplace_factory.test | RUN | 0.252830 | 0.891623 | 0.871843 | 0.002068 | 0.001942 | 0.002012 |
| optional_test_io.test | RUN | 0.240466 | 0.976054 | 0.890349 | 0.001844 | 0.001884 | 0.002056 |
| optional_test_move.test | RUN | 0.220919 | 0.658558 | 0.812298 | 0.001611 | 0.001930 | 0.001813 |
| optional_test_noexcept_move.test | RUN | 0.140623 | 0.299369 | 0.400931 | 0.000780 | 0.000793 | 0.001752 |
| optional_test_cmp_none.test | RUN | 0.191079 | 0.460975 | 0.651870 | 0.002092 | 0.002114 | 0.001968 |
| optional_test_value_access.test | RUN | 0.244327 | 0.784738 | 0.900135 | 0.002182 | 0.001926 | 0.001958 |
| optional_test_emplace.test | RUN | 0.231257 | 0.784088 | 0.913091 | 0.001580 | 0.001660 | 0.001475 |
| optional_test_minimum_requirements.test | RUN | 0.216250 | 0.619357 | 0.780166 | 0.001824 | 0.001718 | 0.002008 |
| optional_test_msvc_bug_workaround.test | RUN | 0.198259 | 0.446608 | 0.685477 | 0.002052 | 0.001872 | 0.001828 |
| optional_test_member_T.test | RUN | 0.184694 | 0.427535 | 0.649042 | 0.001981 | 0.001751 | 0.001960 |
| optional_test_tc_base.test | RUN | 0.191424 | 0.438147 | 0.647715 | 0.001732 | 0.002106 | 0.001886 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.146973 | 0.305250 | 0.468779 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.140979 | 0.310203 | 0.397147 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.123109 | 0.272578 | 0.375442 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.178231 | 0.380418 | 0.622105 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.128219 | 0.284967 | 0.400977 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.130253 | 0.286124 | 0.428551 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.130775 | 0.273517 | 0.415709 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.131077 | 0.276987 | 0.401509 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.126756 | 0.278842 | 0.402460 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.129440 | 0.281046 | 0.411792 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.127077 | 0.271285 | 0.403727 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.209549 | 0.447242 | 0.696667 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.207915 | 0.433641 | 0.684333 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.126908 | 0.283172 | 0.403938 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.131778 | 0.288825 | 0.410884 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.128567 | 0.274635 | 0.395348 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.130485 | 0.270060 | 0.410775 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.128812 | 0.277085 | 0.417283 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.129251 | 0.284937 | 0.401954 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.129960 | 0.267686 | 0.405433 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.128634 | 0.273797 | 0.385910 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.128222 | 0.277592 | 0.417060 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.127422 | 0.286518 | 0.413427 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.175147 | 0.368433 | 0.581402 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.140531 | 0.304817 | 0.489428 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.128834 | 0.270754 | 0.421892 | — | — | — |
| optional_test_static_properties.test | RUN | 0.303145 | 0.634982 | 1.058991 | 0.002032 | 0.001874 | 0.001971 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.137026 | 0.301747 | 0.425385 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.136699 | 0.314132 | 0.463257 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.131939 | 0.293868 | 0.426327 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.159448 | 0.365375 | 0.568989 | 0.001824 | 0.002016 | 0.001762 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.151173 | 0.366902 | 0.525191 | 0.001476 | 0.001635 | 0.001782 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.156420 | 0.362150 | 0.570500 | 0.001846 | 0.001850 | 0.001790 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.155672 | 0.377047 | 0.548793 | 0.002138 | 0.001474 | 0.001954 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.104603 | 0.259550 | 0.409973 | 0.001569 | 0.001457 | 0.001280 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.095038 | 0.245642 | 0.340839 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 0.999×, 1.007× | 0.983× |
| clang | 1.023× | 1.028×, 1.018× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001267s | 0.001263s | 0.001318s | byte equality observed |
| optional_test_assign.test | 10 | 0.001158s | 0.001194s | 0.001214s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001213s | 0.001241s | 0.001233s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001242s | 0.001196s | 0.001224s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001155s | 0.001236s | 0.001232s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001159s | 0.001164s | 0.001220s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001172s | 0.001169s | 0.001237s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001192s | 0.001247s | 0.001234s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001205s | 0.001204s | 0.001247s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001183s | 0.001200s | 0.001239s | byte equality observed |
| optional_test_hash.test | 10 | 0.001243s | 0.001237s | 0.001260s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001229s | 0.001216s | 0.001255s | byte equality observed |
| optional_test_io.test | 10 | 0.001204s | 0.001220s | 0.001230s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001232s | 0.001217s | 0.001203s | byte equality observed |
| optional_test_map.test | 10 | 0.001234s | 0.001194s | 0.001245s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001210s | 0.001228s | 0.001266s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001237s | 0.001271s | 0.001211s | byte equality observed |
| optional_test_move.test | 10 | 0.001189s | 0.001219s | 0.001238s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001195s | 0.001182s | 0.001219s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000569s | 0.000576s | 0.001204s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001211s | 0.001191s | 0.001152s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001198s | 0.001196s | 0.001212s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001195s | 0.001191s | 0.001248s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 8 | 0.001205s | 0.001221s | 0.001246s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001241s | 0.001191s | 0.001203s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001212s | 0.001240s | 0.001214s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001246s | 0.001197s | 0.001169s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001261s | 0.001210s | 0.001158s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001239s | 0.001273s | 0.001180s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001260s | 0.001218s | 0.001235s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001228s | 0.001249s | 0.001226s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001215s | 0.001215s | 0.001202s | byte equality observed |
| optional_test_swap.test | 10 | 0.001236s | 0.001200s | 0.001227s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001241s | 0.001228s | 0.001249s | byte equality observed |
| optional_test_tie.test | 10 | 0.001217s | 0.001241s | 0.001258s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001262s | 0.001276s | 0.001228s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001178s | 0.001179s | 0.001236s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001170s | 0.001197s | 0.001197s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001162s | 0.001182s | 0.001194s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
