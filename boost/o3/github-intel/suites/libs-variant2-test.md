# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.095974 | 0.212864 | 0.271370 | 0.001130 | 0.000533 | 0.001046 |
| variant_size.test | RUN | 0.160593 | 0.525200 | 0.538649 | 0.001174 | 0.001146 | 0.001031 |
| variant_alternative.test | RUN | 0.214594 | 1.750088 | 0.936430 | 0.001150 | 0.001216 | 0.001048 |
| variant_holds_alternative.test | RUN | 0.152920 | 0.392575 | 0.513435 | 0.001200 | 0.001218 | 0.001096 |
| variant_holds_alternative_cx.test | COMPILE | 0.097283 | 0.223760 | 0.290866 | — | — | — |
| variant_get_by_index.test | RUN | 0.256125 | 1.914396 | 1.142769 | 0.001296 | 0.001302 | 0.001154 |
| variant_get_by_index_cx.test | COMPILE | 0.098378 | 0.234750 | 0.304773 | — | — | — |
| variant_get_by_type.test | RUN | 0.265933 | 2.056905 | 1.224023 | 0.001230 | 0.001333 | 0.001025 |
| variant_get_by_type_cx.test | COMPILE | 0.089722 | 0.204440 | 0.248757 | — | — | — |
| variant_default_construct.test | RUN | 0.245862 | 1.489619 | 1.008721 | 0.001337 | 0.001103 | 0.001058 |
| variant_default_construct_cx.test | COMPILE | 0.100887 | 0.225897 | 0.275550 | — | — | — |
| variant_copy_construct.test | RUN | 0.375967 | 2.517501 | 1.781646 | 0.001250 | 0.001127 | 0.001035 |
| variant_copy_construct_cx.test | COMPILE | 0.115234 | 0.260166 | 0.348659 | — | — | — |
| variant_move_construct.test | RUN | 0.350211 | 2.151332 | 1.613815 | 0.001156 | 0.001227 | 0.001075 |
| variant_move_construct_cx.test | COMPILE | 0.090876 | 0.209362 | 0.266936 | — | — | — |
| variant_value_construct.test | RUN | 0.198171 | 0.530314 | 0.683073 | 0.001166 | 0.001252 | 0.001104 |
| variant_value_construct_cx.test | COMPILE | 0.098810 | 0.238206 | 0.310704 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.194387 | 0.536543 | 0.678690 | 0.001325 | 0.001149 | 0.001135 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.096413 | 0.244539 | 0.304489 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.197481 | 0.528422 | 0.669802 | 0.001224 | 0.001174 | 0.001017 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.101607 | 0.237864 | 0.304165 | — | — | — |
| variant_copy_assign.test | RUN | 0.260858 | 1.753315 | 1.082596 | 0.001170 | 0.001175 | 0.001115 |
| variant_copy_assign_cx.test | COMPILE | 0.087906 | 0.200184 | 0.244443 | — | — | — |
| variant_move_assign.test | RUN | 0.259476 | 1.721382 | 1.078410 | 0.001294 | 0.001223 | 0.001105 |
| variant_move_assign_cx.test | COMPILE | 0.088499 | 0.200221 | 0.251473 | — | — | — |
| variant_value_assign.test | RUN | 0.200293 | 0.594176 | 0.734337 | 0.001251 | 0.001364 | 0.001107 |
| variant_value_assign_cx.test | COMPILE | 0.089566 | 0.206123 | 0.253068 | — | — | — |
| variant_emplace_index.test | RUN | 0.217575 | 0.695134 | 0.813730 | 0.001195 | 0.001224 | 0.001089 |
| variant_emplace_index_cx.test | COMPILE | 0.087525 | 0.195086 | 0.257441 | — | — | — |
| variant_emplace_type.test | RUN | 0.199126 | 0.597571 | 0.724485 | 0.001267 | 0.001205 | 0.001126 |
| variant_emplace_type_cx.test | COMPILE | 0.087402 | 0.202438 | 0.254193 | — | — | — |
| variant_swap.test | RUN | 0.212556 | 0.747499 | 0.778729 | 0.001309 | 0.001224 | 0.001055 |
| variant_eq_ne.test | RUN | 0.165265 | 0.436011 | 0.552197 | 0.001167 | 0.001186 | 0.001131 |
| variant_eq_ne_cx.test | COMPILE | 0.090683 | 0.207456 | 0.261067 | — | — | — |
| variant_lt_gt.test | RUN | 0.188982 | 0.515113 | 0.594300 | 0.001092 | 0.001188 | 0.001113 |
| variant_lt_gt_cx.test | COMPILE | 0.090521 | 0.200177 | 0.243326 | — | — | — |
| variant_destroy.test | RUN | 0.180909 | 0.503192 | 0.611271 | 0.001206 | 0.001210 | 0.001172 |
| variant_visit.test | RUN | 1.079248 | 3.839041 | 10.495771 | 0.001187 | 0.001332 | 0.001182 |
| variant_convert_construct.test | RUN | 0.233983 | 0.664424 | 0.838402 | 0.001434 | 0.001231 | 0.001047 |
| variant_subset.test | RUN | 0.224970 | 0.714950 | 0.903338 | 0.001139 | 0.001210 | 0.001059 |
| variant_valueless.test | RUN | 0.172017 | 0.469641 | 0.583128 | 0.001210 | 0.001302 | 0.001244 |
| variant_copy_construct_throw.test | RUN | 0.133950 | 0.340343 | 0.414419 | 0.001268 | 0.001247 | 0.001090 |
| variant_move_construct_throw.test | RUN | 0.133581 | 0.334713 | 0.419451 | 0.001219 | 0.001275 | 0.001269 |
| variant_convert_construct_throw.test | RUN | 0.141189 | 0.369297 | 0.450244 | 0.001356 | 0.001292 | 0.001117 |
| variant_copy_assign_throw.test | RUN | 0.127315 | 0.325389 | 0.409258 | 0.001168 | 0.001141 | 0.001020 |
| variant_move_assign_throw.test | RUN | 0.129930 | 0.330394 | 0.416151 | 0.001272 | 0.001183 | 0.001233 |
| variant_get_by_index_nx.test | RUN | 0.322195 | 1.625116 | 1.118567 | 0.001314 | 0.001326 | 0.001078 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.100477 | 0.235240 | 0.301256 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.333705 | 1.809119 | 1.191337 | 0.001198 | 0.001218 | 0.001125 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.086696 | 0.201384 | 0.256202 | — | — | — |
| variant_subset_nx.test | RUN | 0.234599 | 0.692199 | 0.920043 | 0.001331 | 0.001161 | 0.001094 |
| variant_hash.test | RUN | 0.230183 | 0.812187 | 0.815831 | 0.001141 | 0.001356 | 0.001101 |
| variant_trivial.test | RUN | 1.345413 | 4.627745 | 6.064315 | 0.001217 | 0.001250 | 0.001125 |
| variant_special.test | RUN | 1.335621 | 4.928920 | 6.582854 | 0.001207 | 0.001346 | 0.001252 |
| variant_visit_derived.test | RUN | 0.163458 | 0.424391 | 0.614062 | 0.001296 | 0.001221 | 0.001131 |
| variant_many_types.test | RUN | 1.368281 | 6.119052 | 8.568919 | 0.001205 | 0.001330 | 0.001203 |
| variant_visit_r.test | RUN | 0.583927 | 1.930729 | 3.404761 | 0.001386 | 0.001238 | 0.001092 |
| variant_derived_construct.test | COMPILE | 0.094659 | 0.211856 | 0.258720 | — | — | — |
| variant_visit_by_index.test | RUN | 0.210886 | 0.546177 | 0.798218 | 0.001082 | 0.001156 | 0.001060 |
| variant_ostream_insert.test | RUN | 0.153666 | 0.440590 | 0.538831 | 0.001195 | 0.001151 | 0.001187 |
| is_output_streamable.test | RUN | 0.187491 | 0.933034 | 0.736998 | 0.001076 | 0.001132 | 0.001144 |
| variant_json_value_from.test | RUN | 0.283689 | 0.738920 | 0.930343 | 0.001338 | 0.001224 | 0.001164 |
| variant_json_value_to.test | RUN | 0.368631 | 1.009529 | 1.268020 | 0.001280 | 0.001281 | 0.001074 |
| variant_uses_double_storage.test | COMPILE | 0.096063 | 0.216900 | 0.301507 | — | — | — |
| variant_derived_construct2.test | RUN | 0.134410 | 0.360138 | 0.427851 | 0.001167 | 0.001185 | 0.001123 |
| variant_visit_cx.test | COMPILE | 0.089512 | 0.203399 | 0.256556 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.087170 | 0.205480 | 0.245769 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.086400 | 0.201096 | 0.263384 | — | — | — |
| variant_index_type_126.test | RUN | 0.807527 | 1.967340 | 3.770978 | 0.001266 | 0.001139 | 0.001180 |
| variant_index_type_127.test | RUN | 0.819454 | 1.973135 | 3.840396 | 0.001193 | 0.001218 | 0.001108 |
| variant_index_type_128.test | RUN | 0.833669 | 2.013275 | 3.828398 | 0.001285 | 0.001119 | 0.001033 |
| variant_index_type_129.test | RUN | 0.831543 | 1.987061 | 3.763348 | 0.001254 | 0.001202 | 0.001038 |
| variant_index_type_254.test | RUN | 2.946322 | 7.626404 | 11.970505 | 0.001330 | 0.001170 | 0.001213 |
| variant_index_type_255.test | RUN | 2.957217 | 7.922178 | 12.155233 | 0.001235 | 0.001226 | 0.001150 |
| variant_index_type_256.test | RUN | 3.010727 | 8.023095 | 12.311721 | 0.001171 | 0.001205 | 0.001104 |
| variant_index_type_257.test | RUN | 3.025388 | 7.939127 | 12.420054 | 0.001200 | 0.001065 | 0.001078 |
| variant_default_construct_cx_2.test | COMPILE | 0.082788 | 0.213993 | 0.235331 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.091382 | 0.214142 | 0.255102 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.092243 | 0.200141 | 0.253987 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.090406 | 0.197454 | 0.233593 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.088484 | 0.202507 | 0.251297 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.086808 | 0.189847 | 0.247774 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.074363 | 0.191542 | 0.190569 | — | — | — |
| variant_issue_55.test | RUN | 0.119474 | 0.382517 | 0.394518 | 0.000872 | 0.000918 | 0.000800 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.987×, 0.989× | 0.994× |
| clang | 0.988× | 0.992×, 0.984× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000803s | 0.000812s | 0.000820s | byte equality observed |
| quick.test | 10 | 0.000795s | 0.000362s | 0.000783s | byte equality observed |
| variant_alternative.test | 10 | 0.000768s | 0.000819s | 0.000783s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000798s | 0.000783s | 0.000780s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000819s | 0.000817s | 0.000817s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000816s | 0.000801s | 0.000782s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000805s | 0.000790s | 0.000796s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000806s | 0.000798s | 0.000780s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000815s | 0.000805s | 0.000798s | byte equality observed |
| variant_default_construct.test | 10 | 0.000815s | 0.000809s | 0.000807s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000791s | 0.000777s | 0.000819s | byte equality observed |
| variant_destroy.test | 10 | 0.000785s | 0.000794s | 0.000817s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000824s | 0.000795s | 0.000812s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000818s | 0.000812s | 0.000800s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000803s | 0.000812s | 0.000779s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000844s | 0.000863s | 0.000819s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000807s | 0.000799s | 0.000779s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000854s | 0.000825s | 0.000844s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000827s | 0.000800s | 0.000815s | byte equality observed |
| variant_hash.test | 10 | 0.000802s | 0.000803s | 0.000770s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000824s | 0.000792s | 0.000811s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000808s | 0.000830s | 0.000804s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000802s | 0.000792s | 0.000817s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000797s | 0.000803s | 0.000822s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000802s | 0.000827s | 0.000796s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000810s | 0.000832s | 0.000804s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000817s | 0.000815s | 0.000824s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000829s | 0.000799s | 0.000834s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000807s | 0.000790s | 0.000807s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000827s | 0.000791s | 0.000799s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000797s | 0.000799s | 0.000800s | byte equality observed |
| variant_issue_55.test | 10 | 0.000810s | 0.000829s | 0.000796s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000849s | 0.000825s | 0.000807s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000840s | 0.000843s | 0.000804s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000800s | 0.000820s | 0.000788s | byte equality observed |
| variant_many_types.test | 10 | 0.000814s | 0.000810s | 0.000833s | byte equality observed |
| variant_move_assign.test | 10 | 0.000809s | 0.000825s | 0.000798s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000820s | 0.000836s | 0.000819s | byte equality observed |
| variant_move_construct.test | 10 | 0.000809s | 0.000857s | 0.000788s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000838s | 0.000857s | 0.000791s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000829s | 0.000858s | 0.000843s | byte equality observed |
| variant_size.test | 10 | 0.000793s | 0.000815s | 0.000798s | byte equality observed |
| variant_special.test | 10 | 0.000844s | 0.000860s | 0.000823s | byte equality observed |
| variant_subset.test | 10 | 0.000831s | 0.000800s | 0.000816s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000805s | 0.000780s | 0.000770s | byte equality observed |
| variant_swap.test | 10 | 0.000825s | 0.000810s | 0.000779s | byte equality observed |
| variant_trivial.test | 10 | 0.000822s | 0.000835s | 0.000793s | byte equality observed |
| variant_value_assign.test | 10 | 0.000813s | 0.000803s | 0.000797s | byte equality observed |
| variant_value_construct.test | 10 | 0.000811s | 0.000798s | 0.000784s | byte equality observed |
| variant_valueless.test | 10 | 0.000832s | 0.000818s | 0.000844s | byte equality observed |
| variant_visit.test | 10 | 0.000816s | 0.000843s | 0.000774s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000802s | 0.000819s | 0.000811s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000818s | 0.000794s | 0.000806s | byte equality observed |
| variant_visit_r.test | 10 | 0.000775s | 0.000769s | 0.000765s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
