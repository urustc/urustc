# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.096160 | 0.214077 | 0.279423 | 0.001300 | 0.000560 | 0.001326 |
| variant_size.test | RUN | 0.160904 | 0.532456 | 0.540356 | 0.001189 | 0.001472 | 0.001397 |
| variant_alternative.test | RUN | 0.218536 | 1.771361 | 0.956228 | 0.001257 | 0.001488 | 0.001271 |
| variant_holds_alternative.test | RUN | 0.152036 | 0.394345 | 0.553645 | 0.001118 | 0.001430 | 0.001322 |
| variant_holds_alternative_cx.test | COMPILE | 0.097586 | 0.228272 | 0.300118 | — | — | — |
| variant_get_by_index.test | RUN | 0.242595 | 1.946012 | 1.181403 | 0.001295 | 0.001494 | 0.001587 |
| variant_get_by_index_cx.test | COMPILE | 0.099781 | 0.239865 | 0.318286 | — | — | — |
| variant_get_by_type.test | RUN | 0.248006 | 2.054450 | 1.276206 | 0.001444 | 0.001346 | 0.001241 |
| variant_get_by_type_cx.test | COMPILE | 0.089632 | 0.207169 | 0.272725 | — | — | — |
| variant_default_construct.test | RUN | 0.236652 | 1.534590 | 1.042114 | 0.001311 | 0.001224 | 0.001379 |
| variant_default_construct_cx.test | COMPILE | 0.100472 | 0.231570 | 0.325722 | — | — | — |
| variant_copy_construct.test | RUN | 0.379252 | 2.576043 | 1.874047 | 0.001299 | 0.001272 | 0.001396 |
| variant_copy_construct_cx.test | COMPILE | 0.111853 | 0.255854 | 0.388227 | — | — | — |
| variant_move_construct.test | RUN | 0.350747 | 2.178530 | 1.715278 | 0.001250 | 0.001269 | 0.001434 |
| variant_move_construct_cx.test | COMPILE | 0.089875 | 0.203813 | 0.285267 | — | — | — |
| variant_value_construct.test | RUN | 0.184061 | 0.532552 | 0.714753 | 0.001354 | 0.001341 | 0.001353 |
| variant_value_construct_cx.test | COMPILE | 0.101300 | 0.239019 | 0.338199 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.193789 | 0.538791 | 0.719993 | 0.001447 | 0.001253 | 0.001487 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.099513 | 0.240522 | 0.324476 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.189554 | 0.537574 | 0.707659 | 0.001475 | 0.001404 | 0.001345 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.103724 | 0.241327 | 0.319509 | — | — | — |
| variant_copy_assign.test | RUN | 0.264989 | 1.746604 | 1.131280 | 0.001195 | 0.001351 | 0.001503 |
| variant_copy_assign_cx.test | COMPILE | 0.090938 | 0.207748 | 0.259409 | — | — | — |
| variant_move_assign.test | RUN | 0.252275 | 1.731149 | 1.136268 | 0.001304 | 0.001459 | 0.001408 |
| variant_move_assign_cx.test | COMPILE | 0.090324 | 0.204481 | 0.270639 | — | — | — |
| variant_value_assign.test | RUN | 0.196811 | 0.604496 | 0.766574 | 0.001278 | 0.001484 | 0.001184 |
| variant_value_assign_cx.test | COMPILE | 0.093037 | 0.206144 | 0.268680 | — | — | — |
| variant_emplace_index.test | RUN | 0.225259 | 0.704784 | 0.861484 | 0.001197 | 0.001325 | 0.001505 |
| variant_emplace_index_cx.test | COMPILE | 0.093634 | 0.207827 | 0.267765 | — | — | — |
| variant_emplace_type.test | RUN | 0.197806 | 0.604001 | 0.752881 | 0.001292 | 0.001461 | 0.001387 |
| variant_emplace_type_cx.test | COMPILE | 0.092732 | 0.203153 | 0.267377 | — | — | — |
| variant_swap.test | RUN | 0.210758 | 0.749147 | 0.823853 | 0.001377 | 0.001255 | 0.001456 |
| variant_eq_ne.test | RUN | 0.164773 | 0.447442 | 0.582823 | 0.001187 | 0.001588 | 0.001129 |
| variant_eq_ne_cx.test | COMPILE | 0.090242 | 0.200435 | 0.276274 | — | — | — |
| variant_lt_gt.test | RUN | 0.173508 | 0.510449 | 0.610909 | 0.001276 | 0.001412 | 0.001562 |
| variant_lt_gt_cx.test | COMPILE | 0.091706 | 0.205710 | 0.258186 | — | — | — |
| variant_destroy.test | RUN | 0.175705 | 0.504847 | 0.634852 | 0.001267 | 0.001336 | 0.001548 |
| variant_visit.test | RUN | 1.055422 | 3.935069 | 11.047724 | 0.001179 | 0.001250 | 0.001231 |
| variant_convert_construct.test | RUN | 0.218217 | 0.670767 | 0.890441 | 0.001265 | 0.001405 | 0.001454 |
| variant_subset.test | RUN | 0.227142 | 0.742766 | 0.934484 | 0.001381 | 0.001353 | 0.001506 |
| variant_valueless.test | RUN | 0.165736 | 0.452606 | 0.620653 | 0.001342 | 0.001459 | 0.001268 |
| variant_copy_construct_throw.test | RUN | 0.132146 | 0.340279 | 0.440555 | 0.001215 | 0.001411 | 0.001618 |
| variant_move_construct_throw.test | RUN | 0.130512 | 0.341850 | 0.432221 | 0.001273 | 0.001281 | 0.001540 |
| variant_convert_construct_throw.test | RUN | 0.138365 | 0.369444 | 0.465647 | 0.001345 | 0.001270 | 0.001488 |
| variant_copy_assign_throw.test | RUN | 0.126113 | 0.322371 | 0.433176 | 0.001240 | 0.001312 | 0.001398 |
| variant_move_assign_throw.test | RUN | 0.129445 | 0.319336 | 0.432622 | 0.001394 | 0.001419 | 0.001435 |
| variant_get_by_index_nx.test | RUN | 0.307860 | 1.616471 | 1.126464 | 0.001288 | 0.001372 | 0.001484 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.100070 | 0.242733 | 0.315582 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.313032 | 1.825885 | 1.230709 | 0.001268 | 0.001457 | 0.001297 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.089882 | 0.207014 | 0.266703 | — | — | — |
| variant_subset_nx.test | RUN | 0.236863 | 0.690924 | 0.932632 | 0.001223 | 0.001354 | 0.001373 |
| variant_hash.test | RUN | 0.227055 | 0.805160 | 0.849226 | 0.001312 | 0.001495 | 0.001488 |
| variant_trivial.test | RUN | 1.326350 | 4.648353 | 6.274407 | 0.001200 | 0.001514 | 0.001483 |
| variant_special.test | RUN | 1.306250 | 4.873905 | 6.685935 | 0.001305 | 0.001519 | 0.001465 |
| variant_visit_derived.test | RUN | 0.156499 | 0.428260 | 0.639030 | 0.001242 | 0.001427 | 0.001409 |
| variant_many_types.test | RUN | 1.329672 | 6.180076 | 9.427457 | 0.001345 | 0.001513 | 0.001372 |
| variant_visit_r.test | RUN | 0.572765 | 1.909288 | 3.633640 | 0.001295 | 0.001255 | 0.001262 |
| variant_derived_construct.test | COMPILE | 0.094409 | 0.209480 | 0.276663 | — | — | — |
| variant_visit_by_index.test | RUN | 0.214624 | 0.554523 | 0.825354 | 0.001186 | 0.001297 | 0.001287 |
| variant_ostream_insert.test | RUN | 0.150928 | 0.446965 | 0.507472 | 0.001348 | 0.001212 | 0.001220 |
| is_output_streamable.test | RUN | 0.190333 | 0.941178 | 0.759756 | 0.001249 | 0.001221 | 0.001356 |
| variant_json_value_from.test | RUN | 0.289533 | 0.745992 | 0.973880 | 0.001199 | 0.001589 | 0.001517 |
| variant_json_value_to.test | RUN | 0.357906 | 1.022632 | 1.334016 | 0.001333 | 0.001468 | 0.001324 |
| variant_uses_double_storage.test | COMPILE | 0.099538 | 0.217319 | 0.335411 | — | — | — |
| variant_derived_construct2.test | RUN | 0.133450 | 0.360708 | 0.451731 | 0.001177 | 0.001333 | 0.001370 |
| variant_visit_cx.test | COMPILE | 0.088934 | 0.203607 | 0.265661 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.089304 | 0.204358 | 0.268696 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.090231 | 0.202754 | 0.262980 | — | — | — |
| variant_index_type_126.test | RUN | 0.818539 | 2.002259 | 3.981578 | 0.001311 | 0.001374 | 0.001186 |
| variant_index_type_127.test | RUN | 0.828552 | 2.000049 | 4.017612 | 0.001330 | 0.001298 | 0.001375 |
| variant_index_type_128.test | RUN | 0.838517 | 2.073723 | 4.072272 | 0.001276 | 0.001356 | 0.001246 |
| variant_index_type_129.test | RUN | 0.830925 | 2.039491 | 4.012281 | 0.001183 | 0.001436 | 0.001413 |
| variant_index_type_254.test | RUN | 2.946432 | 7.805949 | 12.873671 | 0.001270 | 0.001351 | 0.001314 |
| variant_index_type_255.test | RUN | 2.966277 | 7.955578 | 12.882512 | 0.001454 | 0.001461 | 0.001409 |
| variant_index_type_256.test | RUN | 2.978709 | 8.034000 | 13.074451 | 0.001167 | 0.001256 | 0.001384 |
| variant_index_type_257.test | RUN | 3.032608 | 8.199717 | 13.074500 | 0.001217 | 0.000881 | 0.001376 |
| variant_default_construct_cx_2.test | COMPILE | 0.087269 | 0.219120 | 0.249738 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.088941 | 0.213714 | 0.254524 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.089118 | 0.215954 | 0.259014 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.087332 | 0.205874 | 0.256598 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.087306 | 0.202015 | 0.257634 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088887 | 0.203373 | 0.260507 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.083997 | 0.187200 | 0.240548 | — | — | — |
| variant_issue_55.test | RUN | 0.141766 | 0.345841 | 0.396866 | 0.000908 | 0.000902 | 0.000965 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.995×, 0.975× | 1.008× |
| clang | 1.002× | 1.019×, 0.984× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000781s | 0.000775s | 0.000801s | byte equality observed |
| quick.test | 10 | 0.000799s | 0.000360s | 0.000789s | byte equality observed |
| variant_alternative.test | 10 | 0.000801s | 0.000781s | 0.000774s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000804s | 0.000795s | 0.000790s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000790s | 0.000820s | 0.000832s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000802s | 0.000842s | 0.000810s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000830s | 0.000809s | 0.000813s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000813s | 0.000790s | 0.000792s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000795s | 0.000801s | 0.000815s | byte equality observed |
| variant_default_construct.test | 10 | 0.000796s | 0.000803s | 0.000816s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000767s | 0.000808s | 0.000804s | byte equality observed |
| variant_destroy.test | 10 | 0.000782s | 0.000803s | 0.000800s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000790s | 0.000790s | 0.000787s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000805s | 0.000800s | 0.000808s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000779s | 0.000768s | 0.000830s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000835s | 0.000836s | 0.000833s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000797s | 0.000786s | 0.000801s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000835s | 0.000822s | 0.000831s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000809s | 0.000814s | 0.000813s | byte equality observed |
| variant_hash.test | 10 | 0.000788s | 0.000801s | 0.000821s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000800s | 0.000781s | 0.000782s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000795s | 0.000790s | 0.000808s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000806s | 0.000794s | 0.000784s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000788s | 0.000775s | 0.000817s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000796s | 0.000805s | 0.000784s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000799s | 0.000807s | 0.000785s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000793s | 0.000799s | 0.000790s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000791s | 0.000791s | 0.000798s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000810s | 0.000787s | 0.000819s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000811s | 0.000833s | 0.000786s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000819s | 0.000816s | 0.000819s | byte equality observed |
| variant_issue_55.test | 10 | 0.000834s | 0.000802s | 0.000792s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000825s | 0.000805s | 0.000834s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000820s | 0.000794s | 0.000824s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000798s | 0.000781s | 0.000774s | byte equality observed |
| variant_many_types.test | 10 | 0.000829s | 0.000784s | 0.000845s | byte equality observed |
| variant_move_assign.test | 10 | 0.000775s | 0.000781s | 0.000781s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000811s | 0.000798s | 0.000809s | byte equality observed |
| variant_move_construct.test | 10 | 0.000806s | 0.000788s | 0.000792s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000826s | 0.000797s | 0.000814s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000826s | 0.000794s | 0.000841s | byte equality observed |
| variant_size.test | 10 | 0.000783s | 0.000810s | 0.000836s | byte equality observed |
| variant_special.test | 10 | 0.000843s | 0.000859s | 0.000845s | byte equality observed |
| variant_subset.test | 10 | 0.000817s | 0.000813s | 0.000822s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000801s | 0.000789s | 0.000808s | byte equality observed |
| variant_swap.test | 10 | 0.000827s | 0.000821s | 0.000802s | byte equality observed |
| variant_trivial.test | 10 | 0.000829s | 0.000830s | 0.000819s | byte equality observed |
| variant_value_assign.test | 10 | 0.000812s | 0.000782s | 0.000789s | byte equality observed |
| variant_value_construct.test | 10 | 0.000794s | 0.000801s | 0.000824s | byte equality observed |
| variant_valueless.test | 10 | 0.000821s | 0.000853s | 0.000857s | byte equality observed |
| variant_visit.test | 10 | 0.000829s | 0.000813s | 0.000838s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000791s | 0.000773s | 0.000806s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000797s | 0.000780s | 0.000809s | byte equality observed |
| variant_visit_r.test | 10 | 0.000789s | 0.000778s | 0.000789s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
