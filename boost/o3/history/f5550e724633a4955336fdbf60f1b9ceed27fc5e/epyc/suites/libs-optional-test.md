# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.248754 | 1.514691 | 0.938089 | 0.001802 | 0.001932 | 0.001756 |
| optional_test_assign.test | RUN | 0.137966 | 0.324102 | 0.433397 | 0.001511 | 0.001933 | 0.001732 |
| optional_test_swap.test | RUN | 0.146899 | 0.400960 | 0.495751 | 0.001319 | 0.001854 | 0.001644 |
| optional_test_constexpr.test | COMPILE | 0.098485 | 0.220582 | 0.289947 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.142410 | 0.521673 | 0.412536 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.096091 | 0.223435 | 0.270881 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.155460 | 0.417685 | 0.537146 | 0.001543 | 0.001838 | 0.001621 |
| optional_test_constructors.test | RUN | 0.317965 | 1.516186 | 1.292561 | 0.001584 | 0.001623 | 0.001669 |
| optional_test_convert_from_T.test | RUN | 0.144592 | 0.339431 | 0.463376 | 0.001631 | 0.001866 | 0.001494 |
| optional_test_convert_assign.test | RUN | 0.145402 | 0.329425 | 0.446463 | 0.001594 | 0.001808 | 0.001688 |
| optional_test_empty_braces.test | RUN | 0.137270 | 0.335038 | 0.441742 | 0.001776 | 0.001698 | 0.001594 |
| optional_test_make_optional.test | RUN | 0.193304 | 0.500526 | 0.713629 | 0.001656 | 0.001639 | 0.001689 |
| optional_test_flat_map.test | RUN | 0.206171 | 0.584711 | 0.781554 | 0.001670 | 0.001762 | 0.001464 |
| optional_test_hash.test | RUN | 0.168616 | 0.481729 | 0.552643 | 0.001645 | 0.001775 | 0.001584 |
| optional_test_map.test | RUN | 0.212015 | 0.575553 | 0.793057 | 0.001646 | 0.001754 | 0.001434 |
| optional_test_tie.test | RUN | 0.151933 | 0.384823 | 0.447089 | 0.001681 | 0.001730 | 0.001556 |
| optional_test_ranges_find.test | RUN | 0.134435 | 0.313358 | 0.414303 | 0.001675 | 0.001722 | 0.001682 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.175904 | 0.928408 | 0.595636 | 0.001646 | 0.001558 | 0.001696 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.146203 | 0.393422 | 0.459173 | 0.001599 | 0.001614 | 0.001704 |
| optional_test_ref_assign_const_int.test | RUN | 0.149401 | 0.411088 | 0.457340 | 0.001515 | 0.001552 | 0.001473 |
| optional_test_ref_converting_ctor.test | RUN | 0.168169 | 0.557584 | 0.524743 | 0.001809 | 0.001834 | 0.001670 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.142121 | 0.377134 | 0.428140 | 0.001431 | 0.001530 | 0.001740 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.137089 | 0.337481 | 0.463744 | 0.001998 | 0.001617 | 0.001445 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.141953 | 0.347408 | 0.459704 | 0.001712 | 0.001487 | 0.001377 |
| optional_test_ref_portable_minimum.test | RUN | 0.505639 | 1.822534 | 1.560691 | 0.001583 | 0.001596 | 0.001454 |
| optional_test_ref_move.test | RUN | 0.149216 | 0.358150 | 0.496534 | 0.001737 | 0.001733 | 0.001638 |
| optional_test_ref_to_val.test | RUN | 0.185127 | 0.724133 | 0.655305 | 0.001714 | 0.001535 | 0.001417 |
| optional_test_inplace_factory.test | RUN | 0.184899 | 0.664789 | 0.605500 | 0.001673 | 0.001567 | 0.001610 |
| optional_test_io.test | RUN | 0.177872 | 0.740154 | 0.577533 | 0.001606 | 0.001552 | 0.001601 |
| optional_test_move.test | RUN | 0.165270 | 0.491794 | 0.561603 | 0.001495 | 0.001688 | 0.001878 |
| optional_test_noexcept_move.test | RUN | 0.100171 | 0.218098 | 0.304870 | 0.000716 | 0.000765 | 0.001742 |
| optional_test_cmp_none.test | RUN | 0.140888 | 0.347938 | 0.433799 | 0.001706 | 0.001806 | 0.001796 |
| optional_test_value_access.test | RUN | 0.170509 | 0.587825 | 0.598140 | 0.001620 | 0.001649 | 0.001840 |
| optional_test_emplace.test | RUN | 0.165901 | 0.590172 | 0.628318 | 0.001305 | 0.001512 | 0.001811 |
| optional_test_minimum_requirements.test | RUN | 0.154489 | 0.444999 | 0.483124 | 0.001803 | 0.001541 | 0.001830 |
| optional_test_msvc_bug_workaround.test | RUN | 0.134911 | 0.322424 | 0.417765 | 0.001746 | 0.001770 | 0.001761 |
| optional_test_member_T.test | RUN | 0.134622 | 0.317141 | 0.424015 | 0.001561 | 0.001620 | 0.001401 |
| optional_test_tc_base.test | RUN | 0.133839 | 0.324711 | 0.433658 | 0.001609 | 0.001569 | 0.001638 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.103054 | 0.220441 | 0.273954 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.097329 | 0.213352 | 0.272034 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.092738 | 0.198792 | 0.235627 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.126345 | 0.272458 | 0.404625 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.091795 | 0.207592 | 0.278275 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.092339 | 0.213725 | 0.263071 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.095033 | 0.199920 | 0.270989 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.092847 | 0.197214 | 0.271385 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.090307 | 0.187070 | 0.263781 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.093571 | 0.198686 | 0.257708 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.090975 | 0.203517 | 0.263185 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.150537 | 0.321448 | 0.447706 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.151725 | 0.323256 | 0.447768 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.089429 | 0.201544 | 0.260983 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.094887 | 0.203075 | 0.266051 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.090520 | 0.195345 | 0.256372 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.093169 | 0.201822 | 0.260715 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.093860 | 0.208803 | 0.268982 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.090267 | 0.200964 | 0.264748 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.092287 | 0.200502 | 0.262540 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.092964 | 0.206437 | 0.271433 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.090379 | 0.201461 | 0.248889 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.089801 | 0.208610 | 0.265550 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.124174 | 0.266152 | 0.386654 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.099181 | 0.232236 | 0.318078 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.094077 | 0.214719 | 0.281211 | — | — | — |
| optional_test_static_properties.test | RUN | 0.218731 | 0.461124 | 0.690941 | 0.001695 | 0.001823 | 0.001763 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.100388 | 0.220758 | 0.289459 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.097664 | 0.229439 | 0.290718 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.093967 | 0.216980 | 0.284840 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.111827 | 0.264828 | 0.368631 | 0.001522 | 0.001452 | 0.001424 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.110228 | 0.281637 | 0.353825 | 0.001560 | 0.001700 | 0.001598 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.111195 | 0.277456 | 0.381765 | 0.001372 | 0.001463 | 0.001432 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.113193 | 0.276029 | 0.353960 | 0.001387 | 0.001836 | 0.001274 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.089328 | 0.195788 | 0.270531 | 0.001243 | 0.001242 | 0.001208 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.064026 | 0.183043 | 0.262462 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.013×, 1.000× | 0.985× |
| clang | 1.010× | 1.014×, 1.005× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001031s | 0.001035s | 0.001059s | byte equality observed |
| optional_test_assign.test | 10 | 0.000971s | 0.000980s | 0.000991s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000972s | 0.000977s | 0.000969s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000993s | 0.000982s | 0.000981s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000983s | 0.001007s | 0.000970s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000981s | 0.001006s | 0.000989s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000990s | 0.000998s | 0.000981s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000995s | 0.001026s | 0.001011s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000988s | 0.000980s | 0.001001s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000981s | 0.001005s | 0.000993s | byte equality observed |
| optional_test_hash.test | 10 | 0.000980s | 0.001010s | 0.001013s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000993s | 0.000984s | 0.000991s | byte equality observed |
| optional_test_io.test | 10 | 0.000990s | 0.001002s | 0.001012s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000980s | 0.000984s | 0.000991s | byte equality observed |
| optional_test_map.test | 10 | 0.000979s | 0.000973s | 0.000986s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001010s | 0.000973s | 0.001009s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001026s | 0.000999s | 0.000999s | byte equality observed |
| optional_test_move.test | 10 | 0.000984s | 0.000966s | 0.001009s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000990s | 0.001020s | 0.000971s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000468s | 0.000467s | 0.000979s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000986s | 0.001029s | 0.000976s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000981s | 0.000986s | 0.000966s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001008s | 0.000979s | 0.000976s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000976s | 0.000997s | 0.000983s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000971s | 0.001038s | 0.000968s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000971s | 0.000988s | 0.000967s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000974s | 0.000996s | 0.000971s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000983s | 0.001009s | 0.000995s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000985s | 0.000977s | 0.001000s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001020s | 0.000995s | 0.001007s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000987s | 0.000964s | 0.000959s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000994s | 0.000967s | 0.000981s | byte equality observed |
| optional_test_swap.test | 10 | 0.000976s | 0.000975s | 0.000981s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000980s | 0.000983s | 0.000996s | byte equality observed |
| optional_test_tie.test | 10 | 0.000961s | 0.001005s | 0.000990s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001014s | 0.001046s | 0.001008s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000970s | 0.000966s | 0.000975s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000970s | 0.000992s | 0.000990s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000993s | 0.000993s | 0.000957s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
