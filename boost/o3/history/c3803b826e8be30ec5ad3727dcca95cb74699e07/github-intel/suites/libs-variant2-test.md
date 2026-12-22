# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.109985 | 0.235472 | 0.314220 | 0.001573 | 0.000609 | 0.001405 |
| variant_size.test | RUN | 0.189293 | 0.579765 | 0.598399 | 0.001649 | 0.001527 | 0.001520 |
| variant_alternative.test | RUN | 0.248388 | 1.932682 | 1.039211 | 0.001584 | 0.001634 | 0.001407 |
| variant_holds_alternative.test | RUN | 0.184647 | 0.446623 | 0.591737 | 0.001374 | 0.001423 | 0.001569 |
| variant_holds_alternative_cx.test | COMPILE | 0.113016 | 0.251967 | 0.337833 | — | — | — |
| variant_get_by_index.test | RUN | 0.294254 | 2.149232 | 1.295687 | 0.001566 | 0.001712 | 0.001672 |
| variant_get_by_index_cx.test | COMPILE | 0.119802 | 0.263082 | 0.353513 | — | — | — |
| variant_get_by_type.test | RUN | 0.311252 | 2.241081 | 1.385132 | 0.001654 | 0.001374 | 0.001646 |
| variant_get_by_type_cx.test | COMPILE | 0.104002 | 0.231370 | 0.286187 | — | — | — |
| variant_default_construct.test | RUN | 0.285053 | 1.678094 | 1.153510 | 0.001437 | 0.001368 | 0.001601 |
| variant_default_construct_cx.test | COMPILE | 0.116382 | 0.259231 | 0.324130 | — | — | — |
| variant_copy_construct.test | RUN | 0.442449 | 2.845148 | 2.034195 | 0.001569 | 0.001492 | 0.001566 |
| variant_copy_construct_cx.test | COMPILE | 0.140537 | 0.287315 | 0.419008 | — | — | — |
| variant_move_construct.test | RUN | 0.419847 | 2.420244 | 1.890618 | 0.001462 | 0.001383 | 0.001562 |
| variant_move_construct_cx.test | COMPILE | 0.105484 | 0.230003 | 0.288275 | — | — | — |
| variant_value_construct.test | RUN | 0.230357 | 0.590810 | 0.776195 | 0.001516 | 0.001477 | 0.001489 |
| variant_value_construct_cx.test | COMPILE | 0.119792 | 0.276548 | 0.349092 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.227957 | 0.596936 | 0.780252 | 0.001434 | 0.001578 | 0.001354 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.119102 | 0.265327 | 0.363838 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.228886 | 0.601742 | 0.750406 | 0.001618 | 0.001522 | 0.001490 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.122263 | 0.256547 | 0.360018 | — | — | — |
| variant_copy_assign.test | RUN | 0.305401 | 1.939858 | 1.245808 | 0.001500 | 0.001516 | 0.001393 |
| variant_copy_assign_cx.test | COMPILE | 0.105721 | 0.232383 | 0.290507 | — | — | — |
| variant_move_assign.test | RUN | 0.301974 | 1.947605 | 1.241588 | 0.001568 | 0.001533 | 0.001464 |
| variant_move_assign_cx.test | COMPILE | 0.105559 | 0.235791 | 0.287354 | — | — | — |
| variant_value_assign.test | RUN | 0.232137 | 0.674012 | 0.863527 | 0.001437 | 0.001544 | 0.001294 |
| variant_value_assign_cx.test | COMPILE | 0.104520 | 0.228354 | 0.315387 | — | — | — |
| variant_emplace_index.test | RUN | 0.256977 | 0.772256 | 0.927846 | 0.001480 | 0.001555 | 0.001332 |
| variant_emplace_index_cx.test | COMPILE | 0.108176 | 0.227620 | 0.278789 | — | — | — |
| variant_emplace_type.test | RUN | 0.240548 | 0.663513 | 0.816522 | 0.001409 | 0.001494 | 0.001489 |
| variant_emplace_type_cx.test | COMPILE | 0.101322 | 0.228783 | 0.287753 | — | — | — |
| variant_swap.test | RUN | 0.252109 | 0.842705 | 0.896362 | 0.001830 | 0.001594 | 0.001351 |
| variant_eq_ne.test | RUN | 0.190853 | 0.498761 | 0.647298 | 0.001431 | 0.001602 | 0.001220 |
| variant_eq_ne_cx.test | COMPILE | 0.105881 | 0.237170 | 0.280083 | — | — | — |
| variant_lt_gt.test | RUN | 0.225271 | 0.582224 | 0.668204 | 0.001762 | 0.001582 | 0.001538 |
| variant_lt_gt_cx.test | COMPILE | 0.107043 | 0.225412 | 0.297641 | — | — | — |
| variant_destroy.test | RUN | 0.204002 | 0.565909 | 0.683655 | 0.001552 | 0.001429 | 0.001623 |
| variant_visit.test | RUN | 1.248681 | 4.378305 | 12.030576 | 0.001464 | 0.001539 | 0.001613 |
| variant_convert_construct.test | RUN | 0.268610 | 0.746416 | 0.953141 | 0.001823 | 0.001496 | 0.001554 |
| variant_subset.test | RUN | 0.263609 | 0.802622 | 1.022740 | 0.001455 | 0.001705 | 0.001382 |
| variant_valueless.test | RUN | 0.201749 | 0.534504 | 0.673652 | 0.001484 | 0.001570 | 0.001522 |
| variant_copy_construct_throw.test | RUN | 0.154039 | 0.380849 | 0.468611 | 0.001573 | 0.001619 | 0.001594 |
| variant_move_construct_throw.test | RUN | 0.154467 | 0.402236 | 0.465686 | 0.001197 | 0.001564 | 0.001482 |
| variant_convert_construct_throw.test | RUN | 0.163855 | 0.423733 | 0.512407 | 0.001605 | 0.001520 | 0.001468 |
| variant_copy_assign_throw.test | RUN | 0.147094 | 0.359204 | 0.464372 | 0.001478 | 0.001598 | 0.001501 |
| variant_move_assign_throw.test | RUN | 0.150953 | 0.367778 | 0.474337 | 0.001588 | 0.001658 | 0.001571 |
| variant_get_by_index_nx.test | RUN | 0.378371 | 1.799413 | 1.281345 | 0.001532 | 0.001446 | 0.001528 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.119212 | 0.269491 | 0.345865 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.391474 | 1.986263 | 1.333153 | 0.001528 | 0.001509 | 0.001532 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.106374 | 0.231106 | 0.302969 | — | — | — |
| variant_subset_nx.test | RUN | 0.281073 | 0.788154 | 1.043490 | 0.001531 | 0.001550 | 0.001621 |
| variant_hash.test | RUN | 0.275260 | 0.918344 | 0.945148 | 0.001504 | 0.001812 | 0.001559 |
| variant_trivial.test | RUN | 1.722840 | 5.148980 | 6.849562 | 0.001564 | 0.001749 | 0.001417 |
| variant_special.test | RUN | 1.608127 | 5.599617 | 7.326117 | 0.002008 | 0.001866 | 0.001542 |
| variant_visit_derived.test | RUN | 0.194362 | 0.486166 | 0.728447 | 0.001713 | 0.001549 | 0.001636 |
| variant_many_types.test | RUN | 1.660424 | 6.967891 | 10.422080 | 0.001785 | 0.001682 | 0.001701 |
| variant_visit_r.test | RUN | 0.775367 | 2.211039 | 3.959388 | 0.001786 | 0.001700 | 0.001640 |
| variant_derived_construct.test | COMPILE | 0.113014 | 0.253445 | 0.323967 | — | — | — |
| variant_visit_by_index.test | RUN | 0.246200 | 0.584036 | 0.905384 | 0.001438 | 0.001556 | 0.001518 |
| variant_ostream_insert.test | RUN | 0.177897 | 0.510719 | 0.575495 | 0.001472 | 0.001606 | 0.001668 |
| is_output_streamable.test | RUN | 0.216514 | 1.050671 | 0.833184 | 0.001304 | 0.001594 | 0.001510 |
| variant_json_value_from.test | RUN | 0.342578 | 0.873205 | 1.070417 | 0.001279 | 0.001768 | 0.001586 |
| variant_json_value_to.test | RUN | 0.427217 | 1.149991 | 1.453152 | 0.001709 | 0.001728 | 0.001436 |
| variant_uses_double_storage.test | COMPILE | 0.114289 | 0.242839 | 0.366120 | — | — | — |
| variant_derived_construct2.test | RUN | 0.162261 | 0.396048 | 0.526224 | 0.001493 | 0.001621 | 0.001515 |
| variant_visit_cx.test | COMPILE | 0.104676 | 0.227790 | 0.292404 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.106756 | 0.161423 | 0.286392 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.109292 | 0.227965 | 0.279657 | — | — | — |
| variant_index_type_126.test | RUN | 1.002153 | 2.264221 | 4.341857 | 0.001492 | 0.001516 | 0.001512 |
| variant_index_type_127.test | RUN | 1.003081 | 2.268133 | 4.352762 | 0.001449 | 0.001712 | 0.001420 |
| variant_index_type_128.test | RUN | 1.036718 | 2.319108 | 4.374274 | 0.001650 | 0.001451 | 0.001579 |
| variant_index_type_129.test | RUN | 1.030818 | 2.299476 | 4.374942 | 0.001677 | 0.001400 | 0.001486 |
| variant_index_type_254.test | RUN | 3.549713 | 8.765154 | 14.327288 | 0.001328 | 0.001558 | 0.001559 |
| variant_index_type_255.test | RUN | 3.587022 | 8.936491 | 14.191654 | 0.001779 | 0.001592 | 0.001500 |
| variant_index_type_256.test | RUN | 3.584252 | 8.880982 | 14.609999 | 0.001251 | 0.001403 | 0.001342 |
| variant_index_type_257.test | RUN | 3.631303 | 9.165776 | 14.585778 | 0.001662 | 0.001365 | 0.001519 |
| variant_default_construct_cx_2.test | COMPILE | 0.095641 | 0.236685 | 0.288116 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.106169 | 0.227719 | 0.301626 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.102433 | 0.224281 | 0.276755 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.104134 | 0.226626 | 0.286739 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.104028 | 0.226845 | 0.284013 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.104646 | 0.226701 | 0.267065 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.102221 | 0.182031 | 0.252625 | — | — | — |
| variant_issue_55.test | RUN | 0.176208 | 0.423108 | 0.459220 | 0.001182 | 0.001072 | 0.001069 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.989×, 0.965× | 0.982× |
| clang | 0.998× | 0.999×, 0.996× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000997s | 0.000990s | 0.000988s | byte equality observed |
| quick.test | 10 | 0.000965s | 0.000442s | 0.000965s | byte equality observed |
| variant_alternative.test | 10 | 0.000979s | 0.000998s | 0.001001s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000992s | 0.000987s | 0.000993s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001005s | 0.001020s | 0.001015s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001002s | 0.001005s | 0.000992s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001007s | 0.001036s | 0.001022s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000996s | 0.001000s | 0.001004s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001011s | 0.001003s | 0.001019s | byte equality observed |
| variant_default_construct.test | 10 | 0.000992s | 0.000985s | 0.000984s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000988s | 0.000978s | 0.000994s | byte equality observed |
| variant_destroy.test | 10 | 0.000998s | 0.000977s | 0.000987s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001013s | 0.000988s | 0.000997s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000991s | 0.001018s | 0.000993s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000986s | 0.000981s | 0.000980s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001053s | 0.001052s | 0.001054s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001004s | 0.000988s | 0.001001s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001030s | 0.001044s | 0.001009s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001008s | 0.000994s | 0.000975s | byte equality observed |
| variant_hash.test | 10 | 0.000994s | 0.000994s | 0.000983s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000994s | 0.000982s | 0.000995s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001010s | 0.000990s | 0.000989s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001004s | 0.000983s | 0.000992s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000970s | 0.000982s | 0.000978s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000970s | 0.000959s | 0.000999s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000990s | 0.000963s | 0.000986s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000991s | 0.000982s | 0.001000s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000986s | 0.000984s | 0.000989s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000997s | 0.000968s | 0.000997s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000991s | 0.000978s | 0.000988s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000992s | 0.000999s | 0.000998s | byte equality observed |
| variant_issue_55.test | 10 | 0.001013s | 0.000974s | 0.000991s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001026s | 0.001017s | 0.001022s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001038s | 0.001023s | 0.001004s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000975s | 0.000984s | 0.000987s | byte equality observed |
| variant_many_types.test | 10 | 0.001019s | 0.000995s | 0.001002s | byte equality observed |
| variant_move_assign.test | 10 | 0.000975s | 0.000988s | 0.000993s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001009s | 0.000993s | 0.001003s | byte equality observed |
| variant_move_construct.test | 10 | 0.001001s | 0.001016s | 0.000991s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001008s | 0.001004s | 0.000998s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001015s | 0.001005s | 0.001002s | byte equality observed |
| variant_size.test | 10 | 0.000987s | 0.000999s | 0.000991s | byte equality observed |
| variant_special.test | 10 | 0.001061s | 0.001059s | 0.001042s | byte equality observed |
| variant_subset.test | 10 | 0.001014s | 0.000994s | 0.001007s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000990s | 0.000986s | 0.001000s | byte equality observed |
| variant_swap.test | 10 | 0.001001s | 0.000994s | 0.000992s | byte equality observed |
| variant_trivial.test | 10 | 0.001034s | 0.001044s | 0.000996s | byte equality observed |
| variant_value_assign.test | 10 | 0.000993s | 0.000971s | 0.000958s | byte equality observed |
| variant_value_construct.test | 10 | 0.000994s | 0.000982s | 0.000990s | byte equality observed |
| variant_valueless.test | 10 | 0.001023s | 0.001002s | 0.001017s | byte equality observed |
| variant_visit.test | 10 | 0.001004s | 0.000999s | 0.001006s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000988s | 0.000978s | 0.000994s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000986s | 0.000976s | 0.000982s | byte equality observed |
| variant_visit_r.test | 10 | 0.000992s | 0.000965s | 0.000978s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
