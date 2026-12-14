# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.094703 | 0.213495 | 0.287687 | 0.001260 | 0.000585 | 0.001283 |
| variant_size.test | RUN | 0.155126 | 0.528969 | 0.542012 | 0.001194 | 0.001285 | 0.001331 |
| variant_alternative.test | RUN | 0.209752 | 1.767675 | 0.963527 | 0.001227 | 0.001393 | 0.001243 |
| variant_holds_alternative.test | RUN | 0.145520 | 0.396414 | 0.538378 | 0.001198 | 0.001360 | 0.001191 |
| variant_holds_alternative_cx.test | COMPILE | 0.093208 | 0.224869 | 0.311087 | — | — | — |
| variant_get_by_index.test | RUN | 0.242433 | 1.887560 | 1.172809 | 0.001206 | 0.001275 | 0.001324 |
| variant_get_by_index_cx.test | COMPILE | 0.097685 | 0.238977 | 0.313740 | — | — | — |
| variant_get_by_type.test | RUN | 0.248522 | 2.070348 | 1.269192 | 0.001283 | 0.001204 | 0.001233 |
| variant_get_by_type_cx.test | COMPILE | 0.088057 | 0.209600 | 0.254381 | — | — | — |
| variant_default_construct.test | RUN | 0.236178 | 1.497243 | 1.030689 | 0.001136 | 0.001223 | 0.001254 |
| variant_default_construct_cx.test | COMPILE | 0.083435 | 0.228221 | 0.296842 | — | — | — |
| variant_copy_construct.test | RUN | 0.322507 | 2.548303 | 1.842295 | 0.001399 | 0.001345 | 0.001465 |
| variant_copy_construct_cx.test | COMPILE | 0.109872 | 0.257267 | 0.372378 | — | — | — |
| variant_move_construct.test | RUN | 0.346842 | 2.145904 | 1.679472 | 0.001288 | 0.001210 | 0.001212 |
| variant_move_construct_cx.test | COMPILE | 0.077426 | 0.210199 | 0.264497 | — | — | — |
| variant_value_construct.test | RUN | 0.182307 | 0.534488 | 0.703247 | 0.001363 | 0.001303 | 0.001337 |
| variant_value_construct_cx.test | COMPILE | 0.085545 | 0.240124 | 0.313894 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.160368 | 0.541546 | 0.711706 | 0.001048 | 0.001163 | 0.001198 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.098771 | 0.239280 | 0.323631 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.182441 | 0.532725 | 0.673671 | 0.001326 | 0.001214 | 0.001261 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.081788 | 0.239287 | 0.324895 | — | — | — |
| variant_copy_assign.test | RUN | 0.252964 | 1.735591 | 1.113640 | 0.001290 | 0.001471 | 0.001296 |
| variant_copy_assign_cx.test | COMPILE | 0.079160 | 0.204662 | 0.252845 | — | — | — |
| variant_move_assign.test | RUN | 0.250063 | 1.749329 | 1.100725 | 0.001146 | 0.001275 | 0.001194 |
| variant_move_assign_cx.test | COMPILE | 0.088284 | 0.203816 | 0.257940 | — | — | — |
| variant_value_assign.test | RUN | 0.190284 | 0.592679 | 0.753164 | 0.001097 | 0.001348 | 0.001474 |
| variant_value_assign_cx.test | COMPILE | 0.088166 | 0.206275 | 0.263640 | — | — | — |
| variant_emplace_index.test | RUN | 0.216665 | 0.702303 | 0.844783 | 0.001253 | 0.001362 | 0.001180 |
| variant_emplace_index_cx.test | COMPILE | 0.085728 | 0.207051 | 0.267607 | — | — | — |
| variant_emplace_type.test | RUN | 0.194246 | 0.598834 | 0.753744 | 0.001302 | 0.001232 | 0.001421 |
| variant_emplace_type_cx.test | COMPILE | 0.089363 | 0.203515 | 0.266145 | — | — | — |
| variant_swap.test | RUN | 0.199826 | 0.746711 | 0.799167 | 0.001195 | 0.001268 | 0.000924 |
| variant_eq_ne.test | RUN | 0.162650 | 0.451775 | 0.569724 | 0.001186 | 0.001321 | 0.001180 |
| variant_eq_ne_cx.test | COMPILE | 0.088665 | 0.200043 | 0.266320 | — | — | — |
| variant_lt_gt.test | RUN | 0.164250 | 0.509349 | 0.596332 | 0.001249 | 0.001451 | 0.001279 |
| variant_lt_gt_cx.test | COMPILE | 0.087201 | 0.208543 | 0.248304 | — | — | — |
| variant_destroy.test | RUN | 0.172727 | 0.504835 | 0.618765 | 0.001314 | 0.001333 | 0.001291 |
| variant_visit.test | RUN | 1.053587 | 3.899094 | 10.571449 | 0.001103 | 0.001312 | 0.001236 |
| variant_convert_construct.test | RUN | 0.216502 | 0.671664 | 0.842351 | 0.001187 | 0.001263 | 0.001145 |
| variant_subset.test | RUN | 0.218104 | 0.741344 | 0.914325 | 0.001287 | 0.001289 | 0.001183 |
| variant_valueless.test | RUN | 0.159844 | 0.455444 | 0.616380 | 0.001302 | 0.001392 | 0.001245 |
| variant_copy_construct_throw.test | RUN | 0.129650 | 0.338005 | 0.422246 | 0.001181 | 0.001360 | 0.001318 |
| variant_move_construct_throw.test | RUN | 0.127220 | 0.338327 | 0.424636 | 0.001361 | 0.001383 | 0.001322 |
| variant_convert_construct_throw.test | RUN | 0.131700 | 0.363244 | 0.454104 | 0.001109 | 0.001201 | 0.001263 |
| variant_copy_assign_throw.test | RUN | 0.124302 | 0.322540 | 0.418237 | 0.001179 | 0.001296 | 0.001082 |
| variant_move_assign_throw.test | RUN | 0.128536 | 0.320994 | 0.423614 | 0.001305 | 0.001358 | 0.001233 |
| variant_get_by_index_nx.test | RUN | 0.307986 | 1.614520 | 1.130355 | 0.001222 | 0.001256 | 0.001173 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.099440 | 0.228982 | 0.312110 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.308335 | 1.836137 | 1.225169 | 0.001237 | 0.001224 | 0.001253 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.089094 | 0.207304 | 0.243974 | — | — | — |
| variant_subset_nx.test | RUN | 0.233019 | 0.698751 | 0.930459 | 0.001288 | 0.001352 | 0.001342 |
| variant_hash.test | RUN | 0.228124 | 0.797168 | 0.858962 | 0.001280 | 0.001284 | 0.001194 |
| variant_trivial.test | RUN | 1.323910 | 4.554815 | 6.346866 | 0.001260 | 0.001334 | 0.001104 |
| variant_special.test | RUN | 1.287149 | 4.886856 | 6.615733 | 0.001554 | 0.001430 | 0.001295 |
| variant_visit_derived.test | RUN | 0.155743 | 0.412241 | 0.627018 | 0.001312 | 0.001389 | 0.001308 |
| variant_many_types.test | RUN | 1.403959 | 6.231903 | 8.913171 | 0.001241 | 0.001313 | 0.001074 |
| variant_visit_r.test | RUN | 0.562754 | 1.950385 | 3.506115 | 0.001239 | 0.001148 | 0.001281 |
| variant_derived_construct.test | COMPILE | 0.091209 | 0.210282 | 0.267635 | — | — | — |
| variant_visit_by_index.test | RUN | 0.206440 | 0.534994 | 0.815438 | 0.001140 | 0.001300 | 0.001208 |
| variant_ostream_insert.test | RUN | 0.154700 | 0.474323 | 0.538709 | 0.001565 | 0.001336 | 0.001373 |
| is_output_streamable.test | RUN | 0.187393 | 0.917054 | 0.734078 | 0.001243 | 0.001359 | 0.001492 |
| variant_json_value_from.test | RUN | 0.296862 | 0.753524 | 0.937704 | 0.001205 | 0.001371 | 0.001317 |
| variant_json_value_to.test | RUN | 0.354482 | 1.020335 | 1.254648 | 0.001440 | 0.001199 | 0.001114 |
| variant_uses_double_storage.test | COMPILE | 0.099002 | 0.215917 | 0.301992 | — | — | — |
| variant_derived_construct2.test | RUN | 0.132776 | 0.359060 | 0.457163 | 0.001224 | 0.001213 | 0.001225 |
| variant_visit_cx.test | COMPILE | 0.093848 | 0.202561 | 0.245044 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.089100 | 0.202624 | 0.259553 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.091359 | 0.200627 | 0.254140 | — | — | — |
| variant_index_type_126.test | RUN | 0.835617 | 1.983989 | 3.813878 | 0.001321 | 0.001249 | 0.001288 |
| variant_index_type_127.test | RUN | 0.836317 | 1.976571 | 3.839041 | 0.001164 | 0.001294 | 0.001170 |
| variant_index_type_128.test | RUN | 0.862149 | 2.022503 | 3.957227 | 0.001164 | 0.001253 | 0.001118 |
| variant_index_type_129.test | RUN | 0.853950 | 2.036333 | 3.933736 | 0.001208 | 0.001309 | 0.001153 |
| variant_index_type_254.test | RUN | 2.982523 | 7.885361 | 12.452620 | 0.001156 | 0.001190 | 0.001308 |
| variant_index_type_255.test | RUN | 3.015018 | 7.888874 | 12.575692 | 0.001183 | 0.001250 | 0.001428 |
| variant_index_type_256.test | RUN | 3.045189 | 8.172227 | 12.894572 | 0.001274 | 0.001329 | 0.001376 |
| variant_index_type_257.test | RUN | 3.057457 | 8.312734 | 12.983226 | 0.001218 | 0.000923 | 0.001235 |
| variant_default_construct_cx_2.test | COMPILE | 0.092621 | 0.202392 | 0.269542 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.091109 | 0.199229 | 0.263209 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.089821 | 0.198857 | 0.257795 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.088379 | 0.201638 | 0.257790 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.089468 | 0.202114 | 0.258850 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088734 | 0.198907 | 0.260510 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.075099 | 0.198276 | 0.243361 | — | — | — |
| variant_issue_55.test | RUN | 0.136844 | 0.382889 | 0.386654 | 0.000916 | 0.000968 | 0.000912 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.996×, 0.985× | 1.009× |
| clang | 0.997× | 1.009×, 0.985× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000777s | 0.000805s | 0.000826s | byte equality observed |
| quick.test | 10 | 0.000782s | 0.000352s | 0.000824s | byte equality observed |
| variant_alternative.test | 10 | 0.000782s | 0.000806s | 0.000805s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000815s | 0.000793s | 0.000803s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000811s | 0.000802s | 0.000819s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000827s | 0.000809s | 0.000818s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000826s | 0.000814s | 0.000810s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000820s | 0.000797s | 0.000797s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000817s | 0.000794s | 0.000810s | byte equality observed |
| variant_default_construct.test | 10 | 0.000810s | 0.000806s | 0.000801s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000793s | 0.000785s | 0.000796s | byte equality observed |
| variant_destroy.test | 10 | 0.000784s | 0.000799s | 0.000808s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000823s | 0.000825s | 0.000807s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000810s | 0.000829s | 0.000804s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000805s | 0.000793s | 0.000780s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000822s | 0.000833s | 0.000838s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000835s | 0.000771s | 0.000779s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000845s | 0.000812s | 0.000804s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000821s | 0.000790s | 0.000781s | byte equality observed |
| variant_hash.test | 10 | 0.000815s | 0.000786s | 0.000782s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000798s | 0.000798s | 0.000793s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000789s | 0.000793s | 0.000793s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000822s | 0.000830s | 0.000809s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000812s | 0.000795s | 0.000817s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000789s | 0.000792s | 0.000800s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000795s | 0.000781s | 0.000794s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000794s | 0.000802s | 0.000798s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000804s | 0.000789s | 0.000783s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000808s | 0.000800s | 0.000799s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000818s | 0.000830s | 0.000812s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000814s | 0.000817s | 0.000796s | byte equality observed |
| variant_issue_55.test | 10 | 0.000795s | 0.000821s | 0.000829s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000825s | 0.000835s | 0.000828s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000819s | 0.000858s | 0.000800s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000783s | 0.000816s | 0.000804s | byte equality observed |
| variant_many_types.test | 10 | 0.000815s | 0.000828s | 0.000824s | byte equality observed |
| variant_move_assign.test | 10 | 0.000798s | 0.000839s | 0.000823s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000808s | 0.000821s | 0.000829s | byte equality observed |
| variant_move_construct.test | 10 | 0.000794s | 0.000788s | 0.000813s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000806s | 0.000813s | 0.000829s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000814s | 0.000840s | 0.000831s | byte equality observed |
| variant_size.test | 10 | 0.000769s | 0.000803s | 0.000818s | byte equality observed |
| variant_special.test | 10 | 0.000827s | 0.000858s | 0.000859s | byte equality observed |
| variant_subset.test | 10 | 0.000829s | 0.000796s | 0.000851s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000769s | 0.000792s | 0.000787s | byte equality observed |
| variant_swap.test | 10 | 0.000790s | 0.000832s | 0.000803s | byte equality observed |
| variant_trivial.test | 10 | 0.000826s | 0.000830s | 0.000804s | byte equality observed |
| variant_value_assign.test | 10 | 0.000812s | 0.000785s | 0.000801s | byte equality observed |
| variant_value_construct.test | 10 | 0.000810s | 0.000782s | 0.000774s | byte equality observed |
| variant_valueless.test | 10 | 0.000822s | 0.000824s | 0.000820s | byte equality observed |
| variant_visit.test | 10 | 0.000825s | 0.000790s | 0.000776s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000792s | 0.000772s | 0.000794s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000782s | 0.000775s | 0.000786s | byte equality observed |
| variant_visit_r.test | 10 | 0.000764s | 0.000761s | 0.000773s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
