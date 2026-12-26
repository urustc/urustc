# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.217448 | 1.351968 | 0.757061 | 0.001273 | 0.001357 | 0.001129 |
| optional_test_assign.test | RUN | 0.108521 | 0.276814 | 0.343451 | 0.001318 | 0.001338 | 0.001160 |
| optional_test_swap.test | RUN | 0.117492 | 0.350659 | 0.371730 | 0.001269 | 0.001353 | 0.001083 |
| optional_test_constexpr.test | COMPILE | 0.077936 | 0.186372 | 0.212275 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.112926 | 0.462341 | 0.349554 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.076486 | 0.185632 | 0.207985 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.123626 | 0.363294 | 0.410732 | 0.001128 | 0.001459 | 0.001092 |
| optional_test_constructors.test | RUN | 0.255063 | 1.360234 | 1.075434 | 0.001102 | 0.001240 | 0.001337 |
| optional_test_convert_from_T.test | RUN | 0.113480 | 0.296876 | 0.362049 | 0.001267 | 0.001408 | 0.001059 |
| optional_test_convert_assign.test | RUN | 0.111844 | 0.286754 | 0.344981 | 0.001238 | 0.001243 | 0.001063 |
| optional_test_empty_braces.test | RUN | 0.109742 | 0.280960 | 0.349916 | 0.001248 | 0.001370 | 0.001175 |
| optional_test_make_optional.test | RUN | 0.160437 | 0.442281 | 0.550212 | 0.001394 | 0.001279 | 0.001137 |
| optional_test_flat_map.test | RUN | 0.166497 | 0.513289 | 0.627151 | 0.001092 | 0.001344 | 0.001099 |
| optional_test_hash.test | RUN | 0.136739 | 0.415671 | 0.451052 | 0.001281 | 0.001246 | 0.001120 |
| optional_test_map.test | RUN | 0.169402 | 0.490783 | 0.648692 | 0.001197 | 0.001287 | 0.001046 |
| optional_test_tie.test | RUN | 0.121970 | 0.324308 | 0.367520 | 0.001301 | 0.001282 | 0.001025 |
| optional_test_ranges_find.test | RUN | 0.105172 | 0.268964 | 0.323269 | 0.001148 | 0.001141 | 0.001042 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.144908 | 0.821451 | 0.487270 | 0.001202 | 0.001220 | 0.001334 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.118724 | 0.343471 | 0.368547 | 0.001217 | 0.001418 | 0.001194 |
| optional_test_ref_assign_const_int.test | RUN | 0.117844 | 0.350093 | 0.364072 | 0.001217 | 0.001163 | 0.001121 |
| optional_test_ref_converting_ctor.test | RUN | 0.137270 | 0.500928 | 0.408094 | 0.001272 | 0.001362 | 0.001057 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.114253 | 0.328482 | 0.362575 | 0.001169 | 0.000893 | 0.001047 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.109106 | 0.300152 | 0.340629 | 0.001364 | 0.001320 | 0.001069 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.107627 | 0.290433 | 0.330519 | 0.001306 | 0.001144 | 0.001058 |
| optional_test_ref_portable_minimum.test | RUN | 0.424473 | 1.632150 | 1.244933 | 0.001307 | 0.001250 | 0.001122 |
| optional_test_ref_move.test | RUN | 0.115856 | 0.305724 | 0.354776 | 0.001163 | 0.001220 | 0.001080 |
| optional_test_ref_to_val.test | RUN | 0.150599 | 0.633042 | 0.500774 | 0.001318 | 0.001171 | 0.001064 |
| optional_test_inplace_factory.test | RUN | 0.148879 | 0.590540 | 0.462710 | 0.001153 | 0.001154 | 0.001053 |
| optional_test_io.test | RUN | 0.140979 | 0.658132 | 0.483782 | 0.001167 | 0.001282 | 0.001251 |
| optional_test_move.test | RUN | 0.129468 | 0.438228 | 0.409497 | 0.001132 | 0.001359 | 0.001106 |
| optional_test_noexcept_move.test | RUN | 0.078344 | 0.186159 | 0.214233 | 0.000511 | 0.000568 | 0.001080 |
| optional_test_cmp_none.test | RUN | 0.113087 | 0.301418 | 0.345377 | 0.001169 | 0.001349 | 0.001232 |
| optional_test_value_access.test | RUN | 0.140398 | 0.518407 | 0.467216 | 0.001309 | 0.001458 | 0.001219 |
| optional_test_emplace.test | RUN | 0.140684 | 0.505671 | 0.478099 | 0.001189 | 0.001136 | 0.001157 |
| optional_test_minimum_requirements.test | RUN | 0.124968 | 0.398833 | 0.412596 | 0.001391 | 0.001219 | 0.001135 |
| optional_test_msvc_bug_workaround.test | RUN | 0.109301 | 0.277063 | 0.342652 | 0.001099 | 0.001272 | 0.001143 |
| optional_test_member_T.test | RUN | 0.110945 | 0.273015 | 0.332467 | 0.001176 | 0.001229 | 0.001063 |
| optional_test_tc_base.test | RUN | 0.107221 | 0.276445 | 0.336845 | 0.001250 | 0.001336 | 0.001065 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.082251 | 0.187828 | 0.217373 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.077227 | 0.182489 | 0.209830 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.070901 | 0.169280 | 0.188442 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.099735 | 0.234292 | 0.303751 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.070863 | 0.173206 | 0.194613 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.072226 | 0.172653 | 0.195177 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.073606 | 0.177162 | 0.201092 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.071733 | 0.164968 | 0.197067 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.070747 | 0.170786 | 0.193358 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.071194 | 0.167612 | 0.194483 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.071565 | 0.171603 | 0.189807 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.116771 | 0.270663 | 0.336659 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.116961 | 0.270876 | 0.337538 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.070063 | 0.168800 | 0.191607 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.072856 | 0.172421 | 0.197489 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069868 | 0.169159 | 0.188260 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.072510 | 0.167502 | 0.191733 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.072109 | 0.165770 | 0.192501 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.072387 | 0.169000 | 0.181978 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.070125 | 0.167438 | 0.194108 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069774 | 0.169123 | 0.187827 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070799 | 0.169629 | 0.189718 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.070768 | 0.172628 | 0.188965 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.096090 | 0.221377 | 0.286893 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.077299 | 0.190022 | 0.237662 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.072783 | 0.172416 | 0.199301 | — | — | — |
| optional_test_static_properties.test | RUN | 0.169796 | 0.397478 | 0.513064 | 0.001350 | 0.001253 | 0.001188 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.075454 | 0.188133 | 0.217982 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.076565 | 0.192868 | 0.226620 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.073661 | 0.176444 | 0.206054 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.088148 | 0.231863 | 0.286913 | 0.001138 | 0.001272 | 0.001037 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088582 | 0.239827 | 0.286592 | 0.001130 | 0.001266 | 0.001033 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.085728 | 0.230933 | 0.279707 | 0.001142 | 0.001144 | 0.001086 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.090364 | 0.243413 | 0.286027 | 0.000880 | 0.000938 | 0.001154 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.075606 | 0.161235 | 0.214374 | 0.000860 | 0.000909 | 0.000791 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.057203 | 0.151856 | 0.165571 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.009×, 0.987× | 1.008× |
| clang | 1.014× | 1.022×, 1.006× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000875s | 0.000899s | 0.000869s | byte equality observed |
| optional_test_assign.test | 10 | 0.000817s | 0.000825s | 0.000811s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000804s | 0.000782s | 0.000822s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000828s | 0.000849s | 0.000817s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000818s | 0.000833s | 0.000806s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000818s | 0.000817s | 0.000827s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000811s | 0.000815s | 0.000802s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000828s | 0.000836s | 0.000815s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000820s | 0.000828s | 0.000805s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000814s | 0.000794s | 0.000780s | byte equality observed |
| optional_test_hash.test | 10 | 0.000823s | 0.000815s | 0.000790s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000832s | 0.000822s | 0.000829s | byte equality observed |
| optional_test_io.test | 10 | 0.000822s | 0.000802s | 0.000833s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000816s | 0.000788s | 0.000818s | byte equality observed |
| optional_test_map.test | 10 | 0.000820s | 0.000804s | 0.000786s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000822s | 0.000828s | 0.000798s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000857s | 0.000825s | 0.000829s | byte equality observed |
| optional_test_move.test | 10 | 0.000802s | 0.000842s | 0.000800s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000802s | 0.000804s | 0.000802s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000376s | 0.000364s | 0.000793s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000796s | 0.000803s | 0.000784s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000814s | 0.000795s | 0.000793s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000805s | 0.000819s | 0.000807s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000798s | 0.000803s | 0.000827s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000824s | 0.000852s | 0.000821s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000792s | 0.000851s | 0.000827s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000813s | 0.000826s | 0.000845s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000815s | 0.000815s | 0.000785s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000822s | 0.000821s | 0.000832s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000857s | 0.000818s | 0.000863s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000820s | 0.000833s | 0.000829s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000795s | 0.000835s | 0.000806s | byte equality observed |
| optional_test_swap.test | 10 | 0.000807s | 0.000859s | 0.000790s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000817s | 0.000848s | 0.000783s | byte equality observed |
| optional_test_tie.test | 10 | 0.000810s | 0.000796s | 0.000782s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000844s | 0.000846s | 0.000816s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000785s | 0.000794s | 0.000786s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000796s | 0.000791s | 0.000798s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000807s | 0.000798s | 0.000803s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
