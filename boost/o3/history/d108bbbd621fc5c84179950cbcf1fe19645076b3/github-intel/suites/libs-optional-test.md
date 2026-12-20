# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.293887 | 1.717820 | 0.990242 | 0.001593 | 0.001617 | 0.001640 |
| optional_test_assign.test | RUN | 0.142441 | 0.356769 | 0.448009 | 0.001102 | 0.001399 | 0.001503 |
| optional_test_swap.test | RUN | 0.157918 | 0.452088 | 0.492594 | 0.001743 | 0.001384 | 0.001378 |
| optional_test_constexpr.test | COMPILE | 0.103727 | 0.248120 | 0.283102 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.161438 | 0.589881 | 0.456335 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.102722 | 0.234171 | 0.268104 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.159646 | 0.472690 | 0.529321 | 0.001253 | 0.001468 | 0.001465 |
| optional_test_constructors.test | RUN | 0.327752 | 1.729896 | 1.418743 | 0.001349 | 0.001399 | 0.001358 |
| optional_test_convert_from_T.test | RUN | 0.148442 | 0.377505 | 0.483186 | 0.001684 | 0.001374 | 0.001485 |
| optional_test_convert_assign.test | RUN | 0.142352 | 0.371658 | 0.435350 | 0.001521 | 0.001596 | 0.001424 |
| optional_test_empty_braces.test | RUN | 0.159089 | 0.363310 | 0.433271 | 0.001401 | 0.001545 | 0.001529 |
| optional_test_make_optional.test | RUN | 0.216361 | 0.559921 | 0.715448 | 0.001536 | 0.001379 | 0.001485 |
| optional_test_flat_map.test | RUN | 0.229790 | 0.650890 | 0.799063 | 0.001362 | 0.001531 | 0.001577 |
| optional_test_hash.test | RUN | 0.183104 | 0.524521 | 0.591578 | 0.001564 | 0.001470 | 0.001400 |
| optional_test_map.test | RUN | 0.231766 | 0.631766 | 0.834055 | 0.001468 | 0.001407 | 0.001295 |
| optional_test_tie.test | RUN | 0.160651 | 0.409545 | 0.493262 | 0.001411 | 0.001427 | 0.001543 |
| optional_test_ranges_find.test | RUN | 0.144057 | 0.355565 | 0.430755 | 0.001434 | 0.001331 | 0.001459 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.196997 | 1.051952 | 0.628277 | 0.001338 | 0.001325 | 0.001472 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.152183 | 0.450583 | 0.483053 | 0.001440 | 0.001458 | 0.001486 |
| optional_test_ref_assign_const_int.test | RUN | 0.155364 | 0.458936 | 0.487641 | 0.001409 | 0.001549 | 0.001473 |
| optional_test_ref_converting_ctor.test | RUN | 0.179157 | 0.640865 | 0.543654 | 0.001271 | 0.001552 | 0.001344 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.146560 | 0.418791 | 0.490773 | 0.001371 | 0.001454 | 0.001426 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.141913 | 0.388814 | 0.450254 | 0.001498 | 0.001499 | 0.001469 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.144844 | 0.377456 | 0.460867 | 0.001450 | 0.001335 | 0.001469 |
| optional_test_ref_portable_minimum.test | RUN | 0.548555 | 2.103752 | 1.666710 | 0.001393 | 0.001584 | 0.001510 |
| optional_test_ref_move.test | RUN | 0.157613 | 0.400881 | 0.471234 | 0.001448 | 0.001625 | 0.001452 |
| optional_test_ref_to_val.test | RUN | 0.196266 | 0.828238 | 0.671491 | 0.001483 | 0.001369 | 0.001401 |
| optional_test_inplace_factory.test | RUN | 0.194443 | 0.743561 | 0.599826 | 0.001326 | 0.001528 | 0.001337 |
| optional_test_io.test | RUN | 0.179368 | 0.843695 | 0.627669 | 0.001326 | 0.001234 | 0.001466 |
| optional_test_move.test | RUN | 0.170705 | 0.557833 | 0.562717 | 0.001560 | 0.001416 | 0.001518 |
| optional_test_noexcept_move.test | RUN | 0.102280 | 0.242373 | 0.277457 | 0.000577 | 0.000550 | 0.001392 |
| optional_test_cmp_none.test | RUN | 0.146585 | 0.383542 | 0.458690 | 0.001411 | 0.001503 | 0.001538 |
| optional_test_value_access.test | RUN | 0.187262 | 0.680607 | 0.610613 | 0.001472 | 0.001381 | 0.001510 |
| optional_test_emplace.test | RUN | 0.177509 | 0.668143 | 0.612324 | 0.001199 | 0.001467 | 0.001440 |
| optional_test_minimum_requirements.test | RUN | 0.162013 | 0.519228 | 0.552986 | 0.001442 | 0.001434 | 0.001582 |
| optional_test_msvc_bug_workaround.test | RUN | 0.145729 | 0.368374 | 0.459092 | 0.001379 | 0.001395 | 0.001499 |
| optional_test_member_T.test | RUN | 0.145609 | 0.362138 | 0.437242 | 0.001409 | 0.001370 | 0.001485 |
| optional_test_tc_base.test | RUN | 0.141502 | 0.369692 | 0.447382 | 0.001496 | 0.001326 | 0.001456 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.105601 | 0.252945 | 0.296582 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.100058 | 0.245453 | 0.271861 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.092633 | 0.218737 | 0.251628 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.132151 | 0.309298 | 0.404759 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.094323 | 0.220604 | 0.256028 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.095562 | 0.221196 | 0.264496 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.100409 | 0.226463 | 0.262557 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.097713 | 0.219066 | 0.262381 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.095251 | 0.221160 | 0.252774 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.096832 | 0.219183 | 0.260206 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.094984 | 0.228378 | 0.254578 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.158418 | 0.359232 | 0.454252 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.156857 | 0.363699 | 0.450721 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.094160 | 0.226288 | 0.254588 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.095543 | 0.231199 | 0.261386 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.091496 | 0.220390 | 0.242251 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.092843 | 0.221921 | 0.263874 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.092203 | 0.223795 | 0.262218 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.097209 | 0.219281 | 0.255351 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.093525 | 0.222359 | 0.258491 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.091918 | 0.219917 | 0.261648 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.092858 | 0.225260 | 0.263212 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.089841 | 0.224523 | 0.256646 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.130128 | 0.298645 | 0.402087 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.103866 | 0.252894 | 0.334333 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.097642 | 0.227441 | 0.286899 | — | — | — |
| optional_test_static_properties.test | RUN | 0.226398 | 0.508220 | 0.677044 | 0.001464 | 0.001427 | 0.001448 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.099593 | 0.243659 | 0.272861 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.100729 | 0.245425 | 0.284708 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.099401 | 0.234264 | 0.257456 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.120141 | 0.302004 | 0.373727 | 0.001650 | 0.001436 | 0.001476 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.117727 | 0.306209 | 0.362420 | 0.001382 | 0.001508 | 0.001442 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.118620 | 0.299622 | 0.363556 | 0.001276 | 0.001448 | 0.001442 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.117220 | 0.308922 | 0.361092 | 0.001010 | 0.001490 | 0.001524 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.099577 | 0.193354 | 0.254514 | 0.001043 | 0.001081 | 0.001035 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.047317 | 0.169926 | 0.225846 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 0.986×, 1.029× | 1.002× |
| clang | 1.017× | 1.022×, 1.012× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001054s | 0.001002s | 0.001036s | byte equality observed |
| optional_test_assign.test | 10 | 0.000978s | 0.000968s | 0.000961s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000951s | 0.000961s | 0.001006s | byte equality observed |
| optional_test_constructors.test | 10 | 0.000983s | 0.000950s | 0.001001s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.000964s | 0.000930s | 0.000994s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.000977s | 0.000978s | 0.000984s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.000988s | 0.000960s | 0.001048s | byte equality observed |
| optional_test_emplace.test | 10 | 0.000997s | 0.000997s | 0.001004s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000976s | 0.000954s | 0.001002s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.000994s | 0.000969s | 0.001002s | byte equality observed |
| optional_test_hash.test | 10 | 0.000982s | 0.001013s | 0.000979s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000984s | 0.001019s | 0.001000s | byte equality observed |
| optional_test_io.test | 10 | 0.000992s | 0.001033s | 0.000995s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.000996s | 0.001007s | 0.001005s | byte equality observed |
| optional_test_map.test | 10 | 0.000955s | 0.001003s | 0.001005s | byte equality observed |
| optional_test_member_T.test | 10 | 0.000968s | 0.001014s | 0.000984s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.000981s | 0.001002s | 0.001038s | byte equality observed |
| optional_test_move.test | 10 | 0.000961s | 0.000995s | 0.000951s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000957s | 0.000999s | 0.001020s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000453s | 0.000437s | 0.000931s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.000960s | 0.000974s | 0.000963s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.000970s | 0.000946s | 0.000985s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.000950s | 0.001005s | 0.000969s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001026s | 0.001004s | 0.000981s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.000977s | 0.001010s | 0.000983s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.000960s | 0.001004s | 0.000974s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.000958s | 0.000969s | 0.000991s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.000950s | 0.000966s | 0.001010s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.000987s | 0.000946s | 0.001029s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001034s | 0.000996s | 0.001037s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.000957s | 0.000953s | 0.000972s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.000949s | 0.000953s | 0.000984s | byte equality observed |
| optional_test_swap.test | 10 | 0.000981s | 0.000973s | 0.000983s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.000979s | 0.000984s | 0.000958s | byte equality observed |
| optional_test_tie.test | 10 | 0.000970s | 0.000989s | 0.000994s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001048s | 0.001015s | 0.000997s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.000957s | 0.000969s | 0.000976s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000977s | 0.000971s | 0.000970s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.000999s | 0.000951s | 0.000995s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
