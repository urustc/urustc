# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.087055 | 0.204824 | 0.243945 | 0.001852 | 0.000730 | 0.001534 |
| variant_size.test | RUN | 0.153227 | 0.484891 | 0.476770 | 0.001635 | 0.001688 | 0.001546 |
| variant_alternative.test | RUN | 0.200478 | 1.560726 | 0.818851 | 0.001536 | 0.001715 | 0.001424 |
| variant_holds_alternative.test | RUN | 0.142795 | 0.358547 | 0.477548 | 0.001360 | 0.001713 | 0.001579 |
| variant_holds_alternative_cx.test | COMPILE | 0.092619 | 0.219442 | 0.263058 | — | — | — |
| variant_get_by_index.test | RUN | 0.212025 | 1.694169 | 0.996437 | 0.001516 | 0.001577 | 0.001546 |
| variant_get_by_index_cx.test | COMPILE | 0.093952 | 0.217339 | 0.275468 | — | — | — |
| variant_get_by_type.test | RUN | 0.223539 | 1.793529 | 1.083861 | 0.001639 | 0.001599 | 0.001465 |
| variant_get_by_type_cx.test | COMPILE | 0.089336 | 0.192784 | 0.235255 | — | — | — |
| variant_default_construct.test | RUN | 0.212846 | 1.316766 | 0.858702 | 0.001411 | 0.001481 | 0.001538 |
| variant_default_construct_cx.test | COMPILE | 0.094481 | 0.198652 | 0.269812 | — | — | — |
| variant_copy_construct.test | RUN | 0.322013 | 2.201929 | 1.602321 | 0.001504 | 0.001653 | 0.001543 |
| variant_copy_construct_cx.test | COMPILE | 0.105694 | 0.239519 | 0.334239 | — | — | — |
| variant_move_construct.test | RUN | 0.305761 | 1.903975 | 1.461155 | 0.001231 | 0.001515 | 0.001519 |
| variant_move_construct_cx.test | COMPILE | 0.090364 | 0.194389 | 0.235037 | — | — | — |
| variant_value_construct.test | RUN | 0.171102 | 0.488057 | 0.603445 | 0.001370 | 0.001596 | 0.001580 |
| variant_value_construct_cx.test | COMPILE | 0.098643 | 0.226049 | 0.290363 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.170395 | 0.500768 | 0.612311 | 0.001407 | 0.001408 | 0.001426 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.093905 | 0.216463 | 0.273789 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.174783 | 0.493571 | 0.595149 | 0.001370 | 0.001655 | 0.001526 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.094840 | 0.217515 | 0.276131 | — | — | — |
| variant_copy_assign.test | RUN | 0.231964 | 1.512048 | 0.957047 | 0.001506 | 0.001640 | 0.001367 |
| variant_copy_assign_cx.test | COMPILE | 0.085317 | 0.189284 | 0.229428 | — | — | — |
| variant_move_assign.test | RUN | 0.227724 | 1.506793 | 0.938090 | 0.001402 | 0.001586 | 0.001449 |
| variant_move_assign_cx.test | COMPILE | 0.090905 | 0.186541 | 0.228240 | — | — | — |
| variant_value_assign.test | RUN | 0.171720 | 0.537138 | 0.658040 | 0.001412 | 0.001534 | 0.001313 |
| variant_value_assign_cx.test | COMPILE | 0.090577 | 0.190759 | 0.237104 | — | — | — |
| variant_emplace_index.test | RUN | 0.200067 | 0.637587 | 0.719969 | 0.001369 | 0.001398 | 0.001529 |
| variant_emplace_index_cx.test | COMPILE | 0.087450 | 0.184857 | 0.217228 | — | — | — |
| variant_emplace_type.test | RUN | 0.178652 | 0.527207 | 0.633859 | 0.001331 | 0.001664 | 0.001556 |
| variant_emplace_type_cx.test | COMPILE | 0.086544 | 0.185851 | 0.218631 | — | — | — |
| variant_swap.test | RUN | 0.181552 | 0.456726 | 0.697698 | 0.001444 | 0.001326 | 0.001246 |
| variant_eq_ne.test | RUN | 0.149078 | 0.430072 | 0.512920 | 0.001325 | 0.001733 | 0.001280 |
| variant_eq_ne_cx.test | COMPILE | 0.086533 | 0.194323 | 0.224043 | — | — | — |
| variant_lt_gt.test | RUN | 0.157365 | 0.497559 | 0.528121 | 0.001450 | 0.001676 | 0.001480 |
| variant_lt_gt_cx.test | COMPILE | 0.087696 | 0.195568 | 0.226181 | — | — | — |
| variant_destroy.test | RUN | 0.160184 | 0.467051 | 0.527118 | 0.001600 | 0.001678 | 0.001486 |
| variant_visit.test | RUN | 0.924937 | 3.556098 | 9.150064 | 0.001455 | 0.001675 | 0.001504 |
| variant_convert_construct.test | RUN | 0.195950 | 0.629122 | 0.739390 | 0.001639 | 0.001767 | 0.001559 |
| variant_subset.test | RUN | 0.221016 | 0.666959 | 0.786105 | 0.001588 | 0.001529 | 0.001370 |
| variant_valueless.test | RUN | 0.160648 | 0.439279 | 0.541420 | 0.001337 | 0.001341 | 0.001295 |
| variant_copy_construct_throw.test | RUN | 0.124593 | 0.308950 | 0.378933 | 0.001605 | 0.001801 | 0.001553 |
| variant_move_construct_throw.test | RUN | 0.128693 | 0.312298 | 0.368582 | 0.001634 | 0.001738 | 0.001565 |
| variant_convert_construct_throw.test | RUN | 0.131032 | 0.342173 | 0.402939 | 0.001504 | 0.001509 | 0.001513 |
| variant_copy_assign_throw.test | RUN | 0.117713 | 0.296023 | 0.404126 | 0.001666 | 0.001745 | 0.001515 |
| variant_move_assign_throw.test | RUN | 0.125182 | 0.318967 | 0.367038 | 0.001454 | 0.001611 | 0.001520 |
| variant_get_by_index_nx.test | RUN | 0.260823 | 1.443803 | 0.964730 | 0.001430 | 0.001561 | 0.001436 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.094734 | 0.204699 | 0.278247 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.270846 | 1.593082 | 1.018466 | 0.001481 | 0.001785 | 0.001489 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.087469 | 0.195044 | 0.226500 | — | — | — |
| variant_subset_nx.test | RUN | 0.219486 | 0.639730 | 0.814759 | 0.001660 | 0.001486 | 0.001484 |
| variant_hash.test | RUN | 0.213004 | 0.743634 | 0.735299 | 0.001619 | 0.001674 | 0.001505 |
| variant_trivial.test | RUN | 1.136579 | 4.015407 | 5.419421 | 0.001654 | 0.001620 | 0.001567 |
| variant_special.test | RUN | 1.146597 | 4.111883 | 5.558163 | 0.001974 | 0.001858 | 0.001644 |
| variant_visit_derived.test | RUN | 0.144273 | 0.373815 | 0.546791 | 0.001765 | 0.001648 | 0.001514 |
| variant_many_types.test | RUN | 1.106262 | 5.642913 | 7.910528 | 0.001566 | 0.001598 | 0.001413 |
| variant_visit_r.test | RUN | 0.485527 | 1.701553 | 2.952753 | 0.001490 | 0.001507 | 0.001580 |
| variant_derived_construct.test | COMPILE | 0.087870 | 0.181619 | 0.239182 | — | — | — |
| variant_visit_by_index.test | RUN | 0.201690 | 0.446555 | 0.712241 | 0.001270 | 0.001563 | 0.001451 |
| variant_ostream_insert.test | RUN | 0.145098 | 0.391119 | 0.483716 | 0.001042 | 0.001656 | 0.001347 |
| is_output_streamable.test | RUN | 0.172737 | 0.813351 | 0.682989 | 0.001438 | 0.001425 | 0.001606 |
| variant_json_value_from.test | RUN | 0.265739 | 0.681197 | 0.847483 | 0.001379 | 0.001545 | 0.001612 |
| variant_json_value_to.test | RUN | 0.321027 | 0.975901 | 1.118357 | 0.001603 | 0.001700 | 0.001189 |
| variant_uses_double_storage.test | COMPILE | 0.089706 | 0.193572 | 0.267665 | — | — | — |
| variant_derived_construct2.test | RUN | 0.124489 | 0.321217 | 0.402071 | 0.001210 | 0.003277 | 0.001484 |
| variant_visit_cx.test | COMPILE | 0.085087 | 0.189879 | 0.230764 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.084973 | 0.219160 | 0.228345 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.085171 | 0.190550 | 0.227039 | — | — | — |
| variant_index_type_126.test | RUN | 0.780227 | 1.841341 | 3.296522 | 0.001418 | 0.001420 | 0.001614 |
| variant_index_type_127.test | RUN | 0.781802 | 1.874718 | 3.380041 | 0.001318 | 0.001474 | 0.001181 |
| variant_index_type_128.test | RUN | 0.794358 | 1.870441 | 3.421885 | 0.001307 | 0.001725 | 0.001214 |
| variant_index_type_129.test | RUN | 0.794264 | 1.868106 | 3.380030 | 0.001520 | 0.001660 | 0.001485 |
| variant_index_type_254.test | RUN | 2.743377 | 6.820082 | 10.823519 | 0.001562 | 0.001614 | 0.001502 |
| variant_index_type_255.test | RUN | 2.859830 | 7.031709 | 10.858869 | 0.001319 | 0.001588 | 0.001572 |
| variant_index_type_256.test | RUN | 2.865604 | 7.183936 | 11.008956 | 0.001334 | 0.001300 | 0.001384 |
| variant_index_type_257.test | RUN | 2.806761 | 6.987122 | 11.114206 | 0.001293 | 0.001643 | 0.001467 |
| variant_default_construct_cx_2.test | COMPILE | 0.091642 | 0.185629 | 0.226749 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.082668 | 0.185457 | 0.224177 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.082700 | 0.153426 | 0.214143 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.082881 | 0.186056 | 0.211941 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.083323 | 0.184697 | 0.217103 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.068973 | 0.182309 | 0.221930 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.070889 | 0.167899 | 0.207360 | — | — | — |
| variant_issue_55.test | RUN | 0.123139 | 0.328561 | 0.339396 | 0.001049 | 0.001226 | 0.001048 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992×† | 0.966×, 1.018× | 0.985× |
| clang | 0.994× | 0.972×, 1.017× | 1.040× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000971s | 0.000915s | 0.000964s | byte equality observed |
| quick.test | 10 | 0.000946s | 0.000433s | 0.000955s | byte equality observed |
| variant_alternative.test | 10 | 0.000972s | 0.000907s | 0.000963s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000979s | 0.000930s | 0.000967s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000988s | 0.000948s | 0.000988s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000976s | 0.000929s | 0.000991s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000977s | 0.000958s | 0.000989s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000959s | 0.000972s | 0.000969s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000994s | 0.000976s | 0.000993s | byte equality observed |
| variant_default_construct.test | 10 | 0.000988s | 0.000968s | 0.000978s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000972s | 0.000983s | 0.000981s | byte equality observed |
| variant_destroy.test | 10 | 0.000973s | 0.000980s | 0.000955s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000969s | 0.000997s | 0.000961s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000965s | 0.000969s | 0.000954s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000970s | 0.000974s | 0.000942s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001012s | 0.001056s | 0.001017s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000958s | 0.000991s | 0.000943s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001004s | 0.001015s | 0.000991s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000963s | 0.000990s | 0.000970s | byte equality observed |
| variant_hash.test | 10 | 0.000969s | 0.000978s | 0.000962s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000968s | 0.000973s | 0.000969s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000987s | 0.000998s | 0.000980s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000967s | 0.000989s | 0.000974s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000966s | 0.000974s | 0.000957s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000961s | 0.000979s | 0.000956s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000972s | 0.000971s | 0.000950s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000963s | 0.000983s | 0.000974s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000975s | 0.000954s | 0.000957s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000959s | 0.000956s | 0.000954s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000968s | 0.000985s | 0.000961s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000974s | 0.000993s | 0.000971s | byte equality observed |
| variant_issue_55.test | 10 | 0.000974s | 0.000988s | 0.000991s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001013s | 0.001029s | 0.001004s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001016s | 0.001006s | 0.001014s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000973s | 0.000976s | 0.000981s | byte equality observed |
| variant_many_types.test | 10 | 0.000996s | 0.001014s | 0.001003s | byte equality observed |
| variant_move_assign.test | 10 | 0.000978s | 0.001003s | 0.000992s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000998s | 0.001007s | 0.000998s | byte equality observed |
| variant_move_construct.test | 10 | 0.000982s | 0.000986s | 0.000995s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001000s | 0.001001s | 0.000995s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000979s | 0.000987s | 0.000979s | byte equality observed |
| variant_size.test | 10 | 0.000955s | 0.000995s | 0.001005s | byte equality observed |
| variant_special.test | 10 | 0.001047s | 0.001052s | 0.001046s | byte equality observed |
| variant_subset.test | 10 | 0.000992s | 0.001014s | 0.001021s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000983s | 0.000985s | 0.000991s | byte equality observed |
| variant_swap.test | 10 | 0.000973s | 0.000994s | 0.000977s | byte equality observed |
| variant_trivial.test | 10 | 0.001010s | 0.001030s | 0.001010s | byte equality observed |
| variant_value_assign.test | 10 | 0.000960s | 0.000980s | 0.001008s | byte equality observed |
| variant_value_construct.test | 10 | 0.000975s | 0.001002s | 0.000975s | byte equality observed |
| variant_valueless.test | 10 | 0.000999s | 0.000991s | 0.001020s | byte equality observed |
| variant_visit.test | 10 | 0.000972s | 0.000992s | 0.000984s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000952s | 0.000987s | 0.000979s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000945s | 0.000971s | 0.000970s | byte equality observed |
| variant_visit_r.test | 10 | 0.000967s | 0.000974s | 0.001012s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
