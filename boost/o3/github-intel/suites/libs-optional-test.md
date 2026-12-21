# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.219310 | 1.353530 | 0.760853 | 0.001335 | 0.001375 | 0.001218 |
| optional_test_assign.test | RUN | 0.106850 | 0.275711 | 0.331844 | 0.001255 | 0.001369 | 0.001247 |
| optional_test_swap.test | RUN | 0.117538 | 0.343345 | 0.376353 | 0.001183 | 0.001396 | 0.001149 |
| optional_test_constexpr.test | COMPILE | 0.075870 | 0.182729 | 0.213411 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.117135 | 0.450943 | 0.348498 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.076171 | 0.181467 | 0.205697 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.125397 | 0.352048 | 0.410785 | 0.001363 | 0.001342 | 0.001277 |
| optional_test_constructors.test | RUN | 0.258776 | 1.346138 | 1.076942 | 0.001198 | 0.000890 | 0.001251 |
| optional_test_convert_from_T.test | RUN | 0.117515 | 0.285730 | 0.360380 | 0.001337 | 0.001395 | 0.001417 |
| optional_test_convert_assign.test | RUN | 0.112430 | 0.275480 | 0.336375 | 0.001134 | 0.001142 | 0.001207 |
| optional_test_empty_braces.test | RUN | 0.110655 | 0.276580 | 0.345643 | 0.001282 | 0.001285 | 0.001110 |
| optional_test_make_optional.test | RUN | 0.154837 | 0.432582 | 0.550528 | 0.001351 | 0.001280 | 0.001255 |
| optional_test_flat_map.test | RUN | 0.169729 | 0.513042 | 0.630124 | 0.001173 | 0.001128 | 0.001293 |
| optional_test_hash.test | RUN | 0.135875 | 0.406444 | 0.443215 | 0.001168 | 0.001207 | 0.001115 |
| optional_test_map.test | RUN | 0.173117 | 0.482550 | 0.644710 | 0.001197 | 0.001284 | 0.001280 |
| optional_test_tie.test | RUN | 0.119317 | 0.311138 | 0.367179 | 0.001367 | 0.001174 | 0.001277 |
| optional_test_ranges_find.test | RUN | 0.106309 | 0.270056 | 0.330642 | 0.001128 | 0.001308 | 0.001149 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.148596 | 0.810401 | 0.480366 | 0.001136 | 0.001359 | 0.001196 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.115120 | 0.340744 | 0.370283 | 0.001310 | 0.001355 | 0.001156 |
| optional_test_ref_assign_const_int.test | RUN | 0.119570 | 0.348886 | 0.366170 | 0.001342 | 0.001133 | 0.001184 |
| optional_test_ref_converting_ctor.test | RUN | 0.135461 | 0.488695 | 0.411866 | 0.001240 | 0.001238 | 0.001257 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.114842 | 0.325847 | 0.347368 | 0.001120 | 0.001295 | 0.001262 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.111968 | 0.298259 | 0.341087 | 0.000912 | 0.001085 | 0.001154 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.111449 | 0.288222 | 0.338269 | 0.001199 | 0.001236 | 0.001179 |
| optional_test_ref_portable_minimum.test | RUN | 0.431279 | 1.626580 | 1.250481 | 0.001312 | 0.001360 | 0.001099 |
| optional_test_ref_move.test | RUN | 0.120735 | 0.306190 | 0.356885 | 0.001334 | 0.001424 | 0.001192 |
| optional_test_ref_to_val.test | RUN | 0.153383 | 0.628022 | 0.503502 | 0.001214 | 0.001168 | 0.001198 |
| optional_test_inplace_factory.test | RUN | 0.148497 | 0.583109 | 0.466112 | 0.001222 | 0.001472 | 0.001320 |
| optional_test_io.test | RUN | 0.143725 | 0.654974 | 0.489648 | 0.001298 | 0.001235 | 0.001250 |
| optional_test_move.test | RUN | 0.131764 | 0.428970 | 0.404635 | 0.001087 | 0.000988 | 0.001151 |
| optional_test_noexcept_move.test | RUN | 0.079946 | 0.187631 | 0.214164 | 0.000437 | 0.000532 | 0.001115 |
| optional_test_cmp_none.test | RUN | 0.111767 | 0.295409 | 0.347706 | 0.001262 | 0.001207 | 0.001185 |
| optional_test_value_access.test | RUN | 0.141864 | 0.520132 | 0.462962 | 0.001268 | 0.001394 | 0.001182 |
| optional_test_emplace.test | RUN | 0.136231 | 0.498601 | 0.462731 | 0.001222 | 0.001438 | 0.001212 |
| optional_test_minimum_requirements.test | RUN | 0.125658 | 0.396788 | 0.411475 | 0.001424 | 0.001062 | 0.001127 |
| optional_test_msvc_bug_workaround.test | RUN | 0.111061 | 0.270212 | 0.334312 | 0.001141 | 0.001139 | 0.001192 |
| optional_test_member_T.test | RUN | 0.108278 | 0.262365 | 0.332979 | 0.001308 | 0.001209 | 0.001177 |
| optional_test_tc_base.test | RUN | 0.112233 | 0.270405 | 0.336506 | 0.001142 | 0.001173 | 0.001248 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.081701 | 0.187629 | 0.221592 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.075859 | 0.182988 | 0.208396 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.071757 | 0.170369 | 0.187354 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.096077 | 0.237444 | 0.302711 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.069849 | 0.167861 | 0.194052 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.072682 | 0.169430 | 0.202375 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.073653 | 0.171066 | 0.204012 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.071710 | 0.172017 | 0.199553 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.070250 | 0.167779 | 0.194966 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.071390 | 0.167727 | 0.199987 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.072024 | 0.165387 | 0.197534 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.117230 | 0.267218 | 0.346766 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.118025 | 0.264756 | 0.338758 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.069269 | 0.165557 | 0.193545 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.074184 | 0.169555 | 0.197293 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069666 | 0.164733 | 0.184853 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.071998 | 0.159874 | 0.193006 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.071532 | 0.169720 | 0.198545 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.072089 | 0.168364 | 0.191890 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.072166 | 0.165484 | 0.193856 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069343 | 0.168252 | 0.192031 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070744 | 0.167844 | 0.196021 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.070492 | 0.167506 | 0.189461 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.096122 | 0.221653 | 0.285687 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.078185 | 0.188338 | 0.241768 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.074016 | 0.168291 | 0.207954 | — | — | — |
| optional_test_static_properties.test | RUN | 0.168285 | 0.383876 | 0.514347 | 0.001233 | 0.001219 | 0.001309 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.076784 | 0.177892 | 0.215083 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.077770 | 0.191893 | 0.219673 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.075805 | 0.179797 | 0.209574 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.090782 | 0.232311 | 0.283934 | 0.001295 | 0.001344 | 0.001234 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088217 | 0.232624 | 0.285485 | 0.001454 | 0.001267 | 0.001198 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.089726 | 0.233847 | 0.282612 | 0.001117 | 0.001276 | 0.001035 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.091880 | 0.235677 | 0.289766 | 0.000895 | 0.001379 | 0.000918 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.067557 | 0.165661 | 0.214955 | 0.000897 | 0.000833 | 0.000802 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.050089 | 0.137728 | 0.195506 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.993×, 0.997× | 1.005× |
| clang | 1.004× | 1.002×, 1.007× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000841s | 0.000835s | 0.000856s | byte equality observed |
| optional_test_assign.test | 10 | 0.000769s | 0.000780s | 0.000817s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000813s | 0.000774s | 0.000774s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000828s | 0.000771s | 0.000788s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000807s | 0.000787s | 0.000808s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000791s | 0.000793s | 0.000807s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000804s | 0.000785s | 0.000780s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000820s | 0.000815s | 0.000818s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000786s | 0.000811s | 0.000802s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000792s | 0.000799s | 0.000801s | byte equality observed |
| optional_test_hash.test | 10 | 0.000780s | 0.000800s | 0.000815s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000801s | 0.000809s | 0.000813s | byte equality observed |
| optional_test_io.test | 10 | 0.000824s | 0.000818s | 0.000786s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000777s | 0.000798s | 0.000781s | byte equality observed |
| optional_test_map.test | 10 | 0.000794s | 0.000819s | 0.000815s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000805s | 0.000796s | 0.000800s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000837s | 0.000837s | 0.000801s | byte equality observed |
| optional_test_move.test | 10 | 0.000823s | 0.000828s | 0.000814s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000790s | 0.000804s | 0.000797s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000366s | 0.000363s | 0.000780s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000771s | 0.000783s | 0.000771s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000813s | 0.000807s | 0.000801s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000810s | 0.000791s | 0.000790s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000805s | 0.000786s | 0.000831s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000799s | 0.000780s | 0.000804s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000784s | 0.000789s | 0.000800s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000793s | 0.000799s | 0.000812s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000812s | 0.000781s | 0.000798s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000845s | 0.000807s | 0.000796s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000835s | 0.000809s | 0.000821s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000801s | 0.000783s | 0.000808s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000790s | 0.000802s | 0.000790s | byte equality observed |
| optional_test_swap.test | 10 | 0.000811s | 0.000769s | 0.000794s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000817s | 0.000798s | 0.000792s | byte equality observed |
| optional_test_tie.test | 10 | 0.000806s | 0.000791s | 0.000799s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000840s | 0.000812s | 0.000806s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000779s | 0.000810s | 0.000777s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000777s | 0.000786s | 0.000785s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000797s | 0.000790s | 0.000803s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
