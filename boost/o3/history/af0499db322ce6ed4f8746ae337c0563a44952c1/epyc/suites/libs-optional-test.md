# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.180587 | 1.105078 | 0.645369 | 0.001457 | 0.001699 | 0.001546 |
| optional_test_assign.test | RUN | 0.101676 | 0.237755 | 0.291727 | 0.001539 | 0.001645 | 0.001541 |
| optional_test_swap.test | RUN | 0.109084 | 0.293768 | 0.339217 | 0.001190 | 0.001491 | 0.001447 |
| optional_test_constexpr.test | COMPILE | 0.072166 | 0.162197 | 0.184134 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.109840 | 0.403723 | 0.301673 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.072869 | 0.184557 | 0.184910 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.118646 | 0.313059 | 0.350861 | 0.001589 | 0.001538 | 0.001466 |
| optional_test_constructors.test | RUN | 0.226836 | 1.071187 | 0.928152 | 0.001284 | 0.001408 | 0.001480 |
| optional_test_convert_from_T.test | RUN | 0.108606 | 0.244253 | 0.331349 | 0.001492 | 0.001602 | 0.001518 |
| optional_test_convert_assign.test | RUN | 0.107323 | 0.242466 | 0.289543 | 0.001473 | 0.001494 | 0.001420 |
| optional_test_empty_braces.test | RUN | 0.102579 | 0.230261 | 0.291746 | 0.001458 | 0.001502 | 0.001453 |
| optional_test_make_optional.test | RUN | 0.142282 | 0.365213 | 0.470809 | 0.001441 | 0.001500 | 0.001521 |
| optional_test_flat_map.test | RUN | 0.150884 | 0.432071 | 0.538138 | 0.001300 | 0.001533 | 0.001465 |
| optional_test_hash.test | RUN | 0.128605 | 0.357600 | 0.406534 | 0.001428 | 0.001522 | 0.001503 |
| optional_test_map.test | RUN | 0.157489 | 0.416949 | 0.537606 | 0.001442 | 0.001232 | 0.001198 |
| optional_test_tie.test | RUN | 0.107403 | 0.269245 | 0.323529 | 0.001386 | 0.001684 | 0.001458 |
| optional_test_ranges_find.test | RUN | 0.101442 | 0.245108 | 0.295552 | 0.001447 | 0.001558 | 0.001465 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.125593 | 0.682713 | 0.421627 | 0.001497 | 0.001316 | 0.001512 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.112366 | 0.292282 | 0.330415 | 0.001490 | 0.001433 | 0.001347 |
| optional_test_ref_assign_const_int.test | RUN | 0.112313 | 0.301447 | 0.315438 | 0.001304 | 0.001486 | 0.001496 |
| optional_test_ref_converting_ctor.test | RUN | 0.124998 | 0.406346 | 0.367446 | 0.001408 | 0.001526 | 0.001548 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.112184 | 0.286433 | 0.330184 | 0.001303 | 0.001636 | 0.001333 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.100584 | 0.262750 | 0.299334 | 0.001502 | 0.001393 | 0.001440 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.099854 | 0.258300 | 0.297853 | 0.001337 | 0.001148 | 0.001316 |
| optional_test_ref_portable_minimum.test | RUN | 0.355612 | 1.233173 | 1.077915 | 0.001220 | 0.001528 | 0.001340 |
| optional_test_ref_move.test | RUN | 0.112118 | 0.271378 | 0.314423 | 0.001540 | 0.001153 | 0.001546 |
| optional_test_ref_to_val.test | RUN | 0.129729 | 0.496242 | 0.436540 | 0.001352 | 0.001136 | 0.001357 |
| optional_test_inplace_factory.test | RUN | 0.128128 | 0.407550 | 0.401541 | 0.001354 | 0.001492 | 0.001354 |
| optional_test_io.test | RUN | 0.126275 | 0.544245 | 0.421590 | 0.001507 | 0.001397 | 0.002118 |
| optional_test_move.test | RUN | 0.120641 | 0.364929 | 0.365706 | 0.001304 | 0.001547 | 0.001490 |
| optional_test_noexcept_move.test | RUN | 0.073929 | 0.160035 | 0.196707 | 0.000710 | 0.000629 | 0.001185 |
| optional_test_cmp_none.test | RUN | 0.103389 | 0.253043 | 0.317511 | 0.001195 | 0.001401 | 0.001461 |
| optional_test_value_access.test | RUN | 0.127619 | 0.438864 | 0.402362 | 0.001694 | 0.001633 | 0.001467 |
| optional_test_emplace.test | RUN | 0.124865 | 0.433392 | 0.407290 | 0.001634 | 0.001402 | 0.001265 |
| optional_test_minimum_requirements.test | RUN | 0.114796 | 0.358157 | 0.371437 | 0.001322 | 0.001440 | 0.001519 |
| optional_test_msvc_bug_workaround.test | RUN | 0.102324 | 0.239427 | 0.288232 | 0.001354 | 0.001435 | 0.001515 |
| optional_test_member_T.test | RUN | 0.105333 | 0.240340 | 0.299828 | 0.001505 | 0.001615 | 0.001324 |
| optional_test_tc_base.test | RUN | 0.103899 | 0.240115 | 0.304106 | 0.001579 | 0.001478 | 0.001254 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.076456 | 0.162947 | 0.192690 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.074513 | 0.162016 | 0.187498 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.068334 | 0.146767 | 0.174321 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.090897 | 0.204780 | 0.272868 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.068625 | 0.142766 | 0.177835 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.068709 | 0.147560 | 0.163148 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.067742 | 0.144966 | 0.178532 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.067552 | 0.150825 | 0.172321 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.068216 | 0.146898 | 0.167338 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.102947 | 0.149011 | 0.169861 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.103443 | 0.146515 | 0.168926 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.133863 | 0.242741 | 0.304083 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.122296 | 0.236721 | 0.294392 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.065706 | 0.153223 | 0.167800 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.067433 | 0.156863 | 0.168886 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.067658 | 0.142123 | 0.167269 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.068439 | 0.141366 | 0.169354 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.067289 | 0.146076 | 0.171347 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.066934 | 0.147134 | 0.176709 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.066724 | 0.143814 | 0.174552 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.065102 | 0.142973 | 0.172121 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.064313 | 0.144402 | 0.178911 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.064436 | 0.146507 | 0.173891 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.089470 | 0.187456 | 0.263399 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.071254 | 0.161993 | 0.217778 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.066975 | 0.147033 | 0.179346 | — | — | — |
| optional_test_static_properties.test | RUN | 0.153320 | 0.336249 | 0.446761 | 0.001422 | 0.001541 | 0.001532 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.070277 | 0.159699 | 0.188593 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.072025 | 0.164467 | 0.197003 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.069943 | 0.152603 | 0.179988 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.082151 | 0.204429 | 0.244736 | 0.001403 | 0.001306 | 0.001444 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.082640 | 0.196317 | 0.256149 | 0.001291 | 0.001504 | 0.001164 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.084050 | 0.201350 | 0.252105 | 0.001150 | 0.001330 | 0.001155 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.086767 | 0.212560 | 0.247642 | 0.001424 | 0.001177 | 0.001540 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.062904 | 0.146875 | 0.183034 | 0.001049 | 0.001123 | 0.001051 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.038965 | 0.139810 | 0.153571 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.017× | 1.018×, 1.016× | 0.992× |
| clang | 1.033× | 1.042×, 1.023× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000933s | 0.000943s | 0.000944s | byte equality observed |
| optional_test_assign.test | 10 | 0.000847s | 0.000869s | 0.000869s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000849s | 0.000867s | 0.000881s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000880s | 0.000868s | 0.000870s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000842s | 0.000868s | 0.000866s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000847s | 0.000874s | 0.000872s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000867s | 0.000880s | 0.000871s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000875s | 0.000884s | 0.000893s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000863s | 0.000861s | 0.000904s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000845s | 0.000857s | 0.000876s | byte equality observed |
| optional_test_hash.test | 10 | 0.000845s | 0.000886s | 0.000892s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000839s | 0.000852s | 0.000880s | byte equality observed |
| optional_test_io.test | 10 | 0.000858s | 0.000885s | 0.000909s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000843s | 0.000864s | 0.000874s | byte equality observed |
| optional_test_map.test | 10 | 0.000855s | 0.000847s | 0.000874s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000856s | 0.000850s | 0.000868s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000861s | 0.000883s | 0.000886s | byte equality observed |
| optional_test_move.test | 10 | 0.000857s | 0.000853s | 0.000891s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000862s | 0.000865s | 0.000884s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000407s | 0.000418s | 0.000860s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000828s | 0.000847s | 0.000880s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000871s | 0.000872s | 0.000896s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000852s | 0.000852s | 0.000882s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000859s | 0.000862s | 0.000871s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000840s | 0.000850s | 0.000886s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000857s | 0.000864s | 0.000883s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000866s | 0.000866s | 0.000878s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000847s | 0.000858s | 0.000897s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000871s | 0.000863s | 0.000858s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000903s | 0.000887s | 0.000909s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000875s | 0.000861s | 0.000874s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000867s | 0.000850s | 0.000871s | byte equality observed |
| optional_test_swap.test | 10 | 0.000860s | 0.000876s | 0.000897s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000846s | 0.000859s | 0.000853s | byte equality observed |
| optional_test_tie.test | 10 | 0.000848s | 0.000872s | 0.000880s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000889s | 0.000895s | 0.000894s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000840s | 0.000835s | 0.000842s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000862s | 0.000850s | 0.000872s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000860s | 0.000841s | 0.000862s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
