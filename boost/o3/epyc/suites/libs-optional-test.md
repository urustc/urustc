# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.193097 | 1.136501 | 0.646958 | 0.001551 | 0.001615 | 0.001471 |
| optional_test_assign.test | RUN | 0.103232 | 0.245140 | 0.293678 | 0.001578 | 0.001648 | 0.001605 |
| optional_test_swap.test | RUN | 0.111754 | 0.307589 | 0.338341 | 0.001242 | 0.001614 | 0.001431 |
| optional_test_constexpr.test | COMPILE | 0.074954 | 0.166477 | 0.185120 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.115917 | 0.392838 | 0.304680 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.073272 | 0.169377 | 0.188614 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.120207 | 0.311886 | 0.371252 | 0.001495 | 0.001646 | 0.001563 |
| optional_test_constructors.test | RUN | 0.235309 | 1.139961 | 0.943220 | 0.001433 | 0.001469 | 0.001575 |
| optional_test_convert_from_T.test | RUN | 0.112653 | 0.261754 | 0.300734 | 0.001482 | 0.001630 | 0.001612 |
| optional_test_convert_assign.test | RUN | 0.110312 | 0.250818 | 0.319568 | 0.001351 | 0.001574 | 0.001561 |
| optional_test_empty_braces.test | RUN | 0.107371 | 0.259696 | 0.306350 | 0.001473 | 0.001647 | 0.001603 |
| optional_test_make_optional.test | RUN | 0.146704 | 0.384827 | 0.466915 | 0.001613 | 0.001468 | 0.001512 |
| optional_test_flat_map.test | RUN | 0.165738 | 0.470987 | 0.555416 | 0.001356 | 0.001471 | 0.001424 |
| optional_test_hash.test | RUN | 0.134392 | 0.381952 | 0.402894 | 0.001398 | 0.001514 | 0.001551 |
| optional_test_map.test | RUN | 0.161437 | 0.444120 | 0.563186 | 0.001397 | 0.001408 | 0.001412 |
| optional_test_tie.test | RUN | 0.117653 | 0.296069 | 0.347890 | 0.001539 | 0.001612 | 0.001527 |
| optional_test_ranges_find.test | RUN | 0.105505 | 0.239528 | 0.289167 | 0.001397 | 0.001373 | 0.001571 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.140186 | 0.708538 | 0.429987 | 0.001510 | 0.001368 | 0.001610 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.114265 | 0.301490 | 0.329502 | 0.001516 | 0.001648 | 0.001644 |
| optional_test_ref_assign_const_int.test | RUN | 0.114493 | 0.314060 | 0.321541 | 0.001516 | 0.001421 | 0.001349 |
| optional_test_ref_converting_ctor.test | RUN | 0.130687 | 0.424628 | 0.362387 | 0.001422 | 0.001485 | 0.001593 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.110645 | 0.287574 | 0.329557 | 0.001364 | 0.001556 | 0.001465 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.107244 | 0.265043 | 0.304888 | 0.001511 | 0.001355 | 0.001510 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.108276 | 0.267867 | 0.312202 | 0.001415 | 0.001374 | 0.001471 |
| optional_test_ref_portable_minimum.test | RUN | 0.318167 | 1.417317 | 1.097253 | 0.001568 | 0.001476 | 0.001321 |
| optional_test_ref_move.test | RUN | 0.119266 | 0.278573 | 0.326738 | 0.001595 | 0.001639 | 0.001625 |
| optional_test_ref_to_val.test | RUN | 0.143188 | 0.547582 | 0.450459 | 0.001394 | 0.001266 | 0.001444 |
| optional_test_inplace_factory.test | RUN | 0.145956 | 0.508053 | 0.421496 | 0.001503 | 0.001648 | 0.001302 |
| optional_test_io.test | RUN | 0.141571 | 0.571897 | 0.420368 | 0.001597 | 0.001358 | 0.001566 |
| optional_test_move.test | RUN | 0.122708 | 0.379645 | 0.363876 | 0.001514 | 0.001460 | 0.001517 |
| optional_test_noexcept_move.test | RUN | 0.075836 | 0.166246 | 0.196334 | 0.000704 | 0.000718 | 0.001397 |
| optional_test_cmp_none.test | RUN | 0.111789 | 0.269834 | 0.309687 | 0.001488 | 0.001691 | 0.001558 |
| optional_test_value_access.test | RUN | 0.138092 | 0.453878 | 0.397373 | 0.001718 | 0.001525 | 0.001456 |
| optional_test_emplace.test | RUN | 0.130745 | 0.436558 | 0.410995 | 0.001510 | 0.001243 | 0.001449 |
| optional_test_minimum_requirements.test | RUN | 0.121121 | 0.366239 | 0.334957 | 0.001498 | 0.001534 | 0.001333 |
| optional_test_msvc_bug_workaround.test | RUN | 0.105355 | 0.248823 | 0.295432 | 0.001340 | 0.001570 | 0.001549 |
| optional_test_member_T.test | RUN | 0.105693 | 0.240315 | 0.291892 | 0.001430 | 0.001536 | 0.001820 |
| optional_test_tc_base.test | RUN | 0.105863 | 0.247147 | 0.295868 | 0.001407 | 0.001277 | 0.001348 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.078822 | 0.171552 | 0.200988 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.075533 | 0.170504 | 0.180175 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.068352 | 0.154411 | 0.169761 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.094068 | 0.210463 | 0.266075 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.068550 | 0.157769 | 0.170599 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.070257 | 0.162726 | 0.173518 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.071097 | 0.162628 | 0.177795 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.069406 | 0.153533 | 0.168335 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.065650 | 0.152477 | 0.162531 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.070421 | 0.149823 | 0.168617 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.070485 | 0.156587 | 0.163099 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.111736 | 0.241991 | 0.304313 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.111428 | 0.240537 | 0.302766 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.069096 | 0.150997 | 0.173922 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.069391 | 0.155741 | 0.179478 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.069268 | 0.149575 | 0.165138 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.069963 | 0.150297 | 0.175534 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.069348 | 0.156109 | 0.182394 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.069603 | 0.153540 | 0.181450 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.070179 | 0.150991 | 0.180382 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.068465 | 0.151454 | 0.166741 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.068381 | 0.159370 | 0.175226 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.067989 | 0.155972 | 0.173244 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.093526 | 0.201122 | 0.259993 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.074404 | 0.166205 | 0.211335 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.070633 | 0.157526 | 0.180896 | — | — | — |
| optional_test_static_properties.test | RUN | 0.164156 | 0.348678 | 0.444818 | 0.001604 | 0.001570 | 0.001472 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.074289 | 0.165127 | 0.190204 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.068611 | 0.173866 | 0.192984 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.073686 | 0.167544 | 0.182719 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.085250 | 0.205375 | 0.248182 | 0.001505 | 0.001359 | 0.001429 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.083896 | 0.209570 | 0.244566 | 0.001351 | 0.001605 | 0.001327 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.084573 | 0.216068 | 0.253379 | 0.001212 | 0.001389 | 0.001519 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.090343 | 0.217489 | 0.237589 | 0.001206 | 0.001590 | 0.001568 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.073198 | 0.151393 | 0.187074 | 0.001152 | 0.001108 | 0.001164 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.052951 | 0.128071 | 0.176583 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.004×, 0.997× | 0.987× |
| clang | 0.998× | 1.010×, 0.986× | 1.021× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000984s | 0.001008s | 0.000947s | byte equality observed |
| optional_test_assign.test | 10 | 0.000931s | 0.000943s | 0.000883s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000926s | 0.000934s | 0.000876s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000919s | 0.000956s | 0.000916s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000905s | 0.000929s | 0.000894s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000893s | 0.000921s | 0.000890s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000909s | 0.000961s | 0.000889s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000923s | 0.000981s | 0.000894s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000912s | 0.000953s | 0.000883s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000886s | 0.000930s | 0.000869s | byte equality observed |
| optional_test_hash.test | 10 | 0.000924s | 0.000964s | 0.000887s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000940s | 0.000955s | 0.000875s | byte equality observed |
| optional_test_io.test | 10 | 0.000922s | 0.000968s | 0.000896s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000931s | 0.000934s | 0.000875s | byte equality observed |
| optional_test_map.test | 10 | 0.000909s | 0.000948s | 0.000873s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000907s | 0.000943s | 0.000869s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000918s | 0.000981s | 0.000892s | byte equality observed |
| optional_test_move.test | 10 | 0.000911s | 0.000984s | 0.000901s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000906s | 0.000973s | 0.000874s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000426s | 0.000442s | 0.000853s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000914s | 0.000950s | 0.000865s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000890s | 0.000922s | 0.000866s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000899s | 0.000933s | 0.000854s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000920s | 0.000963s | 0.000856s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000923s | 0.000954s | 0.000853s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000904s | 0.000925s | 0.000857s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000907s | 0.000950s | 0.000863s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000926s | 0.000946s | 0.000883s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000931s | 0.000946s | 0.000868s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000972s | 0.000973s | 0.000910s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000917s | 0.000961s | 0.000876s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000913s | 0.000931s | 0.000876s | byte equality observed |
| optional_test_swap.test | 10 | 0.000934s | 0.000945s | 0.000882s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000909s | 0.000950s | 0.000872s | byte equality observed |
| optional_test_tie.test | 10 | 0.000935s | 0.000947s | 0.000875s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000936s | 0.000998s | 0.000896s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000886s | 0.000927s | 0.000840s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000912s | 0.000929s | 0.000863s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000914s | 0.000920s | 0.000851s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
