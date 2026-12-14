# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.097851 | 0.210289 | 0.280620 | 0.001286 | 0.000521 | 0.001395 |
| variant_size.test | RUN | 0.158201 | 0.523996 | 0.561671 | 0.001235 | 0.001190 | 0.001316 |
| variant_alternative.test | RUN | 0.216790 | 1.745171 | 0.979572 | 0.001212 | 0.001287 | 0.001338 |
| variant_holds_alternative.test | RUN | 0.151998 | 0.389491 | 0.529222 | 0.001181 | 0.001228 | 0.001160 |
| variant_holds_alternative_cx.test | COMPILE | 0.100812 | 0.225412 | 0.297548 | — | — | — |
| variant_get_by_index.test | RUN | 0.245440 | 1.910430 | 1.171516 | 0.001280 | 0.001450 | 0.001458 |
| variant_get_by_index_cx.test | COMPILE | 0.101880 | 0.232858 | 0.317463 | — | — | — |
| variant_get_by_type.test | RUN | 0.256904 | 2.050841 | 1.280377 | 0.001429 | 0.001285 | 0.001466 |
| variant_get_by_type_cx.test | COMPILE | 0.091875 | 0.203020 | 0.270671 | — | — | — |
| variant_default_construct.test | RUN | 0.241578 | 1.500047 | 1.009421 | 0.001267 | 0.001181 | 0.001234 |
| variant_default_construct_cx.test | COMPILE | 0.102396 | 0.227526 | 0.307369 | — | — | — |
| variant_copy_construct.test | RUN | 0.383448 | 2.545296 | 1.853295 | 0.001223 | 0.001245 | 0.001232 |
| variant_copy_construct_cx.test | COMPILE | 0.114725 | 0.255572 | 0.384329 | — | — | — |
| variant_move_construct.test | RUN | 0.348909 | 2.153998 | 1.679331 | 0.001300 | 0.001226 | 0.001181 |
| variant_move_construct_cx.test | COMPILE | 0.089437 | 0.202407 | 0.283186 | — | — | — |
| variant_value_construct.test | RUN | 0.189504 | 0.534489 | 0.693101 | 0.001397 | 0.001363 | 0.001261 |
| variant_value_construct_cx.test | COMPILE | 0.107074 | 0.234651 | 0.330903 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.197065 | 0.531933 | 0.710982 | 0.001293 | 0.001274 | 0.001344 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.103743 | 0.237337 | 0.315142 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.188075 | 0.537432 | 0.693478 | 0.001157 | 0.001384 | 0.001167 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.104757 | 0.232480 | 0.321372 | — | — | — |
| variant_copy_assign.test | RUN | 0.259131 | 1.737146 | 1.106429 | 0.001296 | 0.001370 | 0.001250 |
| variant_copy_assign_cx.test | COMPILE | 0.091620 | 0.207008 | 0.255393 | — | — | — |
| variant_move_assign.test | RUN | 0.257462 | 1.735538 | 1.127591 | 0.001350 | 0.001241 | 0.001347 |
| variant_move_assign_cx.test | COMPILE | 0.089502 | 0.205893 | 0.262452 | — | — | — |
| variant_value_assign.test | RUN | 0.195465 | 0.597544 | 0.785707 | 0.001305 | 0.001276 | 0.001098 |
| variant_value_assign_cx.test | COMPILE | 0.092105 | 0.205026 | 0.271508 | — | — | — |
| variant_emplace_index.test | RUN | 0.221146 | 0.687205 | 0.845020 | 0.001273 | 0.001266 | 0.001233 |
| variant_emplace_index_cx.test | COMPILE | 0.091063 | 0.203969 | 0.263636 | — | — | — |
| variant_emplace_type.test | RUN | 0.204670 | 0.597936 | 0.750509 | 0.001278 | 0.001264 | 0.001295 |
| variant_emplace_type_cx.test | COMPILE | 0.092646 | 0.206692 | 0.265114 | — | — | — |
| variant_swap.test | RUN | 0.212471 | 0.747440 | 0.819646 | 0.001207 | 0.001233 | 0.001191 |
| variant_eq_ne.test | RUN | 0.167840 | 0.445510 | 0.592052 | 0.001280 | 0.001270 | 0.001201 |
| variant_eq_ne_cx.test | COMPILE | 0.091092 | 0.213093 | 0.254443 | — | — | — |
| variant_lt_gt.test | RUN | 0.174643 | 0.507695 | 0.619902 | 0.001396 | 0.001336 | 0.001221 |
| variant_lt_gt_cx.test | COMPILE | 0.091996 | 0.205177 | 0.268058 | — | — | — |
| variant_destroy.test | RUN | 0.175149 | 0.508971 | 0.637957 | 0.001332 | 0.001276 | 0.001316 |
| variant_visit.test | RUN | 1.081664 | 3.938802 | 10.853013 | 0.001178 | 0.001401 | 0.001391 |
| variant_convert_construct.test | RUN | 0.221187 | 0.661645 | 0.887392 | 0.001251 | 0.001488 | 0.001351 |
| variant_subset.test | RUN | 0.223093 | 0.705253 | 0.916128 | 0.001374 | 0.000925 | 0.001367 |
| variant_valueless.test | RUN | 0.169356 | 0.472616 | 0.612389 | 0.001523 | 0.001282 | 0.001264 |
| variant_copy_construct_throw.test | RUN | 0.131520 | 0.338940 | 0.438376 | 0.001303 | 0.001406 | 0.001294 |
| variant_move_construct_throw.test | RUN | 0.134148 | 0.345916 | 0.428089 | 0.001224 | 0.001527 | 0.001462 |
| variant_convert_construct_throw.test | RUN | 0.136099 | 0.369769 | 0.453899 | 0.001246 | 0.001084 | 0.001195 |
| variant_copy_assign_throw.test | RUN | 0.130573 | 0.326522 | 0.427802 | 0.001164 | 0.001270 | 0.001228 |
| variant_move_assign_throw.test | RUN | 0.131309 | 0.320858 | 0.431406 | 0.001268 | 0.001258 | 0.001260 |
| variant_get_by_index_nx.test | RUN | 0.317803 | 1.628677 | 1.127620 | 0.001412 | 0.001233 | 0.001314 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.104047 | 0.228317 | 0.307547 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.305423 | 1.820282 | 1.217361 | 0.001289 | 0.001393 | 0.001306 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.090523 | 0.205416 | 0.266122 | — | — | — |
| variant_subset_nx.test | RUN | 0.243055 | 0.698523 | 0.933393 | 0.001261 | 0.001189 | 0.001372 |
| variant_hash.test | RUN | 0.230761 | 0.805337 | 0.839654 | 0.001237 | 0.001238 | 0.001347 |
| variant_trivial.test | RUN | 1.349259 | 4.572841 | 6.257918 | 0.001305 | 0.001340 | 0.001236 |
| variant_special.test | RUN | 1.311708 | 5.107050 | 6.824450 | 0.001232 | 0.001348 | 0.001277 |
| variant_visit_derived.test | RUN | 0.158921 | 0.423122 | 0.631148 | 0.001182 | 0.001375 | 0.001314 |
| variant_many_types.test | RUN | 1.427298 | 6.096687 | 8.923233 | 0.001221 | 0.001370 | 0.001184 |
| variant_visit_r.test | RUN | 0.574983 | 1.977305 | 3.513217 | 0.001954 | 0.001252 | 0.001279 |
| variant_derived_construct.test | COMPILE | 0.095466 | 0.212707 | 0.276474 | — | — | — |
| variant_visit_by_index.test | RUN | 0.207244 | 0.543387 | 0.832906 | 0.001266 | 0.001248 | 0.001384 |
| variant_ostream_insert.test | RUN | 0.150250 | 0.451851 | 0.548656 | 0.001231 | 0.001226 | 0.001338 |
| is_output_streamable.test | RUN | 0.191990 | 0.941101 | 0.749535 | 0.001203 | 0.001303 | 0.001371 |
| variant_json_value_from.test | RUN | 0.288112 | 0.724164 | 0.965711 | 0.001346 | 0.001251 | 0.001314 |
| variant_json_value_to.test | RUN | 0.361474 | 1.021290 | 1.320706 | 0.001321 | 0.001191 | 0.001382 |
| variant_uses_double_storage.test | COMPILE | 0.097968 | 0.216562 | 0.320619 | — | — | — |
| variant_derived_construct2.test | RUN | 0.132425 | 0.356060 | 0.442148 | 0.000899 | 0.001242 | 0.001340 |
| variant_visit_cx.test | COMPILE | 0.091713 | 0.206526 | 0.264729 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.088734 | 0.201958 | 0.259935 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.090472 | 0.205494 | 0.278165 | — | — | — |
| variant_index_type_126.test | RUN | 0.851738 | 1.975357 | 3.925011 | 0.001333 | 0.001408 | 0.001220 |
| variant_index_type_127.test | RUN | 0.849405 | 1.979098 | 4.008194 | 0.001516 | 0.001314 | 0.001197 |
| variant_index_type_128.test | RUN | 0.871619 | 2.044770 | 4.088621 | 0.001266 | 0.001157 | 0.000931 |
| variant_index_type_129.test | RUN | 0.869212 | 2.011465 | 4.006029 | 0.001336 | 0.001235 | 0.001381 |
| variant_index_type_254.test | RUN | 3.052755 | 7.666260 | 12.688464 | 0.001423 | 0.001145 | 0.001269 |
| variant_index_type_255.test | RUN | 3.049507 | 7.956104 | 12.892493 | 0.001255 | 0.001340 | 0.001385 |
| variant_index_type_256.test | RUN | 3.101815 | 8.065641 | 13.088678 | 0.001291 | 0.001372 | 0.001176 |
| variant_index_type_257.test | RUN | 3.130329 | 8.077973 | 12.992321 | 0.001340 | 0.001234 | 0.001275 |
| variant_default_construct_cx_2.test | COMPILE | 0.091472 | 0.212423 | 0.241967 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.089420 | 0.211571 | 0.255677 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.090756 | 0.203055 | 0.257550 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.091676 | 0.203090 | 0.262052 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.091155 | 0.201485 | 0.258713 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.084920 | 0.196115 | 0.263247 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.074034 | 0.173796 | 0.237399 | — | — | — |
| variant_issue_55.test | RUN | 0.130127 | 0.390931 | 0.402746 | 0.000928 | 0.000910 | 0.000893 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.991×, 0.988× | 0.985× |
| clang | 0.986× | 0.979×, 0.992× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000803s | 0.000810s | 0.000806s | byte equality observed |
| quick.test | 10 | 0.000784s | 0.000378s | 0.000780s | byte equality observed |
| variant_alternative.test | 10 | 0.000789s | 0.000824s | 0.000810s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000820s | 0.000785s | 0.000800s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000830s | 0.000836s | 0.000841s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000820s | 0.000816s | 0.000796s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000846s | 0.000830s | 0.000818s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000820s | 0.000813s | 0.000795s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000840s | 0.000803s | 0.000820s | byte equality observed |
| variant_default_construct.test | 10 | 0.000813s | 0.000821s | 0.000811s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000815s | 0.000809s | 0.000817s | byte equality observed |
| variant_destroy.test | 10 | 0.000813s | 0.000827s | 0.000827s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000817s | 0.000821s | 0.000833s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000833s | 0.000837s | 0.000820s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000810s | 0.000783s | 0.000838s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000857s | 0.000855s | 0.000841s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000821s | 0.000794s | 0.000780s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000838s | 0.000828s | 0.000821s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000811s | 0.000812s | 0.000799s | byte equality observed |
| variant_hash.test | 10 | 0.000815s | 0.000804s | 0.000788s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000828s | 0.000806s | 0.000785s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000828s | 0.000811s | 0.000799s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000814s | 0.000815s | 0.000812s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000816s | 0.000802s | 0.000818s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000817s | 0.000799s | 0.000850s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000813s | 0.000803s | 0.000844s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000848s | 0.000827s | 0.000843s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000841s | 0.000828s | 0.000818s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000814s | 0.000801s | 0.000831s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000802s | 0.000806s | 0.000848s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000822s | 0.000815s | 0.000808s | byte equality observed |
| variant_issue_55.test | 10 | 0.000858s | 0.000849s | 0.000829s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000859s | 0.000876s | 0.000818s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000845s | 0.000874s | 0.000825s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000781s | 0.000833s | 0.000794s | byte equality observed |
| variant_many_types.test | 10 | 0.000838s | 0.000851s | 0.000817s | byte equality observed |
| variant_move_assign.test | 10 | 0.000809s | 0.000845s | 0.000835s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000832s | 0.000838s | 0.000858s | byte equality observed |
| variant_move_construct.test | 10 | 0.000812s | 0.000821s | 0.000792s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000837s | 0.000818s | 0.000822s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000857s | 0.000826s | 0.000841s | byte equality observed |
| variant_size.test | 10 | 0.000830s | 0.000808s | 0.000808s | byte equality observed |
| variant_special.test | 10 | 0.000871s | 0.000862s | 0.000843s | byte equality observed |
| variant_subset.test | 10 | 0.000848s | 0.000863s | 0.000833s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000804s | 0.000812s | 0.000813s | byte equality observed |
| variant_swap.test | 10 | 0.000815s | 0.000812s | 0.000840s | byte equality observed |
| variant_trivial.test | 10 | 0.000873s | 0.000843s | 0.000806s | byte equality observed |
| variant_value_assign.test | 10 | 0.000846s | 0.000819s | 0.000824s | byte equality observed |
| variant_value_construct.test | 10 | 0.000822s | 0.000799s | 0.000781s | byte equality observed |
| variant_valueless.test | 10 | 0.000834s | 0.000839s | 0.000819s | byte equality observed |
| variant_visit.test | 10 | 0.000832s | 0.000801s | 0.000816s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000820s | 0.000791s | 0.000805s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000822s | 0.000819s | 0.000847s | byte equality observed |
| variant_visit_r.test | 10 | 0.000799s | 0.000795s | 0.000840s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
