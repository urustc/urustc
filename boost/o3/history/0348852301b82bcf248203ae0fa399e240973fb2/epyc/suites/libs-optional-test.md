# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.202692 | 1.248890 | 0.672053 | 0.001556 | 0.001794 | 0.001650 |
| optional_test_assign.test | RUN | 0.110028 | 0.269155 | 0.314320 | 0.001693 | 0.001896 | 0.001454 |
| optional_test_swap.test | RUN | 0.119113 | 0.339370 | 0.328523 | 0.001551 | 0.001780 | 0.001453 |
| optional_test_constexpr.test | COMPILE | 0.077319 | 0.180922 | 0.194196 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.121574 | 0.426763 | 0.319895 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.077399 | 0.189286 | 0.193265 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.122140 | 0.357344 | 0.364034 | 0.002050 | 0.001880 | 0.001596 |
| optional_test_constructors.test | RUN | 0.252889 | 1.279523 | 0.950702 | 0.001723 | 0.001757 | 0.001782 |
| optional_test_convert_from_T.test | RUN | 0.119877 | 0.283060 | 0.331760 | 0.001586 | 0.001900 | 0.001584 |
| optional_test_convert_assign.test | RUN | 0.121429 | 0.297571 | 0.293302 | 0.001516 | 0.001849 | 0.001402 |
| optional_test_empty_braces.test | RUN | 0.109589 | 0.279299 | 0.304065 | 0.001682 | 0.001625 | 0.001647 |
| optional_test_make_optional.test | RUN | 0.162028 | 0.432735 | 0.481690 | 0.001730 | 0.001753 | 0.001421 |
| optional_test_flat_map.test | RUN | 0.170778 | 0.513093 | 0.553841 | 0.001536 | 0.001658 | 0.001430 |
| optional_test_hash.test | RUN | 0.142326 | 0.392224 | 0.415402 | 0.001432 | 0.001535 | 0.001601 |
| optional_test_map.test | RUN | 0.170918 | 0.483180 | 0.567203 | 0.001732 | 0.001760 | 0.001360 |
| optional_test_tie.test | RUN | 0.123158 | 0.310488 | 0.350023 | 0.001418 | 0.001467 | 0.001360 |
| optional_test_ranges_find.test | RUN | 0.109506 | 0.271587 | 0.304402 | 0.001429 | 0.001777 | 0.001270 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.149171 | 0.777571 | 0.434082 | 0.001776 | 0.001404 | 0.001673 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.120098 | 0.335082 | 0.345633 | 0.001676 | 0.001783 | 0.001412 |
| optional_test_ref_assign_const_int.test | RUN | 0.123853 | 0.356440 | 0.333933 | 0.001671 | 0.001476 | 0.001408 |
| optional_test_ref_converting_ctor.test | RUN | 0.143517 | 0.477388 | 0.376929 | 0.001474 | 0.001770 | 0.001767 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.117308 | 0.320430 | 0.336318 | 0.001736 | 0.001530 | 0.001601 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.113979 | 0.298108 | 0.307678 | 0.002044 | 0.001393 | 0.001693 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.115576 | 0.290916 | 0.315450 | 0.001442 | 0.001622 | 0.001347 |
| optional_test_ref_portable_minimum.test | RUN | 0.325871 | 1.543777 | 1.119492 | 0.001689 | 0.001729 | 0.001275 |
| optional_test_ref_move.test | RUN | 0.124613 | 0.304559 | 0.311644 | 0.001735 | 0.001740 | 0.001613 |
| optional_test_ref_to_val.test | RUN | 0.154434 | 0.615969 | 0.460863 | 0.001512 | 0.001571 | 0.001609 |
| optional_test_inplace_factory.test | RUN | 0.150196 | 0.563393 | 0.413400 | 0.003049 | 0.001724 | 0.001201 |
| optional_test_io.test | RUN | 0.161333 | 0.629393 | 0.446057 | 0.001708 | 0.001572 | 0.001482 |
| optional_test_move.test | RUN | 0.181576 | 0.431803 | 0.373108 | 0.001426 | 0.001368 | 0.001708 |
| optional_test_noexcept_move.test | RUN | 0.101561 | 0.188641 | 0.191338 | 0.000894 | 0.000694 | 0.001647 |
| optional_test_cmp_none.test | RUN | 0.127411 | 0.277512 | 0.327187 | 0.001649 | 0.001896 | 0.001632 |
| optional_test_value_access.test | RUN | 0.148487 | 0.505708 | 0.394415 | 0.001816 | 0.001765 | 0.001273 |
| optional_test_emplace.test | RUN | 0.141972 | 0.479873 | 0.418427 | 0.001592 | 0.001613 | 0.001715 |
| optional_test_minimum_requirements.test | RUN | 0.132191 | 0.393226 | 0.388993 | 0.001679 | 0.001323 | 0.001700 |
| optional_test_msvc_bug_workaround.test | RUN | 0.118798 | 0.273799 | 0.328046 | 0.001769 | 0.001733 | 0.001630 |
| optional_test_member_T.test | RUN | 0.123365 | 0.267816 | 0.293254 | 0.001562 | 0.001776 | 0.001438 |
| optional_test_tc_base.test | RUN | 0.114228 | 0.277228 | 0.310256 | 0.001391 | 0.001572 | 0.001749 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.087909 | 0.188813 | 0.195492 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.084530 | 0.192688 | 0.201004 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.077688 | 0.171736 | 0.175025 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.101325 | 0.228894 | 0.288267 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.074863 | 0.161387 | 0.183418 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.072339 | 0.167925 | 0.188357 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.078814 | 0.168494 | 0.184350 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.074463 | 0.159830 | 0.181800 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.069051 | 0.153206 | 0.178513 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.070361 | 0.153257 | 0.177623 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.075090 | 0.166697 | 0.177768 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.120755 | 0.261690 | 0.309784 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.118739 | 0.258721 | 0.317988 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.074230 | 0.162889 | 0.185016 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.078393 | 0.167446 | 0.190280 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.075333 | 0.160821 | 0.179865 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.073552 | 0.162613 | 0.178405 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.073633 | 0.165337 | 0.186241 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.076401 | 0.160877 | 0.182874 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.073848 | 0.159732 | 0.187778 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.069661 | 0.158924 | 0.178182 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.069698 | 0.162119 | 0.180633 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.073376 | 0.156576 | 0.182944 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.102002 | 0.214501 | 0.271322 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.079580 | 0.176280 | 0.227188 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.075710 | 0.163608 | 0.192533 | — | — | — |
| optional_test_static_properties.test | RUN | 0.179468 | 0.364351 | 0.460037 | 0.001825 | 0.001559 | 0.001694 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.080056 | 0.176384 | 0.193920 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.079442 | 0.180092 | 0.204971 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.078764 | 0.171491 | 0.185248 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.089695 | 0.220412 | 0.262357 | 0.001699 | 0.001359 | 0.001488 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.088219 | 0.222424 | 0.263827 | 0.001290 | 0.001725 | 0.001308 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.088608 | 0.222626 | 0.252391 | 0.001432 | 0.001661 | 0.001159 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.092983 | 0.225758 | 0.254048 | 0.001582 | 0.001415 | 0.001323 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.066330 | 0.148775 | 0.193376 | 0.001259 | 0.001259 | 0.001085 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.045600 | 0.143100 | 0.179759 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.029×, 0.991× | 0.950× |
| clang | 1.014× | 0.991×, 1.038× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.000955s | 0.000895s | 0.001004s | byte equality observed |
| optional_test_assign.test | 10 | 0.000890s | 0.000830s | 0.000914s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000895s | 0.000829s | 0.000920s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000892s | 0.000835s | 0.000941s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000881s | 0.000869s | 0.000935s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000895s | 0.000840s | 0.000907s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000873s | 0.000857s | 0.000908s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000919s | 0.000888s | 0.000941s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000870s | 0.000830s | 0.000914s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000892s | 0.000847s | 0.000909s | byte equality observed |
| optional_test_hash.test | 10 | 0.000871s | 0.000857s | 0.000906s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000921s | 0.000868s | 0.000923s | byte equality observed |
| optional_test_io.test | 10 | 0.000910s | 0.000872s | 0.000940s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000879s | 0.000861s | 0.000921s | byte equality observed |
| optional_test_map.test | 10 | 0.000921s | 0.000870s | 0.000922s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000887s | 0.000888s | 0.000936s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000900s | 0.000925s | 0.000965s | byte equality observed |
| optional_test_move.test | 10 | 0.000896s | 0.000880s | 0.000917s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000902s | 0.000871s | 0.000935s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000426s | 0.000412s | 0.000896s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000886s | 0.000882s | 0.000919s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000886s | 0.000898s | 0.000899s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000884s | 0.000884s | 0.000914s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000904s | 0.000861s | 0.000930s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000909s | 0.000898s | 0.000913s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000898s | 0.000904s | 0.000915s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000888s | 0.000856s | 0.000899s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000899s | 0.000876s | 0.000938s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000898s | 0.000890s | 0.000943s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.000970s | 0.000944s | 0.000968s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000896s | 0.000881s | 0.000937s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000906s | 0.000880s | 0.000931s | byte equality observed |
| optional_test_swap.test | 10 | 0.000915s | 0.000874s | 0.000920s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000891s | 0.000868s | 0.000920s | byte equality observed |
| optional_test_tie.test | 10 | 0.000901s | 0.000892s | 0.000924s | byte equality observed |
| optional_test_value_access.test | 10 | 0.000935s | 0.000927s | 0.000955s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000867s | 0.000837s | 0.000918s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000882s | 0.000854s | 0.000919s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000874s | 0.000855s | 0.000920s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
