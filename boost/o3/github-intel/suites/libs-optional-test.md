# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.215826 | 1.324428 | 0.743359 | 0.001227 | 0.001392 | 0.001297 |
| optional_test_assign.test | RUN | 0.106275 | 0.271241 | 0.336027 | 0.001318 | 0.001340 | 0.001216 |
| optional_test_swap.test | RUN | 0.115673 | 0.341942 | 0.363622 | 0.001260 | 0.001231 | 0.001064 |
| optional_test_constexpr.test | COMPILE | 0.076253 | 0.182222 | 0.211071 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.113523 | 0.449160 | 0.345112 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.075001 | 0.179102 | 0.206127 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.124552 | 0.346579 | 0.398465 | 0.001202 | 0.001289 | 0.001074 |
| optional_test_constructors.test | RUN | 0.244528 | 1.302146 | 1.068899 | 0.001161 | 0.001303 | 0.001141 |
| optional_test_convert_from_T.test | RUN | 0.113947 | 0.283001 | 0.361257 | 0.001188 | 0.001228 | 0.001140 |
| optional_test_convert_assign.test | RUN | 0.111440 | 0.271823 | 0.336386 | 0.001151 | 0.001094 | 0.001175 |
| optional_test_empty_braces.test | RUN | 0.106315 | 0.275376 | 0.337559 | 0.001320 | 0.001195 | 0.001270 |
| optional_test_make_optional.test | RUN | 0.149190 | 0.425903 | 0.539925 | 0.001396 | 0.001490 | 0.001285 |
| optional_test_flat_map.test | RUN | 0.164978 | 0.501723 | 0.620883 | 0.001067 | 0.001101 | 0.001285 |
| optional_test_hash.test | RUN | 0.137050 | 0.402991 | 0.446658 | 0.001071 | 0.001137 | 0.001115 |
| optional_test_map.test | RUN | 0.172983 | 0.482605 | 0.637526 | 0.001382 | 0.001256 | 0.001201 |
| optional_test_tie.test | RUN | 0.119530 | 0.311364 | 0.374761 | 0.001156 | 0.001051 | 0.001122 |
| optional_test_ranges_find.test | RUN | 0.106102 | 0.269989 | 0.333103 | 0.001231 | 0.001164 | 0.001098 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.146304 | 0.800432 | 0.484005 | 0.001174 | 0.001174 | 0.001256 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.112516 | 0.331537 | 0.365059 | 0.001365 | 0.001188 | 0.001127 |
| optional_test_ref_assign_const_int.test | RUN | 0.114842 | 0.343509 | 0.365761 | 0.001333 | 0.001398 | 0.001055 |
| optional_test_ref_converting_ctor.test | RUN | 0.137360 | 0.471429 | 0.402649 | 0.001218 | 0.001226 | 0.000997 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.109814 | 0.314311 | 0.361239 | 0.001101 | 0.001233 | 0.001045 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.107249 | 0.295471 | 0.341962 | 0.001297 | 0.001334 | 0.001074 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.105101 | 0.285419 | 0.330236 | 0.001184 | 0.001198 | 0.001076 |
| optional_test_ref_portable_minimum.test | RUN | 0.420809 | 1.605659 | 1.230735 | 0.001342 | 0.001092 | 0.001289 |
| optional_test_ref_move.test | RUN | 0.118283 | 0.309933 | 0.364757 | 0.001194 | 0.001244 | 0.001129 |
| optional_test_ref_to_val.test | RUN | 0.145673 | 0.624406 | 0.507972 | 0.001368 | 0.001295 | 0.001313 |
| optional_test_inplace_factory.test | RUN | 0.142885 | 0.576536 | 0.461790 | 0.001213 | 0.001130 | 0.001081 |
| optional_test_io.test | RUN | 0.140195 | 0.639818 | 0.469569 | 0.001172 | 0.001327 | 0.001347 |
| optional_test_move.test | RUN | 0.128969 | 0.426717 | 0.425775 | 0.001320 | 0.001200 | 0.001102 |
| optional_test_noexcept_move.test | RUN | 0.074998 | 0.181784 | 0.223425 | 0.000373 | 0.000523 | 0.001107 |
| optional_test_cmp_none.test | RUN | 0.109231 | 0.292132 | 0.344769 | 0.001492 | 0.001110 | 0.001180 |
| optional_test_value_access.test | RUN | 0.137516 | 0.510874 | 0.459991 | 0.001233 | 0.001011 | 0.001136 |
| optional_test_emplace.test | RUN | 0.136772 | 0.493164 | 0.459960 | 0.001244 | 0.001020 | 0.001143 |
| optional_test_minimum_requirements.test | RUN | 0.122283 | 0.389943 | 0.411661 | 0.001173 | 0.001193 | 0.001142 |
| optional_test_msvc_bug_workaround.test | RUN | 0.106977 | 0.273811 | 0.336837 | 0.001138 | 0.001368 | 0.001182 |
| optional_test_member_T.test | RUN | 0.106912 | 0.268572 | 0.327194 | 0.001057 | 0.001355 | 0.001161 |
| optional_test_tc_base.test | RUN | 0.104565 | 0.270365 | 0.331744 | 0.001225 | 0.001199 | 0.001160 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.079523 | 0.186151 | 0.220295 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.076805 | 0.182592 | 0.207534 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.070242 | 0.168421 | 0.187620 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.096813 | 0.230663 | 0.299486 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.068457 | 0.168697 | 0.195507 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.067095 | 0.169083 | 0.193884 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.071791 | 0.171737 | 0.202045 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.068414 | 0.166765 | 0.205693 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.068281 | 0.165645 | 0.191145 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.068007 | 0.164588 | 0.200300 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.068776 | 0.171033 | 0.192683 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.113151 | 0.265639 | 0.339849 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.112912 | 0.263853 | 0.337300 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.067099 | 0.164911 | 0.190905 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.070138 | 0.168393 | 0.196131 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.068290 | 0.163693 | 0.188231 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.069414 | 0.165420 | 0.189532 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.069597 | 0.168296 | 0.194702 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.069922 | 0.166744 | 0.193916 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.069569 | 0.165887 | 0.195032 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069656 | 0.165964 | 0.185507 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.069280 | 0.168418 | 0.188182 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.069497 | 0.166396 | 0.194820 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.095098 | 0.217920 | 0.286258 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.075251 | 0.181462 | 0.240802 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.071240 | 0.165734 | 0.198970 | — | — | — |
| optional_test_static_properties.test | RUN | 0.166008 | 0.385457 | 0.500070 | 0.001261 | 0.001238 | 0.001100 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.073990 | 0.184951 | 0.215139 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.074097 | 0.189233 | 0.216765 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.072363 | 0.175010 | 0.204307 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.086759 | 0.232742 | 0.285927 | 0.001051 | 0.001320 | 0.001114 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088271 | 0.232314 | 0.282288 | 0.001138 | 0.001061 | 0.001016 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.086199 | 0.223099 | 0.275843 | 0.001030 | 0.001060 | 0.001161 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.087416 | 0.237781 | 0.279964 | 0.001235 | 0.001318 | 0.000808 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.063535 | 0.152566 | 0.202034 | 0.000822 | 0.000946 | 0.000820 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.047673 | 0.140816 | 0.192802 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.996×, 1.005× | 1.003× |
| clang | 1.011× | 1.011×, 1.011× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000837s | 0.000828s | 0.000820s | byte equality observed |
| optional_test_assign.test | 10 | 0.000770s | 0.000772s | 0.000780s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000792s | 0.000795s | 0.000777s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000798s | 0.000813s | 0.000790s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000789s | 0.000805s | 0.000791s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000811s | 0.000802s | 0.000777s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000765s | 0.000766s | 0.000794s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000797s | 0.000821s | 0.000810s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000785s | 0.000805s | 0.000799s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000796s | 0.000781s | 0.000795s | byte equality observed |
| optional_test_hash.test | 10 | 0.000778s | 0.000770s | 0.000819s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000793s | 0.000796s | 0.000811s | byte equality observed |
| optional_test_io.test | 10 | 0.000842s | 0.000812s | 0.000771s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000822s | 0.000800s | 0.000785s | byte equality observed |
| optional_test_map.test | 10 | 0.000784s | 0.000800s | 0.000778s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000783s | 0.000792s | 0.000807s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000806s | 0.000798s | 0.000827s | byte equality observed |
| optional_test_move.test | 10 | 0.000784s | 0.000777s | 0.000769s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000769s | 0.000769s | 0.000780s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000365s | 0.000355s | 0.000775s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000787s | 0.000774s | 0.000787s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000802s | 0.000759s | 0.000820s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000781s | 0.000786s | 0.000802s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000796s | 0.000797s | 0.000782s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000795s | 0.000784s | 0.000791s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000795s | 0.000793s | 0.000805s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000781s | 0.000780s | 0.000796s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000778s | 0.000786s | 0.000812s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000808s | 0.000803s | 0.000795s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000838s | 0.000851s | 0.000814s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000801s | 0.000841s | 0.000777s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000796s | 0.000826s | 0.000765s | byte equality observed |
| optional_test_swap.test | 10 | 0.000790s | 0.000791s | 0.000796s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000803s | 0.000782s | 0.000778s | byte equality observed |
| optional_test_tie.test | 10 | 0.000798s | 0.000766s | 0.000789s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000817s | 0.000791s | 0.000793s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000764s | 0.000774s | 0.000770s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000782s | 0.000782s | 0.000821s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000773s | 0.000773s | 0.000812s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
