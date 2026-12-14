# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.206376 | 1.314931 | 0.743383 | 0.001141 | 0.001264 | 0.001207 |
| optional_test_assign.test | RUN | 0.104696 | 0.270318 | 0.334549 | 0.001249 | 0.001372 | 0.001057 |
| optional_test_swap.test | RUN | 0.112014 | 0.338421 | 0.365200 | 0.001066 | 0.001308 | 0.001016 |
| optional_test_constexpr.test | COMPILE | 0.075146 | 0.180923 | 0.214209 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.109503 | 0.446220 | 0.358280 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.064457 | 0.180676 | 0.206983 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.117380 | 0.351232 | 0.399923 | 0.001190 | 0.001310 | 0.001057 |
| optional_test_constructors.test | RUN | 0.246375 | 1.307188 | 1.056064 | 0.001210 | 0.001142 | 0.001071 |
| optional_test_convert_from_T.test | RUN | 0.104871 | 0.286596 | 0.357075 | 0.001067 | 0.001223 | 0.001035 |
| optional_test_convert_assign.test | RUN | 0.108963 | 0.273347 | 0.332126 | 0.001184 | 0.001221 | 0.001033 |
| optional_test_empty_braces.test | RUN | 0.098859 | 0.273499 | 0.327908 | 0.001148 | 0.001307 | 0.001114 |
| optional_test_make_optional.test | RUN | 0.146353 | 0.429521 | 0.538717 | 0.001110 | 0.001280 | 0.001137 |
| optional_test_flat_map.test | RUN | 0.152976 | 0.501009 | 0.608746 | 0.001176 | 0.001076 | 0.001087 |
| optional_test_hash.test | RUN | 0.131974 | 0.404693 | 0.452425 | 0.000966 | 0.001285 | 0.000995 |
| optional_test_map.test | RUN | 0.164068 | 0.483056 | 0.617255 | 0.001172 | 0.001207 | 0.001006 |
| optional_test_tie.test | RUN | 0.119873 | 0.309818 | 0.365702 | 0.001256 | 0.001167 | 0.001108 |
| optional_test_ranges_find.test | RUN | 0.104643 | 0.270580 | 0.318650 | 0.001081 | 0.001188 | 0.000996 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.135789 | 0.801183 | 0.479962 | 0.001102 | 0.001168 | 0.001047 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.112842 | 0.337517 | 0.355227 | 0.001142 | 0.001343 | 0.001050 |
| optional_test_ref_assign_const_int.test | RUN | 0.112712 | 0.349563 | 0.369675 | 0.001250 | 0.001155 | 0.001141 |
| optional_test_ref_converting_ctor.test | RUN | 0.122234 | 0.489767 | 0.410009 | 0.001157 | 0.001343 | 0.001000 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.113465 | 0.320297 | 0.354998 | 0.001134 | 0.001099 | 0.001063 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.101293 | 0.289167 | 0.339275 | 0.001191 | 0.001124 | 0.001063 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.102344 | 0.292107 | 0.332954 | 0.001097 | 0.001015 | 0.000999 |
| optional_test_ref_portable_minimum.test | RUN | 0.411727 | 1.591956 | 1.222140 | 0.001303 | 0.001388 | 0.001056 |
| optional_test_ref_move.test | RUN | 0.111156 | 0.304598 | 0.353395 | 0.001132 | 0.001233 | 0.001101 |
| optional_test_ref_to_val.test | RUN | 0.134296 | 0.627231 | 0.502561 | 0.001189 | 0.001152 | 0.001087 |
| optional_test_inplace_factory.test | RUN | 0.137904 | 0.570203 | 0.438928 | 0.001226 | 0.001281 | 0.001031 |
| optional_test_io.test | RUN | 0.133484 | 0.641968 | 0.473017 | 0.001137 | 0.001266 | 0.001068 |
| optional_test_move.test | RUN | 0.120734 | 0.419525 | 0.411375 | 0.001219 | 0.001274 | 0.001024 |
| optional_test_noexcept_move.test | RUN | 0.070928 | 0.182276 | 0.200052 | 0.000518 | 0.000527 | 0.000738 |
| optional_test_cmp_none.test | RUN | 0.106646 | 0.292650 | 0.334064 | 0.001236 | 0.001361 | 0.001052 |
| optional_test_value_access.test | RUN | 0.127541 | 0.507598 | 0.454653 | 0.001185 | 0.001401 | 0.001005 |
| optional_test_emplace.test | RUN | 0.128729 | 0.492636 | 0.460415 | 0.001013 | 0.001254 | 0.001036 |
| optional_test_minimum_requirements.test | RUN | 0.116887 | 0.388606 | 0.399342 | 0.001147 | 0.001069 | 0.001043 |
| optional_test_msvc_bug_workaround.test | RUN | 0.101042 | 0.267606 | 0.331262 | 0.001119 | 0.001052 | 0.001003 |
| optional_test_member_T.test | RUN | 0.104773 | 0.263645 | 0.325040 | 0.001065 | 0.001319 | 0.001027 |
| optional_test_tc_base.test | RUN | 0.101914 | 0.265970 | 0.328616 | 0.001127 | 0.001151 | 0.000980 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.076314 | 0.184508 | 0.208950 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.075439 | 0.181179 | 0.193358 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.066905 | 0.164591 | 0.185495 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.091178 | 0.231018 | 0.296666 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.067702 | 0.161926 | 0.188084 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.064656 | 0.169090 | 0.193349 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.065769 | 0.166016 | 0.193979 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.061126 | 0.165508 | 0.192982 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.066432 | 0.164569 | 0.187391 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.064947 | 0.165953 | 0.193557 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.062586 | 0.160300 | 0.189825 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.107734 | 0.265495 | 0.332858 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.109915 | 0.260585 | 0.333080 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.065463 | 0.165034 | 0.189886 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.063201 | 0.168628 | 0.192914 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.063573 | 0.163471 | 0.186606 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.065402 | 0.162815 | 0.197816 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.065237 | 0.165758 | 0.195755 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.067434 | 0.165763 | 0.185962 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.063779 | 0.164904 | 0.189303 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.066495 | 0.161837 | 0.193614 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.065418 | 0.167933 | 0.188018 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.063100 | 0.167966 | 0.192306 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.084660 | 0.222578 | 0.281832 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.073442 | 0.180974 | 0.237534 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.066430 | 0.168538 | 0.194537 | — | — | — |
| optional_test_static_properties.test | RUN | 0.152892 | 0.377035 | 0.495371 | 0.001225 | 0.001222 | 0.001073 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.073264 | 0.181129 | 0.211318 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.073984 | 0.185773 | 0.213215 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.072815 | 0.176137 | 0.198149 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.083171 | 0.226453 | 0.280448 | 0.001237 | 0.001364 | 0.000967 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.080637 | 0.230670 | 0.276334 | 0.001037 | 0.001006 | 0.000984 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.080089 | 0.228256 | 0.274745 | 0.001192 | 0.001113 | 0.000932 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.086656 | 0.232367 | 0.276857 | 0.000845 | 0.000826 | 0.001043 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.065108 | 0.166236 | 0.186595 | 0.000797 | 0.000891 | 0.000709 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.049578 | 0.149529 | 0.174755 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.004×, 1.002× | 0.990× |
| clang | 1.024× | 1.021×, 1.027× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000831s | 0.000852s | 0.000816s | byte equality observed |
| optional_test_assign.test | 10 | 0.000788s | 0.000779s | 0.000782s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000756s | 0.000763s | 0.000768s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000773s | 0.000761s | 0.000797s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000775s | 0.000802s | 0.000808s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000776s | 0.000763s | 0.000794s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000773s | 0.000781s | 0.000812s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000819s | 0.000840s | 0.000821s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000780s | 0.000800s | 0.000788s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000764s | 0.000807s | 0.000770s | byte equality observed |
| optional_test_hash.test | 10 | 0.000804s | 0.000767s | 0.000776s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000793s | 0.000786s | 0.000798s | byte equality observed |
| optional_test_io.test | 10 | 0.000799s | 0.000803s | 0.000828s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000778s | 0.000810s | 0.000771s | byte equality observed |
| optional_test_map.test | 10 | 0.000779s | 0.000788s | 0.000772s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000801s | 0.000786s | 0.000784s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000838s | 0.000819s | 0.000806s | byte equality observed |
| optional_test_move.test | 10 | 0.000790s | 0.000785s | 0.000779s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000779s | 0.000777s | 0.000785s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000359s | 0.000363s | 0.000781s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000766s | 0.000788s | 0.000785s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000770s | 0.000787s | 0.000774s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000774s | 0.000773s | 0.000779s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000798s | 0.000781s | 0.000788s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000775s | 0.000803s | 0.000794s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000769s | 0.000791s | 0.000790s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000794s | 0.000789s | 0.000812s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000805s | 0.000778s | 0.000805s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000776s | 0.000799s | 0.000817s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000804s | 0.000823s | 0.000833s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000797s | 0.000799s | 0.000802s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000785s | 0.000808s | 0.000804s | byte equality observed |
| optional_test_swap.test | 10 | 0.000787s | 0.000785s | 0.000793s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000779s | 0.000794s | 0.000800s | byte equality observed |
| optional_test_tie.test | 10 | 0.000790s | 0.000796s | 0.000816s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000823s | 0.000792s | 0.000824s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000753s | 0.000753s | 0.000783s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000763s | 0.000768s | 0.000764s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000767s | 0.000798s | 0.000775s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
