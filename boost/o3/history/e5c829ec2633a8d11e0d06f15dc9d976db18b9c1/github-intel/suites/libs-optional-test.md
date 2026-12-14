# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.207082 | 1.325136 | 0.752235 | 0.001252 | 0.001218 | 0.001229 |
| optional_test_assign.test | RUN | 0.106505 | 0.270206 | 0.332946 | 0.001259 | 0.001333 | 0.001236 |
| optional_test_swap.test | RUN | 0.116789 | 0.334808 | 0.365501 | 0.001116 | 0.001287 | 0.001073 |
| optional_test_constexpr.test | COMPILE | 0.076610 | 0.182016 | 0.213042 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.114360 | 0.454813 | 0.365652 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.075373 | 0.174148 | 0.207356 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.121057 | 0.352018 | 0.415461 | 0.001216 | 0.001370 | 0.001095 |
| optional_test_constructors.test | RUN | 0.253464 | 1.318320 | 1.081501 | 0.001284 | 0.001182 | 0.001062 |
| optional_test_convert_from_T.test | RUN | 0.111821 | 0.290547 | 0.352520 | 0.001283 | 0.001279 | 0.001168 |
| optional_test_convert_assign.test | RUN | 0.111955 | 0.275635 | 0.351116 | 0.001181 | 0.001130 | 0.001222 |
| optional_test_empty_braces.test | RUN | 0.109426 | 0.275017 | 0.338026 | 0.001170 | 0.001279 | 0.001236 |
| optional_test_make_optional.test | RUN | 0.151085 | 0.427081 | 0.533769 | 0.001331 | 0.001296 | 0.001132 |
| optional_test_flat_map.test | RUN | 0.162885 | 0.505808 | 0.614738 | 0.001163 | 0.001138 | 0.001194 |
| optional_test_hash.test | RUN | 0.135273 | 0.399027 | 0.447709 | 0.001270 | 0.001141 | 0.001054 |
| optional_test_map.test | RUN | 0.171703 | 0.484887 | 0.634811 | 0.001182 | 0.001275 | 0.001095 |
| optional_test_tie.test | RUN | 0.115034 | 0.310566 | 0.353781 | 0.001136 | 0.001106 | 0.001069 |
| optional_test_ranges_find.test | RUN | 0.106088 | 0.270391 | 0.319913 | 0.001168 | 0.001265 | 0.001079 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.139187 | 0.803744 | 0.478261 | 0.001109 | 0.001408 | 0.001225 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.111776 | 0.337289 | 0.360269 | 0.001148 | 0.001188 | 0.001107 |
| optional_test_ref_assign_const_int.test | RUN | 0.113981 | 0.350626 | 0.360829 | 0.001083 | 0.001400 | 0.001441 |
| optional_test_ref_converting_ctor.test | RUN | 0.125523 | 0.493632 | 0.415099 | 0.001257 | 0.001281 | 0.001155 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.113268 | 0.318681 | 0.361531 | 0.001101 | 0.001281 | 0.001096 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.109450 | 0.298395 | 0.336267 | 0.001252 | 0.000932 | 0.001203 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.107468 | 0.293352 | 0.330832 | 0.001243 | 0.001194 | 0.001220 |
| optional_test_ref_portable_minimum.test | RUN | 0.429199 | 1.615840 | 1.246545 | 0.001256 | 0.001247 | 0.001225 |
| optional_test_ref_move.test | RUN | 0.118376 | 0.303334 | 0.367563 | 0.001116 | 0.001174 | 0.001245 |
| optional_test_ref_to_val.test | RUN | 0.136689 | 0.620612 | 0.503015 | 0.001176 | 0.001265 | 0.001208 |
| optional_test_inplace_factory.test | RUN | 0.142700 | 0.577242 | 0.463136 | 0.001386 | 0.001186 | 0.001279 |
| optional_test_io.test | RUN | 0.139253 | 0.639285 | 0.472984 | 0.001125 | 0.001459 | 0.001449 |
| optional_test_move.test | RUN | 0.130395 | 0.429547 | 0.409052 | 0.001104 | 0.001208 | 0.001042 |
| optional_test_noexcept_move.test | RUN | 0.078048 | 0.180225 | 0.210363 | 0.000492 | 0.000510 | 0.001052 |
| optional_test_cmp_none.test | RUN | 0.111579 | 0.295124 | 0.340094 | 0.001114 | 0.001304 | 0.001101 |
| optional_test_value_access.test | RUN | 0.133627 | 0.507753 | 0.460479 | 0.001209 | 0.001518 | 0.001275 |
| optional_test_emplace.test | RUN | 0.132639 | 0.499890 | 0.461476 | 0.001157 | 0.001146 | 0.001220 |
| optional_test_minimum_requirements.test | RUN | 0.121935 | 0.396416 | 0.411850 | 0.001226 | 0.001227 | 0.001232 |
| optional_test_msvc_bug_workaround.test | RUN | 0.105199 | 0.263600 | 0.330032 | 0.001108 | 0.001229 | 0.001237 |
| optional_test_member_T.test | RUN | 0.109349 | 0.266369 | 0.329180 | 0.001158 | 0.001116 | 0.001115 |
| optional_test_tc_base.test | RUN | 0.110179 | 0.268494 | 0.339087 | 0.001262 | 0.001202 | 0.000905 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.080232 | 0.185486 | 0.220749 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.076734 | 0.180853 | 0.199718 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.069694 | 0.168043 | 0.185672 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.095837 | 0.229589 | 0.304276 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.064881 | 0.165209 | 0.198328 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.070501 | 0.164949 | 0.200115 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.071818 | 0.167059 | 0.200698 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.068484 | 0.163139 | 0.199782 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.069092 | 0.165400 | 0.191260 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.070461 | 0.163830 | 0.191716 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.069788 | 0.164159 | 0.193504 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.115751 | 0.267314 | 0.339967 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.115447 | 0.260406 | 0.342940 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.068433 | 0.166973 | 0.193151 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.071494 | 0.167870 | 0.196962 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.067967 | 0.163654 | 0.186497 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.070941 | 0.165678 | 0.190140 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.068903 | 0.165109 | 0.194233 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.068356 | 0.164433 | 0.192760 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.068285 | 0.165014 | 0.195727 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069838 | 0.165707 | 0.186018 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.070448 | 0.166566 | 0.193414 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.069031 | 0.168743 | 0.195103 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.096136 | 0.220297 | 0.290321 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.077214 | 0.185422 | 0.235289 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.072170 | 0.168767 | 0.200337 | — | — | — |
| optional_test_static_properties.test | RUN | 0.165720 | 0.385777 | 0.507845 | 0.001191 | 0.001212 | 0.001236 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.074747 | 0.182197 | 0.213834 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.072073 | 0.186814 | 0.223566 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.074701 | 0.175890 | 0.204700 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.087887 | 0.228633 | 0.279517 | 0.001208 | 0.001280 | 0.001175 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.084732 | 0.235457 | 0.274970 | 0.001100 | 0.001291 | 0.001188 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.086575 | 0.226312 | 0.276974 | 0.001100 | 0.001105 | 0.001081 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088343 | 0.239712 | 0.268118 | 0.001166 | 0.001344 | 0.000827 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.071704 | 0.145064 | 0.253387 | 0.000833 | 0.000865 | 0.000836 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.037874 | 0.145389 | 0.229120 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.000×, 1.014× | 0.996× |
| clang | 1.012× | 1.019×, 1.006× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000866s | 0.000861s | 0.000854s | byte equality observed |
| optional_test_assign.test | 10 | 0.000799s | 0.000779s | 0.000817s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000758s | 0.000777s | 0.000807s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000787s | 0.000770s | 0.000820s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000798s | 0.000799s | 0.000798s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000793s | 0.000774s | 0.000795s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000794s | 0.000779s | 0.000817s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000807s | 0.000812s | 0.000832s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000816s | 0.000791s | 0.000780s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000811s | 0.000778s | 0.000800s | byte equality observed |
| optional_test_hash.test | 10 | 0.000800s | 0.000806s | 0.000770s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000798s | 0.000803s | 0.000797s | byte equality observed |
| optional_test_io.test | 10 | 0.000811s | 0.000791s | 0.000836s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000801s | 0.000768s | 0.000824s | byte equality observed |
| optional_test_map.test | 10 | 0.000788s | 0.000779s | 0.000793s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000788s | 0.000777s | 0.000770s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000810s | 0.000831s | 0.000809s | byte equality observed |
| optional_test_move.test | 10 | 0.000778s | 0.000771s | 0.000767s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000767s | 0.000782s | 0.000784s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000368s | 0.000367s | 0.000777s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000790s | 0.000809s | 0.000788s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000786s | 0.000846s | 0.000808s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000796s | 0.000811s | 0.000827s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000808s | 0.000812s | 0.000788s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000793s | 0.000799s | 0.000822s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000781s | 0.000823s | 0.000792s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000785s | 0.000800s | 0.000781s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000777s | 0.000801s | 0.000784s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000796s | 0.000792s | 0.000805s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000833s | 0.000811s | 0.000804s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000783s | 0.000808s | 0.000803s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000775s | 0.000808s | 0.000774s | byte equality observed |
| optional_test_swap.test | 10 | 0.000823s | 0.000782s | 0.000776s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000797s | 0.000818s | 0.000786s | byte equality observed |
| optional_test_tie.test | 10 | 0.000784s | 0.000817s | 0.000802s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000846s | 0.000833s | 0.000824s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000745s | 0.000758s | 0.000766s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000791s | 0.000771s | 0.000765s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000762s | 0.000767s | 0.000772s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
