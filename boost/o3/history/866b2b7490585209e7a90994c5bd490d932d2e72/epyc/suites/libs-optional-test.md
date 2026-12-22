# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.346514 | 2.021877 | 1.401316 | 0.002169 | 0.002154 | 0.002062 |
| optional_test_assign.test | RUN | 0.193435 | 0.437875 | 0.671587 | 0.001915 | 0.002060 | 0.001664 |
| optional_test_swap.test | RUN | 0.204851 | 0.538038 | 0.725143 | 0.001921 | 0.002002 | 0.001590 |
| optional_test_constexpr.test | COMPILE | 0.137719 | 0.297307 | 0.431311 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.198157 | 0.729517 | 0.713662 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.136860 | 0.299810 | 0.413781 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.221479 | 0.576702 | 0.769479 | 0.002038 | 0.001970 | 0.001914 |
| optional_test_constructors.test | RUN | 0.448885 | 2.086718 | 2.005242 | 0.001884 | 0.001321 | 0.001930 |
| optional_test_convert_from_T.test | RUN | 0.196104 | 0.456891 | 0.722623 | 0.002020 | 0.002008 | 0.001925 |
| optional_test_convert_assign.test | RUN | 0.206668 | 0.471215 | 0.643491 | 0.002108 | 0.001834 | 0.001834 |
| optional_test_empty_braces.test | RUN | 0.197428 | 0.434159 | 0.643798 | 0.002060 | 0.002138 | 0.001921 |
| optional_test_make_optional.test | RUN | 0.283094 | 0.668678 | 1.031942 | 0.001917 | 0.002208 | 0.001873 |
| optional_test_flat_map.test | RUN | 0.280759 | 0.766155 | 1.090662 | 0.002012 | 0.001962 | 0.001646 |
| optional_test_hash.test | RUN | 0.253991 | 0.634709 | 0.825455 | 0.002028 | 0.001670 | 0.001625 |
| optional_test_map.test | RUN | 0.292066 | 0.749874 | 1.155892 | 0.002014 | 0.001802 | 0.001974 |
| optional_test_tie.test | RUN | 0.200495 | 0.492290 | 0.730744 | 0.001938 | 0.001728 | 0.001978 |
| optional_test_ranges_find.test | RUN | 0.189518 | 0.449283 | 0.637045 | 0.001926 | 0.001847 | 0.001903 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.243150 | 1.245138 | 0.890088 | 0.001944 | 0.001555 | 0.001788 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.199868 | 0.533438 | 0.694522 | 0.002026 | 0.001672 | 0.001767 |
| optional_test_ref_assign_const_int.test | RUN | 0.214566 | 0.549803 | 0.679473 | 0.001816 | 0.001828 | 0.001699 |
| optional_test_ref_converting_ctor.test | RUN | 0.225268 | 0.743629 | 0.826909 | 0.002072 | 0.001919 | 0.001674 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.194773 | 0.511475 | 0.707642 | 0.001785 | 0.001622 | 0.001789 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.187348 | 0.465307 | 0.683588 | 0.001765 | 0.001895 | 0.001770 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.194783 | 0.463075 | 0.676692 | 0.001992 | 0.001884 | 0.001606 |
| optional_test_ref_portable_minimum.test | RUN | 0.693191 | 2.500315 | 2.345825 | 0.001832 | 0.002150 | 0.001830 |
| optional_test_ref_move.test | RUN | 0.218770 | 0.486497 | 0.723160 | 0.002098 | 0.001997 | 0.001889 |
| optional_test_ref_to_val.test | RUN | 0.241476 | 1.000638 | 0.960401 | 0.002082 | 0.001821 | 0.001859 |
| optional_test_inplace_factory.test | RUN | 0.244694 | 0.913227 | 0.902253 | 0.001874 | 0.002039 | 0.001392 |
| optional_test_io.test | RUN | 0.233380 | 0.984731 | 0.841287 | 0.001792 | 0.001994 | 0.001658 |
| optional_test_move.test | RUN | 0.213719 | 0.661838 | 0.782705 | 0.002096 | 0.002029 | 0.001906 |
| optional_test_noexcept_move.test | RUN | 0.132566 | 0.301296 | 0.448399 | 0.000707 | 0.000885 | 0.001778 |
| optional_test_cmp_none.test | RUN | 0.198934 | 0.474571 | 0.634199 | 0.001955 | 0.002069 | 0.001977 |
| optional_test_value_access.test | RUN | 0.232781 | 0.785546 | 0.831067 | 0.002054 | 0.001944 | 0.001837 |
| optional_test_emplace.test | RUN | 0.234516 | 0.791978 | 0.879869 | 0.001960 | 0.001895 | 0.001850 |
| optional_test_minimum_requirements.test | RUN | 0.215041 | 0.613703 | 0.751927 | 0.001953 | 0.001822 | 0.001785 |
| optional_test_msvc_bug_workaround.test | RUN | 0.187196 | 0.442299 | 0.676224 | 0.001966 | 0.001702 | 0.001879 |
| optional_test_member_T.test | RUN | 0.178932 | 0.424419 | 0.626222 | 0.001848 | 0.001852 | 0.001877 |
| optional_test_tc_base.test | RUN | 0.188937 | 0.442188 | 0.660559 | 0.001828 | 0.002000 | 0.001839 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.134246 | 0.303510 | 0.462942 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.133115 | 0.296048 | 0.402048 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.125547 | 0.277463 | 0.357360 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.172692 | 0.381645 | 0.596564 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.126263 | 0.275404 | 0.417546 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.125338 | 0.285702 | 0.393020 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.132147 | 0.281807 | 0.405288 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.126094 | 0.271164 | 0.395358 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.126453 | 0.269780 | 0.391162 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.126195 | 0.271582 | 0.388829 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.125531 | 0.266038 | 0.388667 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.204298 | 0.429839 | 0.663969 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.202725 | 0.441606 | 0.670731 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.123465 | 0.277263 | 0.397103 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.127057 | 0.282483 | 0.409466 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.122969 | 0.268733 | 0.373307 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.124464 | 0.267708 | 0.394899 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.123621 | 0.269342 | 0.394707 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.125791 | 0.277095 | 0.397048 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.128672 | 0.259316 | 0.403028 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.125139 | 0.274526 | 0.389627 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.124328 | 0.262916 | 0.397842 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.124651 | 0.276219 | 0.402155 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.177613 | 0.361180 | 0.578110 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.143285 | 0.299177 | 0.487565 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.133699 | 0.277252 | 0.409566 | — | — | — |
| optional_test_static_properties.test | RUN | 0.301363 | 0.630040 | 1.039224 | 0.002140 | 0.002080 | 0.001883 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.127246 | 0.312627 | 0.412724 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.129083 | 0.305144 | 0.449725 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.133057 | 0.298160 | 0.415843 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.156129 | 0.360350 | 0.560445 | 0.001816 | 0.002012 | 0.001680 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.153545 | 0.377606 | 0.519946 | 0.001904 | 0.001712 | 0.001835 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.152478 | 0.374876 | 0.562189 | 0.001775 | 0.001887 | 0.001686 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.147415 | 0.375920 | 0.516160 | 0.002098 | 0.002140 | 0.001323 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.113137 | 0.270792 | 0.390112 | 0.001595 | 0.001548 | 0.001350 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.066852 | 0.239089 | 0.385695 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.015×, 0.996× | 1.002× |
| clang | 1.016× | 1.013×, 1.020× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001287s | 0.001282s | 0.001286s | byte equality observed |
| optional_test_assign.test | 10 | 0.001180s | 0.001191s | 0.001193s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001223s | 0.001216s | 0.001237s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001222s | 0.001233s | 0.001239s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001204s | 0.001303s | 0.001259s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001266s | 0.001215s | 0.001230s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001198s | 0.001226s | 0.001183s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001217s | 0.001288s | 0.001229s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001200s | 0.001278s | 0.001186s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001206s | 0.001300s | 0.001236s | byte equality observed |
| optional_test_hash.test | 10 | 0.001251s | 0.001236s | 0.001207s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001214s | 0.001203s | 0.001215s | byte equality observed |
| optional_test_io.test | 10 | 0.001217s | 0.001223s | 0.001238s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001199s | 0.001204s | 0.001204s | byte equality observed |
| optional_test_map.test | 10 | 0.001231s | 0.001244s | 0.001176s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001187s | 0.001237s | 0.001199s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001255s | 0.001238s | 0.001268s | byte equality observed |
| optional_test_move.test | 10 | 0.001260s | 0.001273s | 0.001195s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.001225s | 0.001248s | 0.001234s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000586s | 0.000577s | 0.001194s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001209s | 0.001214s | 0.001190s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001211s | 0.001235s | 0.001238s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001235s | 0.001209s | 0.001250s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001235s | 0.001249s | 0.001259s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001225s | 0.001218s | 0.001234s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001234s | 0.001191s | 0.001205s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001219s | 0.001238s | 0.001250s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001207s | 0.001214s | 0.001220s | byte equality observed |
| optional_test_ref_move.test | 9 | 0.001236s | 0.001245s | 0.001207s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001293s | 0.001260s | 0.001272s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001250s | 0.001217s | 0.001191s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001213s | 0.001203s | 0.001204s | byte equality observed |
| optional_test_swap.test | 10 | 0.001240s | 0.001225s | 0.001190s | byte equality observed |
| optional_test_tc_base.test | 9 | 0.001230s | 0.001241s | 0.001235s | byte equality observed |
| optional_test_tie.test | 9 | 0.001267s | 0.001254s | 0.001220s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001241s | 0.001293s | 0.001252s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001170s | 0.001170s | 0.001216s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.001190s | 0.001223s | 0.001209s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001183s | 0.001173s | 0.001207s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
