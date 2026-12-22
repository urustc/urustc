# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.249697 | 1.462488 | 0.923213 | 0.001610 | 0.001760 | 0.001796 |
| optional_test_assign.test | RUN | 0.134774 | 0.319261 | 0.432524 | 0.001326 | 0.001708 | 0.001805 |
| optional_test_swap.test | RUN | 0.146578 | 0.391781 | 0.495731 | 0.001738 | 0.001377 | 0.001689 |
| optional_test_constexpr.test | COMPILE | 0.095735 | 0.216271 | 0.288314 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.140512 | 0.522843 | 0.433132 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.093431 | 0.211193 | 0.270468 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.150471 | 0.411152 | 0.537005 | 0.001710 | 0.001782 | 0.001679 |
| optional_test_constructors.test | RUN | 0.305768 | 1.483955 | 1.342202 | 0.001613 | 0.001756 | 0.001754 |
| optional_test_convert_from_T.test | RUN | 0.146526 | 0.331429 | 0.468090 | 0.001757 | 0.001740 | 0.001212 |
| optional_test_convert_assign.test | RUN | 0.136396 | 0.339803 | 0.444278 | 0.001572 | 0.001767 | 0.001634 |
| optional_test_empty_braces.test | RUN | 0.137867 | 0.316137 | 0.464601 | 0.001790 | 0.001678 | 0.001758 |
| optional_test_make_optional.test | RUN | 0.191860 | 0.501510 | 0.695854 | 0.001719 | 0.001600 | 0.001626 |
| optional_test_flat_map.test | RUN | 0.202758 | 0.582701 | 0.775220 | 0.001572 | 0.001698 | 0.001698 |
| optional_test_hash.test | RUN | 0.171120 | 0.447758 | 0.559589 | 0.001623 | 0.001544 | 0.001696 |
| optional_test_map.test | RUN | 0.206867 | 0.554281 | 0.791953 | 0.001485 | 0.001550 | 0.001478 |
| optional_test_tie.test | RUN | 0.149123 | 0.374694 | 0.460730 | 0.001562 | 0.001680 | 0.001596 |
| optional_test_ranges_find.test | RUN | 0.131703 | 0.311917 | 0.417028 | 0.001511 | 0.001519 | 0.001594 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.175259 | 0.903814 | 0.591768 | 0.001671 | 0.001346 | 0.001512 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.146970 | 0.391853 | 0.431151 | 0.001552 | 0.001620 | 0.001655 |
| optional_test_ref_assign_const_int.test | RUN | 0.147201 | 0.399350 | 0.488440 | 0.001628 | 0.001406 | 0.001645 |
| optional_test_ref_converting_ctor.test | RUN | 0.173039 | 0.541110 | 0.544325 | 0.001588 | 0.001753 | 0.001702 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.147381 | 0.361902 | 0.460846 | 0.001529 | 0.001334 | 0.001573 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.138007 | 0.342108 | 0.444823 | 0.001744 | 0.001384 | 0.001688 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.136525 | 0.334812 | 0.431366 | 0.001658 | 0.001716 | 0.001682 |
| optional_test_ref_portable_minimum.test | RUN | 0.489860 | 1.805105 | 1.621169 | 0.001588 | 0.001810 | 0.001478 |
| optional_test_ref_move.test | RUN | 0.143145 | 0.352876 | 0.427882 | 0.001760 | 0.001703 | 0.001583 |
| optional_test_ref_to_val.test | RUN | 0.180004 | 0.722073 | 0.665161 | 0.001586 | 0.001738 | 0.001599 |
| optional_test_inplace_factory.test | RUN | 0.182685 | 0.643392 | 0.562927 | 0.001503 | 0.001808 | 0.001690 |
| optional_test_io.test | RUN | 0.167343 | 0.702847 | 0.568817 | 0.001503 | 0.001571 | 0.001619 |
| optional_test_move.test | RUN | 0.157672 | 0.488520 | 0.499092 | 0.001709 | 0.001614 | 0.001502 |
| optional_test_noexcept_move.test | RUN | 0.098478 | 0.217435 | 0.263699 | 0.000665 | 0.000705 | 0.001138 |
| optional_test_cmp_none.test | RUN | 0.136051 | 0.349126 | 0.444932 | 0.001314 | 0.001668 | 0.001721 |
| optional_test_value_access.test | RUN | 0.167384 | 0.567453 | 0.569737 | 0.001788 | 0.001800 | 0.001802 |
| optional_test_emplace.test | RUN | 0.165753 | 0.573451 | 0.605218 | 0.001580 | 0.001318 | 0.001387 |
| optional_test_minimum_requirements.test | RUN | 0.150206 | 0.463087 | 0.538156 | 0.001798 | 0.001638 | 0.001506 |
| optional_test_msvc_bug_workaround.test | RUN | 0.138973 | 0.316840 | 0.420504 | 0.001607 | 0.001683 | 0.001676 |
| optional_test_member_T.test | RUN | 0.135581 | 0.314203 | 0.433062 | 0.001678 | 0.001536 | 0.001745 |
| optional_test_tc_base.test | RUN | 0.140351 | 0.322905 | 0.414308 | 0.001567 | 0.001581 | 0.001496 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.100783 | 0.229903 | 0.307941 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.099049 | 0.225025 | 0.262957 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.092416 | 0.193809 | 0.238381 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.118704 | 0.264117 | 0.403234 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.090665 | 0.201415 | 0.257259 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.093497 | 0.204751 | 0.276162 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.091721 | 0.203481 | 0.270545 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.091425 | 0.196449 | 0.256021 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.089251 | 0.198097 | 0.261063 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.090128 | 0.203186 | 0.268946 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.088705 | 0.199229 | 0.254527 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.147121 | 0.318681 | 0.442624 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.145799 | 0.330953 | 0.439457 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.089950 | 0.202924 | 0.263300 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.092938 | 0.200708 | 0.266276 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.090005 | 0.193197 | 0.251679 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.090384 | 0.202147 | 0.252503 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.090923 | 0.193571 | 0.263284 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.090256 | 0.192651 | 0.255233 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.090819 | 0.194348 | 0.262981 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.088986 | 0.214376 | 0.247746 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.090903 | 0.196502 | 0.257481 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.088668 | 0.198618 | 0.256339 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.122510 | 0.270933 | 0.374131 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.099058 | 0.220086 | 0.311823 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.093553 | 0.203293 | 0.275634 | — | — | — |
| optional_test_static_properties.test | RUN | 0.214235 | 0.449790 | 0.667250 | 0.001673 | 0.001765 | 0.001710 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.095868 | 0.219170 | 0.292459 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.097527 | 0.227451 | 0.289564 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.095459 | 0.218809 | 0.272825 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.111614 | 0.289208 | 0.372405 | 0.001624 | 0.001481 | 0.001668 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.108302 | 0.275969 | 0.345527 | 0.001260 | 0.001695 | 0.001373 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.112453 | 0.274648 | 0.372944 | 0.001490 | 0.001548 | 0.001348 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.112778 | 0.279240 | 0.346532 | 0.001332 | 0.001730 | 0.001254 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.092072 | 0.214108 | 0.272811 | 0.001214 | 0.001236 | 0.001192 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.069642 | 0.171025 | 0.264081 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986×† | 0.988×, 0.984× | 1.058× |
| clang | 1.023× | 1.019×, 1.027× | 1.017× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001048s | 0.001041s | 0.001052s | byte equality observed |
| optional_test_assign.test | 10 | 0.000978s | 0.000955s | 0.000963s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.001009s | 0.000994s | 0.001008s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001012s | 0.000963s | 0.001017s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000998s | 0.000954s | 0.000989s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001007s | 0.000966s | 0.000992s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000973s | 0.000974s | 0.001013s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000996s | 0.001029s | 0.001024s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.001004s | 0.000961s | 0.000998s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000979s | 0.000988s | 0.000994s | byte equality observed |
| optional_test_hash.test | 10 | 0.000992s | 0.000990s | 0.000965s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000999s | 0.000979s | 0.000961s | byte equality observed |
| optional_test_io.test | 10 | 0.000984s | 0.001000s | 0.000995s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000988s | 0.001020s | 0.000978s | byte equality observed |
| optional_test_map.test | 10 | 0.000970s | 0.000976s | 0.000997s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000968s | 0.000998s | 0.000971s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001021s | 0.000992s | 0.001036s | byte equality observed |
| optional_test_move.test | 10 | 0.001001s | 0.000951s | 0.000969s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000983s | 0.000971s | 0.000974s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000467s | 0.000463s | 0.000948s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000966s | 0.000972s | 0.000966s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000979s | 0.001009s | 0.000980s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000974s | 0.000963s | 0.000964s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.000979s | 0.000981s | 0.000987s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000964s | 0.000988s | 0.000986s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000985s | 0.000983s | 0.001004s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001001s | 0.000999s | 0.000985s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000990s | 0.000999s | 0.000978s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000968s | 0.000975s | 0.000988s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001008s | 0.001006s | 0.001017s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000976s | 0.000994s | 0.000995s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000965s | 0.000974s | 0.000976s | byte equality observed |
| optional_test_swap.test | 10 | 0.000998s | 0.000967s | 0.001017s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000997s | 0.000968s | 0.000971s | byte equality observed |
| optional_test_tie.test | 10 | 0.000999s | 0.000989s | 0.000984s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001027s | 0.001021s | 0.001035s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000947s | 0.000947s | 0.000954s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000965s | 0.000982s | 0.000992s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000980s | 0.000970s | 0.000983s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
