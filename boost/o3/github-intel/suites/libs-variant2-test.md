# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.091698 | 0.205877 | 0.266674 | 0.001198 | 0.000488 | 0.001196 |
| variant_size.test | RUN | 0.153256 | 0.510668 | 0.525933 | 0.001187 | 0.001295 | 0.001165 |
| variant_alternative.test | RUN | 0.212431 | 1.706700 | 0.934794 | 0.001164 | 0.001214 | 0.001107 |
| variant_holds_alternative.test | RUN | 0.147622 | 0.377030 | 0.535749 | 0.001083 | 0.001196 | 0.001246 |
| variant_holds_alternative_cx.test | COMPILE | 0.091651 | 0.220009 | 0.295862 | — | — | — |
| variant_get_by_index.test | RUN | 0.237890 | 1.881575 | 1.164542 | 0.001186 | 0.001386 | 0.001344 |
| variant_get_by_index_cx.test | COMPILE | 0.093181 | 0.230591 | 0.308188 | — | — | — |
| variant_get_by_type.test | RUN | 0.247936 | 2.006125 | 1.246422 | 0.001180 | 0.001308 | 0.001278 |
| variant_get_by_type_cx.test | COMPILE | 0.080811 | 0.199748 | 0.261496 | — | — | — |
| variant_default_construct.test | RUN | 0.229939 | 1.481621 | 0.998187 | 0.001184 | 0.001328 | 0.001273 |
| variant_default_construct_cx.test | COMPILE | 0.094848 | 0.220410 | 0.305866 | — | — | — |
| variant_copy_construct.test | RUN | 0.367571 | 2.486027 | 1.796208 | 0.001152 | 0.001183 | 0.001134 |
| variant_copy_construct_cx.test | COMPILE | 0.107234 | 0.248235 | 0.368348 | — | — | — |
| variant_move_construct.test | RUN | 0.338064 | 2.130719 | 1.663511 | 0.001127 | 0.001149 | 0.001121 |
| variant_move_construct_cx.test | COMPILE | 0.088355 | 0.197323 | 0.254762 | — | — | — |
| variant_value_construct.test | RUN | 0.183218 | 0.518727 | 0.682167 | 0.001138 | 0.001245 | 0.001201 |
| variant_value_construct_cx.test | COMPILE | 0.097377 | 0.231061 | 0.305565 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.185755 | 0.523366 | 0.686407 | 0.001242 | 0.001185 | 0.001241 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.096221 | 0.228883 | 0.306240 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.179295 | 0.529045 | 0.663332 | 0.001137 | 0.001274 | 0.001106 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.095213 | 0.226258 | 0.317357 | — | — | — |
| variant_copy_assign.test | RUN | 0.252239 | 1.715911 | 1.087818 | 0.001118 | 0.001259 | 0.001201 |
| variant_copy_assign_cx.test | COMPILE | 0.083841 | 0.202936 | 0.247196 | — | — | — |
| variant_move_assign.test | RUN | 0.247313 | 1.696678 | 1.073415 | 0.001196 | 0.001189 | 0.001075 |
| variant_move_assign_cx.test | COMPILE | 0.083597 | 0.199164 | 0.252654 | — | — | — |
| variant_value_assign.test | RUN | 0.186810 | 0.578833 | 0.739243 | 0.001206 | 0.001255 | 0.001125 |
| variant_value_assign_cx.test | COMPILE | 0.083568 | 0.198409 | 0.259006 | — | — | — |
| variant_emplace_index.test | RUN | 0.209797 | 0.668549 | 0.825985 | 0.001252 | 0.001197 | 0.001305 |
| variant_emplace_index_cx.test | COMPILE | 0.084271 | 0.196792 | 0.248399 | — | — | — |
| variant_emplace_type.test | RUN | 0.191313 | 0.586967 | 0.739937 | 0.001145 | 0.001239 | 0.001159 |
| variant_emplace_type_cx.test | COMPILE | 0.082557 | 0.198309 | 0.248676 | — | — | — |
| variant_swap.test | RUN | 0.192677 | 0.722978 | 0.788924 | 0.001137 | 0.001207 | 0.001182 |
| variant_eq_ne.test | RUN | 0.162224 | 0.429201 | 0.555343 | 0.001224 | 0.001171 | 0.001120 |
| variant_eq_ne_cx.test | COMPILE | 0.086210 | 0.202726 | 0.263108 | — | — | — |
| variant_lt_gt.test | RUN | 0.159617 | 0.491187 | 0.587256 | 0.001137 | 0.001151 | 0.001277 |
| variant_lt_gt_cx.test | COMPILE | 0.084206 | 0.191498 | 0.253236 | — | — | — |
| variant_destroy.test | RUN | 0.166040 | 0.491863 | 0.619642 | 0.001128 | 0.001265 | 0.001102 |
| variant_visit.test | RUN | 1.031265 | 3.769237 | 10.564593 | 0.001186 | 0.001272 | 0.001134 |
| variant_convert_construct.test | RUN | 0.210019 | 0.648939 | 0.870594 | 0.001082 | 0.001189 | 0.001156 |
| variant_subset.test | RUN | 0.213201 | 0.694572 | 0.890242 | 0.001114 | 0.001187 | 0.001012 |
| variant_valueless.test | RUN | 0.160632 | 0.460274 | 0.597684 | 0.001156 | 0.001313 | 0.001208 |
| variant_copy_construct_throw.test | RUN | 0.127371 | 0.332833 | 0.418315 | 0.001170 | 0.001205 | 0.001090 |
| variant_move_construct_throw.test | RUN | 0.122201 | 0.331113 | 0.418895 | 0.001091 | 0.001306 | 0.001095 |
| variant_convert_construct_throw.test | RUN | 0.128271 | 0.361759 | 0.441697 | 0.001114 | 0.001075 | 0.001182 |
| variant_copy_assign_throw.test | RUN | 0.119370 | 0.308225 | 0.417044 | 0.001064 | 0.001137 | 0.001174 |
| variant_move_assign_throw.test | RUN | 0.119347 | 0.315274 | 0.414624 | 0.001198 | 0.001272 | 0.001158 |
| variant_get_by_index_nx.test | RUN | 0.302196 | 1.586451 | 1.090626 | 0.001097 | 0.001222 | 0.001304 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.093848 | 0.219997 | 0.302668 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.291287 | 1.777408 | 1.190814 | 0.001240 | 0.001190 | 0.001266 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.083209 | 0.199869 | 0.259693 | — | — | — |
| variant_subset_nx.test | RUN | 0.226509 | 0.682248 | 0.921331 | 0.001186 | 0.001122 | 0.001257 |
| variant_hash.test | RUN | 0.216407 | 0.779739 | 0.814000 | 0.001181 | 0.001182 | 0.001343 |
| variant_trivial.test | RUN | 1.311612 | 4.535474 | 6.066090 | 0.001273 | 0.001428 | 0.001174 |
| variant_special.test | RUN | 1.287230 | 4.794353 | 6.440108 | 0.001361 | 0.001280 | 0.001238 |
| variant_visit_derived.test | RUN | 0.148355 | 0.419921 | 0.626599 | 0.001166 | 0.001233 | 0.001279 |
| variant_many_types.test | RUN | 1.375629 | 5.963902 | 8.941080 | 0.001091 | 0.001194 | 0.001157 |
| variant_visit_r.test | RUN | 0.557260 | 1.835965 | 3.486447 | 0.001232 | 0.001177 | 0.001145 |
| variant_derived_construct.test | COMPILE | 0.091416 | 0.204189 | 0.269217 | — | — | — |
| variant_visit_by_index.test | RUN | 0.203247 | 0.530873 | 0.797594 | 0.001155 | 0.001291 | 0.001030 |
| variant_ostream_insert.test | RUN | 0.141704 | 0.437017 | 0.502436 | 0.001190 | 0.001186 | 0.001250 |
| is_output_streamable.test | RUN | 0.188079 | 0.912045 | 0.726476 | 0.001132 | 0.001230 | 0.001279 |
| variant_json_value_from.test | RUN | 0.276746 | 0.725737 | 1.010395 | 0.001255 | 0.001151 | 0.001179 |
| variant_json_value_to.test | RUN | 0.355164 | 0.990523 | 1.295953 | 0.001288 | 0.001313 | 0.001137 |
| variant_uses_double_storage.test | COMPILE | 0.093831 | 0.208449 | 0.301095 | — | — | — |
| variant_derived_construct2.test | RUN | 0.127583 | 0.348725 | 0.446924 | 0.001188 | 0.001147 | 0.001196 |
| variant_visit_cx.test | COMPILE | 0.086432 | 0.203521 | 0.258483 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.084095 | 0.201006 | 0.249767 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.082415 | 0.193888 | 0.254443 | — | — | — |
| variant_index_type_126.test | RUN | 0.812124 | 1.907473 | 3.782989 | 0.001255 | 0.001160 | 0.001290 |
| variant_index_type_127.test | RUN | 0.811518 | 1.903256 | 3.877682 | 0.001194 | 0.001147 | 0.001200 |
| variant_index_type_128.test | RUN | 0.826907 | 1.933153 | 3.886948 | 0.001137 | 0.001250 | 0.001105 |
| variant_index_type_129.test | RUN | 0.825279 | 1.953360 | 3.869957 | 0.001305 | 0.001095 | 0.001174 |
| variant_index_type_254.test | RUN | 2.934406 | 7.718914 | 12.436378 | 0.001136 | 0.001282 | 0.001060 |
| variant_index_type_255.test | RUN | 2.942143 | 7.659482 | 12.332167 | 0.001156 | 0.001035 | 0.001115 |
| variant_index_type_256.test | RUN | 2.961311 | 7.882071 | 12.596955 | 0.001151 | 0.001312 | 0.001315 |
| variant_index_type_257.test | RUN | 3.005211 | 8.015339 | 12.650496 | 0.001242 | 0.001187 | 0.001166 |
| variant_default_construct_cx_2.test | COMPILE | 0.087067 | 0.195963 | 0.258951 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.082581 | 0.197660 | 0.258756 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.085418 | 0.192255 | 0.256347 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.082626 | 0.199444 | 0.253448 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.085391 | 0.195658 | 0.255829 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.082814 | 0.195140 | 0.253954 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.077126 | 0.174127 | 0.186687 | — | — | — |
| variant_issue_55.test | RUN | 0.116329 | 0.331991 | 0.380905 | 0.000850 | 0.000855 | 0.000827 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.986×, 0.983× | 0.997× |
| clang | 0.993× | 0.994×, 0.991× | 1.019× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000783s | 0.000787s | 0.000769s | byte equality observed |
| quick.test | 10 | 0.000755s | 0.000365s | 0.000763s | byte equality observed |
| variant_alternative.test | 10 | 0.000805s | 0.000839s | 0.000769s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000815s | 0.000775s | 0.000791s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000795s | 0.000797s | 0.000797s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000791s | 0.000778s | 0.000802s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000804s | 0.000818s | 0.000828s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000800s | 0.000813s | 0.000786s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000837s | 0.000817s | 0.000812s | byte equality observed |
| variant_default_construct.test | 10 | 0.000797s | 0.000790s | 0.000761s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000781s | 0.000794s | 0.000783s | byte equality observed |
| variant_destroy.test | 10 | 0.000783s | 0.000799s | 0.000778s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000826s | 0.000786s | 0.000799s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000802s | 0.000833s | 0.000798s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000786s | 0.000798s | 0.000798s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000825s | 0.000841s | 0.000818s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000793s | 0.000803s | 0.000785s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000824s | 0.000813s | 0.000842s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000803s | 0.000775s | 0.000786s | byte equality observed |
| variant_hash.test | 10 | 0.000776s | 0.000777s | 0.000780s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000800s | 0.000797s | 0.000772s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000815s | 0.000811s | 0.000792s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000812s | 0.000799s | 0.000817s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000796s | 0.000803s | 0.000810s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000790s | 0.000784s | 0.000818s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000817s | 0.000797s | 0.000808s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000809s | 0.000825s | 0.000770s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000812s | 0.000814s | 0.000768s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000792s | 0.000774s | 0.000802s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000805s | 0.000797s | 0.000782s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000809s | 0.000810s | 0.000801s | byte equality observed |
| variant_issue_55.test | 10 | 0.000806s | 0.000795s | 0.000807s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000843s | 0.000831s | 0.000800s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000814s | 0.000819s | 0.000805s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000800s | 0.000809s | 0.000772s | byte equality observed |
| variant_many_types.test | 10 | 0.000819s | 0.000813s | 0.000792s | byte equality observed |
| variant_move_assign.test | 10 | 0.000811s | 0.000792s | 0.000774s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000800s | 0.000792s | 0.000794s | byte equality observed |
| variant_move_construct.test | 10 | 0.000809s | 0.000782s | 0.000784s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000828s | 0.000801s | 0.000777s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000822s | 0.000825s | 0.000830s | byte equality observed |
| variant_size.test | 10 | 0.000800s | 0.000817s | 0.000818s | byte equality observed |
| variant_special.test | 10 | 0.000858s | 0.000834s | 0.000815s | byte equality observed |
| variant_subset.test | 10 | 0.000835s | 0.000817s | 0.000826s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000801s | 0.000782s | 0.000767s | byte equality observed |
| variant_swap.test | 10 | 0.000800s | 0.000819s | 0.000779s | byte equality observed |
| variant_trivial.test | 10 | 0.000830s | 0.000845s | 0.000816s | byte equality observed |
| variant_value_assign.test | 10 | 0.000823s | 0.000789s | 0.000806s | byte equality observed |
| variant_value_construct.test | 10 | 0.000821s | 0.000795s | 0.000816s | byte equality observed |
| variant_valueless.test | 10 | 0.000845s | 0.000807s | 0.000838s | byte equality observed |
| variant_visit.test | 10 | 0.000804s | 0.000842s | 0.000813s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000797s | 0.000779s | 0.000801s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000808s | 0.000800s | 0.000795s | byte equality observed |
| variant_visit_r.test | 10 | 0.000804s | 0.000828s | 0.000780s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
