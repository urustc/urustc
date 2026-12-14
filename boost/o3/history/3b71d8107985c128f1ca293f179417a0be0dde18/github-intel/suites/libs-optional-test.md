# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.204156 | 1.309865 | 0.770133 | 0.001195 | 0.001306 | 0.001475 |
| optional_test_assign.test | RUN | 0.104592 | 0.266948 | 0.337188 | 0.001254 | 0.001322 | 0.001255 |
| optional_test_swap.test | RUN | 0.110993 | 0.337353 | 0.384796 | 0.001198 | 0.001227 | 0.001286 |
| optional_test_constexpr.test | COMPILE | 0.074553 | 0.180718 | 0.215863 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.108142 | 0.441133 | 0.352388 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.071344 | 0.177144 | 0.210695 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.111231 | 0.346004 | 0.409937 | 0.001285 | 0.001190 | 0.000893 |
| optional_test_constructors.test | RUN | 0.244024 | 1.295967 | 1.092343 | 0.001108 | 0.001172 | 0.001231 |
| optional_test_convert_from_T.test | RUN | 0.109950 | 0.288255 | 0.366648 | 0.001256 | 0.001185 | 0.001225 |
| optional_test_convert_assign.test | RUN | 0.104824 | 0.269207 | 0.339461 | 0.001209 | 0.001152 | 0.001131 |
| optional_test_empty_braces.test | RUN | 0.103680 | 0.271454 | 0.339602 | 0.001150 | 0.001264 | 0.001344 |
| optional_test_make_optional.test | RUN | 0.144896 | 0.419755 | 0.557530 | 0.001033 | 0.001152 | 0.001164 |
| optional_test_flat_map.test | RUN | 0.157296 | 0.495422 | 0.624812 | 0.001125 | 0.001095 | 0.001108 |
| optional_test_hash.test | RUN | 0.120119 | 0.393208 | 0.463732 | 0.001121 | 0.001092 | 0.001143 |
| optional_test_map.test | RUN | 0.153698 | 0.479860 | 0.641529 | 0.001156 | 0.001094 | 0.001296 |
| optional_test_tie.test | RUN | 0.111281 | 0.307044 | 0.375802 | 0.001229 | 0.001143 | 0.001307 |
| optional_test_ranges_find.test | RUN | 0.100238 | 0.260720 | 0.333552 | 0.001038 | 0.001127 | 0.001129 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.128488 | 0.787198 | 0.500767 | 0.001098 | 0.001096 | 0.001331 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.106338 | 0.331740 | 0.365349 | 0.001189 | 0.001195 | 0.001122 |
| optional_test_ref_assign_const_int.test | RUN | 0.105652 | 0.342923 | 0.379182 | 0.001174 | 0.001277 | 0.001109 |
| optional_test_ref_converting_ctor.test | RUN | 0.122498 | 0.483758 | 0.415695 | 0.001088 | 0.001160 | 0.001230 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.105336 | 0.317698 | 0.370741 | 0.001139 | 0.001269 | 0.001308 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.103903 | 0.288073 | 0.348536 | 0.001146 | 0.001198 | 0.001260 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.099175 | 0.287682 | 0.343441 | 0.001151 | 0.001026 | 0.001206 |
| optional_test_ref_portable_minimum.test | RUN | 0.407489 | 1.601533 | 1.245017 | 0.001149 | 0.001171 | 0.001159 |
| optional_test_ref_move.test | RUN | 0.108933 | 0.304437 | 0.354956 | 0.001099 | 0.001332 | 0.001231 |
| optional_test_ref_to_val.test | RUN | 0.136587 | 0.620325 | 0.505665 | 0.001252 | 0.001202 | 0.001245 |
| optional_test_inplace_factory.test | RUN | 0.137143 | 0.573681 | 0.465820 | 0.001055 | 0.001255 | 0.001210 |
| optional_test_io.test | RUN | 0.134345 | 0.632547 | 0.488556 | 0.001081 | 0.001228 | 0.001162 |
| optional_test_move.test | RUN | 0.119569 | 0.418926 | 0.411425 | 0.001264 | 0.001243 | 0.001275 |
| optional_test_noexcept_move.test | RUN | 0.074095 | 0.176677 | 0.215938 | 0.000520 | 0.000516 | 0.001126 |
| optional_test_cmp_none.test | RUN | 0.103337 | 0.287067 | 0.348837 | 0.001135 | 0.001105 | 0.001293 |
| optional_test_value_access.test | RUN | 0.128156 | 0.498896 | 0.461627 | 0.001226 | 0.001210 | 0.001231 |
| optional_test_emplace.test | RUN | 0.123165 | 0.486090 | 0.473255 | 0.001184 | 0.001166 | 0.001171 |
| optional_test_minimum_requirements.test | RUN | 0.115585 | 0.387317 | 0.423238 | 0.001252 | 0.001104 | 0.001269 |
| optional_test_msvc_bug_workaround.test | RUN | 0.099726 | 0.264957 | 0.345601 | 0.001090 | 0.001241 | 0.001142 |
| optional_test_member_T.test | RUN | 0.105966 | 0.258512 | 0.337024 | 0.001133 | 0.001452 | 0.001191 |
| optional_test_tc_base.test | RUN | 0.101872 | 0.261796 | 0.340397 | 0.001108 | 0.001146 | 0.001210 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.077309 | 0.186556 | 0.228863 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.070008 | 0.178549 | 0.216075 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.068575 | 0.161360 | 0.196986 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.092369 | 0.231578 | 0.309328 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.065050 | 0.161527 | 0.200644 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.066146 | 0.165072 | 0.199465 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.067452 | 0.164671 | 0.206868 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.066977 | 0.159588 | 0.202062 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.065785 | 0.160262 | 0.199715 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.065822 | 0.165145 | 0.198223 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.065360 | 0.163846 | 0.201366 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.109491 | 0.257397 | 0.350856 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.106813 | 0.250305 | 0.349394 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.063682 | 0.165945 | 0.197774 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.061968 | 0.166404 | 0.203846 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.064067 | 0.161323 | 0.195687 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.064566 | 0.162885 | 0.199631 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.064660 | 0.164437 | 0.194913 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.064011 | 0.163901 | 0.197799 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.062440 | 0.162452 | 0.198267 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.065221 | 0.163608 | 0.197296 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.065456 | 0.162764 | 0.196062 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.065703 | 0.166513 | 0.198354 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.091505 | 0.215221 | 0.290217 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.069264 | 0.182403 | 0.241525 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.067065 | 0.166465 | 0.203901 | — | — | — |
| optional_test_static_properties.test | RUN | 0.156017 | 0.380339 | 0.510166 | 0.001258 | 0.001201 | 0.001264 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.074134 | 0.179897 | 0.218721 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.073413 | 0.183472 | 0.220093 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.069151 | 0.171670 | 0.207605 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.083020 | 0.222287 | 0.288071 | 0.001254 | 0.000967 | 0.001059 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.082719 | 0.222825 | 0.282803 | 0.001067 | 0.001020 | 0.001326 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.083010 | 0.220951 | 0.282891 | 0.001013 | 0.000808 | 0.001005 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.082972 | 0.233251 | 0.281386 | 0.001159 | 0.000836 | 0.001276 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.060102 | 0.146668 | 0.191902 | 0.000785 | 0.000851 | 0.000830 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.050105 | 0.144345 | 0.182302 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.995×, 0.991× | 0.999× |
| clang | 1.008× | 1.006×, 1.009× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000831s | 0.000814s | 0.000821s | byte equality observed |
| optional_test_assign.test | 10 | 0.000777s | 0.000772s | 0.000792s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000783s | 0.000765s | 0.000784s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000809s | 0.000772s | 0.000806s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000843s | 0.000789s | 0.000785s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000797s | 0.000806s | 0.000795s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000811s | 0.000799s | 0.000792s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000828s | 0.000819s | 0.000794s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000794s | 0.000788s | 0.000788s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000815s | 0.000796s | 0.000798s | byte equality observed |
| optional_test_hash.test | 10 | 0.000791s | 0.000799s | 0.000790s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000795s | 0.000780s | 0.000777s | byte equality observed |
| optional_test_io.test | 10 | 0.000814s | 0.000798s | 0.000783s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000775s | 0.000786s | 0.000786s | byte equality observed |
| optional_test_map.test | 10 | 0.000789s | 0.000784s | 0.000805s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000782s | 0.000802s | 0.000786s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000821s | 0.000835s | 0.000805s | byte equality observed |
| optional_test_move.test | 10 | 0.000809s | 0.000781s | 0.000766s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000796s | 0.000776s | 0.000774s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000366s | 0.000369s | 0.000765s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000801s | 0.000804s | 0.000772s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000768s | 0.000799s | 0.000796s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000796s | 0.000788s | 0.000825s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000794s | 0.000812s | 0.000832s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000784s | 0.000786s | 0.000825s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000785s | 0.000807s | 0.000786s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000799s | 0.000787s | 0.000801s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000802s | 0.000788s | 0.000796s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000785s | 0.000806s | 0.000787s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000806s | 0.000803s | 0.000831s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000786s | 0.000788s | 0.000793s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000775s | 0.000767s | 0.000754s | byte equality observed |
| optional_test_swap.test | 10 | 0.000779s | 0.000778s | 0.000780s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000793s | 0.000781s | 0.000793s | byte equality observed |
| optional_test_tie.test | 10 | 0.000789s | 0.000801s | 0.000802s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000812s | 0.000805s | 0.000811s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000767s | 0.000772s | 0.000762s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000785s | 0.000770s | 0.000773s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000791s | 0.000790s | 0.000778s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
