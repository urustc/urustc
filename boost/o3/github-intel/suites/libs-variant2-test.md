# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.099642 | 0.203454 | 0.266477 | 0.001306 | 0.000547 | 0.001257 |
| variant_size.test | RUN | 0.163971 | 0.527514 | 0.522456 | 0.001526 | 0.001362 | 0.001186 |
| variant_alternative.test | RUN | 0.221403 | 1.735862 | 0.934065 | 0.001372 | 0.001382 | 0.001168 |
| variant_holds_alternative.test | RUN | 0.157041 | 0.391653 | 0.532598 | 0.001200 | 0.001228 | 0.001161 |
| variant_holds_alternative_cx.test | COMPILE | 0.101278 | 0.225069 | 0.293311 | — | — | — |
| variant_get_by_index.test | RUN | 0.256391 | 1.927199 | 1.150755 | 0.001442 | 0.001309 | 0.001213 |
| variant_get_by_index_cx.test | COMPILE | 0.103475 | 0.237691 | 0.298899 | — | — | — |
| variant_get_by_type.test | RUN | 0.260784 | 2.031762 | 1.245507 | 0.001512 | 0.001193 | 0.001223 |
| variant_get_by_type_cx.test | COMPILE | 0.093982 | 0.202472 | 0.259907 | — | — | — |
| variant_default_construct.test | RUN | 0.247813 | 1.505836 | 0.999839 | 0.001322 | 0.001218 | 0.001203 |
| variant_default_construct_cx.test | COMPILE | 0.103524 | 0.226259 | 0.301687 | — | — | — |
| variant_copy_construct.test | RUN | 0.389073 | 2.513355 | 1.816045 | 0.001476 | 0.001240 | 0.001176 |
| variant_copy_construct_cx.test | COMPILE | 0.118121 | 0.258252 | 0.345820 | — | — | — |
| variant_move_construct.test | RUN | 0.362276 | 2.144382 | 1.630943 | 0.001402 | 0.001267 | 0.001264 |
| variant_move_construct_cx.test | COMPILE | 0.093709 | 0.209273 | 0.256293 | — | — | — |
| variant_value_construct.test | RUN | 0.189155 | 0.535306 | 0.671585 | 0.001343 | 0.001184 | 0.001283 |
| variant_value_construct_cx.test | COMPILE | 0.106240 | 0.235099 | 0.321769 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.196761 | 0.539550 | 0.703378 | 0.001336 | 0.001194 | 0.001156 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.106076 | 0.235988 | 0.312787 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.194564 | 0.533187 | 0.689008 | 0.001311 | 0.001186 | 0.001340 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.105742 | 0.230065 | 0.311351 | — | — | — |
| variant_copy_assign.test | RUN | 0.266387 | 1.732025 | 1.098062 | 0.001282 | 0.001274 | 0.001213 |
| variant_copy_assign_cx.test | COMPILE | 0.093651 | 0.205437 | 0.251175 | — | — | — |
| variant_move_assign.test | RUN | 0.264004 | 1.705037 | 1.089500 | 0.001459 | 0.001323 | 0.001184 |
| variant_move_assign_cx.test | COMPILE | 0.095007 | 0.203976 | 0.255217 | — | — | — |
| variant_value_assign.test | RUN | 0.200197 | 0.593097 | 0.762398 | 0.001261 | 0.001248 | 0.001308 |
| variant_value_assign_cx.test | COMPILE | 0.092784 | 0.202826 | 0.262378 | — | — | — |
| variant_emplace_index.test | RUN | 0.223106 | 0.711357 | 0.839691 | 0.001570 | 0.001339 | 0.001324 |
| variant_emplace_index_cx.test | COMPILE | 0.092884 | 0.210907 | 0.261206 | — | — | — |
| variant_emplace_type.test | RUN | 0.203883 | 0.593520 | 0.748923 | 0.001172 | 0.001335 | 0.001241 |
| variant_emplace_type_cx.test | COMPILE | 0.092883 | 0.209164 | 0.257451 | — | — | — |
| variant_swap.test | RUN | 0.210371 | 0.744191 | 0.796022 | 0.001390 | 0.001194 | 0.001309 |
| variant_eq_ne.test | RUN | 0.169391 | 0.434942 | 0.571434 | 0.001299 | 0.001180 | 0.001261 |
| variant_eq_ne_cx.test | COMPILE | 0.093087 | 0.207626 | 0.260291 | — | — | — |
| variant_lt_gt.test | RUN | 0.176317 | 0.508259 | 0.597113 | 0.001333 | 0.001241 | 0.001273 |
| variant_lt_gt_cx.test | COMPILE | 0.091630 | 0.201489 | 0.249661 | — | — | — |
| variant_destroy.test | RUN | 0.179919 | 0.500800 | 0.612734 | 0.001504 | 0.001248 | 0.001303 |
| variant_visit.test | RUN | 1.105682 | 3.852308 | 10.433873 | 0.001259 | 0.001375 | 0.001370 |
| variant_convert_construct.test | RUN | 0.227224 | 0.676614 | 0.863016 | 0.001554 | 0.001394 | 0.001150 |
| variant_subset.test | RUN | 0.229974 | 0.715424 | 0.900135 | 0.001389 | 0.001304 | 0.001125 |
| variant_valueless.test | RUN | 0.170904 | 0.463101 | 0.605082 | 0.001138 | 0.001124 | 0.001107 |
| variant_copy_construct_throw.test | RUN | 0.134062 | 0.348667 | 0.415798 | 0.001326 | 0.001252 | 0.001276 |
| variant_move_construct_throw.test | RUN | 0.137632 | 0.341403 | 0.420922 | 0.001343 | 0.001443 | 0.001340 |
| variant_convert_construct_throw.test | RUN | 0.139418 | 0.371750 | 0.454304 | 0.001445 | 0.001255 | 0.001194 |
| variant_copy_assign_throw.test | RUN | 0.136747 | 0.319015 | 0.417475 | 0.001299 | 0.001228 | 0.001272 |
| variant_move_assign_throw.test | RUN | 0.135065 | 0.320845 | 0.429789 | 0.001441 | 0.001380 | 0.001226 |
| variant_get_by_index_nx.test | RUN | 0.323898 | 1.601237 | 1.121102 | 0.001377 | 0.001205 | 0.001264 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.107505 | 0.231208 | 0.312627 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.321149 | 1.815389 | 1.185995 | 0.001268 | 0.001378 | 0.001259 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.094043 | 0.204043 | 0.269067 | — | — | — |
| variant_subset_nx.test | RUN | 0.243353 | 0.686811 | 0.921069 | 0.001372 | 0.001147 | 0.001252 |
| variant_hash.test | RUN | 0.238877 | 0.789166 | 0.845735 | 0.001308 | 0.001300 | 0.001209 |
| variant_trivial.test | RUN | 1.377342 | 4.503259 | 6.137488 | 0.001564 | 0.001296 | 0.001307 |
| variant_special.test | RUN | 1.341880 | 4.876486 | 6.589642 | 0.001877 | 0.001459 | 0.001271 |
| variant_visit_derived.test | RUN | 0.164527 | 0.410638 | 0.625135 | 0.001365 | 0.001369 | 0.001254 |
| variant_many_types.test | RUN | 1.482412 | 6.133089 | 8.729034 | 0.001548 | 0.001398 | 0.001339 |
| variant_visit_r.test | RUN | 0.605000 | 1.929394 | 3.559588 | 0.001092 | 0.001110 | 0.001256 |
| variant_derived_construct.test | COMPILE | 0.098552 | 0.198702 | 0.277243 | — | — | — |
| variant_visit_by_index.test | RUN | 0.214313 | 0.523904 | 0.826599 | 0.001283 | 0.001199 | 0.001460 |
| variant_ostream_insert.test | RUN | 0.153394 | 0.458826 | 0.499897 | 0.001282 | 0.001286 | 0.001155 |
| is_output_streamable.test | RUN | 0.197192 | 0.939426 | 0.788928 | 0.001315 | 0.001301 | 0.001157 |
| variant_json_value_from.test | RUN | 0.298294 | 0.736966 | 0.950951 | 0.001465 | 0.001336 | 0.001197 |
| variant_json_value_to.test | RUN | 0.368700 | 1.022031 | 1.321413 | 0.001412 | 0.001302 | 0.001323 |
| variant_uses_double_storage.test | COMPILE | 0.102500 | 0.216192 | 0.300479 | — | — | — |
| variant_derived_construct2.test | RUN | 0.139734 | 0.352438 | 0.447639 | 0.001160 | 0.001179 | 0.001327 |
| variant_visit_cx.test | COMPILE | 0.095303 | 0.207315 | 0.275250 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.092273 | 0.207096 | 0.256140 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.092671 | 0.202456 | 0.263811 | — | — | — |
| variant_index_type_126.test | RUN | 0.857063 | 2.003559 | 3.875672 | 0.001255 | 0.001293 | 0.001256 |
| variant_index_type_127.test | RUN | 0.876276 | 1.992541 | 3.928755 | 0.001357 | 0.001232 | 0.001140 |
| variant_index_type_128.test | RUN | 0.891379 | 2.036722 | 4.014470 | 0.001376 | 0.001251 | 0.001107 |
| variant_index_type_129.test | RUN | 0.890466 | 1.985962 | 3.985949 | 0.001448 | 0.001249 | 0.001052 |
| variant_index_type_254.test | RUN | 3.107894 | 7.722040 | 12.400207 | 0.001310 | 0.001243 | 0.001594 |
| variant_index_type_255.test | RUN | 3.127715 | 7.831606 | 12.660950 | 0.001236 | 0.001212 | 0.001349 |
| variant_index_type_256.test | RUN | 3.143763 | 7.896993 | 12.657623 | 0.001236 | 0.001283 | 0.001273 |
| variant_index_type_257.test | RUN | 3.204070 | 8.030810 | 12.977536 | 0.001221 | 0.001241 | 0.001240 |
| variant_default_construct_cx_2.test | COMPILE | 0.095820 | 0.218840 | 0.290187 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.085419 | 0.200864 | 0.237996 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.093021 | 0.214900 | 0.264786 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.092200 | 0.198642 | 0.258915 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.091099 | 0.197076 | 0.256977 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.091605 | 0.196231 | 0.249250 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.085280 | 0.150563 | 0.189508 | — | — | — |
| variant_issue_55.test | RUN | 0.124550 | 0.347011 | 0.376155 | 0.001010 | 0.000980 | 0.000847 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.993×, 0.985× | 0.996× |
| clang | 0.997× | 0.995×, 0.999× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000789s | 0.000806s | 0.000787s | byte equality observed |
| quick.test | 10 | 0.000781s | 0.000363s | 0.000789s | byte equality observed |
| variant_alternative.test | 10 | 0.000791s | 0.000789s | 0.000760s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000809s | 0.000776s | 0.000799s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000816s | 0.000829s | 0.000799s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000800s | 0.000807s | 0.000816s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000784s | 0.000811s | 0.000807s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000799s | 0.000826s | 0.000768s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000803s | 0.000789s | 0.000822s | byte equality observed |
| variant_default_construct.test | 10 | 0.000811s | 0.000819s | 0.000782s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000799s | 0.000775s | 0.000793s | byte equality observed |
| variant_destroy.test | 10 | 0.000814s | 0.000783s | 0.000783s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000819s | 0.000801s | 0.000818s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000814s | 0.000777s | 0.000801s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000780s | 0.000793s | 0.000814s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000849s | 0.000865s | 0.000817s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000800s | 0.000816s | 0.000809s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000837s | 0.000828s | 0.000834s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000811s | 0.000786s | 0.000834s | byte equality observed |
| variant_hash.test | 10 | 0.000807s | 0.000810s | 0.000812s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000809s | 0.000826s | 0.000813s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000808s | 0.000808s | 0.000819s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000796s | 0.000810s | 0.000804s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000814s | 0.000794s | 0.000810s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000804s | 0.000793s | 0.000847s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000782s | 0.000830s | 0.000830s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000800s | 0.000805s | 0.000825s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000801s | 0.000788s | 0.000798s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000799s | 0.000786s | 0.000811s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000818s | 0.000814s | 0.000830s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000799s | 0.000820s | 0.000796s | byte equality observed |
| variant_issue_55.test | 10 | 0.000813s | 0.000824s | 0.000802s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000846s | 0.000845s | 0.000818s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000825s | 0.000839s | 0.000822s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000811s | 0.000779s | 0.000789s | byte equality observed |
| variant_many_types.test | 10 | 0.000844s | 0.000810s | 0.000812s | byte equality observed |
| variant_move_assign.test | 10 | 0.000830s | 0.000810s | 0.000804s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000832s | 0.000817s | 0.000821s | byte equality observed |
| variant_move_construct.test | 10 | 0.000827s | 0.000822s | 0.000803s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000831s | 0.000803s | 0.000810s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000806s | 0.000836s | 0.000816s | byte equality observed |
| variant_size.test | 10 | 0.000773s | 0.000771s | 0.000770s | byte equality observed |
| variant_special.test | 10 | 0.000833s | 0.000830s | 0.000822s | byte equality observed |
| variant_subset.test | 10 | 0.000806s | 0.000832s | 0.000823s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000796s | 0.000783s | 0.000796s | byte equality observed |
| variant_swap.test | 10 | 0.000792s | 0.000796s | 0.000780s | byte equality observed |
| variant_trivial.test | 10 | 0.000829s | 0.000847s | 0.000826s | byte equality observed |
| variant_value_assign.test | 10 | 0.000796s | 0.000799s | 0.000803s | byte equality observed |
| variant_value_construct.test | 10 | 0.000806s | 0.000803s | 0.000811s | byte equality observed |
| variant_valueless.test | 10 | 0.000825s | 0.000862s | 0.000817s | byte equality observed |
| variant_visit.test | 10 | 0.000806s | 0.000820s | 0.000823s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000792s | 0.000810s | 0.000765s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000806s | 0.000781s | 0.000790s | byte equality observed |
| variant_visit_r.test | 10 | 0.000788s | 0.000815s | 0.000791s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
