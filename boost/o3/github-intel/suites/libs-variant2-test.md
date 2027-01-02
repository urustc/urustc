# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.093329 | 0.221942 | 0.273697 | 0.001495 | 0.000562 | 0.001214 |
| variant_size.test | RUN | 0.168807 | 0.533914 | 0.534709 | 0.001434 | 0.001455 | 0.001186 |
| variant_alternative.test | RUN | 0.217730 | 1.765112 | 0.944997 | 0.001548 | 0.001397 | 0.001246 |
| variant_holds_alternative.test | RUN | 0.161174 | 0.395907 | 0.540853 | 0.001241 | 0.001488 | 0.001372 |
| variant_holds_alternative_cx.test | COMPILE | 0.101257 | 0.228171 | 0.295950 | — | — | — |
| variant_get_by_index.test | RUN | 0.252118 | 1.912127 | 1.169235 | 0.001366 | 0.001454 | 0.001340 |
| variant_get_by_index_cx.test | COMPILE | 0.104720 | 0.236904 | 0.314824 | — | — | — |
| variant_get_by_type.test | RUN | 0.265900 | 2.072145 | 1.261345 | 0.001403 | 0.001128 | 0.001294 |
| variant_get_by_type_cx.test | COMPILE | 0.093828 | 0.204576 | 0.265868 | — | — | — |
| variant_default_construct.test | RUN | 0.250351 | 1.511039 | 1.022365 | 0.001228 | 0.001121 | 0.001395 |
| variant_default_construct_cx.test | COMPILE | 0.103422 | 0.227846 | 0.314315 | — | — | — |
| variant_copy_construct.test | RUN | 0.398088 | 2.559284 | 1.849107 | 0.001267 | 0.001279 | 0.001448 |
| variant_copy_construct_cx.test | COMPILE | 0.119319 | 0.257379 | 0.372832 | — | — | — |
| variant_move_construct.test | RUN | 0.363398 | 2.185174 | 1.679065 | 0.001341 | 0.001197 | 0.001418 |
| variant_move_construct_cx.test | COMPILE | 0.092509 | 0.205733 | 0.275369 | — | — | — |
| variant_value_construct.test | RUN | 0.198012 | 0.537864 | 0.702624 | 0.001119 | 0.001298 | 0.001369 |
| variant_value_construct_cx.test | COMPILE | 0.106066 | 0.238395 | 0.331813 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.197729 | 0.540844 | 0.715922 | 0.001361 | 0.001149 | 0.001282 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.105204 | 0.239492 | 0.321997 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.199806 | 0.543168 | 0.712162 | 0.001329 | 0.001261 | 0.001327 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.105226 | 0.236475 | 0.317353 | — | — | — |
| variant_copy_assign.test | RUN | 0.264125 | 1.741609 | 1.131846 | 0.001336 | 0.001250 | 0.001250 |
| variant_copy_assign_cx.test | COMPILE | 0.092559 | 0.206051 | 0.261690 | — | — | — |
| variant_move_assign.test | RUN | 0.259613 | 1.744249 | 1.121899 | 0.001340 | 0.001382 | 0.001397 |
| variant_move_assign_cx.test | COMPILE | 0.094191 | 0.204690 | 0.263445 | — | — | — |
| variant_value_assign.test | RUN | 0.204217 | 0.602685 | 0.778972 | 0.001356 | 0.001340 | 0.001320 |
| variant_value_assign_cx.test | COMPILE | 0.095734 | 0.204632 | 0.273613 | — | — | — |
| variant_emplace_index.test | RUN | 0.228951 | 0.702673 | 0.843440 | 0.001325 | 0.001464 | 0.001383 |
| variant_emplace_index_cx.test | COMPILE | 0.093228 | 0.207449 | 0.268289 | — | — | — |
| variant_emplace_type.test | RUN | 0.208815 | 0.595798 | 0.750468 | 0.001430 | 0.001312 | 0.001350 |
| variant_emplace_type_cx.test | COMPILE | 0.092998 | 0.208352 | 0.267460 | — | — | — |
| variant_swap.test | RUN | 0.211460 | 0.748954 | 0.821677 | 0.001320 | 0.001326 | 0.001363 |
| variant_eq_ne.test | RUN | 0.152443 | 0.442733 | 0.577220 | 0.001230 | 0.001396 | 0.001318 |
| variant_eq_ne_cx.test | COMPILE | 0.091755 | 0.208171 | 0.275557 | — | — | — |
| variant_lt_gt.test | RUN | 0.188908 | 0.516219 | 0.606524 | 0.001373 | 0.001385 | 0.001303 |
| variant_lt_gt_cx.test | COMPILE | 0.091750 | 0.204158 | 0.257429 | — | — | — |
| variant_destroy.test | RUN | 0.176476 | 0.513678 | 0.623357 | 0.001317 | 0.001387 | 0.001326 |
| variant_visit.test | RUN | 1.069699 | 3.972436 | 10.845527 | 0.001396 | 0.001532 | 0.001385 |
| variant_convert_construct.test | RUN | 0.230373 | 0.667050 | 0.860392 | 0.001606 | 0.001470 | 0.001383 |
| variant_subset.test | RUN | 0.224268 | 0.751820 | 0.932478 | 0.001540 | 0.001299 | 0.001255 |
| variant_valueless.test | RUN | 0.170061 | 0.451128 | 0.633174 | 0.001534 | 0.001511 | 0.001321 |
| variant_copy_construct_throw.test | RUN | 0.134905 | 0.340576 | 0.429253 | 0.001240 | 0.001430 | 0.001255 |
| variant_move_construct_throw.test | RUN | 0.133338 | 0.338174 | 0.429261 | 0.001450 | 0.001276 | 0.001242 |
| variant_convert_construct_throw.test | RUN | 0.138310 | 0.377034 | 0.452228 | 0.001283 | 0.001357 | 0.001179 |
| variant_copy_assign_throw.test | RUN | 0.133706 | 0.326032 | 0.430337 | 0.001348 | 0.001264 | 0.001311 |
| variant_move_assign_throw.test | RUN | 0.134054 | 0.321629 | 0.430650 | 0.001336 | 0.001506 | 0.001203 |
| variant_get_by_index_nx.test | RUN | 0.298339 | 1.641626 | 1.131836 | 0.001164 | 0.001258 | 0.001314 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.104765 | 0.233188 | 0.321118 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.310285 | 1.848991 | 1.208355 | 0.001497 | 0.001396 | 0.001440 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.092480 | 0.207374 | 0.272105 | — | — | — |
| variant_subset_nx.test | RUN | 0.245126 | 0.700619 | 0.946012 | 0.001404 | 0.001152 | 0.001307 |
| variant_hash.test | RUN | 0.235961 | 0.829898 | 0.848395 | 0.001506 | 0.001493 | 0.001313 |
| variant_trivial.test | RUN | 1.429679 | 4.656149 | 6.344773 | 0.001420 | 0.001613 | 0.001330 |
| variant_special.test | RUN | 1.387184 | 5.124198 | 6.747640 | 0.001535 | 0.001597 | 0.001156 |
| variant_visit_derived.test | RUN | 0.165664 | 0.427819 | 0.629594 | 0.001358 | 0.001365 | 0.001327 |
| variant_many_types.test | RUN | 1.399490 | 6.300107 | 9.041051 | 0.001379 | 0.001468 | 0.001407 |
| variant_visit_r.test | RUN | 0.567675 | 2.018162 | 3.634007 | 0.001672 | 0.001433 | 0.001452 |
| variant_derived_construct.test | COMPILE | 0.096476 | 0.213723 | 0.283541 | — | — | — |
| variant_visit_by_index.test | RUN | 0.220961 | 0.553803 | 0.764470 | 0.001186 | 0.001249 | 0.001235 |
| variant_ostream_insert.test | RUN | 0.155369 | 0.470530 | 0.549942 | 0.001147 | 0.001379 | 0.001473 |
| is_output_streamable.test | RUN | 0.193017 | 0.959233 | 0.762934 | 0.001292 | 0.001622 | 0.001442 |
| variant_json_value_from.test | RUN | 0.291150 | 0.745048 | 1.031321 | 0.001740 | 0.001357 | 0.001393 |
| variant_json_value_to.test | RUN | 0.370241 | 1.053187 | 1.344731 | 0.001341 | 0.001558 | 0.001457 |
| variant_uses_double_storage.test | COMPILE | 0.100289 | 0.219074 | 0.307286 | — | — | — |
| variant_derived_construct2.test | RUN | 0.138537 | 0.372091 | 0.453706 | 0.001313 | 0.001414 | 0.001197 |
| variant_visit_cx.test | COMPILE | 0.091802 | 0.208740 | 0.274974 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.093545 | 0.207016 | 0.261266 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.092527 | 0.207775 | 0.251511 | — | — | — |
| variant_index_type_126.test | RUN | 0.859052 | 2.063415 | 3.893600 | 0.001182 | 0.001606 | 0.001367 |
| variant_index_type_127.test | RUN | 0.873571 | 2.064736 | 3.956404 | 0.001198 | 0.001600 | 0.001356 |
| variant_index_type_128.test | RUN | 0.885897 | 2.123123 | 4.084777 | 0.001168 | 0.001438 | 0.001220 |
| variant_index_type_129.test | RUN | 0.877445 | 2.060422 | 4.028053 | 0.001314 | 0.001612 | 0.001259 |
| variant_index_type_254.test | RUN | 3.102657 | 7.999176 | 12.698285 | 0.001330 | 0.001502 | 0.001284 |
| variant_index_type_255.test | RUN | 3.137556 | 8.180631 | 12.843322 | 0.001427 | 0.001481 | 0.001412 |
| variant_index_type_256.test | RUN | 3.181161 | 8.170893 | 13.110595 | 0.001378 | 0.001376 | 0.001262 |
| variant_index_type_257.test | RUN | 3.183055 | 8.407333 | 13.135896 | 0.001389 | 0.001285 | 0.001275 |
| variant_default_construct_cx_2.test | COMPILE | 0.087805 | 0.218602 | 0.298835 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.092572 | 0.209062 | 0.250398 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.092311 | 0.204187 | 0.268282 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.092504 | 0.206125 | 0.259100 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.093747 | 0.202751 | 0.261667 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.092719 | 0.205955 | 0.245741 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.082774 | 0.165967 | 0.207031 | — | — | — |
| variant_issue_55.test | RUN | 0.126226 | 0.357144 | 0.401855 | 0.000983 | 0.000938 | 0.000919 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981× | 0.977×, 0.985× | 1.005× |
| clang | 1.002× | 1.003×, 1.001× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000820s | 0.000834s | 0.000798s | byte equality observed |
| quick.test | 10 | 0.000794s | 0.000377s | 0.000791s | byte equality observed |
| variant_alternative.test | 10 | 0.000804s | 0.000816s | 0.000797s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000820s | 0.000818s | 0.000832s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000837s | 0.000831s | 0.000829s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000809s | 0.000824s | 0.000824s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000818s | 0.000815s | 0.000842s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000805s | 0.000820s | 0.000850s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000844s | 0.000827s | 0.000858s | byte equality observed |
| variant_default_construct.test | 10 | 0.000822s | 0.000798s | 0.000838s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000823s | 0.000824s | 0.000843s | byte equality observed |
| variant_destroy.test | 10 | 0.000840s | 0.000805s | 0.000814s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000840s | 0.000823s | 0.000830s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000815s | 0.000812s | 0.000820s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000812s | 0.000796s | 0.000803s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000839s | 0.000852s | 0.000894s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000819s | 0.000820s | 0.000832s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000831s | 0.000854s | 0.000833s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000815s | 0.000846s | 0.000800s | byte equality observed |
| variant_hash.test | 10 | 0.000820s | 0.000822s | 0.000805s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000834s | 0.000844s | 0.000808s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000834s | 0.000814s | 0.000807s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000822s | 0.000804s | 0.000828s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000845s | 0.000777s | 0.000809s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000830s | 0.000814s | 0.000806s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000838s | 0.000817s | 0.000815s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000820s | 0.000823s | 0.000777s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000815s | 0.000855s | 0.000812s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000833s | 0.000833s | 0.000798s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000828s | 0.000823s | 0.000802s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000802s | 0.000808s | 0.000821s | byte equality observed |
| variant_issue_55.test | 10 | 0.000802s | 0.000829s | 0.000805s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000852s | 0.000814s | 0.000850s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000864s | 0.000831s | 0.000839s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000815s | 0.000781s | 0.000800s | byte equality observed |
| variant_many_types.test | 10 | 0.000832s | 0.000815s | 0.000817s | byte equality observed |
| variant_move_assign.test | 10 | 0.000811s | 0.000796s | 0.000843s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000830s | 0.000828s | 0.000839s | byte equality observed |
| variant_move_construct.test | 10 | 0.000792s | 0.000828s | 0.000817s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000815s | 0.000842s | 0.000871s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000869s | 0.000834s | 0.000836s | byte equality observed |
| variant_size.test | 10 | 0.000826s | 0.000820s | 0.000832s | byte equality observed |
| variant_special.test | 10 | 0.000845s | 0.000862s | 0.000876s | byte equality observed |
| variant_subset.test | 10 | 0.000845s | 0.000826s | 0.000857s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000828s | 0.000806s | 0.000853s | byte equality observed |
| variant_swap.test | 10 | 0.000808s | 0.000813s | 0.000839s | byte equality observed |
| variant_trivial.test | 10 | 0.000862s | 0.000868s | 0.000825s | byte equality observed |
| variant_value_assign.test | 10 | 0.000816s | 0.000844s | 0.000815s | byte equality observed |
| variant_value_construct.test | 10 | 0.000830s | 0.000809s | 0.000841s | byte equality observed |
| variant_valueless.test | 10 | 0.000852s | 0.000839s | 0.000854s | byte equality observed |
| variant_visit.test | 10 | 0.000835s | 0.000857s | 0.000805s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000817s | 0.000821s | 0.000807s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000831s | 0.000814s | 0.000812s | byte equality observed |
| variant_visit_r.test | 10 | 0.000811s | 0.000823s | 0.000785s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
