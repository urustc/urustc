# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.303258 | 1.955454 | 1.128853 | 0.001743 | 0.001858 | 0.001781 |
| optional_test_assign.test | RUN | 0.164971 | 0.414580 | 0.530246 | 0.001667 | 0.001678 | 0.001688 |
| optional_test_swap.test | RUN | 0.181222 | 0.510010 | 0.575094 | 0.001219 | 0.001715 | 0.001453 |
| optional_test_constexpr.test | COMPILE | 0.118506 | 0.281643 | 0.333634 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.171613 | 0.673965 | 0.552220 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.115537 | 0.274727 | 0.330493 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.184772 | 0.528962 | 0.655487 | 0.001633 | 0.001665 | 0.001637 |
| optional_test_constructors.test | RUN | 0.374885 | 1.982467 | 1.626668 | 0.001502 | 0.001593 | 0.001622 |
| optional_test_convert_from_T.test | RUN | 0.170234 | 0.430290 | 0.557010 | 0.001643 | 0.001684 | 0.001615 |
| optional_test_convert_assign.test | RUN | 0.169844 | 0.414452 | 0.538328 | 0.001627 | 0.001557 | 0.001573 |
| optional_test_empty_braces.test | RUN | 0.162979 | 0.422451 | 0.537702 | 0.001644 | 0.001704 | 0.001598 |
| optional_test_make_optional.test | RUN | 0.230718 | 0.630477 | 0.837792 | 0.001742 | 0.001611 | 0.001610 |
| optional_test_flat_map.test | RUN | 0.247619 | 0.727752 | 0.929487 | 0.001568 | 0.001642 | 0.001584 |
| optional_test_hash.test | RUN | 0.203607 | 0.592059 | 0.710236 | 0.001581 | 0.001625 | 0.001639 |
| optional_test_map.test | RUN | 0.251109 | 0.717344 | 0.987280 | 0.001778 | 0.001664 | 0.001506 |
| optional_test_tie.test | RUN | 0.177737 | 0.465762 | 0.563304 | 0.001672 | 0.001487 | 0.001588 |
| optional_test_ranges_find.test | RUN | 0.160991 | 0.397602 | 0.502987 | 0.001610 | 0.001467 | 0.001616 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.213450 | 1.207731 | 0.755984 | 0.001510 | 0.001667 | 0.001621 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.172624 | 0.490423 | 0.562962 | 0.001490 | 0.001586 | 0.001646 |
| optional_test_ref_assign_const_int.test | RUN | 0.175441 | 0.505141 | 0.567056 | 0.001546 | 0.001572 | 0.001650 |
| optional_test_ref_converting_ctor.test | RUN | 0.204345 | 0.740174 | 0.623511 | 0.001496 | 0.001685 | 0.001513 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.169807 | 0.481964 | 0.563163 | 0.001456 | 0.001421 | 0.001634 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.164471 | 0.445490 | 0.522795 | 0.001577 | 0.001575 | 0.001606 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.165281 | 0.442335 | 0.518171 | 0.001647 | 0.001543 | 0.001625 |
| optional_test_ref_portable_minimum.test | RUN | 0.612327 | 2.446905 | 2.010758 | 0.001845 | 0.001539 | 0.001653 |
| optional_test_ref_move.test | RUN | 0.178603 | 0.464859 | 0.553202 | 0.001658 | 0.001636 | 0.001608 |
| optional_test_ref_to_val.test | RUN | 0.215458 | 0.944703 | 0.777996 | 0.001583 | 0.001633 | 0.001672 |
| optional_test_inplace_factory.test | RUN | 0.219611 | 0.857912 | 0.715976 | 0.001714 | 0.001101 | 0.001659 |
| optional_test_io.test | RUN | 0.211889 | 0.957043 | 0.749424 | 0.001473 | 0.001662 | 0.001676 |
| optional_test_move.test | RUN | 0.191283 | 0.656167 | 0.630105 | 0.001604 | 0.001726 | 0.001589 |
| optional_test_noexcept_move.test | RUN | 0.117138 | 0.278398 | 0.342917 | 0.000611 | 0.000766 | 0.001297 |
| optional_test_cmp_none.test | RUN | 0.167354 | 0.447496 | 0.542926 | 0.001679 | 0.001628 | 0.001626 |
| optional_test_value_access.test | RUN | 0.202770 | 0.742223 | 0.707313 | 0.001684 | 0.001722 | 0.001557 |
| optional_test_emplace.test | RUN | 0.201735 | 0.745044 | 0.725285 | 0.001215 | 0.001555 | 0.001571 |
| optional_test_minimum_requirements.test | RUN | 0.185734 | 0.584354 | 0.638680 | 0.001499 | 0.001610 | 0.001501 |
| optional_test_msvc_bug_workaround.test | RUN | 0.167021 | 0.419266 | 0.527012 | 0.001504 | 0.001469 | 0.001626 |
| optional_test_member_T.test | RUN | 0.164560 | 0.404359 | 0.518115 | 0.001495 | 0.001586 | 0.001612 |
| optional_test_tc_base.test | RUN | 0.162688 | 0.415253 | 0.526351 | 0.001407 | 0.001708 | 0.001648 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.122358 | 0.282530 | 0.351260 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.115394 | 0.279062 | 0.336445 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.107098 | 0.257244 | 0.312497 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.150341 | 0.359242 | 0.477233 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.107708 | 0.260641 | 0.312114 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.110702 | 0.264192 | 0.314931 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.113068 | 0.257236 | 0.321264 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.110907 | 0.256602 | 0.310121 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.107786 | 0.258690 | 0.305377 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.111966 | 0.251813 | 0.310279 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.110771 | 0.254813 | 0.315424 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.180597 | 0.408804 | 0.532091 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.179306 | 0.411636 | 0.539771 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.109556 | 0.257550 | 0.312425 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.113255 | 0.261000 | 0.313856 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.106667 | 0.257577 | 0.302510 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.111599 | 0.255301 | 0.310323 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.111032 | 0.253802 | 0.308985 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.109198 | 0.256039 | 0.308604 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.110330 | 0.258665 | 0.315542 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.110571 | 0.259895 | 0.315666 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.109179 | 0.251769 | 0.309673 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.107373 | 0.250053 | 0.310350 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.148598 | 0.346553 | 0.456294 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.119319 | 0.288267 | 0.383297 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.104929 | 0.261620 | 0.315507 | — | — | — |
| optional_test_static_properties.test | RUN | 0.255592 | 0.588997 | 0.799350 | 0.001594 | 0.001587 | 0.001604 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.117009 | 0.280542 | 0.333810 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.115566 | 0.284656 | 0.344136 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.112794 | 0.271158 | 0.323048 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.132718 | 0.346394 | 0.440656 | 0.001603 | 0.001482 | 0.001561 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.134058 | 0.351686 | 0.424201 | 0.001427 | 0.001418 | 0.001437 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.136288 | 0.344764 | 0.440645 | 0.001266 | 0.001481 | 0.001280 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.135059 | 0.357150 | 0.417876 | 0.001868 | 0.001768 | 0.001642 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.098990 | 0.203693 | 0.325568 | 0.001150 | 0.001088 | 0.001089 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.054622 | 0.207621 | 0.272296 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.006×, 0.995× | 0.995× |
| clang | 1.007× | 1.009×, 1.006× | 0.979× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001036s | 0.001039s | 0.001036s | byte equality observed |
| optional_test_assign.test | 10 | 0.001018s | 0.000945s | 0.000986s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000960s | 0.000956s | 0.000954s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000968s | 0.001012s | 0.000960s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000981s | 0.001008s | 0.001008s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000968s | 0.000974s | 0.000971s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000993s | 0.001024s | 0.000968s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001011s | 0.000998s | 0.000998s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000981s | 0.000968s | 0.000955s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000977s | 0.000996s | 0.000976s | byte equality observed |
| optional_test_hash.test | 10 | 0.000955s | 0.000951s | 0.001004s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.001005s | 0.000990s | 0.000970s | byte equality observed |
| optional_test_io.test | 10 | 0.000997s | 0.001006s | 0.001016s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000986s | 0.000967s | 0.000989s | byte equality observed |
| optional_test_map.test | 10 | 0.000974s | 0.000993s | 0.000966s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000961s | 0.000992s | 0.000994s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000991s | 0.000988s | 0.001019s | byte equality observed |
| optional_test_move.test | 10 | 0.000990s | 0.000971s | 0.000993s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000972s | 0.000994s | 0.000956s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000432s | 0.000440s | 0.000995s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000987s | 0.000991s | 0.000950s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000962s | 0.000967s | 0.000995s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000953s | 0.000982s | 0.000968s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001005s | 0.001020s | 0.000996s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000968s | 0.001003s | 0.001005s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000976s | 0.000990s | 0.000985s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000994s | 0.000968s | 0.000956s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000973s | 0.000985s | 0.000946s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000975s | 0.000962s | 0.000983s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001015s | 0.000970s | 0.000970s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001015s | 0.001007s | 0.001003s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000977s | 0.000975s | 0.000979s | byte equality observed |
| optional_test_swap.test | 10 | 0.000958s | 0.000988s | 0.000983s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000987s | 0.001011s | 0.000950s | byte equality observed |
| optional_test_tie.test | 10 | 0.001012s | 0.000948s | 0.000934s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001010s | 0.001001s | 0.000981s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000988s | 0.000986s | 0.000998s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000958s | 0.000952s | 0.000947s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000965s | 0.000965s | 0.000963s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
