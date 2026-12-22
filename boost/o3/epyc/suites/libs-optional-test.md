# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.249681 | 1.453715 | 0.923021 | 0.001838 | 0.001566 | 0.001865 |
| optional_test_assign.test | RUN | 0.134158 | 0.315455 | 0.434298 | 0.001618 | 0.001718 | 0.001859 |
| optional_test_swap.test | RUN | 0.147410 | 0.393646 | 0.496276 | 0.001566 | 0.001534 | 0.001702 |
| optional_test_constexpr.test | COMPILE | 0.097416 | 0.214847 | 0.289472 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.143977 | 0.501094 | 0.435746 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.096657 | 0.214080 | 0.271248 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.155151 | 0.410073 | 0.524160 | 0.001796 | 0.001757 | 0.001742 |
| optional_test_constructors.test | RUN | 0.312501 | 1.480212 | 1.341952 | 0.001544 | 0.001646 | 0.001812 |
| optional_test_convert_from_T.test | RUN | 0.140976 | 0.330614 | 0.466983 | 0.001612 | 0.001730 | 0.001550 |
| optional_test_convert_assign.test | RUN | 0.147874 | 0.316474 | 0.423670 | 0.001690 | 0.001704 | 0.001458 |
| optional_test_empty_braces.test | RUN | 0.137714 | 0.331997 | 0.467668 | 0.001539 | 0.001728 | 0.001619 |
| optional_test_make_optional.test | RUN | 0.197298 | 0.500258 | 0.701800 | 0.001664 | 0.001724 | 0.001717 |
| optional_test_flat_map.test | RUN | 0.203512 | 0.586314 | 0.789215 | 0.001566 | 0.001456 | 0.001477 |
| optional_test_hash.test | RUN | 0.172045 | 0.457307 | 0.514925 | 0.001405 | 0.001749 | 0.001672 |
| optional_test_map.test | RUN | 0.207318 | 0.553921 | 0.797341 | 0.001587 | 0.001385 | 0.001160 |
| optional_test_tie.test | RUN | 0.155466 | 0.359944 | 0.492979 | 0.001620 | 0.001565 | 0.001446 |
| optional_test_ranges_find.test | RUN | 0.135362 | 0.315363 | 0.425056 | 0.001679 | 0.001532 | 0.001535 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.177356 | 0.911000 | 0.603196 | 0.001675 | 0.001585 | 0.001652 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.151276 | 0.388564 | 0.477909 | 0.001780 | 0.001718 | 0.001505 |
| optional_test_ref_assign_const_int.test | RUN | 0.150237 | 0.390060 | 0.447604 | 0.001288 | 0.001494 | 0.001384 |
| optional_test_ref_converting_ctor.test | RUN | 0.171374 | 0.552882 | 0.526177 | 0.001696 | 0.001744 | 0.001517 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.140855 | 0.365537 | 0.460341 | 0.001471 | 0.001411 | 0.001641 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.138313 | 0.340775 | 0.419823 | 0.001694 | 0.001705 | 0.001798 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.140155 | 0.331824 | 0.440036 | 0.001676 | 0.001633 | 0.001719 |
| optional_test_ref_portable_minimum.test | RUN | 0.494232 | 1.812762 | 1.574938 | 0.001534 | 0.001582 | 0.001790 |
| optional_test_ref_move.test | RUN | 0.151626 | 0.345571 | 0.434030 | 0.001697 | 0.001743 | 0.001760 |
| optional_test_ref_to_val.test | RUN | 0.186132 | 0.729534 | 0.640122 | 0.001715 | 0.001563 | 0.001671 |
| optional_test_inplace_factory.test | RUN | 0.182682 | 0.649296 | 0.570788 | 0.001707 | 0.001527 | 0.001714 |
| optional_test_io.test | RUN | 0.172525 | 0.714562 | 0.602905 | 0.001604 | 0.001614 | 0.001658 |
| optional_test_move.test | RUN | 0.165133 | 0.490878 | 0.503844 | 0.001566 | 0.001542 | 0.001674 |
| optional_test_noexcept_move.test | RUN | 0.101688 | 0.220288 | 0.265622 | 0.000755 | 0.000630 | 0.001509 |
| optional_test_cmp_none.test | RUN | 0.139968 | 0.344273 | 0.439519 | 0.001670 | 0.001735 | 0.001742 |
| optional_test_value_access.test | RUN | 0.173044 | 0.573534 | 0.565437 | 0.001790 | 0.001689 | 0.001729 |
| optional_test_emplace.test | RUN | 0.171658 | 0.561016 | 0.580306 | 0.001510 | 0.001684 | 0.001642 |
| optional_test_minimum_requirements.test | RUN | 0.150582 | 0.450578 | 0.517801 | 0.001837 | 0.001450 | 0.001784 |
| optional_test_msvc_bug_workaround.test | RUN | 0.142346 | 0.322583 | 0.420995 | 0.001604 | 0.001441 | 0.001685 |
| optional_test_member_T.test | RUN | 0.137060 | 0.310573 | 0.387975 | 0.001645 | 0.001493 | 0.001651 |
| optional_test_tc_base.test | RUN | 0.138284 | 0.321730 | 0.450840 | 0.001520 | 0.001672 | 0.001564 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.103332 | 0.218254 | 0.307688 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.099887 | 0.218209 | 0.255830 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.093600 | 0.193707 | 0.251086 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.124158 | 0.274312 | 0.393921 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.090036 | 0.203407 | 0.252611 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.092392 | 0.199276 | 0.274727 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.093953 | 0.202981 | 0.265923 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.091469 | 0.197223 | 0.256103 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.089995 | 0.198684 | 0.268380 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.093215 | 0.204190 | 0.266975 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.090846 | 0.198212 | 0.251910 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.149605 | 0.317015 | 0.440180 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.148199 | 0.315311 | 0.445769 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.091131 | 0.201294 | 0.262482 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.094231 | 0.208373 | 0.266224 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.089149 | 0.193333 | 0.247144 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.092091 | 0.202169 | 0.255761 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.093409 | 0.203796 | 0.266102 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.091974 | 0.200036 | 0.270090 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.093504 | 0.194949 | 0.256761 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.090010 | 0.200374 | 0.253788 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.089703 | 0.196741 | 0.265537 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.094520 | 0.205760 | 0.267157 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.125121 | 0.265388 | 0.366927 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.099710 | 0.229803 | 0.319048 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.093981 | 0.196876 | 0.271086 | — | — | — |
| optional_test_static_properties.test | RUN | 0.214238 | 0.454232 | 0.662968 | 0.001756 | 0.001779 | 0.001721 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.096232 | 0.219297 | 0.294685 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.097858 | 0.228132 | 0.294045 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.097009 | 0.213576 | 0.282152 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.111599 | 0.274022 | 0.355547 | 0.001742 | 0.001501 | 0.001370 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.111309 | 0.270907 | 0.366082 | 0.001504 | 0.001495 | 0.001661 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.112601 | 0.274975 | 0.369950 | 0.001462 | 0.001467 | 0.001469 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.112737 | 0.276622 | 0.352214 | 0.001814 | 0.001880 | 0.001810 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.092592 | 0.185763 | 0.281871 | 0.001291 | 0.001311 | 0.001191 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.053911 | 0.176946 | 0.221867 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.990×, 1.000× | 1.001× |
| clang | 1.008× | 1.014×, 1.001× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001032s | 0.001067s | 0.001067s | byte equality observed |
| optional_test_assign.test | 10 | 0.001004s | 0.000975s | 0.000980s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000997s | 0.000963s | 0.000968s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001001s | 0.001009s | 0.001018s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000991s | 0.000981s | 0.001019s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001002s | 0.000970s | 0.000984s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001002s | 0.000972s | 0.000986s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001005s | 0.001011s | 0.000995s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000984s | 0.000974s | 0.000968s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000983s | 0.000962s | 0.000969s | byte equality observed |
| optional_test_hash.test | 10 | 0.000989s | 0.000959s | 0.000962s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000976s | 0.000978s | 0.000961s | byte equality observed |
| optional_test_io.test | 10 | 0.000989s | 0.000990s | 0.000984s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000969s | 0.000974s | 0.000972s | byte equality observed |
| optional_test_map.test | 10 | 0.001017s | 0.000974s | 0.001006s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000981s | 0.000996s | 0.000981s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001010s | 0.001009s | 0.001009s | byte equality observed |
| optional_test_move.test | 10 | 0.001027s | 0.000958s | 0.000967s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000984s | 0.000963s | 0.000963s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000466s | 0.000470s | 0.000977s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000973s | 0.000985s | 0.000995s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001002s | 0.000986s | 0.000993s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000999s | 0.000965s | 0.000992s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000972s | 0.001002s | 0.001005s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000975s | 0.000953s | 0.000960s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000971s | 0.000964s | 0.000974s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000980s | 0.000965s | 0.000973s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000994s | 0.000954s | 0.001018s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001007s | 0.000962s | 0.000986s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001014s | 0.001020s | 0.000987s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000967s | 0.000976s | 0.000975s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000976s | 0.001001s | 0.000980s | byte equality observed |
| optional_test_swap.test | 10 | 0.000982s | 0.000979s | 0.000997s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000962s | 0.000979s | 0.000995s | byte equality observed |
| optional_test_tie.test | 10 | 0.000971s | 0.000986s | 0.000968s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001012s | 0.001000s | 0.001007s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000957s | 0.000954s | 0.000958s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000954s | 0.000987s | 0.000993s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000964s | 0.000980s | 0.000976s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
