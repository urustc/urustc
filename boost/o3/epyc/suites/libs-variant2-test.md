# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.096234 | 0.186898 | 0.256285 | 0.001524 | 0.000717 | 0.001602 |
| variant_size.test | RUN | 0.164576 | 0.450514 | 0.468614 | 0.001787 | 0.001600 | 0.001630 |
| variant_alternative.test | RUN | 0.203555 | 1.494959 | 0.838570 | 0.001766 | 0.001706 | 0.001327 |
| variant_holds_alternative.test | RUN | 0.162501 | 0.358978 | 0.501211 | 0.001805 | 0.001570 | 0.001548 |
| variant_holds_alternative_cx.test | COMPILE | 0.103430 | 0.202287 | 0.270052 | — | — | — |
| variant_get_by_index.test | RUN | 0.245222 | 1.688694 | 1.032464 | 0.001612 | 0.001752 | 0.001698 |
| variant_get_by_index_cx.test | COMPILE | 0.103192 | 0.201235 | 0.276711 | — | — | — |
| variant_get_by_type.test | RUN | 0.244932 | 1.807300 | 1.091447 | 0.001868 | 0.001529 | 0.001497 |
| variant_get_by_type_cx.test | COMPILE | 0.091874 | 0.191395 | 0.242965 | — | — | — |
| variant_default_construct.test | RUN | 0.234824 | 1.291631 | 0.878124 | 0.001764 | 0.001799 | 0.001403 |
| variant_default_construct_cx.test | COMPILE | 0.103373 | 0.199507 | 0.274739 | — | — | — |
| variant_copy_construct.test | RUN | 0.356613 | 2.265554 | 1.644709 | 0.001432 | 0.001499 | 0.001635 |
| variant_copy_construct_cx.test | COMPILE | 0.111398 | 0.266119 | 0.315136 | — | — | — |
| variant_move_construct.test | RUN | 0.330960 | 1.988360 | 1.445454 | 0.001304 | 0.001447 | 0.001664 |
| variant_move_construct_cx.test | COMPILE | 0.094500 | 0.201364 | 0.226480 | — | — | — |
| variant_value_construct.test | RUN | 0.186511 | 0.498382 | 0.598087 | 0.001437 | 0.001585 | 0.001737 |
| variant_value_construct_cx.test | COMPILE | 0.103143 | 0.220750 | 0.299935 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.178986 | 0.492497 | 0.609009 | 0.001782 | 0.001590 | 0.001300 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.098542 | 0.211788 | 0.282116 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.185089 | 0.492407 | 0.609195 | 0.001576 | 0.001565 | 0.001700 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.103044 | 0.214928 | 0.292114 | — | — | — |
| variant_copy_assign.test | RUN | 0.246764 | 1.500009 | 0.967698 | 0.001648 | 0.001611 | 0.001409 |
| variant_copy_assign_cx.test | COMPILE | 0.091300 | 0.195082 | 0.220253 | — | — | — |
| variant_move_assign.test | RUN | 0.243542 | 1.514883 | 0.998717 | 0.001431 | 0.001714 | 0.001335 |
| variant_move_assign_cx.test | COMPILE | 0.086919 | 0.190942 | 0.236194 | — | — | — |
| variant_value_assign.test | RUN | 0.185234 | 0.519748 | 0.686329 | 0.001490 | 0.001755 | 0.001352 |
| variant_value_assign_cx.test | COMPILE | 0.089180 | 0.187328 | 0.244842 | — | — | — |
| variant_emplace_index.test | RUN | 0.206680 | 0.606158 | 0.725924 | 0.001647 | 0.001538 | 0.001576 |
| variant_emplace_index_cx.test | COMPILE | 0.089347 | 0.188334 | 0.244854 | — | — | — |
| variant_emplace_type.test | RUN | 0.197662 | 0.518881 | 0.651505 | 0.001738 | 0.001566 | 0.001608 |
| variant_emplace_type_cx.test | COMPILE | 0.090224 | 0.191888 | 0.235784 | — | — | — |
| variant_swap.test | RUN | 0.201681 | 0.635082 | 0.680920 | 0.001552 | 0.001506 | 0.001625 |
| variant_eq_ne.test | RUN | 0.161472 | 0.384280 | 0.497548 | 0.001485 | 0.001518 | 0.001369 |
| variant_eq_ne_cx.test | COMPILE | 0.095097 | 0.190242 | 0.220827 | — | — | — |
| variant_lt_gt.test | RUN | 0.180563 | 0.447715 | 0.508849 | 0.001562 | 0.001649 | 0.001656 |
| variant_lt_gt_cx.test | COMPILE | 0.092222 | 0.178564 | 0.225390 | — | — | — |
| variant_destroy.test | RUN | 0.169154 | 0.447011 | 0.549302 | 0.001613 | 0.001698 | 0.001636 |
| variant_visit.test | RUN | 0.949293 | 3.479929 | 9.318972 | 0.001654 | 0.001419 | 0.001681 |
| variant_convert_construct.test | RUN | 0.220652 | 0.574172 | 0.736650 | 0.001790 | 0.001623 | 0.001579 |
| variant_subset.test | RUN | 0.222662 | 0.618010 | 0.785022 | 0.001613 | 0.004002 | 0.001349 |
| variant_valueless.test | RUN | 0.166168 | 0.439494 | 0.515338 | 0.001560 | 0.001811 | 0.001719 |
| variant_copy_construct_throw.test | RUN | 0.136133 | 0.355094 | 0.364493 | 0.001768 | 0.001547 | 0.001582 |
| variant_move_construct_throw.test | RUN | 0.132489 | 0.314846 | 0.377860 | 0.001484 | 0.001675 | 0.001577 |
| variant_convert_construct_throw.test | RUN | 0.136571 | 0.332963 | 0.381102 | 0.001537 | 0.001746 | 0.001348 |
| variant_copy_assign_throw.test | RUN | 0.132048 | 0.290261 | 0.361452 | 0.001629 | 0.001729 | 0.001430 |
| variant_move_assign_throw.test | RUN | 0.127847 | 0.291715 | 0.386595 | 0.001812 | 0.001528 | 0.001662 |
| variant_get_by_index_nx.test | RUN | 0.270965 | 1.389324 | 0.988554 | 0.001693 | 0.001624 | 0.001647 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.107629 | 0.203381 | 0.278078 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.291308 | 1.555460 | 1.115259 | 0.001714 | 0.001612 | 0.001647 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.092060 | 0.187660 | 0.237935 | — | — | — |
| variant_subset_nx.test | RUN | 0.236905 | 0.630046 | 0.857945 | 0.001750 | 0.001676 | 0.001732 |
| variant_hash.test | RUN | 0.230398 | 0.715751 | 0.776159 | 0.001836 | 0.001689 | 0.001668 |
| variant_trivial.test | RUN | 1.317904 | 3.949615 | 5.648368 | 0.001797 | 0.001562 | 0.001592 |
| variant_special.test | RUN | 1.301766 | 4.085951 | 5.906719 | 0.001966 | 0.001753 | 0.001790 |
| variant_visit_derived.test | RUN | 0.166792 | 0.361161 | 0.579042 | 0.002199 | 0.001928 | 0.001486 |
| variant_many_types.test | RUN | 1.232139 | 5.551154 | 8.116667 | 0.001754 | 0.001675 | 0.001328 |
| variant_visit_r.test | RUN | 0.512033 | 1.678152 | 3.055600 | 0.001906 | 0.001540 | 0.001634 |
| variant_derived_construct.test | COMPILE | 0.094398 | 0.182740 | 0.238618 | — | — | — |
| variant_visit_by_index.test | RUN | 0.211618 | 0.446160 | 0.731826 | 0.001652 | 0.001515 | 0.001691 |
| variant_ostream_insert.test | RUN | 0.147097 | 0.367540 | 0.493528 | 0.001548 | 0.001623 | 0.001676 |
| is_output_streamable.test | RUN | 0.193458 | 0.782061 | 0.653035 | 0.001514 | 0.001618 | 0.001666 |
| variant_json_value_from.test | RUN | 0.303125 | 0.682203 | 0.835341 | 0.001780 | 0.001793 | 0.001680 |
| variant_json_value_to.test | RUN | 0.369648 | 0.897032 | 1.145533 | 0.001916 | 0.001575 | 0.001436 |
| variant_uses_double_storage.test | COMPILE | 0.105330 | 0.199980 | 0.304376 | — | — | — |
| variant_derived_construct2.test | RUN | 0.146322 | 0.336084 | 0.417507 | 0.001485 | 0.001586 | 0.001649 |
| variant_visit_cx.test | COMPILE | 0.093879 | 0.192199 | 0.240196 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.091802 | 0.189656 | 0.224490 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.089460 | 0.183055 | 0.221195 | — | — | — |
| variant_index_type_126.test | RUN | 0.847770 | 1.786740 | 3.489092 | 0.001542 | 0.001727 | 0.001840 |
| variant_index_type_127.test | RUN | 0.850113 | 1.809974 | 3.558244 | 0.001637 | 0.001629 | 0.001346 |
| variant_index_type_128.test | RUN | 0.859916 | 1.854433 | 3.611687 | 0.001230 | 0.001590 | 0.001758 |
| variant_index_type_129.test | RUN | 0.864702 | 1.830151 | 3.569236 | 0.001744 | 0.001713 | 0.001606 |
| variant_index_type_254.test | RUN | 3.012695 | 6.879795 | 11.437653 | 0.001696 | 0.001622 | 0.001745 |
| variant_index_type_255.test | RUN | 3.028107 | 6.950942 | 11.550344 | 0.001411 | 0.001385 | 0.001759 |
| variant_index_type_256.test | RUN | 3.042179 | 7.008920 | 11.780449 | 0.001333 | 0.001343 | 0.001332 |
| variant_index_type_257.test | RUN | 3.095138 | 7.084368 | 11.825447 | 0.001368 | 0.001724 | 0.001157 |
| variant_default_construct_cx_2.test | COMPILE | 0.091890 | 0.182673 | 0.243718 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.092326 | 0.184612 | 0.278226 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.092691 | 0.187004 | 0.271369 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.091980 | 0.189325 | 0.250493 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.092706 | 0.185537 | 0.249835 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.091645 | 0.186968 | 0.246225 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.084221 | 0.178948 | 0.240326 | — | — | — |
| variant_issue_55.test | RUN | 0.139333 | 0.310958 | 0.385590 | 0.001316 | 0.001180 | 0.001337 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.972×† | 0.916×, 1.027× | 0.935× |
| clang | 0.992×† | 1.020×, 0.963× | 1.046× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001006s | 0.001081s | 0.000915s | byte equality observed |
| quick.test | 10 | 0.000975s | 0.000496s | 0.000894s | byte equality observed |
| variant_alternative.test | 10 | 0.000987s | 0.001075s | 0.000910s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001008s | 0.001066s | 0.000916s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001011s | 0.001086s | 0.000933s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000987s | 0.001053s | 0.000947s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001033s | 0.001081s | 0.000945s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001010s | 0.001095s | 0.000925s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001027s | 0.001065s | 0.000933s | byte equality observed |
| variant_default_construct.test | 10 | 0.000999s | 0.001036s | 0.000947s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001004s | 0.001028s | 0.000929s | byte equality observed |
| variant_destroy.test | 10 | 0.001007s | 0.001052s | 0.000969s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001022s | 0.001051s | 0.000945s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000996s | 0.001059s | 0.000964s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001003s | 0.001048s | 0.000959s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001060s | 0.001133s | 0.000978s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000996s | 0.001066s | 0.000965s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001046s | 0.001104s | 0.000980s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000982s | 0.001033s | 0.000965s | byte equality observed |
| variant_hash.test | 10 | 0.001017s | 0.001024s | 0.000945s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001008s | 0.001035s | 0.000943s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000987s | 0.001049s | 0.000961s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001023s | 0.001053s | 0.000949s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001001s | 0.001036s | 0.000984s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000982s | 0.001016s | 0.000955s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000994s | 0.001016s | 0.000969s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001012s | 0.001030s | 0.000949s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001007s | 0.001020s | 0.000944s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001000s | 0.001016s | 0.000964s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001003s | 0.001020s | 0.000986s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001005s | 0.001023s | 0.000959s | byte equality observed |
| variant_issue_55.test | 10 | 0.001001s | 0.001050s | 0.000985s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001031s | 0.001079s | 0.000987s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001023s | 0.001087s | 0.001013s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001009s | 0.001032s | 0.000981s | byte equality observed |
| variant_many_types.test | 10 | 0.001037s | 0.001060s | 0.000992s | byte equality observed |
| variant_move_assign.test | 10 | 0.001007s | 0.001039s | 0.000970s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001031s | 0.001037s | 0.001000s | byte equality observed |
| variant_move_construct.test | 10 | 0.000992s | 0.001059s | 0.000969s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001022s | 0.001051s | 0.000998s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001012s | 0.001076s | 0.000984s | byte equality observed |
| variant_size.test | 10 | 0.000993s | 0.001061s | 0.000961s | byte equality observed |
| variant_special.test | 10 | 0.001093s | 0.001152s | 0.001028s | byte equality observed |
| variant_subset.test | 10 | 0.001027s | 0.001058s | 0.000994s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001020s | 0.001066s | 0.000969s | byte equality observed |
| variant_swap.test | 10 | 0.001038s | 0.001042s | 0.000979s | byte equality observed |
| variant_trivial.test | 10 | 0.001043s | 0.001137s | 0.001027s | byte equality observed |
| variant_value_assign.test | 10 | 0.001015s | 0.001052s | 0.000979s | byte equality observed |
| variant_value_construct.test | 10 | 0.001016s | 0.001040s | 0.000962s | byte equality observed |
| variant_valueless.test | 10 | 0.001038s | 0.001080s | 0.000995s | byte equality observed |
| variant_visit.test | 10 | 0.001035s | 0.001066s | 0.000987s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001018s | 0.001006s | 0.000979s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001003s | 0.001031s | 0.000964s | byte equality observed |
| variant_visit_r.test | 10 | 0.001028s | 0.001058s | 0.001010s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
