# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.209379 | 1.328016 | 0.758383 | 0.001344 | 0.001335 | 0.001404 |
| optional_test_assign.test | RUN | 0.108027 | 0.274600 | 0.342050 | 0.001224 | 0.001369 | 0.001326 |
| optional_test_swap.test | RUN | 0.114802 | 0.345882 | 0.381802 | 0.001362 | 0.001148 | 0.001194 |
| optional_test_constexpr.test | COMPILE | 0.078251 | 0.181988 | 0.220258 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.116599 | 0.452575 | 0.351855 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.075695 | 0.177584 | 0.212538 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.121591 | 0.354094 | 0.407208 | 0.000993 | 0.001197 | 0.001317 |
| optional_test_constructors.test | RUN | 0.255659 | 1.342563 | 1.115752 | 0.001169 | 0.001391 | 0.001325 |
| optional_test_convert_from_T.test | RUN | 0.115130 | 0.290539 | 0.373427 | 0.001215 | 0.001266 | 0.001258 |
| optional_test_convert_assign.test | RUN | 0.113566 | 0.285225 | 0.342708 | 0.001192 | 0.001258 | 0.001207 |
| optional_test_empty_braces.test | RUN | 0.112074 | 0.275045 | 0.338911 | 0.001183 | 0.001344 | 0.001276 |
| optional_test_make_optional.test | RUN | 0.157807 | 0.429576 | 0.566882 | 0.001286 | 0.001167 | 0.001246 |
| optional_test_flat_map.test | RUN | 0.167368 | 0.518656 | 0.627146 | 0.000992 | 0.001147 | 0.001272 |
| optional_test_hash.test | RUN | 0.137749 | 0.400661 | 0.467765 | 0.001293 | 0.001256 | 0.001097 |
| optional_test_map.test | RUN | 0.170843 | 0.498705 | 0.651947 | 0.001494 | 0.001322 | 0.001192 |
| optional_test_tie.test | RUN | 0.120982 | 0.309184 | 0.381902 | 0.001299 | 0.001079 | 0.001135 |
| optional_test_ranges_find.test | RUN | 0.107148 | 0.269298 | 0.328701 | 0.001164 | 0.001290 | 0.001107 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.137909 | 0.812048 | 0.485164 | 0.001136 | 0.001187 | 0.001295 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.113764 | 0.334391 | 0.375606 | 0.001441 | 0.001314 | 0.001304 |
| optional_test_ref_assign_const_int.test | RUN | 0.108984 | 0.345592 | 0.383218 | 0.001094 | 0.001154 | 0.001112 |
| optional_test_ref_converting_ctor.test | RUN | 0.131486 | 0.497321 | 0.403388 | 0.001336 | 0.001278 | 0.001063 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.116851 | 0.327563 | 0.369801 | 0.001006 | 0.001159 | 0.001364 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.111997 | 0.296173 | 0.355299 | 0.001418 | 0.001245 | 0.001256 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.110240 | 0.292491 | 0.338043 | 0.001212 | 0.001189 | 0.001156 |
| optional_test_ref_portable_minimum.test | RUN | 0.422987 | 1.619457 | 1.269125 | 0.001488 | 0.001351 | 0.001306 |
| optional_test_ref_move.test | RUN | 0.116995 | 0.310157 | 0.365114 | 0.001270 | 0.001151 | 0.001338 |
| optional_test_ref_to_val.test | RUN | 0.140035 | 0.627859 | 0.512781 | 0.001203 | 0.001231 | 0.001269 |
| optional_test_inplace_factory.test | RUN | 0.141242 | 0.590270 | 0.463089 | 0.001366 | 0.001225 | 0.001291 |
| optional_test_io.test | RUN | 0.142488 | 0.646738 | 0.492267 | 0.001228 | 0.001367 | 0.001119 |
| optional_test_move.test | RUN | 0.129991 | 0.434017 | 0.421159 | 0.001312 | 0.001255 | 0.001191 |
| optional_test_noexcept_move.test | RUN | 0.079434 | 0.182397 | 0.218050 | 0.000503 | 0.000483 | 0.001153 |
| optional_test_cmp_none.test | RUN | 0.113481 | 0.297026 | 0.339621 | 0.001246 | 0.001280 | 0.001219 |
| optional_test_value_access.test | RUN | 0.135129 | 0.517704 | 0.477001 | 0.001315 | 0.001117 | 0.001262 |
| optional_test_emplace.test | RUN | 0.128591 | 0.492736 | 0.484245 | 0.001226 | 0.001277 | 0.001219 |
| optional_test_minimum_requirements.test | RUN | 0.120394 | 0.398120 | 0.404253 | 0.001300 | 0.001184 | 0.001342 |
| optional_test_msvc_bug_workaround.test | RUN | 0.108994 | 0.271233 | 0.345505 | 0.001133 | 0.001144 | 0.001332 |
| optional_test_member_T.test | RUN | 0.110889 | 0.267857 | 0.336880 | 0.001237 | 0.001165 | 0.001249 |
| optional_test_tc_base.test | RUN | 0.108231 | 0.275435 | 0.346151 | 0.001204 | 0.001258 | 0.001286 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.078458 | 0.183466 | 0.224713 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.076819 | 0.184511 | 0.213717 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.066326 | 0.167260 | 0.201713 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.099785 | 0.237456 | 0.311818 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.064265 | 0.169796 | 0.202640 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.072570 | 0.169962 | 0.203630 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.073031 | 0.172086 | 0.203347 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.071376 | 0.166898 | 0.207132 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.066111 | 0.167584 | 0.191222 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.072550 | 0.165464 | 0.199707 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.071913 | 0.167978 | 0.196842 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.116076 | 0.262401 | 0.344098 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.115870 | 0.263742 | 0.341592 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.070367 | 0.169406 | 0.192677 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.073312 | 0.171805 | 0.200498 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.068418 | 0.167611 | 0.190670 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.069516 | 0.169123 | 0.203886 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.067536 | 0.167463 | 0.193970 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.066564 | 0.167777 | 0.201610 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.067869 | 0.168282 | 0.194701 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.070861 | 0.167326 | 0.203202 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070294 | 0.167824 | 0.196111 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.064301 | 0.167760 | 0.198175 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.095330 | 0.222032 | 0.290930 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.074321 | 0.187405 | 0.250263 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.068723 | 0.173253 | 0.203768 | — | — | — |
| optional_test_static_properties.test | RUN | 0.168775 | 0.385037 | 0.521473 | 0.001186 | 0.001260 | 0.001305 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.075668 | 0.180017 | 0.219993 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.076453 | 0.180958 | 0.230680 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.073519 | 0.176068 | 0.209729 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.087279 | 0.231929 | 0.289706 | 0.001312 | 0.001047 | 0.001322 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.086028 | 0.235077 | 0.288401 | 0.001013 | 0.001017 | 0.001247 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.082926 | 0.225351 | 0.284978 | 0.001160 | 0.000994 | 0.001266 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088793 | 0.235296 | 0.290138 | 0.000809 | 0.001213 | 0.001296 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.073228 | 0.145364 | 0.215884 | 0.000790 | 0.000869 | 0.000878 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.056137 | 0.133332 | 0.165731 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.991×, 1.009× | 1.023× |
| clang | 1.018× | 1.019×, 1.017× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000850s | 0.000864s | 0.000865s | byte equality observed |
| optional_test_assign.test | 10 | 0.000788s | 0.000792s | 0.000801s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000811s | 0.000800s | 0.000791s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000826s | 0.000802s | 0.000792s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000804s | 0.000809s | 0.000792s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000828s | 0.000818s | 0.000812s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000832s | 0.000794s | 0.000808s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000830s | 0.000808s | 0.000845s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000815s | 0.000796s | 0.000830s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000780s | 0.000821s | 0.000833s | byte equality observed |
| optional_test_hash.test | 10 | 0.000818s | 0.000768s | 0.000802s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000819s | 0.000805s | 0.000806s | byte equality observed |
| optional_test_io.test | 10 | 0.000819s | 0.000847s | 0.000815s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000791s | 0.000778s | 0.000816s | byte equality observed |
| optional_test_map.test | 10 | 0.000809s | 0.000820s | 0.000809s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000826s | 0.000822s | 0.000849s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000829s | 0.000849s | 0.000850s | byte equality observed |
| optional_test_move.test | 10 | 0.000799s | 0.000790s | 0.000822s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000812s | 0.000788s | 0.000833s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000376s | 0.000370s | 0.000811s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000835s | 0.000831s | 0.000809s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000794s | 0.000833s | 0.000794s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000815s | 0.000825s | 0.000834s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000820s | 0.000842s | 0.000817s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000815s | 0.000820s | 0.000821s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000806s | 0.000833s | 0.000832s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000816s | 0.000846s | 0.000803s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000822s | 0.000852s | 0.000845s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000814s | 0.000826s | 0.000827s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000855s | 0.000820s | 0.000845s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000832s | 0.000818s | 0.000845s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000823s | 0.000808s | 0.000836s | byte equality observed |
| optional_test_swap.test | 10 | 0.000823s | 0.000820s | 0.000836s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000788s | 0.000790s | 0.000844s | byte equality observed |
| optional_test_tie.test | 10 | 0.000806s | 0.000816s | 0.000816s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000814s | 0.000836s | 0.000825s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000770s | 0.000825s | 0.000787s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000823s | 0.000786s | 0.000818s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000802s | 0.000799s | 0.000813s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
