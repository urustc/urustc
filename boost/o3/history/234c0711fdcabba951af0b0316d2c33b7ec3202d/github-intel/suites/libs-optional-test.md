# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.205218 | 1.355619 | 0.769641 | 0.001326 | 0.001172 | 0.001375 |
| optional_test_assign.test | RUN | 0.104882 | 0.273425 | 0.334710 | 0.001292 | 0.001420 | 0.001546 |
| optional_test_swap.test | RUN | 0.114172 | 0.344549 | 0.373443 | 0.001276 | 0.001316 | 0.001244 |
| optional_test_constexpr.test | COMPILE | 0.075965 | 0.184203 | 0.218135 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.110842 | 0.455244 | 0.366694 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.072132 | 0.180091 | 0.215931 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.120125 | 0.346488 | 0.414388 | 0.001310 | 0.001276 | 0.001269 |
| optional_test_constructors.test | RUN | 0.249407 | 1.340264 | 1.082960 | 0.001186 | 0.001339 | 0.001222 |
| optional_test_convert_from_T.test | RUN | 0.111879 | 0.291198 | 0.366721 | 0.001176 | 0.001464 | 0.001125 |
| optional_test_convert_assign.test | RUN | 0.109626 | 0.275650 | 0.339768 | 0.001270 | 0.001248 | 0.001357 |
| optional_test_empty_braces.test | RUN | 0.108987 | 0.278867 | 0.342440 | 0.001241 | 0.001449 | 0.001306 |
| optional_test_make_optional.test | RUN | 0.158906 | 0.436377 | 0.546774 | 0.001342 | 0.001380 | 0.001280 |
| optional_test_flat_map.test | RUN | 0.165099 | 0.517824 | 0.624449 | 0.001231 | 0.001187 | 0.001280 |
| optional_test_hash.test | RUN | 0.136430 | 0.408137 | 0.448652 | 0.001369 | 0.001324 | 0.001212 |
| optional_test_map.test | RUN | 0.168360 | 0.491620 | 0.654607 | 0.001182 | 0.001484 | 0.001291 |
| optional_test_tie.test | RUN | 0.116980 | 0.314572 | 0.367550 | 0.001326 | 0.001310 | 0.001418 |
| optional_test_ranges_find.test | RUN | 0.106223 | 0.267422 | 0.342500 | 0.001157 | 0.001292 | 0.001140 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.137173 | 0.810057 | 0.482880 | 0.001093 | 0.001201 | 0.001286 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.113798 | 0.340662 | 0.367385 | 0.001153 | 0.001203 | 0.001224 |
| optional_test_ref_assign_const_int.test | RUN | 0.108561 | 0.350067 | 0.382045 | 0.001199 | 0.001335 | 0.001412 |
| optional_test_ref_converting_ctor.test | RUN | 0.123245 | 0.493772 | 0.411654 | 0.001245 | 0.001469 | 0.001346 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.110266 | 0.326513 | 0.364478 | 0.001089 | 0.001287 | 0.001486 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.108446 | 0.299512 | 0.348379 | 0.001032 | 0.001032 | 0.001379 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.104647 | 0.295305 | 0.343801 | 0.001104 | 0.001230 | 0.001312 |
| optional_test_ref_portable_minimum.test | RUN | 0.422859 | 1.627422 | 1.247702 | 0.001270 | 0.001443 | 0.001214 |
| optional_test_ref_move.test | RUN | 0.113097 | 0.304994 | 0.369015 | 0.001128 | 0.001345 | 0.001316 |
| optional_test_ref_to_val.test | RUN | 0.139982 | 0.620994 | 0.510917 | 0.001194 | 0.001380 | 0.001244 |
| optional_test_inplace_factory.test | RUN | 0.141674 | 0.583636 | 0.455375 | 0.001236 | 0.001094 | 0.001262 |
| optional_test_io.test | RUN | 0.133749 | 0.654400 | 0.487873 | 0.001111 | 0.001482 | 0.001200 |
| optional_test_move.test | RUN | 0.124058 | 0.435738 | 0.428150 | 0.001250 | 0.001262 | 0.001163 |
| optional_test_noexcept_move.test | RUN | 0.073453 | 0.185652 | 0.211217 | 0.000467 | 0.000560 | 0.001116 |
| optional_test_cmp_none.test | RUN | 0.107239 | 0.299593 | 0.344273 | 0.001275 | 0.001265 | 0.001260 |
| optional_test_value_access.test | RUN | 0.130302 | 0.521617 | 0.470717 | 0.001287 | 0.001422 | 0.001242 |
| optional_test_emplace.test | RUN | 0.131121 | 0.507508 | 0.476534 | 0.001170 | 0.001362 | 0.001218 |
| optional_test_minimum_requirements.test | RUN | 0.119443 | 0.399668 | 0.415439 | 0.001305 | 0.001296 | 0.001166 |
| optional_test_msvc_bug_workaround.test | RUN | 0.105480 | 0.270665 | 0.337936 | 0.001266 | 0.001365 | 0.001447 |
| optional_test_member_T.test | RUN | 0.103024 | 0.268844 | 0.336406 | 0.001084 | 0.001331 | 0.001353 |
| optional_test_tc_base.test | RUN | 0.101508 | 0.275550 | 0.342916 | 0.001195 | 0.001300 | 0.001248 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.078297 | 0.189618 | 0.219955 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.076701 | 0.183564 | 0.213413 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.068128 | 0.170626 | 0.196510 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.095995 | 0.235566 | 0.304238 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.068091 | 0.167058 | 0.195747 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.071081 | 0.173777 | 0.192969 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.071036 | 0.168014 | 0.201229 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.069963 | 0.168558 | 0.198763 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.068364 | 0.166534 | 0.192514 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.069299 | 0.171058 | 0.199222 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.069495 | 0.166481 | 0.198283 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.115466 | 0.272886 | 0.347557 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.114764 | 0.266015 | 0.345342 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.069171 | 0.173027 | 0.196049 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.071078 | 0.174118 | 0.204169 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.060187 | 0.167542 | 0.195980 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.055273 | 0.171404 | 0.194071 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.070104 | 0.164184 | 0.198374 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.071868 | 0.162237 | 0.197930 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.070078 | 0.169006 | 0.194203 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069175 | 0.168923 | 0.200498 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.065277 | 0.173293 | 0.194709 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.068387 | 0.171735 | 0.196811 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.093720 | 0.229435 | 0.290942 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.076297 | 0.186591 | 0.242364 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.070073 | 0.172560 | 0.204079 | — | — | — |
| optional_test_static_properties.test | RUN | 0.165545 | 0.387593 | 0.515908 | 0.001177 | 0.001267 | 0.001354 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.074939 | 0.184212 | 0.222831 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.075383 | 0.185077 | 0.227569 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.071355 | 0.179845 | 0.208312 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.084182 | 0.230328 | 0.286649 | 0.001211 | 0.001271 | 0.001276 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.084291 | 0.233311 | 0.284462 | 0.001073 | 0.001250 | 0.001131 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.082354 | 0.231578 | 0.283700 | 0.001204 | 0.001115 | 0.001001 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.086709 | 0.238169 | 0.282762 | 0.000850 | 0.000920 | 0.001481 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.079110 | 0.156131 | 0.215401 | 0.000848 | 0.000936 | 0.000830 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.055077 | 0.147551 | 0.167847 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.009×, 0.993× | 1.007× |
| clang | 1.016× | 1.019×, 1.014× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000833s | 0.000837s | 0.000851s | byte equality observed |
| optional_test_assign.test | 10 | 0.000791s | 0.000786s | 0.000818s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000781s | 0.000811s | 0.000788s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000823s | 0.000795s | 0.000808s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000778s | 0.000814s | 0.000813s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000823s | 0.000776s | 0.000814s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000803s | 0.000800s | 0.000821s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000810s | 0.000787s | 0.000817s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000792s | 0.000792s | 0.000784s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000802s | 0.000771s | 0.000810s | byte equality observed |
| optional_test_hash.test | 10 | 0.000827s | 0.000789s | 0.000802s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000806s | 0.000797s | 0.000807s | byte equality observed |
| optional_test_io.test | 10 | 0.000813s | 0.000816s | 0.000803s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000805s | 0.000765s | 0.000800s | byte equality observed |
| optional_test_map.test | 10 | 0.000786s | 0.000778s | 0.000815s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000791s | 0.000772s | 0.000825s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000823s | 0.000804s | 0.000843s | byte equality observed |
| optional_test_move.test | 10 | 0.000771s | 0.000807s | 0.000807s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000791s | 0.000769s | 0.000799s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000361s | 0.000359s | 0.000786s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000780s | 0.000815s | 0.000788s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000794s | 0.000788s | 0.000806s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000805s | 0.000832s | 0.000783s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000814s | 0.000828s | 0.000786s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000805s | 0.000780s | 0.000753s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000780s | 0.000825s | 0.000797s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000800s | 0.000791s | 0.000775s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000806s | 0.000804s | 0.000808s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000812s | 0.000800s | 0.000790s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000819s | 0.000816s | 0.000838s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000806s | 0.000805s | 0.000795s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000791s | 0.000800s | 0.000808s | byte equality observed |
| optional_test_swap.test | 10 | 0.000796s | 0.000807s | 0.000832s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000761s | 0.000767s | 0.000809s | byte equality observed |
| optional_test_tie.test | 10 | 0.000802s | 0.000795s | 0.000806s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000820s | 0.000827s | 0.000836s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000787s | 0.000765s | 0.000789s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000789s | 0.000787s | 0.000803s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000783s | 0.000776s | 0.000793s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
