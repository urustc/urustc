# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.095905 | 0.179609 | 0.260522 | 0.001549 | 0.000761 | 0.001650 |
| variant_size.test | RUN | 0.167316 | 0.472168 | 0.515260 | 0.001748 | 0.001808 | 0.001718 |
| variant_alternative.test | RUN | 0.207235 | 1.531870 | 0.860454 | 0.001730 | 0.001698 | 0.001396 |
| variant_holds_alternative.test | RUN | 0.162226 | 0.362277 | 0.497390 | 0.001629 | 0.001600 | 0.001640 |
| variant_holds_alternative_cx.test | COMPILE | 0.100763 | 0.239835 | 0.280900 | — | — | — |
| variant_get_by_index.test | RUN | 0.247722 | 1.636662 | 1.032871 | 0.001876 | 0.001692 | 0.001756 |
| variant_get_by_index_cx.test | COMPILE | 0.103813 | 0.208873 | 0.278913 | — | — | — |
| variant_get_by_type.test | RUN | 0.253983 | 1.734257 | 1.112418 | 0.001762 | 0.001625 | 0.001592 |
| variant_get_by_type_cx.test | COMPILE | 0.095874 | 0.195772 | 0.240884 | — | — | — |
| variant_default_construct.test | RUN | 0.246850 | 1.272586 | 0.953592 | 0.001581 | 0.001326 | 0.001565 |
| variant_default_construct_cx.test | COMPILE | 0.097095 | 0.204323 | 0.268069 | — | — | — |
| variant_copy_construct.test | RUN | 0.350132 | 2.247175 | 1.637664 | 0.001430 | 0.001614 | 0.001666 |
| variant_copy_construct_cx.test | COMPILE | 0.110563 | 0.233122 | 0.328703 | — | — | — |
| variant_move_construct.test | RUN | 0.319191 | 1.876117 | 1.474241 | 0.001418 | 0.001454 | 0.001626 |
| variant_move_construct_cx.test | COMPILE | 0.094355 | 0.189793 | 0.232502 | — | — | — |
| variant_value_construct.test | RUN | 0.190576 | 0.488515 | 0.613278 | 0.001510 | 0.001730 | 0.001675 |
| variant_value_construct_cx.test | COMPILE | 0.104296 | 0.223578 | 0.298566 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.183837 | 0.469925 | 0.625275 | 0.001574 | 0.001616 | 0.001558 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.099290 | 0.227303 | 0.294817 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.187027 | 0.456290 | 0.622576 | 0.001662 | 0.001284 | 0.001353 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.102666 | 0.216448 | 0.279523 | — | — | — |
| variant_copy_assign.test | RUN | 0.238104 | 1.494900 | 0.982725 | 0.001402 | 0.001309 | 0.001406 |
| variant_copy_assign_cx.test | COMPILE | 0.092011 | 0.181046 | 0.220154 | — | — | — |
| variant_move_assign.test | RUN | 0.237858 | 1.489786 | 0.971486 | 0.001479 | 0.001767 | 0.001521 |
| variant_move_assign_cx.test | COMPILE | 0.087935 | 0.186814 | 0.222439 | — | — | — |
| variant_value_assign.test | RUN | 0.195809 | 0.548611 | 0.648480 | 0.001372 | 0.001671 | 0.001400 |
| variant_value_assign_cx.test | COMPILE | 0.090163 | 0.190562 | 0.233479 | — | — | — |
| variant_emplace_index.test | RUN | 0.208668 | 0.608833 | 0.711338 | 0.001405 | 0.001328 | 0.001671 |
| variant_emplace_index_cx.test | COMPILE | 0.090617 | 0.179465 | 0.233111 | — | — | — |
| variant_emplace_type.test | RUN | 0.191594 | 0.525693 | 0.621419 | 0.001520 | 0.001545 | 0.001570 |
| variant_emplace_type_cx.test | COMPILE | 0.090190 | 0.198792 | 0.227149 | — | — | — |
| variant_swap.test | RUN | 0.195209 | 0.670357 | 0.663306 | 0.001586 | 0.001370 | 0.001386 |
| variant_eq_ne.test | RUN | 0.161934 | 0.405273 | 0.489879 | 0.001465 | 0.001726 | 0.001319 |
| variant_eq_ne_cx.test | COMPILE | 0.091969 | 0.182522 | 0.229071 | — | — | — |
| variant_lt_gt.test | RUN | 0.171196 | 0.466088 | 0.522657 | 0.001720 | 0.001712 | 0.001623 |
| variant_lt_gt_cx.test | COMPILE | 0.086376 | 0.192835 | 0.230804 | — | — | — |
| variant_destroy.test | RUN | 0.163506 | 0.458654 | 0.518503 | 0.001698 | 0.001680 | 0.001586 |
| variant_visit.test | RUN | 0.976865 | 3.486907 | 9.109873 | 0.001667 | 0.001461 | 0.001654 |
| variant_convert_construct.test | RUN | 0.209423 | 0.591063 | 0.738701 | 0.001693 | 0.001644 | 0.001589 |
| variant_subset.test | RUN | 0.232092 | 0.631948 | 0.781948 | 0.001555 | 0.001653 | 0.001231 |
| variant_valueless.test | RUN | 0.166594 | 0.406612 | 0.545297 | 0.001550 | 0.001740 | 0.001493 |
| variant_copy_construct_throw.test | RUN | 0.131047 | 0.307591 | 0.360723 | 0.001587 | 0.001648 | 0.001577 |
| variant_move_construct_throw.test | RUN | 0.126544 | 0.279503 | 0.383853 | 0.001490 | 0.001738 | 0.001556 |
| variant_convert_construct_throw.test | RUN | 0.136423 | 0.321854 | 0.405516 | 0.001553 | 0.001735 | 0.001467 |
| variant_copy_assign_throw.test | RUN | 0.127464 | 0.291980 | 0.375383 | 0.001468 | 0.001737 | 0.001718 |
| variant_move_assign_throw.test | RUN | 0.132211 | 0.288083 | 0.359754 | 0.001608 | 0.001670 | 0.001601 |
| variant_get_by_index_nx.test | RUN | 0.273826 | 1.397829 | 0.975267 | 0.001654 | 0.001633 | 0.001369 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.096431 | 0.218144 | 0.256741 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.285328 | 1.581664 | 0.975165 | 0.001661 | 0.001596 | 0.001539 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.087920 | 0.196387 | 0.224027 | — | — | — |
| variant_subset_nx.test | RUN | 0.237962 | 0.622175 | 0.793644 | 0.001558 | 0.001636 | 0.001513 |
| variant_hash.test | RUN | 0.218767 | 0.713952 | 0.696886 | 0.001740 | 0.001722 | 0.001596 |
| variant_trivial.test | RUN | 1.297665 | 4.051417 | 5.439843 | 0.001505 | 0.001815 | 0.001380 |
| variant_special.test | RUN | 1.213364 | 4.206056 | 5.748566 | 0.001927 | 0.001740 | 0.001703 |
| variant_visit_derived.test | RUN | 0.155415 | 0.383119 | 0.536446 | 0.001698 | 0.001704 | 0.001577 |
| variant_many_types.test | RUN | 1.231303 | 5.676879 | 7.793465 | 0.001582 | 0.001816 | 0.001598 |
| variant_visit_r.test | RUN | 0.513728 | 1.720823 | 2.935944 | 0.001823 | 0.001764 | 0.001430 |
| variant_derived_construct.test | COMPILE | 0.092447 | 0.176868 | 0.254232 | — | — | — |
| variant_visit_by_index.test | RUN | 0.209634 | 0.433911 | 0.696715 | 0.001488 | 0.001582 | 0.001208 |
| variant_ostream_insert.test | RUN | 0.148125 | 0.426553 | 0.475121 | 0.001448 | 0.001477 | 0.001484 |
| is_output_streamable.test | RUN | 0.179443 | 0.792594 | 0.652177 | 0.001611 | 0.001417 | 0.001363 |
| variant_json_value_from.test | RUN | 0.287355 | 0.663933 | 0.803990 | 0.001473 | 0.001646 | 0.001705 |
| variant_json_value_to.test | RUN | 0.356680 | 0.904069 | 1.132079 | 0.001776 | 0.001734 | 0.001675 |
| variant_uses_double_storage.test | COMPILE | 0.095587 | 0.191757 | 0.274838 | — | — | — |
| variant_derived_construct2.test | RUN | 0.134714 | 0.338146 | 0.384335 | 0.001260 | 0.001639 | 0.001223 |
| variant_visit_cx.test | COMPILE | 0.092877 | 0.190495 | 0.228572 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.093543 | 0.196772 | 0.234365 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.091100 | 0.191338 | 0.226476 | — | — | — |
| variant_index_type_126.test | RUN | 0.806713 | 1.877908 | 3.293406 | 0.001633 | 0.001740 | 0.001659 |
| variant_index_type_127.test | RUN | 0.817531 | 1.898674 | 3.384486 | 0.001390 | 0.001830 | 0.001554 |
| variant_index_type_128.test | RUN | 0.835988 | 2.017547 | 3.423391 | 0.001396 | 0.001571 | 0.001644 |
| variant_index_type_129.test | RUN | 0.832890 | 1.981617 | 3.435489 | 0.001613 | 0.001698 | 0.001517 |
| variant_index_type_254.test | RUN | 2.890472 | 6.987213 | 10.902269 | 0.001560 | 0.001673 | 0.001756 |
| variant_index_type_255.test | RUN | 2.899246 | 7.106723 | 10.979131 | 0.001559 | 0.001312 | 0.001658 |
| variant_index_type_256.test | RUN | 3.060018 | 7.111242 | 11.130671 | 0.001432 | 0.001303 | 0.001561 |
| variant_index_type_257.test | RUN | 3.046147 | 7.262445 | 11.171777 | 0.001568 | 0.001701 | 0.001531 |
| variant_default_construct_cx_2.test | COMPILE | 0.092122 | 0.194563 | 0.237881 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.088337 | 0.185821 | 0.207636 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.088350 | 0.210312 | 0.226101 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.087560 | 0.230327 | 0.215081 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.086749 | 0.219970 | 0.222646 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.089495 | 0.185344 | 0.219942 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.068895 | 0.166486 | 0.215645 | — | — | — |
| variant_issue_55.test | RUN | 0.115297 | 0.364268 | 0.338430 | 0.001167 | 0.001240 | 0.001115 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005×† | 1.065×, 0.945× | 0.970× |
| clang | 1.008× | 0.991×, 1.024× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000970s | 0.000918s | 0.001028s | byte equality observed |
| quick.test | 10 | 0.000959s | 0.000419s | 0.001000s | byte equality observed |
| variant_alternative.test | 10 | 0.000983s | 0.000953s | 0.001029s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001010s | 0.000915s | 0.001025s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001025s | 0.000968s | 0.001069s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001007s | 0.000923s | 0.001026s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001047s | 0.001001s | 0.001040s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000992s | 0.000977s | 0.001036s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000991s | 0.001064s | 0.001052s | byte equality observed |
| variant_default_construct.test | 10 | 0.001016s | 0.000969s | 0.001042s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000990s | 0.001018s | 0.001021s | byte equality observed |
| variant_destroy.test | 10 | 0.001012s | 0.001003s | 0.001037s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001001s | 0.001006s | 0.001040s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000995s | 0.000992s | 0.001034s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000996s | 0.000965s | 0.001031s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001045s | 0.001011s | 0.001086s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001004s | 0.000962s | 0.001048s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001046s | 0.001059s | 0.001076s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001005s | 0.001007s | 0.001023s | byte equality observed |
| variant_hash.test | 10 | 0.001008s | 0.001004s | 0.001051s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001002s | 0.001011s | 0.001024s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001016s | 0.001008s | 0.001016s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001003s | 0.001007s | 0.001033s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001010s | 0.000983s | 0.001033s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001004s | 0.000991s | 0.001016s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001007s | 0.000988s | 0.001033s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001008s | 0.000967s | 0.001056s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000970s | 0.000973s | 0.001023s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001002s | 0.000954s | 0.001022s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000994s | 0.000965s | 0.001057s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001018s | 0.000957s | 0.001047s | byte equality observed |
| variant_issue_55.test | 10 | 0.000999s | 0.000986s | 0.001043s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001054s | 0.000991s | 0.001059s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001043s | 0.001004s | 0.001060s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001010s | 0.000981s | 0.001018s | byte equality observed |
| variant_many_types.test | 10 | 0.001064s | 0.000965s | 0.001075s | byte equality observed |
| variant_move_assign.test | 10 | 0.001021s | 0.000956s | 0.001017s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001021s | 0.001001s | 0.001072s | byte equality observed |
| variant_move_construct.test | 10 | 0.001001s | 0.000954s | 0.001000s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001027s | 0.000982s | 0.001044s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001018s | 0.001031s | 0.001034s | byte equality observed |
| variant_size.test | 10 | 0.000997s | 0.000981s | 0.001032s | byte equality observed |
| variant_special.test | 10 | 0.001125s | 0.001130s | 0.001115s | byte equality observed |
| variant_subset.test | 10 | 0.001012s | 0.001029s | 0.001053s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001000s | 0.000985s | 0.001027s | byte equality observed |
| variant_swap.test | 10 | 0.001007s | 0.000995s | 0.001058s | byte equality observed |
| variant_trivial.test | 10 | 0.001077s | 0.001049s | 0.001086s | byte equality observed |
| variant_value_assign.test | 10 | 0.000989s | 0.001012s | 0.001038s | byte equality observed |
| variant_value_construct.test | 10 | 0.000990s | 0.000947s | 0.001024s | byte equality observed |
| variant_valueless.test | 10 | 0.001020s | 0.001050s | 0.001074s | byte equality observed |
| variant_visit.test | 10 | 0.001023s | 0.000996s | 0.001038s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000982s | 0.000979s | 0.001030s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000991s | 0.000973s | 0.001060s | byte equality observed |
| variant_visit_r.test | 10 | 0.001049s | 0.001012s | 0.001090s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
