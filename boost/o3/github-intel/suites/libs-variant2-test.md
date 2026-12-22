# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.095201 | 0.216425 | 0.265255 | 0.001134 | 0.000676 | 0.001250 |
| variant_size.test | RUN | 0.164714 | 0.544355 | 0.531185 | 0.001207 | 0.001537 | 0.001179 |
| variant_alternative.test | RUN | 0.220030 | 1.788682 | 0.945910 | 0.001300 | 0.001562 | 0.001191 |
| variant_holds_alternative.test | RUN | 0.159400 | 0.408948 | 0.543194 | 0.001216 | 0.001345 | 0.001330 |
| variant_holds_alternative_cx.test | COMPILE | 0.098330 | 0.233026 | 0.292935 | — | — | — |
| variant_get_by_index.test | RUN | 0.256322 | 1.973761 | 1.157482 | 0.001283 | 0.001534 | 0.001422 |
| variant_get_by_index_cx.test | COMPILE | 0.102591 | 0.243810 | 0.309323 | — | — | — |
| variant_get_by_type.test | RUN | 0.266872 | 2.123068 | 1.256867 | 0.001362 | 0.001370 | 0.001181 |
| variant_get_by_type_cx.test | COMPILE | 0.089127 | 0.204751 | 0.261088 | — | — | — |
| variant_default_construct.test | RUN | 0.248284 | 1.532147 | 1.002260 | 0.001149 | 0.001590 | 0.001288 |
| variant_default_construct_cx.test | COMPILE | 0.095483 | 0.236630 | 0.306522 | — | — | — |
| variant_copy_construct.test | RUN | 0.384006 | 2.555551 | 1.836831 | 0.001147 | 0.001533 | 0.001318 |
| variant_copy_construct_cx.test | COMPILE | 0.110634 | 0.263246 | 0.354468 | — | — | — |
| variant_move_construct.test | RUN | 0.354549 | 2.243249 | 1.653100 | 0.001044 | 0.001181 | 0.001214 |
| variant_move_construct_cx.test | COMPILE | 0.089544 | 0.214636 | 0.257687 | — | — | — |
| variant_value_construct.test | RUN | 0.197283 | 0.557901 | 0.672713 | 0.001169 | 0.001402 | 0.001278 |
| variant_value_construct_cx.test | COMPILE | 0.103099 | 0.248561 | 0.329648 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.196965 | 0.562141 | 0.681971 | 0.001296 | 0.001568 | 0.001135 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.101628 | 0.245366 | 0.311991 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.197182 | 0.558021 | 0.685712 | 0.001210 | 0.001614 | 0.001123 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.103378 | 0.244238 | 0.311847 | — | — | — |
| variant_copy_assign.test | RUN | 0.269195 | 1.792853 | 1.107426 | 0.001200 | 0.001500 | 0.001237 |
| variant_copy_assign_cx.test | COMPILE | 0.092564 | 0.210986 | 0.255474 | — | — | — |
| variant_move_assign.test | RUN | 0.265885 | 1.770944 | 1.089637 | 0.001392 | 0.001460 | 0.001140 |
| variant_move_assign_cx.test | COMPILE | 0.092978 | 0.210529 | 0.260879 | — | — | — |
| variant_value_assign.test | RUN | 0.199551 | 0.618652 | 0.752184 | 0.001188 | 0.001504 | 0.001132 |
| variant_value_assign_cx.test | COMPILE | 0.092701 | 0.208324 | 0.265183 | — | — | — |
| variant_emplace_index.test | RUN | 0.223118 | 0.719599 | 0.817708 | 0.001151 | 0.001561 | 0.001321 |
| variant_emplace_index_cx.test | COMPILE | 0.091437 | 0.213031 | 0.259050 | — | — | — |
| variant_emplace_type.test | RUN | 0.203007 | 0.611294 | 0.729971 | 0.001162 | 0.001497 | 0.001198 |
| variant_emplace_type_cx.test | COMPILE | 0.090847 | 0.210929 | 0.265360 | — | — | — |
| variant_swap.test | RUN | 0.212299 | 0.763294 | 0.801409 | 0.001181 | 0.001560 | 0.001168 |
| variant_eq_ne.test | RUN | 0.167453 | 0.449718 | 0.560740 | 0.001196 | 0.001511 | 0.001139 |
| variant_eq_ne_cx.test | COMPILE | 0.092677 | 0.208795 | 0.250067 | — | — | — |
| variant_lt_gt.test | RUN | 0.186057 | 0.520446 | 0.585964 | 0.001387 | 0.001345 | 0.001139 |
| variant_lt_gt_cx.test | COMPILE | 0.087424 | 0.204633 | 0.251649 | — | — | — |
| variant_destroy.test | RUN | 0.174593 | 0.514093 | 0.615960 | 0.001114 | 0.001404 | 0.001137 |
| variant_visit.test | RUN | 1.064233 | 4.027821 | 10.531059 | 0.001327 | 0.001396 | 0.001224 |
| variant_convert_construct.test | RUN | 0.230134 | 0.684798 | 0.856001 | 0.001276 | 0.001493 | 0.001256 |
| variant_subset.test | RUN | 0.234162 | 0.732781 | 0.900570 | 0.001260 | 0.001261 | 0.001267 |
| variant_valueless.test | RUN | 0.171899 | 0.484192 | 0.598877 | 0.001139 | 0.001402 | 0.001165 |
| variant_copy_construct_throw.test | RUN | 0.134495 | 0.348754 | 0.421435 | 0.001240 | 0.001445 | 0.001225 |
| variant_move_construct_throw.test | RUN | 0.136547 | 0.351231 | 0.417262 | 0.001209 | 0.001591 | 0.001146 |
| variant_convert_construct_throw.test | RUN | 0.137819 | 0.379213 | 0.439010 | 0.001211 | 0.001387 | 0.001166 |
| variant_copy_assign_throw.test | RUN | 0.131685 | 0.330652 | 0.426691 | 0.001154 | 0.001418 | 0.001249 |
| variant_move_assign_throw.test | RUN | 0.131426 | 0.330981 | 0.430027 | 0.001207 | 0.001426 | 0.001218 |
| variant_get_by_index_nx.test | RUN | 0.318220 | 1.672465 | 1.119456 | 0.001167 | 0.001467 | 0.001197 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.101015 | 0.245588 | 0.296916 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.330243 | 1.860951 | 1.210771 | 0.001225 | 0.001510 | 0.001302 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.090119 | 0.210832 | 0.253630 | — | — | — |
| variant_subset_nx.test | RUN | 0.245622 | 0.699015 | 0.913239 | 0.001413 | 0.001375 | 0.001242 |
| variant_hash.test | RUN | 0.237122 | 0.827395 | 0.840248 | 0.001426 | 0.001583 | 0.001296 |
| variant_trivial.test | RUN | 1.363155 | 4.689432 | 6.225547 | 0.001228 | 0.001448 | 0.001177 |
| variant_special.test | RUN | 1.338104 | 5.038956 | 6.598247 | 0.001610 | 0.001582 | 0.001338 |
| variant_visit_derived.test | RUN | 0.159753 | 0.423846 | 0.622262 | 0.001361 | 0.001510 | 0.001201 |
| variant_many_types.test | RUN | 1.373457 | 6.436088 | 8.789917 | 0.001243 | 0.001583 | 0.001199 |
| variant_visit_r.test | RUN | 0.586512 | 2.017367 | 3.506159 | 0.001370 | 0.001251 | 0.001143 |
| variant_derived_construct.test | COMPILE | 0.093883 | 0.201716 | 0.281645 | — | — | — |
| variant_visit_by_index.test | RUN | 0.219417 | 0.550699 | 0.819381 | 0.001176 | 0.001350 | 0.001024 |
| variant_ostream_insert.test | RUN | 0.172357 | 0.473429 | 0.502573 | 0.001457 | 0.001459 | 0.001344 |
| is_output_streamable.test | RUN | 0.191702 | 0.936850 | 0.790066 | 0.001266 | 0.001404 | 0.001288 |
| variant_json_value_from.test | RUN | 0.301576 | 0.765778 | 0.942632 | 0.001273 | 0.001530 | 0.001306 |
| variant_json_value_to.test | RUN | 0.374109 | 1.042059 | 1.318749 | 0.001420 | 0.001566 | 0.001200 |
| variant_uses_double_storage.test | COMPILE | 0.101216 | 0.222445 | 0.294721 | — | — | — |
| variant_derived_construct2.test | RUN | 0.137191 | 0.371680 | 0.440309 | 0.001205 | 0.001455 | 0.001184 |
| variant_visit_cx.test | COMPILE | 0.093422 | 0.207566 | 0.266458 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.091086 | 0.208710 | 0.247734 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.093177 | 0.207868 | 0.259736 | — | — | — |
| variant_index_type_126.test | RUN | 0.834999 | 2.052936 | 3.762818 | 0.001072 | 0.001331 | 0.001210 |
| variant_index_type_127.test | RUN | 0.844586 | 2.061415 | 3.898528 | 0.001498 | 0.001506 | 0.001121 |
| variant_index_type_128.test | RUN | 0.865311 | 2.093211 | 3.905610 | 0.001299 | 0.001368 | 0.001155 |
| variant_index_type_129.test | RUN | 0.868508 | 2.121776 | 3.973849 | 0.001210 | 0.001536 | 0.001231 |
| variant_index_type_254.test | RUN | 2.982967 | 8.118370 | 12.379692 | 0.001338 | 0.001508 | 0.001411 |
| variant_index_type_255.test | RUN | 3.013552 | 8.228778 | 12.551759 | 0.001144 | 0.001218 | 0.001110 |
| variant_index_type_256.test | RUN | 3.037186 | 8.278841 | 12.606474 | 0.001253 | 0.001541 | 0.001187 |
| variant_index_type_257.test | RUN | 3.034131 | 8.406249 | 12.775818 | 0.001185 | 0.000935 | 0.001229 |
| variant_default_construct_cx_2.test | COMPILE | 0.086922 | 0.202064 | 0.244918 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.087749 | 0.208618 | 0.256284 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.083637 | 0.208160 | 0.277252 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.085642 | 0.209510 | 0.259238 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.085716 | 0.205957 | 0.257131 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.084095 | 0.203487 | 0.230178 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.077358 | 0.173316 | 0.193630 | — | — | — |
| variant_issue_55.test | RUN | 0.114910 | 0.390231 | 0.412659 | 0.000848 | 0.000997 | 0.000844 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.982×, 0.997× | 1.003× |
| clang | 0.997× | 0.995×, 1.000× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000795s | 0.000791s | 0.000787s | byte equality observed |
| quick.test | 10 | 0.000790s | 0.000362s | 0.000775s | byte equality observed |
| variant_alternative.test | 10 | 0.000793s | 0.000798s | 0.000793s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000794s | 0.000807s | 0.000834s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000842s | 0.000837s | 0.000810s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000797s | 0.000827s | 0.000830s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000826s | 0.000812s | 0.000837s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000816s | 0.000798s | 0.000790s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000843s | 0.000817s | 0.000816s | byte equality observed |
| variant_default_construct.test | 10 | 0.000823s | 0.000789s | 0.000807s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000808s | 0.000782s | 0.000785s | byte equality observed |
| variant_destroy.test | 10 | 0.000810s | 0.000769s | 0.000797s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000804s | 0.000809s | 0.000808s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000810s | 0.000807s | 0.000797s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000793s | 0.000788s | 0.000826s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000857s | 0.000871s | 0.000882s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000806s | 0.000815s | 0.000814s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000846s | 0.000824s | 0.000823s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000816s | 0.000834s | 0.000790s | byte equality observed |
| variant_hash.test | 10 | 0.000800s | 0.000833s | 0.000789s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000788s | 0.000826s | 0.000789s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000812s | 0.000796s | 0.000816s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000820s | 0.000796s | 0.000821s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000805s | 0.000784s | 0.000828s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000790s | 0.000809s | 0.000808s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000792s | 0.000808s | 0.000802s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000815s | 0.000811s | 0.000807s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000785s | 0.000813s | 0.000819s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000808s | 0.000805s | 0.000819s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000815s | 0.000808s | 0.000801s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000809s | 0.000785s | 0.000822s | byte equality observed |
| variant_issue_55.test | 10 | 0.000808s | 0.000800s | 0.000809s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000819s | 0.000834s | 0.000840s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000823s | 0.000842s | 0.000849s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000800s | 0.000807s | 0.000798s | byte equality observed |
| variant_many_types.test | 10 | 0.000835s | 0.000806s | 0.000834s | byte equality observed |
| variant_move_assign.test | 10 | 0.000827s | 0.000796s | 0.000829s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000812s | 0.000801s | 0.000844s | byte equality observed |
| variant_move_construct.test | 10 | 0.000803s | 0.000788s | 0.000813s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000812s | 0.000812s | 0.000828s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000826s | 0.000838s | 0.000845s | byte equality observed |
| variant_size.test | 10 | 0.000808s | 0.000787s | 0.000802s | byte equality observed |
| variant_special.test | 10 | 0.000866s | 0.000847s | 0.000840s | byte equality observed |
| variant_subset.test | 10 | 0.000843s | 0.000820s | 0.000851s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000816s | 0.000829s | 0.000829s | byte equality observed |
| variant_swap.test | 10 | 0.000817s | 0.000823s | 0.000791s | byte equality observed |
| variant_trivial.test | 10 | 0.000845s | 0.000836s | 0.000817s | byte equality observed |
| variant_value_assign.test | 10 | 0.000804s | 0.000788s | 0.000807s | byte equality observed |
| variant_value_construct.test | 10 | 0.000809s | 0.000793s | 0.000798s | byte equality observed |
| variant_valueless.test | 10 | 0.000824s | 0.000823s | 0.000817s | byte equality observed |
| variant_visit.test | 10 | 0.000819s | 0.000806s | 0.000811s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000794s | 0.000790s | 0.000802s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000820s | 0.000772s | 0.000820s | byte equality observed |
| variant_visit_r.test | 10 | 0.000794s | 0.000795s | 0.000787s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
