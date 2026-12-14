# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.214071 | 1.321497 | 0.763396 | 0.001449 | 0.001295 | 0.001337 |
| optional_test_assign.test | RUN | 0.110483 | 0.272541 | 0.343696 | 0.001290 | 0.001376 | 0.001296 |
| optional_test_swap.test | RUN | 0.118636 | 0.335999 | 0.373567 | 0.001249 | 0.001299 | 0.001142 |
| optional_test_constexpr.test | COMPILE | 0.079968 | 0.180891 | 0.217897 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.118397 | 0.453781 | 0.353406 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.078518 | 0.173914 | 0.212464 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.126224 | 0.349772 | 0.421159 | 0.001350 | 0.001195 | 0.001348 |
| optional_test_constructors.test | RUN | 0.264614 | 1.313051 | 1.092211 | 0.001232 | 0.001312 | 0.001292 |
| optional_test_convert_from_T.test | RUN | 0.117620 | 0.287555 | 0.364348 | 0.001357 | 0.001306 | 0.001195 |
| optional_test_convert_assign.test | RUN | 0.115030 | 0.277317 | 0.346205 | 0.001330 | 0.001152 | 0.001320 |
| optional_test_empty_braces.test | RUN | 0.116429 | 0.276101 | 0.355862 | 0.001374 | 0.001190 | 0.001310 |
| optional_test_make_optional.test | RUN | 0.160226 | 0.425310 | 0.559263 | 0.001401 | 0.001278 | 0.001183 |
| optional_test_flat_map.test | RUN | 0.172963 | 0.503676 | 0.633244 | 0.001247 | 0.001052 | 0.001185 |
| optional_test_hash.test | RUN | 0.141514 | 0.399731 | 0.449175 | 0.001244 | 0.001265 | 0.001298 |
| optional_test_map.test | RUN | 0.175030 | 0.485943 | 0.645478 | 0.001287 | 0.001211 | 0.001111 |
| optional_test_tie.test | RUN | 0.122036 | 0.306182 | 0.375277 | 0.001505 | 0.001124 | 0.001192 |
| optional_test_ranges_find.test | RUN | 0.115336 | 0.264495 | 0.326804 | 0.001249 | 0.001367 | 0.001130 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.132960 | 0.806889 | 0.492564 | 0.001287 | 0.001197 | 0.001423 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.119807 | 0.333790 | 0.365071 | 0.001272 | 0.001353 | 0.001311 |
| optional_test_ref_assign_const_int.test | RUN | 0.119681 | 0.348023 | 0.384746 | 0.001538 | 0.001151 | 0.001383 |
| optional_test_ref_converting_ctor.test | RUN | 0.128890 | 0.490489 | 0.422700 | 0.001236 | 0.001216 | 0.001366 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.117309 | 0.320943 | 0.370161 | 0.001318 | 0.001176 | 0.001274 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.114161 | 0.293072 | 0.335538 | 0.001251 | 0.001163 | 0.001361 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.114417 | 0.288404 | 0.349491 | 0.001575 | 0.001205 | 0.001193 |
| optional_test_ref_portable_minimum.test | RUN | 0.438308 | 1.610851 | 1.262406 | 0.001344 | 0.001226 | 0.001240 |
| optional_test_ref_move.test | RUN | 0.118552 | 0.305524 | 0.368905 | 0.001304 | 0.001228 | 0.001297 |
| optional_test_ref_to_val.test | RUN | 0.143222 | 0.623709 | 0.510683 | 0.001354 | 0.001290 | 0.001284 |
| optional_test_inplace_factory.test | RUN | 0.146624 | 0.578326 | 0.463631 | 0.001265 | 0.001178 | 0.001313 |
| optional_test_io.test | RUN | 0.143449 | 0.637953 | 0.487337 | 0.001199 | 0.001271 | 0.001159 |
| optional_test_move.test | RUN | 0.132946 | 0.431039 | 0.430653 | 0.001280 | 0.001214 | 0.001277 |
| optional_test_noexcept_move.test | RUN | 0.081722 | 0.182926 | 0.212759 | 0.000476 | 0.000537 | 0.001339 |
| optional_test_cmp_none.test | RUN | 0.114389 | 0.299183 | 0.355906 | 0.001246 | 0.001171 | 0.001191 |
| optional_test_value_access.test | RUN | 0.137058 | 0.505090 | 0.475509 | 0.001258 | 0.001261 | 0.001338 |
| optional_test_emplace.test | RUN | 0.139370 | 0.486631 | 0.478361 | 0.001386 | 0.001342 | 0.001349 |
| optional_test_minimum_requirements.test | RUN | 0.125471 | 0.387903 | 0.422890 | 0.001248 | 0.001119 | 0.001260 |
| optional_test_msvc_bug_workaround.test | RUN | 0.110891 | 0.274258 | 0.343479 | 0.001361 | 0.001100 | 0.001244 |
| optional_test_member_T.test | RUN | 0.111965 | 0.269686 | 0.335416 | 0.001228 | 0.001230 | 0.001067 |
| optional_test_tc_base.test | RUN | 0.111185 | 0.269463 | 0.341430 | 0.001273 | 0.001319 | 0.001360 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.084225 | 0.182399 | 0.221907 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.078530 | 0.178800 | 0.218706 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.072794 | 0.162954 | 0.199488 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.101581 | 0.230710 | 0.304059 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.072508 | 0.166997 | 0.198633 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.073304 | 0.168232 | 0.200428 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.074962 | 0.168815 | 0.203241 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.073244 | 0.163824 | 0.201451 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.072683 | 0.167063 | 0.197066 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.072504 | 0.165337 | 0.203680 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.073628 | 0.166688 | 0.199321 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.120380 | 0.265403 | 0.345693 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.119075 | 0.268342 | 0.345335 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.072027 | 0.165973 | 0.203087 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.074413 | 0.169361 | 0.203012 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.072129 | 0.165334 | 0.188371 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.072989 | 0.166693 | 0.194872 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.073017 | 0.164664 | 0.200938 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.073160 | 0.167473 | 0.195780 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.073691 | 0.165737 | 0.204511 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.071294 | 0.166991 | 0.197118 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.068762 | 0.168631 | 0.202218 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.069351 | 0.167809 | 0.201398 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.100021 | 0.221436 | 0.296144 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.078392 | 0.187094 | 0.243194 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.073531 | 0.164854 | 0.207353 | — | — | — |
| optional_test_static_properties.test | RUN | 0.172027 | 0.387124 | 0.521611 | 0.001429 | 0.001274 | 0.001226 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.077746 | 0.186122 | 0.221206 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.078978 | 0.188320 | 0.227281 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.075603 | 0.178057 | 0.213032 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.090555 | 0.230524 | 0.290907 | 0.001118 | 0.001193 | 0.001411 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.090644 | 0.232329 | 0.284451 | 0.001305 | 0.001133 | 0.001231 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.089711 | 0.231544 | 0.287809 | 0.001250 | 0.001128 | 0.001215 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091921 | 0.233750 | 0.283214 | 0.000902 | 0.001190 | 0.000966 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.074403 | 0.138428 | 0.224855 | 0.000921 | 0.000816 | 0.000958 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.038902 | 0.140231 | 0.216556 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.991×, 0.987× | 1.001× |
| clang | 1.015× | 1.012×, 1.018× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 5 | 0.000841s | 0.000853s | 0.000836s | byte equality observed |
| optional_test_assign.test | 10 | 0.000800s | 0.000773s | 0.000818s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000786s | 0.000761s | 0.000813s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000821s | 0.000783s | 0.000800s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000809s | 0.000793s | 0.000809s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000782s | 0.000776s | 0.000806s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000799s | 0.000786s | 0.000819s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000828s | 0.000808s | 0.000810s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000811s | 0.000792s | 0.000788s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000790s | 0.000793s | 0.000801s | byte equality observed |
| optional_test_hash.test | 10 | 0.000783s | 0.000819s | 0.000805s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000801s | 0.000828s | 0.000780s | byte equality observed |
| optional_test_io.test | 10 | 0.000801s | 0.000837s | 0.000789s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000781s | 0.000779s | 0.000775s | byte equality observed |
| optional_test_map.test | 10 | 0.000788s | 0.000778s | 0.000791s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000803s | 0.000775s | 0.000827s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000833s | 0.000836s | 0.000840s | byte equality observed |
| optional_test_move.test | 10 | 0.000812s | 0.000761s | 0.000832s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000814s | 0.000775s | 0.000800s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000357s | 0.000361s | 0.000787s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000800s | 0.000781s | 0.000781s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000793s | 0.000793s | 0.000820s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000817s | 0.000764s | 0.000794s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000816s | 0.000789s | 0.000807s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000791s | 0.000750s | 0.000788s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000805s | 0.000786s | 0.000827s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000817s | 0.000778s | 0.000806s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000826s | 0.000816s | 0.000810s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000805s | 0.000775s | 0.000794s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000817s | 0.000809s | 0.000836s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000798s | 0.000806s | 0.000819s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000797s | 0.000781s | 0.000793s | byte equality observed |
| optional_test_swap.test | 10 | 0.000798s | 0.000806s | 0.000816s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000804s | 0.000788s | 0.000825s | byte equality observed |
| optional_test_tie.test | 10 | 0.000790s | 0.000777s | 0.000794s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000809s | 0.000805s | 0.000816s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000771s | 0.000756s | 0.000792s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000763s | 0.000759s | 0.000804s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000790s | 0.000793s | 0.000807s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
