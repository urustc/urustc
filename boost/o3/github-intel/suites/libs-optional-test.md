# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.252518 | 1.507458 | 0.836143 | 0.001788 | 0.001842 | 0.001597 |
| optional_test_assign.test | RUN | 0.127470 | 0.317726 | 0.366858 | 0.001481 | 0.001680 | 0.001535 |
| optional_test_swap.test | RUN | 0.138146 | 0.385104 | 0.414642 | 0.001342 | 0.001653 | 0.001344 |
| optional_test_constexpr.test | COMPILE | 0.090885 | 0.207772 | 0.238847 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.135866 | 0.513599 | 0.386850 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.087466 | 0.207734 | 0.230383 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.144045 | 0.407784 | 0.472035 | 0.001458 | 0.001642 | 0.001370 |
| optional_test_constructors.test | RUN | 0.308167 | 1.495400 | 1.239363 | 0.001432 | 0.001283 | 0.001509 |
| optional_test_convert_from_T.test | RUN | 0.133595 | 0.329807 | 0.395571 | 0.001531 | 0.001739 | 0.001465 |
| optional_test_convert_assign.test | RUN | 0.133326 | 0.315411 | 0.386183 | 0.001688 | 0.001453 | 0.001609 |
| optional_test_empty_braces.test | RUN | 0.130366 | 0.315759 | 0.386061 | 0.001646 | 0.001606 | 0.002361 |
| optional_test_make_optional.test | RUN | 0.186082 | 0.492330 | 0.631397 | 0.001525 | 0.001530 | 0.001450 |
| optional_test_flat_map.test | RUN | 0.195166 | 0.577494 | 0.709855 | 0.001434 | 0.001544 | 0.001365 |
| optional_test_hash.test | RUN | 0.161042 | 0.460974 | 0.501801 | 0.001435 | 0.001676 | 0.001395 |
| optional_test_map.test | RUN | 0.202286 | 0.558188 | 0.734434 | 0.001455 | 0.001710 | 0.001620 |
| optional_test_tie.test | RUN | 0.139603 | 0.355326 | 0.412354 | 0.001642 | 0.001306 | 0.001677 |
| optional_test_ranges_find.test | RUN | 0.123335 | 0.302537 | 0.384222 | 0.001394 | 0.001043 | 0.001349 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.179028 | 0.914933 | 0.544531 | 0.001582 | 0.001543 | 0.001614 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.141041 | 0.382878 | 0.408413 | 0.001735 | 0.001468 | 0.001523 |
| optional_test_ref_assign_const_int.test | RUN | 0.136958 | 0.395218 | 0.428854 | 0.001630 | 0.001686 | 0.001540 |
| optional_test_ref_converting_ctor.test | RUN | 0.158699 | 0.544597 | 0.467511 | 0.001447 | 0.001579 | 0.001416 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.131675 | 0.366415 | 0.409037 | 0.001381 | 0.001300 | 0.001496 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.133004 | 0.336255 | 0.381640 | 0.001521 | 0.001630 | 0.001445 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.133311 | 0.331225 | 0.389256 | 0.001567 | 0.001506 | 0.001472 |
| optional_test_ref_portable_minimum.test | RUN | 0.481097 | 1.813612 | 1.389829 | 0.001497 | 0.001752 | 0.001268 |
| optional_test_ref_move.test | RUN | 0.136247 | 0.347063 | 0.423800 | 0.001550 | 0.001812 | 0.001366 |
| optional_test_ref_to_val.test | RUN | 0.174924 | 0.720849 | 0.567855 | 0.001616 | 0.001510 | 0.001284 |
| optional_test_inplace_factory.test | RUN | 0.174326 | 0.652739 | 0.512612 | 0.001642 | 0.001548 | 0.001468 |
| optional_test_io.test | RUN | 0.164788 | 0.737429 | 0.539756 | 0.001381 | 0.001500 | 0.001537 |
| optional_test_move.test | RUN | 0.157389 | 0.496560 | 0.472732 | 0.001396 | 0.001598 | 0.001437 |
| optional_test_noexcept_move.test | RUN | 0.094860 | 0.208401 | 0.232126 | 0.000651 | 0.000650 | 0.001400 |
| optional_test_cmp_none.test | RUN | 0.130801 | 0.340407 | 0.379921 | 0.001648 | 0.001768 | 0.001393 |
| optional_test_value_access.test | RUN | 0.167231 | 0.593220 | 0.512226 | 0.001692 | 0.001763 | 0.001626 |
| optional_test_emplace.test | RUN | 0.156105 | 0.567322 | 0.506973 | 0.001515 | 0.001672 | 0.001449 |
| optional_test_minimum_requirements.test | RUN | 0.142590 | 0.455739 | 0.444629 | 0.001629 | 0.001615 | 0.001500 |
| optional_test_msvc_bug_workaround.test | RUN | 0.125091 | 0.305936 | 0.382353 | 0.001454 | 0.001896 | 0.001343 |
| optional_test_member_T.test | RUN | 0.130824 | 0.314180 | 0.363160 | 0.001438 | 0.001578 | 0.001336 |
| optional_test_tc_base.test | RUN | 0.125520 | 0.303943 | 0.373976 | 0.001447 | 0.001634 | 0.001468 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.093741 | 0.213947 | 0.246775 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.089348 | 0.211714 | 0.238091 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.083945 | 0.193407 | 0.216069 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.111697 | 0.267522 | 0.342531 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.084317 | 0.189947 | 0.220443 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.084400 | 0.195221 | 0.225055 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.084432 | 0.194372 | 0.222710 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.084091 | 0.189748 | 0.226867 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.082450 | 0.188074 | 0.219765 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.083146 | 0.191096 | 0.232316 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.083944 | 0.189677 | 0.226031 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.133394 | 0.304683 | 0.379209 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.134123 | 0.292680 | 0.376123 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.081369 | 0.193455 | 0.215196 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.085586 | 0.195799 | 0.220116 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.080227 | 0.188956 | 0.210290 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.083776 | 0.188957 | 0.212596 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.083934 | 0.185826 | 0.216293 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.085886 | 0.189837 | 0.221366 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.085681 | 0.190667 | 0.219476 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.086295 | 0.190517 | 0.215525 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.088686 | 0.190026 | 0.218050 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.083809 | 0.191910 | 0.214141 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.112606 | 0.255634 | 0.323279 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.087916 | 0.213447 | 0.265638 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.085356 | 0.190600 | 0.228643 | — | — | — |
| optional_test_static_properties.test | RUN | 0.197253 | 0.438574 | 0.566024 | 0.001446 | 0.001394 | 0.001689 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.088293 | 0.206971 | 0.241539 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.089693 | 0.213674 | 0.247003 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.087815 | 0.202790 | 0.219443 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.104476 | 0.262112 | 0.321349 | 0.001323 | 0.001680 | 0.001276 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.103950 | 0.266388 | 0.319496 | 0.001353 | 0.001048 | 0.001284 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.103363 | 0.258760 | 0.308990 | 0.001409 | 0.001732 | 0.001219 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.105540 | 0.265547 | 0.313401 | 0.001130 | 0.001504 | 0.001521 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.088734 | 0.166107 | 0.234937 | 0.001083 | 0.001114 | 0.001011 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.052278 | 0.164432 | 0.229646 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.988×, 1.000× | 0.987× |
| clang | 1.007× | 1.004×, 1.010× | 0.985× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000947s | 0.000925s | 0.000947s | byte equality observed |
| optional_test_assign.test | 10 | 0.000870s | 0.000877s | 0.000871s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000882s | 0.000870s | 0.000865s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000902s | 0.000879s | 0.000874s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000873s | 0.000894s | 0.000865s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000887s | 0.000860s | 0.000855s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000870s | 0.000881s | 0.000873s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000910s | 0.000888s | 0.000893s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000870s | 0.000863s | 0.000871s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000870s | 0.000864s | 0.000867s | byte equality observed |
| optional_test_hash.test | 10 | 0.000884s | 0.000872s | 0.000864s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000891s | 0.000863s | 0.000871s | byte equality observed |
| optional_test_io.test | 10 | 0.000906s | 0.000892s | 0.000886s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000866s | 0.000873s | 0.000862s | byte equality observed |
| optional_test_map.test | 10 | 0.000878s | 0.000862s | 0.000864s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000872s | 0.000873s | 0.000868s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000910s | 0.000902s | 0.000911s | byte equality observed |
| optional_test_move.test | 10 | 0.000888s | 0.000885s | 0.000870s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000907s | 0.000877s | 0.000896s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000404s | 0.000384s | 0.000855s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000861s | 0.000870s | 0.000894s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000868s | 0.000887s | 0.000876s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000902s | 0.000858s | 0.000870s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000885s | 0.000889s | 0.000882s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000878s | 0.000869s | 0.000876s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000879s | 0.000873s | 0.000878s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000871s | 0.000900s | 0.000871s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000877s | 0.000852s | 0.000891s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000877s | 0.000889s | 0.000894s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000912s | 0.000896s | 0.000911s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000874s | 0.000888s | 0.000871s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000866s | 0.000870s | 0.000888s | byte equality observed |
| optional_test_swap.test | 10 | 0.000862s | 0.000870s | 0.000884s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000870s | 0.000871s | 0.000868s | byte equality observed |
| optional_test_tie.test | 10 | 0.000886s | 0.000899s | 0.000874s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000903s | 0.000932s | 0.000904s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000852s | 0.000854s | 0.000848s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000874s | 0.000876s | 0.000861s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000870s | 0.000868s | 0.000871s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
