# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.218713 | 1.342113 | 0.775282 | 0.001482 | 0.001602 | 0.001445 |
| optional_test_assign.test | RUN | 0.109529 | 0.274095 | 0.348643 | 0.001209 | 0.001394 | 0.001467 |
| optional_test_swap.test | RUN | 0.120003 | 0.344393 | 0.379758 | 0.001112 | 0.001128 | 0.001129 |
| optional_test_constexpr.test | COMPILE | 0.079959 | 0.184115 | 0.221134 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.117700 | 0.460391 | 0.379095 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.076499 | 0.177432 | 0.217900 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.124281 | 0.358771 | 0.419093 | 0.001377 | 0.001430 | 0.001245 |
| optional_test_constructors.test | RUN | 0.257390 | 1.352552 | 1.105035 | 0.001326 | 0.001244 | 0.001466 |
| optional_test_convert_from_T.test | RUN | 0.115549 | 0.293776 | 0.369462 | 0.001546 | 0.001416 | 0.001318 |
| optional_test_convert_assign.test | RUN | 0.111105 | 0.285143 | 0.343117 | 0.001206 | 0.001203 | 0.001203 |
| optional_test_empty_braces.test | RUN | 0.110465 | 0.280481 | 0.343101 | 0.001520 | 0.001370 | 0.001402 |
| optional_test_make_optional.test | RUN | 0.159118 | 0.436384 | 0.568417 | 0.001539 | 0.001159 | 0.001231 |
| optional_test_flat_map.test | RUN | 0.169663 | 0.511301 | 0.630938 | 0.001272 | 0.001306 | 0.001343 |
| optional_test_hash.test | RUN | 0.141280 | 0.396868 | 0.468202 | 0.001338 | 0.001176 | 0.001276 |
| optional_test_map.test | RUN | 0.171903 | 0.493833 | 0.654674 | 0.001297 | 0.001184 | 0.001237 |
| optional_test_tie.test | RUN | 0.125060 | 0.317429 | 0.382274 | 0.001239 | 0.001268 | 0.001188 |
| optional_test_ranges_find.test | RUN | 0.110217 | 0.268505 | 0.333830 | 0.001291 | 0.001228 | 0.001267 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.149877 | 0.813437 | 0.494436 | 0.001192 | 0.001174 | 0.001278 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.115933 | 0.342317 | 0.376523 | 0.001286 | 0.001538 | 0.001264 |
| optional_test_ref_assign_const_int.test | RUN | 0.120118 | 0.350350 | 0.375106 | 0.001328 | 0.001196 | 0.001476 |
| optional_test_ref_converting_ctor.test | RUN | 0.139663 | 0.499010 | 0.414286 | 0.001269 | 0.001331 | 0.001150 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.113763 | 0.321170 | 0.373914 | 0.001320 | 0.001237 | 0.001281 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.108587 | 0.299487 | 0.360093 | 0.001275 | 0.000875 | 0.001159 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.110213 | 0.291225 | 0.348677 | 0.001416 | 0.001160 | 0.001222 |
| optional_test_ref_portable_minimum.test | RUN | 0.364012 | 1.646017 | 1.272531 | 0.001410 | 0.001235 | 0.001180 |
| optional_test_ref_move.test | RUN | 0.117880 | 0.312137 | 0.373554 | 0.001294 | 0.001523 | 0.001391 |
| optional_test_ref_to_val.test | RUN | 0.150049 | 0.642347 | 0.522090 | 0.001283 | 0.001236 | 0.001257 |
| optional_test_inplace_factory.test | RUN | 0.150215 | 0.583885 | 0.471877 | 0.001353 | 0.001225 | 0.001358 |
| optional_test_io.test | RUN | 0.146972 | 0.651006 | 0.486307 | 0.001412 | 0.001254 | 0.001222 |
| optional_test_move.test | RUN | 0.132808 | 0.429492 | 0.433108 | 0.001203 | 0.001353 | 0.001366 |
| optional_test_noexcept_move.test | RUN | 0.079478 | 0.185808 | 0.228581 | 0.000600 | 0.000619 | 0.001419 |
| optional_test_cmp_none.test | RUN | 0.115927 | 0.303508 | 0.357525 | 0.001336 | 0.001232 | 0.001374 |
| optional_test_value_access.test | RUN | 0.140659 | 0.513789 | 0.477017 | 0.001315 | 0.001358 | 0.001498 |
| optional_test_emplace.test | RUN | 0.142466 | 0.508648 | 0.485521 | 0.001165 | 0.001011 | 0.001248 |
| optional_test_minimum_requirements.test | RUN | 0.125652 | 0.402879 | 0.429508 | 0.001077 | 0.001307 | 0.001265 |
| optional_test_msvc_bug_workaround.test | RUN | 0.113466 | 0.276215 | 0.353523 | 0.001422 | 0.001131 | 0.001138 |
| optional_test_member_T.test | RUN | 0.110439 | 0.274595 | 0.340952 | 0.001144 | 0.001274 | 0.001160 |
| optional_test_tc_base.test | RUN | 0.110870 | 0.274763 | 0.345667 | 0.001350 | 0.001258 | 0.001273 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.081655 | 0.189137 | 0.229917 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.079161 | 0.180572 | 0.216214 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.072900 | 0.170101 | 0.201593 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.100167 | 0.235476 | 0.310978 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.071863 | 0.172334 | 0.201149 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.072678 | 0.172499 | 0.203411 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.074028 | 0.171155 | 0.207430 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.072733 | 0.165535 | 0.200078 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.071431 | 0.171570 | 0.200882 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.072262 | 0.169985 | 0.200852 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.071577 | 0.170351 | 0.196627 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.119101 | 0.269383 | 0.353434 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.117960 | 0.270686 | 0.353745 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.071608 | 0.169654 | 0.195498 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.073299 | 0.171383 | 0.204458 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069870 | 0.166165 | 0.195413 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.072298 | 0.166825 | 0.199632 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.072528 | 0.168442 | 0.202183 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.071998 | 0.166430 | 0.202293 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.072664 | 0.166991 | 0.198360 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.071134 | 0.169382 | 0.200030 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.071402 | 0.170549 | 0.201832 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.070478 | 0.169111 | 0.203061 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.098071 | 0.222447 | 0.291963 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.077728 | 0.187147 | 0.249424 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.073846 | 0.172385 | 0.207874 | — | — | — |
| optional_test_static_properties.test | RUN | 0.170744 | 0.389593 | 0.518245 | 0.001284 | 0.001257 | 0.001287 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.078477 | 0.182602 | 0.220828 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.080104 | 0.186660 | 0.230531 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.074932 | 0.175929 | 0.212633 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.088689 | 0.224884 | 0.291045 | 0.001408 | 0.001276 | 0.001352 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.089938 | 0.229203 | 0.288728 | 0.001177 | 0.001255 | 0.001180 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.089689 | 0.229175 | 0.285332 | 0.000900 | 0.001158 | 0.001207 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.092052 | 0.240693 | 0.288085 | 0.000930 | 0.001279 | 0.001279 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.079686 | 0.141483 | 0.218394 | 0.000896 | 0.000895 | 0.000902 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.053502 | 0.147298 | 0.169503 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.007×, 1.002× | 0.994× |
| clang | 1.012× | 1.013×, 1.012× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000862s | 0.000850s | 0.000854s | byte equality observed |
| optional_test_assign.test | 10 | 0.000811s | 0.000782s | 0.000805s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000802s | 0.000795s | 0.000815s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000828s | 0.000819s | 0.000825s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000807s | 0.000842s | 0.000782s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000800s | 0.000798s | 0.000812s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000824s | 0.000788s | 0.000792s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000830s | 0.000838s | 0.000841s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000825s | 0.000835s | 0.000786s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000813s | 0.000834s | 0.000808s | byte equality observed |
| optional_test_hash.test | 10 | 0.000814s | 0.000796s | 0.000826s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000825s | 0.000820s | 0.000801s | byte equality observed |
| optional_test_io.test | 10 | 0.000813s | 0.000806s | 0.000827s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000794s | 0.000828s | 0.000792s | byte equality observed |
| optional_test_map.test | 10 | 0.000810s | 0.000819s | 0.000819s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000783s | 0.000821s | 0.000805s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000821s | 0.000828s | 0.000823s | byte equality observed |
| optional_test_move.test | 10 | 0.000790s | 0.000789s | 0.000784s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000804s | 0.000809s | 0.000803s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000374s | 0.000380s | 0.000799s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000790s | 0.000803s | 0.000814s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000788s | 0.000804s | 0.000851s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000807s | 0.000821s | 0.000835s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000824s | 0.000842s | 0.000824s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000800s | 0.000847s | 0.000783s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000810s | 0.000830s | 0.000817s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000773s | 0.000828s | 0.000803s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000804s | 0.000823s | 0.000831s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000814s | 0.000824s | 0.000826s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000844s | 0.000850s | 0.000831s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000829s | 0.000832s | 0.000818s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000824s | 0.000840s | 0.000813s | byte equality observed |
| optional_test_swap.test | 10 | 0.000825s | 0.000829s | 0.000846s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000812s | 0.000818s | 0.000806s | byte equality observed |
| optional_test_tie.test | 10 | 0.000791s | 0.000804s | 0.000835s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000836s | 0.000830s | 0.000822s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000774s | 0.000806s | 0.000793s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000801s | 0.000791s | 0.000788s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000799s | 0.000780s | 0.000799s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
