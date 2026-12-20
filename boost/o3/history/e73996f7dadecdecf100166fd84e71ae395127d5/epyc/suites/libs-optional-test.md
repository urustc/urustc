# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.246284 | 1.458635 | 0.939413 | 0.001994 | 0.001814 | 0.001887 |
| optional_test_assign.test | RUN | 0.138801 | 0.312647 | 0.437316 | 0.001758 | 0.001805 | 0.001432 |
| optional_test_swap.test | RUN | 0.147872 | 0.389637 | 0.490625 | 0.001309 | 0.001693 | 0.001533 |
| optional_test_constexpr.test | COMPILE | 0.099547 | 0.215826 | 0.292301 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.143446 | 0.512340 | 0.440445 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.097551 | 0.217784 | 0.274967 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.158063 | 0.402410 | 0.520353 | 0.001729 | 0.001845 | 0.001738 |
| optional_test_constructors.test | RUN | 0.315107 | 1.502612 | 1.328595 | 0.001810 | 0.001714 | 0.001758 |
| optional_test_convert_from_T.test | RUN | 0.144758 | 0.345548 | 0.480130 | 0.001711 | 0.001823 | 0.001692 |
| optional_test_convert_assign.test | RUN | 0.142771 | 0.318409 | 0.447972 | 0.001577 | 0.001726 | 0.001764 |
| optional_test_empty_braces.test | RUN | 0.142835 | 0.321329 | 0.467262 | 0.001760 | 0.001831 | 0.001669 |
| optional_test_make_optional.test | RUN | 0.195171 | 0.485877 | 0.701741 | 0.001834 | 0.001722 | 0.001741 |
| optional_test_flat_map.test | RUN | 0.203802 | 0.563067 | 0.778485 | 0.001532 | 0.001412 | 0.001732 |
| optional_test_hash.test | RUN | 0.164124 | 0.457613 | 0.566941 | 0.001646 | 0.001874 | 0.001722 |
| optional_test_map.test | RUN | 0.211320 | 0.552017 | 0.796152 | 0.001738 | 0.001479 | 0.001749 |
| optional_test_tie.test | RUN | 0.151698 | 0.359901 | 0.468112 | 0.001577 | 0.001522 | 0.001574 |
| optional_test_ranges_find.test | RUN | 0.136664 | 0.313122 | 0.419617 | 0.001574 | 0.001605 | 0.001470 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.168364 | 0.908688 | 0.604173 | 0.001582 | 0.001582 | 0.001649 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.144470 | 0.391345 | 0.474221 | 0.001693 | 0.001690 | 0.001626 |
| optional_test_ref_assign_const_int.test | RUN | 0.144812 | 0.399622 | 0.446101 | 0.001784 | 0.001612 | 0.001572 |
| optional_test_ref_converting_ctor.test | RUN | 0.162072 | 0.550819 | 0.534215 | 0.001623 | 0.001853 | 0.001707 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.145276 | 0.369138 | 0.467124 | 0.001536 | 0.001555 | 0.001736 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.144019 | 0.334827 | 0.435965 | 0.001821 | 0.001410 | 0.001850 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.141171 | 0.344872 | 0.408661 | 0.001584 | 0.001588 | 0.001687 |
| optional_test_ref_portable_minimum.test | RUN | 0.505186 | 1.798918 | 1.600839 | 0.001670 | 0.001677 | 0.001392 |
| optional_test_ref_move.test | RUN | 0.146204 | 0.359525 | 0.456192 | 0.001706 | 0.001817 | 0.001890 |
| optional_test_ref_to_val.test | RUN | 0.181767 | 0.720533 | 0.662300 | 0.001727 | 0.001596 | 0.001479 |
| optional_test_inplace_factory.test | RUN | 0.184671 | 0.669040 | 0.581515 | 0.001670 | 0.001594 | 0.001282 |
| optional_test_io.test | RUN | 0.172569 | 0.722450 | 0.595697 | 0.001556 | 0.001576 | 0.001656 |
| optional_test_move.test | RUN | 0.165809 | 0.489150 | 0.523937 | 0.001689 | 0.001511 | 0.001750 |
| optional_test_noexcept_move.test | RUN | 0.102089 | 0.224432 | 0.262921 | 0.000748 | 0.000654 | 0.001317 |
| optional_test_cmp_none.test | RUN | 0.141600 | 0.342900 | 0.469043 | 0.001783 | 0.001854 | 0.001668 |
| optional_test_value_access.test | RUN | 0.170785 | 0.579229 | 0.591601 | 0.001846 | 0.001727 | 0.001698 |
| optional_test_emplace.test | RUN | 0.166958 | 0.570354 | 0.581864 | 0.001614 | 0.001644 | 0.001839 |
| optional_test_minimum_requirements.test | RUN | 0.154325 | 0.466391 | 0.526800 | 0.001832 | 0.001552 | 0.001807 |
| optional_test_msvc_bug_workaround.test | RUN | 0.138622 | 0.327057 | 0.454894 | 0.001548 | 0.001677 | 0.001545 |
| optional_test_member_T.test | RUN | 0.143344 | 0.313219 | 0.408223 | 0.001713 | 0.001544 | 0.001474 |
| optional_test_tc_base.test | RUN | 0.136849 | 0.316801 | 0.462468 | 0.001577 | 0.001522 | 0.001784 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.105500 | 0.226908 | 0.313744 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.098751 | 0.222267 | 0.271137 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.092528 | 0.197149 | 0.264093 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.126469 | 0.280378 | 0.414101 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.089905 | 0.198616 | 0.256130 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.092497 | 0.209816 | 0.249299 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.096778 | 0.207005 | 0.277585 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.090794 | 0.199172 | 0.261609 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.089768 | 0.204833 | 0.254128 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.093501 | 0.198402 | 0.258473 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.093120 | 0.205505 | 0.252113 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.151073 | 0.317560 | 0.453750 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.150702 | 0.320536 | 0.448347 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.091494 | 0.191950 | 0.267367 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.093709 | 0.199324 | 0.275971 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.090628 | 0.201331 | 0.262258 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.092203 | 0.207142 | 0.264190 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.093763 | 0.194356 | 0.270347 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.093959 | 0.201105 | 0.273514 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.093026 | 0.197759 | 0.272179 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.091142 | 0.196285 | 0.266400 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.094775 | 0.201755 | 0.268962 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.092699 | 0.203866 | 0.272788 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.126362 | 0.262929 | 0.381059 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.099547 | 0.225103 | 0.317120 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.096649 | 0.206446 | 0.280955 | — | — | — |
| optional_test_static_properties.test | RUN | 0.218004 | 0.452321 | 0.681023 | 0.001952 | 0.001706 | 0.001827 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.097369 | 0.222027 | 0.290535 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.099569 | 0.225546 | 0.301665 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.095929 | 0.212455 | 0.285883 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.114350 | 0.270740 | 0.367577 | 0.001698 | 0.001614 | 0.001460 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.112506 | 0.269181 | 0.369978 | 0.001617 | 0.001315 | 0.001583 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.115041 | 0.269088 | 0.388232 | 0.001547 | 0.001452 | 0.001492 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.111757 | 0.279154 | 0.362789 | 0.001772 | 0.001333 | 0.001383 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.085132 | 0.181039 | 0.268402 | 0.001322 | 0.001240 | 0.001227 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.069494 | 0.169163 | 0.256868 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012×† | 1.010×, 1.013× | 1.063× |
| clang | 0.976×† | 1.001×, 0.952× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001053s | 0.001089s | 0.001028s | byte equality observed |
| optional_test_assign.test | 10 | 0.001001s | 0.000993s | 0.000969s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001010s | 0.000998s | 0.000993s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000988s | 0.001038s | 0.000997s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000983s | 0.001041s | 0.000995s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001036s | 0.000991s | 0.000973s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001007s | 0.000982s | 0.000968s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001025s | 0.001016s | 0.000991s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000997s | 0.000971s | 0.000983s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001010s | 0.000997s | 0.000993s | byte equality observed |
| optional_test_hash.test | 10 | 0.001008s | 0.001015s | 0.000969s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001017s | 0.001011s | 0.000969s | byte equality observed |
| optional_test_io.test | 10 | 0.001026s | 0.001041s | 0.000993s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000985s | 0.001000s | 0.000978s | byte equality observed |
| optional_test_map.test | 10 | 0.000985s | 0.001021s | 0.000971s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001004s | 0.000999s | 0.000978s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001004s | 0.001009s | 0.001001s | byte equality observed |
| optional_test_move.test | 10 | 0.000966s | 0.001005s | 0.000987s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000991s | 0.000967s | 0.000970s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000470s | 0.000464s | 0.000944s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000989s | 0.001041s | 0.000985s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000991s | 0.000999s | 0.000998s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000982s | 0.000986s | 0.000973s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000974s | 0.000998s | 0.000986s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000986s | 0.001000s | 0.000984s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001032s | 0.000999s | 0.001007s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000973s | 0.000973s | 0.000983s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001000s | 0.000998s | 0.000981s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000999s | 0.000999s | 0.000972s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001025s | 0.001007s | 0.000998s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000973s | 0.000991s | 0.000982s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000975s | 0.001037s | 0.000987s | byte equality observed |
| optional_test_swap.test | 10 | 0.001015s | 0.001015s | 0.000980s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000969s | 0.001026s | 0.000984s | byte equality observed |
| optional_test_tie.test | 10 | 0.001003s | 0.001015s | 0.000966s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001019s | 0.001039s | 0.001018s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000953s | 0.000978s | 0.000970s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000979s | 0.000994s | 0.000987s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001007s | 0.000994s | 0.000979s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
