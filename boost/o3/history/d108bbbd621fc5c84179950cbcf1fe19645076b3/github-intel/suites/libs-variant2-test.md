# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.125897 | 0.307338 | 0.344841 | 0.001401 | 0.000700 | 0.001407 |
| variant_size.test | RUN | 0.223253 | 0.729916 | 0.686393 | 0.001505 | 0.001653 | 0.001489 |
| variant_alternative.test | RUN | 0.298633 | 2.303304 | 1.161638 | 0.001470 | 0.001651 | 0.001302 |
| variant_holds_alternative.test | RUN | 0.213859 | 0.525283 | 0.663532 | 0.001505 | 0.001496 | 0.001322 |
| variant_holds_alternative_cx.test | COMPILE | 0.131850 | 0.303139 | 0.365419 | — | — | — |
| variant_get_by_index.test | RUN | 0.345574 | 2.517395 | 1.419154 | 0.001622 | 0.001565 | 0.001470 |
| variant_get_by_index_cx.test | COMPILE | 0.136888 | 0.310342 | 0.377322 | — | — | — |
| variant_get_by_type.test | RUN | 0.364894 | 2.720863 | 1.548636 | 0.001581 | 0.001536 | 0.001329 |
| variant_get_by_type_cx.test | COMPILE | 0.122000 | 0.284166 | 0.329147 | — | — | — |
| variant_default_construct.test | RUN | 0.325287 | 2.001765 | 1.214002 | 0.001337 | 0.001357 | 0.001271 |
| variant_default_construct_cx.test | COMPILE | 0.136140 | 0.288586 | 0.375467 | — | — | — |
| variant_copy_construct.test | RUN | 0.512303 | 3.338172 | 2.269423 | 0.001484 | 0.001512 | 0.001425 |
| variant_copy_construct_cx.test | COMPILE | 0.150833 | 0.345295 | 0.418574 | — | — | — |
| variant_move_construct.test | RUN | 0.473577 | 2.855240 | 2.030460 | 0.001715 | 0.001594 | 0.001548 |
| variant_move_construct_cx.test | COMPILE | 0.121119 | 0.284655 | 0.325011 | — | — | — |
| variant_value_construct.test | RUN | 0.260775 | 0.725670 | 0.845496 | 0.001578 | 0.001512 | 0.001382 |
| variant_value_construct_cx.test | COMPILE | 0.139696 | 0.321945 | 0.387748 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.263562 | 0.724372 | 0.849952 | 0.001478 | 0.001430 | 0.001152 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.139633 | 0.323805 | 0.381778 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.264302 | 0.721456 | 0.849345 | 0.001558 | 0.001540 | 0.001420 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.136606 | 0.319020 | 0.384358 | — | — | — |
| variant_copy_assign.test | RUN | 0.345709 | 2.328941 | 1.371343 | 0.001520 | 0.001446 | 0.001312 |
| variant_copy_assign_cx.test | COMPILE | 0.124041 | 0.278937 | 0.327327 | — | — | — |
| variant_move_assign.test | RUN | 0.350970 | 2.327265 | 1.374269 | 0.001436 | 0.001595 | 0.001203 |
| variant_move_assign_cx.test | COMPILE | 0.126920 | 0.283837 | 0.318166 | — | — | — |
| variant_value_assign.test | RUN | 0.269664 | 0.808283 | 0.950469 | 0.001467 | 0.001725 | 0.001330 |
| variant_value_assign_cx.test | COMPILE | 0.128473 | 0.279302 | 0.328007 | — | — | — |
| variant_emplace_index.test | RUN | 0.299432 | 0.950213 | 1.003635 | 0.001508 | 0.001575 | 0.001404 |
| variant_emplace_index_cx.test | COMPILE | 0.121113 | 0.276740 | 0.312807 | — | — | — |
| variant_emplace_type.test | RUN | 0.274644 | 0.816748 | 0.922977 | 0.001674 | 0.001563 | 0.001377 |
| variant_emplace_type_cx.test | COMPILE | 0.123193 | 0.280638 | 0.318913 | — | — | — |
| variant_swap.test | RUN | 0.284598 | 1.024726 | 0.985838 | 0.001676 | 0.001507 | 0.001426 |
| variant_eq_ne.test | RUN | 0.219340 | 0.620523 | 0.699210 | 0.001664 | 0.001447 | 0.001319 |
| variant_eq_ne_cx.test | COMPILE | 0.122399 | 0.281364 | 0.324245 | — | — | — |
| variant_lt_gt.test | RUN | 0.256000 | 0.697076 | 0.735205 | 0.001442 | 0.001588 | 0.001394 |
| variant_lt_gt_cx.test | COMPILE | 0.128502 | 0.285657 | 0.300418 | — | — | — |
| variant_destroy.test | RUN | 0.242849 | 0.677863 | 0.758036 | 0.001520 | 0.001578 | 0.001363 |
| variant_visit.test | RUN | 1.433865 | 5.081085 | 12.984291 | 0.001453 | 0.001721 | 0.001384 |
| variant_convert_construct.test | RUN | 0.308513 | 0.911071 | 1.062928 | 0.001547 | 0.001619 | 0.001359 |
| variant_subset.test | RUN | 0.303969 | 0.966404 | 1.111141 | 0.001733 | 0.001612 | 0.001277 |
| variant_valueless.test | RUN | 0.229456 | 0.632621 | 0.758409 | 0.001700 | 0.001664 | 0.001486 |
| variant_copy_construct_throw.test | RUN | 0.189420 | 0.468389 | 0.514724 | 0.001652 | 0.001642 | 0.001365 |
| variant_move_construct_throw.test | RUN | 0.178055 | 0.468894 | 0.507658 | 0.001540 | 0.001546 | 0.001434 |
| variant_convert_construct_throw.test | RUN | 0.184826 | 0.499982 | 0.559466 | 0.001673 | 0.001614 | 0.001317 |
| variant_copy_assign_throw.test | RUN | 0.177210 | 0.430700 | 0.512911 | 0.001559 | 0.001556 | 0.001394 |
| variant_move_assign_throw.test | RUN | 0.175455 | 0.433023 | 0.518474 | 0.001519 | 0.001618 | 0.001387 |
| variant_get_by_index_nx.test | RUN | 0.433702 | 2.158958 | 1.378050 | 0.001439 | 0.001506 | 0.001482 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.135079 | 0.321506 | 0.367502 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.449917 | 2.410376 | 1.481781 | 0.001441 | 0.001580 | 0.001498 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.119168 | 0.280716 | 0.320098 | — | — | — |
| variant_subset_nx.test | RUN | 0.324552 | 0.899116 | 1.139218 | 0.001475 | 0.001522 | 0.001467 |
| variant_hash.test | RUN | 0.308918 | 1.064443 | 1.016786 | 0.001582 | 0.001594 | 0.001506 |
| variant_trivial.test | RUN | 1.711089 | 5.923368 | 7.269916 | 0.001617 | 0.001670 | 0.001506 |
| variant_special.test | RUN | 1.685527 | 6.364307 | 7.838805 | 0.001672 | 0.001720 | 0.001529 |
| variant_visit_derived.test | RUN | 0.210353 | 0.551739 | 0.783890 | 0.001531 | 0.001667 | 0.001370 |
| variant_many_types.test | RUN | 1.770543 | 8.021866 | 11.050899 | 0.001456 | 0.001481 | 0.001408 |
| variant_visit_r.test | RUN | 0.772893 | 2.537856 | 4.330781 | 0.001481 | 0.001463 | 0.001452 |
| variant_derived_construct.test | COMPILE | 0.124963 | 0.286786 | 0.332073 | — | — | — |
| variant_visit_by_index.test | RUN | 0.291160 | 0.740933 | 1.009027 | 0.001529 | 0.001582 | 0.001398 |
| variant_ostream_insert.test | RUN | 0.205262 | 0.593623 | 0.647250 | 0.001477 | 0.001629 | 0.001422 |
| is_output_streamable.test | RUN | 0.249376 | 1.249527 | 0.930989 | 0.001361 | 0.001528 | 0.001514 |
| variant_json_value_from.test | RUN | 0.393996 | 0.983443 | 1.222686 | 0.001645 | 0.001654 | 0.001520 |
| variant_json_value_to.test | RUN | 0.502570 | 1.348141 | 1.598874 | 0.001495 | 0.001622 | 0.001346 |
| variant_uses_double_storage.test | COMPILE | 0.134903 | 0.296270 | 0.405791 | — | — | — |
| variant_derived_construct2.test | RUN | 0.187966 | 0.483744 | 0.562157 | 0.001392 | 0.001651 | 0.001501 |
| variant_visit_cx.test | COMPILE | 0.125140 | 0.275183 | 0.322520 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.122017 | 0.279033 | 0.316632 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.124980 | 0.273428 | 0.319154 | — | — | — |
| variant_index_type_126.test | RUN | 1.055033 | 2.543950 | 4.721237 | 0.001496 | 0.001435 | 0.001430 |
| variant_index_type_127.test | RUN | 1.070501 | 2.581880 | 4.785547 | 0.001529 | 0.001653 | 0.001281 |
| variant_index_type_128.test | RUN | 1.096570 | 2.652064 | 4.814717 | 0.001589 | 0.001503 | 0.001389 |
| variant_index_type_129.test | RUN | 1.086998 | 2.616668 | 4.842209 | 0.001530 | 0.001531 | 0.001366 |
| variant_index_type_254.test | RUN | 3.807912 | 10.077376 | 14.881575 | 0.001575 | 0.001574 | 0.001356 |
| variant_index_type_255.test | RUN | 3.788692 | 10.019650 | 15.295825 | 0.001379 | 0.001550 | 0.001332 |
| variant_index_type_256.test | RUN | 3.865837 | 10.281086 | 15.238147 | 0.001649 | 0.001650 | 0.001310 |
| variant_index_type_257.test | RUN | 3.891609 | 10.364660 | 15.461429 | 0.001461 | 0.001326 | 0.001240 |
| variant_default_construct_cx_2.test | COMPILE | 0.117757 | 0.291437 | 0.297961 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.127423 | 0.280576 | 0.319491 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.124033 | 0.274943 | 0.323746 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.124629 | 0.278315 | 0.297723 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.123597 | 0.266666 | 0.320829 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.110183 | 0.273059 | 0.292544 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.106340 | 0.214207 | 0.322130 | — | — | — |
| variant_issue_55.test | RUN | 0.182510 | 0.521070 | 0.578523 | 0.001080 | 0.001259 | 0.001029 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.966×, 0.985× | 0.988× |
| clang | 0.994× | 0.976×, 1.013× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001133s | 0.001168s | 0.001080s | byte equality observed |
| quick.test | 10 | 0.001126s | 0.000507s | 0.001085s | byte equality observed |
| variant_alternative.test | 10 | 0.001126s | 0.001135s | 0.001127s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001136s | 0.001103s | 0.001081s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001134s | 0.001143s | 0.001157s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001144s | 0.001113s | 0.001117s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001152s | 0.001157s | 0.001154s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001149s | 0.001130s | 0.001123s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001161s | 0.001134s | 0.001148s | byte equality observed |
| variant_default_construct.test | 10 | 0.001132s | 0.001092s | 0.001130s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001111s | 0.001087s | 0.001129s | byte equality observed |
| variant_destroy.test | 10 | 0.001120s | 0.001051s | 0.001123s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001118s | 0.001105s | 0.001123s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001151s | 0.001104s | 0.001125s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001131s | 0.001105s | 0.001103s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001178s | 0.001181s | 0.001186s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001137s | 0.001114s | 0.001092s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001179s | 0.001208s | 0.001149s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001120s | 0.001126s | 0.001095s | byte equality observed |
| variant_hash.test | 10 | 0.001104s | 0.001127s | 0.001086s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001116s | 0.001097s | 0.001119s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001138s | 0.001139s | 0.001091s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001139s | 0.001114s | 0.001126s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001136s | 0.001115s | 0.001139s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001128s | 0.001100s | 0.001120s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001142s | 0.001113s | 0.001101s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001139s | 0.001118s | 0.001127s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001132s | 0.001125s | 0.001100s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001143s | 0.001105s | 0.001099s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001135s | 0.001111s | 0.001126s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001131s | 0.001097s | 0.001116s | byte equality observed |
| variant_issue_55.test | 10 | 0.001130s | 0.001142s | 0.001142s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001176s | 0.001139s | 0.001153s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001176s | 0.001160s | 0.001172s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001130s | 0.001123s | 0.001128s | byte equality observed |
| variant_many_types.test | 10 | 0.001181s | 0.001125s | 0.001125s | byte equality observed |
| variant_move_assign.test | 10 | 0.001125s | 0.001133s | 0.001132s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001142s | 0.001146s | 0.001138s | byte equality observed |
| variant_move_construct.test | 10 | 0.001128s | 0.001118s | 0.001102s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001158s | 0.001161s | 0.001131s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001145s | 0.001118s | 0.001150s | byte equality observed |
| variant_size.test | 10 | 0.001118s | 0.001110s | 0.001109s | byte equality observed |
| variant_special.test | 10 | 0.001187s | 0.001175s | 0.001141s | byte equality observed |
| variant_subset.test | 10 | 0.001165s | 0.001144s | 0.001130s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001126s | 0.001095s | 0.001129s | byte equality observed |
| variant_swap.test | 10 | 0.001119s | 0.001127s | 0.001146s | byte equality observed |
| variant_trivial.test | 10 | 0.001168s | 0.001205s | 0.001131s | byte equality observed |
| variant_value_assign.test | 10 | 0.001131s | 0.001106s | 0.001135s | byte equality observed |
| variant_value_construct.test | 10 | 0.001118s | 0.001122s | 0.001139s | byte equality observed |
| variant_valueless.test | 10 | 0.001169s | 0.001189s | 0.001158s | byte equality observed |
| variant_visit.test | 10 | 0.001143s | 0.001122s | 0.001135s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001122s | 0.001111s | 0.001112s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001112s | 0.001132s | 0.001122s | byte equality observed |
| variant_visit_r.test | 10 | 0.001159s | 0.001136s | 0.001137s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
