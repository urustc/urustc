# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.216737 | 1.332856 | 0.748822 | 0.001236 | 0.001354 | 0.001174 |
| optional_test_assign.test | RUN | 0.104528 | 0.272591 | 0.329298 | 0.001231 | 0.001157 | 0.001155 |
| optional_test_swap.test | RUN | 0.116267 | 0.342036 | 0.374193 | 0.001097 | 0.001197 | 0.001131 |
| optional_test_constexpr.test | COMPILE | 0.075435 | 0.180755 | 0.213776 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.117061 | 0.454191 | 0.341082 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.077171 | 0.177234 | 0.211065 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.123304 | 0.353409 | 0.418374 | 0.001199 | 0.001343 | 0.001153 |
| optional_test_constructors.test | RUN | 0.258581 | 1.335071 | 1.081686 | 0.001186 | 0.001173 | 0.001138 |
| optional_test_convert_from_T.test | RUN | 0.108006 | 0.287807 | 0.361906 | 0.001414 | 0.001279 | 0.001135 |
| optional_test_convert_assign.test | RUN | 0.111161 | 0.273669 | 0.341738 | 0.001163 | 0.001175 | 0.001094 |
| optional_test_empty_braces.test | RUN | 0.107985 | 0.278687 | 0.349789 | 0.001183 | 0.001214 | 0.001076 |
| optional_test_make_optional.test | RUN | 0.158383 | 0.438715 | 0.546866 | 0.001319 | 0.001422 | 0.001038 |
| optional_test_flat_map.test | RUN | 0.170593 | 0.505539 | 0.621223 | 0.001113 | 0.001318 | 0.001046 |
| optional_test_hash.test | RUN | 0.137786 | 0.407260 | 0.437446 | 0.001232 | 0.001178 | 0.000990 |
| optional_test_map.test | RUN | 0.177074 | 0.487202 | 0.638802 | 0.001231 | 0.001274 | 0.001063 |
| optional_test_tie.test | RUN | 0.117017 | 0.313571 | 0.362518 | 0.001269 | 0.001184 | 0.001045 |
| optional_test_ranges_find.test | RUN | 0.104261 | 0.265622 | 0.318858 | 0.001186 | 0.001211 | 0.000984 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.150764 | 0.805999 | 0.481683 | 0.001218 | 0.001197 | 0.001163 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.119091 | 0.337690 | 0.362950 | 0.001267 | 0.001302 | 0.001121 |
| optional_test_ref_assign_const_int.test | RUN | 0.119318 | 0.354052 | 0.361123 | 0.001218 | 0.001108 | 0.001121 |
| optional_test_ref_converting_ctor.test | RUN | 0.135241 | 0.493183 | 0.408743 | 0.001264 | 0.001264 | 0.001067 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.116552 | 0.319259 | 0.359263 | 0.001250 | 0.001264 | 0.001072 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.111111 | 0.297148 | 0.339634 | 0.001320 | 0.001135 | 0.001180 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.108718 | 0.289898 | 0.332348 | 0.001294 | 0.001046 | 0.001019 |
| optional_test_ref_portable_minimum.test | RUN | 0.428458 | 1.618261 | 1.258851 | 0.001210 | 0.001244 | 0.001132 |
| optional_test_ref_move.test | RUN | 0.120327 | 0.309635 | 0.352632 | 0.001333 | 0.001394 | 0.001012 |
| optional_test_ref_to_val.test | RUN | 0.151291 | 0.640005 | 0.502219 | 0.001128 | 0.001221 | 0.001072 |
| optional_test_inplace_factory.test | RUN | 0.147163 | 0.574499 | 0.457173 | 0.001275 | 0.001210 | 0.001085 |
| optional_test_io.test | RUN | 0.141999 | 0.646444 | 0.470801 | 0.001126 | 0.001373 | 0.001077 |
| optional_test_move.test | RUN | 0.129657 | 0.431585 | 0.404033 | 0.001250 | 0.001283 | 0.001070 |
| optional_test_noexcept_move.test | RUN | 0.079459 | 0.183675 | 0.209813 | 0.000485 | 0.000531 | 0.001011 |
| optional_test_cmp_none.test | RUN | 0.110799 | 0.299782 | 0.340781 | 0.001244 | 0.001232 | 0.001051 |
| optional_test_value_access.test | RUN | 0.139890 | 0.513815 | 0.461692 | 0.001200 | 0.001370 | 0.001124 |
| optional_test_emplace.test | RUN | 0.137738 | 0.506185 | 0.454220 | 0.001297 | 0.001239 | 0.001116 |
| optional_test_minimum_requirements.test | RUN | 0.124774 | 0.401414 | 0.414052 | 0.001432 | 0.001198 | 0.001094 |
| optional_test_msvc_bug_workaround.test | RUN | 0.108173 | 0.271735 | 0.332012 | 0.001056 | 0.001177 | 0.001034 |
| optional_test_member_T.test | RUN | 0.113222 | 0.267918 | 0.320256 | 0.001330 | 0.001332 | 0.001068 |
| optional_test_tc_base.test | RUN | 0.108720 | 0.269778 | 0.330272 | 0.001215 | 0.001201 | 0.001068 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.079929 | 0.188089 | 0.220095 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.076571 | 0.180447 | 0.201321 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.069614 | 0.163331 | 0.185905 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.095086 | 0.234131 | 0.296700 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.069424 | 0.164743 | 0.188032 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.069022 | 0.171112 | 0.193822 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.070864 | 0.168971 | 0.196289 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.070163 | 0.161394 | 0.192607 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.069325 | 0.164928 | 0.189044 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.069460 | 0.167620 | 0.193740 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.068149 | 0.167921 | 0.187931 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.116282 | 0.268244 | 0.329578 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.113700 | 0.266549 | 0.330184 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.068541 | 0.171244 | 0.191058 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.069985 | 0.172809 | 0.193927 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069283 | 0.165216 | 0.186306 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.070395 | 0.164415 | 0.192879 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.069700 | 0.165152 | 0.189886 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.067254 | 0.168067 | 0.188855 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.068448 | 0.166234 | 0.190828 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.067877 | 0.165579 | 0.188581 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.069133 | 0.169511 | 0.191389 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.066393 | 0.169122 | 0.191857 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.092761 | 0.226928 | 0.282214 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.074310 | 0.187285 | 0.234765 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.071756 | 0.171225 | 0.197184 | — | — | — |
| optional_test_static_properties.test | RUN | 0.166821 | 0.387730 | 0.500577 | 0.001132 | 0.001214 | 0.001100 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.074194 | 0.184512 | 0.211826 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.076166 | 0.188876 | 0.214018 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.073762 | 0.174925 | 0.201744 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.085700 | 0.229087 | 0.276424 | 0.001370 | 0.001151 | 0.001199 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.085476 | 0.230652 | 0.284761 | 0.001166 | 0.001025 | 0.001207 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.086786 | 0.227543 | 0.280331 | 0.001108 | 0.001096 | 0.001146 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.085481 | 0.235063 | 0.264122 | 0.000822 | 0.001292 | 0.001095 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.067529 | 0.153084 | 0.192557 | 0.000785 | 0.000943 | 0.000747 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.047505 | 0.133939 | 0.176886 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.998×, 0.998× | 0.990× |
| clang | 1.010× | 1.009×, 1.012× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000854s | 0.000835s | 0.000827s | byte equality observed |
| optional_test_assign.test | 10 | 0.000798s | 0.000811s | 0.000797s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000772s | 0.000781s | 0.000813s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000806s | 0.000792s | 0.000843s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000774s | 0.000791s | 0.000789s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000781s | 0.000784s | 0.000794s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000812s | 0.000792s | 0.000821s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000830s | 0.000788s | 0.000811s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000822s | 0.000823s | 0.000789s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000791s | 0.000795s | 0.000833s | byte equality observed |
| optional_test_hash.test | 10 | 0.000828s | 0.000818s | 0.000816s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000813s | 0.000825s | 0.000791s | byte equality observed |
| optional_test_io.test | 10 | 0.000815s | 0.000810s | 0.000826s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000798s | 0.000790s | 0.000796s | byte equality observed |
| optional_test_map.test | 10 | 0.000804s | 0.000767s | 0.000786s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000788s | 0.000814s | 0.000785s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000809s | 0.000831s | 0.000820s | byte equality observed |
| optional_test_move.test | 10 | 0.000808s | 0.000822s | 0.000812s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000795s | 0.000792s | 0.000801s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000377s | 0.000367s | 0.000784s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000819s | 0.000805s | 0.000774s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000808s | 0.000805s | 0.000785s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000821s | 0.000822s | 0.000805s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000792s | 0.000803s | 0.000819s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000796s | 0.000796s | 0.000812s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000802s | 0.000768s | 0.000789s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000809s | 0.000810s | 0.000800s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000798s | 0.000795s | 0.000770s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000813s | 0.000799s | 0.000771s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000843s | 0.000813s | 0.000794s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000824s | 0.000832s | 0.000785s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000806s | 0.000795s | 0.000804s | byte equality observed |
| optional_test_swap.test | 10 | 0.000826s | 0.000793s | 0.000823s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000795s | 0.000818s | 0.000782s | byte equality observed |
| optional_test_tie.test | 10 | 0.000804s | 0.000791s | 0.000789s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000816s | 0.000819s | 0.000851s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000770s | 0.000784s | 0.000785s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000774s | 0.000768s | 0.000820s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000778s | 0.000781s | 0.000830s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
