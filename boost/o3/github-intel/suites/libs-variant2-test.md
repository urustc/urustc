# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.094866 | 0.209232 | 0.261393 | 0.001102 | 0.000533 | 0.001134 |
| variant_size.test | RUN | 0.161864 | 0.525821 | 0.512525 | 0.001248 | 0.001231 | 0.001066 |
| variant_alternative.test | RUN | 0.216926 | 1.728622 | 0.914273 | 0.001215 | 0.001330 | 0.001103 |
| variant_holds_alternative.test | RUN | 0.158015 | 0.394605 | 0.515212 | 0.001290 | 0.001167 | 0.001079 |
| variant_holds_alternative_cx.test | COMPILE | 0.096897 | 0.223762 | 0.285108 | — | — | — |
| variant_get_by_index.test | RUN | 0.258044 | 1.898962 | 1.128284 | 0.001344 | 0.001313 | 0.001136 |
| variant_get_by_index_cx.test | COMPILE | 0.099429 | 0.234620 | 0.297418 | — | — | — |
| variant_get_by_type.test | RUN | 0.266203 | 2.055159 | 1.224169 | 0.001200 | 0.001320 | 0.001120 |
| variant_get_by_type_cx.test | COMPILE | 0.090553 | 0.201443 | 0.253306 | — | — | — |
| variant_default_construct.test | RUN | 0.247225 | 1.486599 | 0.973679 | 0.001216 | 0.001123 | 0.001143 |
| variant_default_construct_cx.test | COMPILE | 0.099025 | 0.226417 | 0.296723 | — | — | — |
| variant_copy_construct.test | RUN | 0.392353 | 2.515258 | 1.795540 | 0.001199 | 0.001323 | 0.001066 |
| variant_copy_construct_cx.test | COMPILE | 0.111798 | 0.250085 | 0.335383 | — | — | — |
| variant_move_construct.test | RUN | 0.360378 | 2.156766 | 1.598496 | 0.001347 | 0.001275 | 0.001052 |
| variant_move_construct_cx.test | COMPILE | 0.088266 | 0.203395 | 0.251505 | — | — | — |
| variant_value_construct.test | RUN | 0.192889 | 0.527427 | 0.659041 | 0.001218 | 0.001297 | 0.001261 |
| variant_value_construct_cx.test | COMPILE | 0.101642 | 0.235216 | 0.311144 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.198458 | 0.533249 | 0.683658 | 0.001261 | 0.001155 | 0.001066 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.100893 | 0.231347 | 0.300966 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.195047 | 0.529482 | 0.667457 | 0.001305 | 0.001146 | 0.001046 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.104693 | 0.234309 | 0.301844 | — | — | — |
| variant_copy_assign.test | RUN | 0.263501 | 1.733081 | 1.071522 | 0.001244 | 0.001295 | 0.001000 |
| variant_copy_assign_cx.test | COMPILE | 0.091710 | 0.195764 | 0.253135 | — | — | — |
| variant_move_assign.test | RUN | 0.261258 | 1.711610 | 1.062138 | 0.001272 | 0.001336 | 0.001133 |
| variant_move_assign_cx.test | COMPILE | 0.089052 | 0.206382 | 0.251025 | — | — | — |
| variant_value_assign.test | RUN | 0.199411 | 0.595622 | 0.731916 | 0.001187 | 0.001298 | 0.001125 |
| variant_value_assign_cx.test | COMPILE | 0.087562 | 0.204494 | 0.255953 | — | — | — |
| variant_emplace_index.test | RUN | 0.226845 | 0.696942 | 0.800007 | 0.001188 | 0.001266 | 0.001130 |
| variant_emplace_index_cx.test | COMPILE | 0.089697 | 0.194865 | 0.243564 | — | — | — |
| variant_emplace_type.test | RUN | 0.203519 | 0.587546 | 0.725056 | 0.001338 | 0.001193 | 0.001166 |
| variant_emplace_type_cx.test | COMPILE | 0.089335 | 0.205129 | 0.261013 | — | — | — |
| variant_swap.test | RUN | 0.209058 | 0.735805 | 0.770205 | 0.001302 | 0.001359 | 0.001042 |
| variant_eq_ne.test | RUN | 0.161325 | 0.440238 | 0.535389 | 0.000939 | 0.001191 | 0.001100 |
| variant_eq_ne_cx.test | COMPILE | 0.089856 | 0.204277 | 0.255520 | — | — | — |
| variant_lt_gt.test | RUN | 0.185063 | 0.505864 | 0.579803 | 0.001294 | 0.001345 | 0.001247 |
| variant_lt_gt_cx.test | COMPILE | 0.089189 | 0.205544 | 0.240752 | — | — | — |
| variant_destroy.test | RUN | 0.174297 | 0.500966 | 0.602178 | 0.001173 | 0.001210 | 0.001079 |
| variant_visit.test | RUN | 1.070505 | 3.834126 | 10.295417 | 0.001196 | 0.001156 | 0.001141 |
| variant_convert_construct.test | RUN | 0.233468 | 0.663376 | 0.847779 | 0.001352 | 0.001244 | 0.001077 |
| variant_subset.test | RUN | 0.227700 | 0.703234 | 0.885755 | 0.001211 | 0.001271 | 0.001108 |
| variant_valueless.test | RUN | 0.171853 | 0.464674 | 0.583621 | 0.001146 | 0.001403 | 0.001193 |
| variant_copy_construct_throw.test | RUN | 0.133659 | 0.336304 | 0.408465 | 0.001172 | 0.001288 | 0.001058 |
| variant_move_construct_throw.test | RUN | 0.135311 | 0.331103 | 0.410838 | 0.001300 | 0.001459 | 0.001077 |
| variant_convert_construct_throw.test | RUN | 0.135815 | 0.369576 | 0.433594 | 0.001175 | 0.001202 | 0.001083 |
| variant_copy_assign_throw.test | RUN | 0.128156 | 0.324706 | 0.412550 | 0.001091 | 0.001190 | 0.001155 |
| variant_move_assign_throw.test | RUN | 0.126991 | 0.328748 | 0.405981 | 0.001370 | 0.001345 | 0.001062 |
| variant_get_by_index_nx.test | RUN | 0.325856 | 1.604736 | 1.100892 | 0.001153 | 0.001306 | 0.001058 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.103092 | 0.236838 | 0.290530 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.321519 | 1.788685 | 1.166384 | 0.001269 | 0.001246 | 0.001086 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.091081 | 0.201218 | 0.249858 | — | — | — |
| variant_subset_nx.test | RUN | 0.242393 | 0.689985 | 0.892140 | 0.001334 | 0.001182 | 0.001111 |
| variant_hash.test | RUN | 0.230174 | 0.806112 | 0.802167 | 0.001348 | 0.001291 | 0.001075 |
| variant_trivial.test | RUN | 1.342486 | 4.565752 | 6.075332 | 0.001207 | 0.001441 | 0.001134 |
| variant_special.test | RUN | 1.319195 | 5.010588 | 6.503079 | 0.001180 | 0.001295 | 0.001137 |
| variant_visit_derived.test | RUN | 0.159994 | 0.422611 | 0.615540 | 0.001317 | 0.001376 | 0.001119 |
| variant_many_types.test | RUN | 1.362047 | 6.064113 | 8.532102 | 0.001402 | 0.001349 | 0.001289 |
| variant_visit_r.test | RUN | 0.584846 | 1.950474 | 3.367626 | 0.001097 | 0.001360 | 0.001273 |
| variant_derived_construct.test | COMPILE | 0.092159 | 0.211172 | 0.262652 | — | — | — |
| variant_visit_by_index.test | RUN | 0.223747 | 0.536135 | 0.779215 | 0.001229 | 0.001166 | 0.001079 |
| variant_ostream_insert.test | RUN | 0.155839 | 0.447264 | 0.531571 | 0.001169 | 0.001264 | 0.001233 |
| is_output_streamable.test | RUN | 0.194051 | 0.927567 | 0.728328 | 0.001198 | 0.001335 | 0.001107 |
| variant_json_value_from.test | RUN | 0.292111 | 0.706677 | 0.909560 | 0.001271 | 0.001274 | 0.001120 |
| variant_json_value_to.test | RUN | 0.367682 | 1.012421 | 1.258067 | 0.001202 | 0.001210 | 0.001114 |
| variant_uses_double_storage.test | COMPILE | 0.095912 | 0.210105 | 0.296615 | — | — | — |
| variant_derived_construct2.test | RUN | 0.133337 | 0.349688 | 0.450477 | 0.001150 | 0.001354 | 0.001074 |
| variant_visit_cx.test | COMPILE | 0.090005 | 0.207931 | 0.236798 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.087006 | 0.201496 | 0.249548 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.088831 | 0.205098 | 0.247059 | — | — | — |
| variant_index_type_126.test | RUN | 0.821273 | 1.958241 | 3.654067 | 0.001351 | 0.001199 | 0.001214 |
| variant_index_type_127.test | RUN | 0.825888 | 1.959455 | 3.699667 | 0.001217 | 0.001306 | 0.001057 |
| variant_index_type_128.test | RUN | 0.841738 | 2.017124 | 3.791516 | 0.001255 | 0.001073 | 0.001040 |
| variant_index_type_129.test | RUN | 0.840630 | 1.960160 | 3.778708 | 0.001130 | 0.001214 | 0.001001 |
| variant_index_type_254.test | RUN | 2.958604 | 7.782405 | 11.912608 | 0.001084 | 0.001250 | 0.001294 |
| variant_index_type_255.test | RUN | 2.962341 | 7.778140 | 12.074035 | 0.001319 | 0.001301 | 0.001184 |
| variant_index_type_256.test | RUN | 3.013437 | 8.031584 | 12.178587 | 0.001160 | 0.001232 | 0.001125 |
| variant_index_type_257.test | RUN | 3.048464 | 8.121755 | 12.379003 | 0.001264 | 0.001269 | 0.001072 |
| variant_default_construct_cx_2.test | COMPILE | 0.087663 | 0.210636 | 0.246058 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.088702 | 0.210164 | 0.250238 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.088966 | 0.197811 | 0.248530 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.089622 | 0.210384 | 0.233017 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.088896 | 0.201825 | 0.249024 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.087477 | 0.202731 | 0.224478 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.080598 | 0.193694 | 0.168445 | — | — | — |
| variant_issue_55.test | RUN | 0.130386 | 0.342227 | 0.370834 | 0.000874 | 0.000917 | 0.000841 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.002×, 1.007× | 0.994× |
| clang | 0.994× | 0.995×, 0.992× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000776s | 0.000794s | 0.000825s | byte equality observed |
| quick.test | 10 | 0.000783s | 0.000374s | 0.000776s | byte equality observed |
| variant_alternative.test | 10 | 0.000777s | 0.000812s | 0.000786s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000787s | 0.000800s | 0.000803s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000810s | 0.000814s | 0.000783s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000806s | 0.000810s | 0.000788s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000816s | 0.000807s | 0.000813s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000785s | 0.000831s | 0.000770s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000803s | 0.000836s | 0.000813s | byte equality observed |
| variant_default_construct.test | 10 | 0.000802s | 0.000800s | 0.000790s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000807s | 0.000798s | 0.000799s | byte equality observed |
| variant_destroy.test | 10 | 0.000796s | 0.000821s | 0.000803s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000801s | 0.000812s | 0.000815s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000830s | 0.000821s | 0.000805s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000787s | 0.000816s | 0.000803s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000818s | 0.000862s | 0.000841s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000812s | 0.000823s | 0.000786s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000844s | 0.000858s | 0.000806s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000802s | 0.000821s | 0.000783s | byte equality observed |
| variant_hash.test | 10 | 0.000785s | 0.000796s | 0.000783s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000791s | 0.000823s | 0.000800s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000780s | 0.000824s | 0.000798s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000801s | 0.000792s | 0.000794s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000801s | 0.000783s | 0.000811s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000777s | 0.000787s | 0.000795s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000799s | 0.000812s | 0.000800s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000796s | 0.000799s | 0.000796s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000799s | 0.000799s | 0.000816s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000794s | 0.000785s | 0.000788s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000782s | 0.000808s | 0.000781s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000813s | 0.000795s | 0.000799s | byte equality observed |
| variant_issue_55.test | 10 | 0.000787s | 0.000823s | 0.000786s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000822s | 0.000829s | 0.000814s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000835s | 0.000829s | 0.000810s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000779s | 0.000806s | 0.000808s | byte equality observed |
| variant_many_types.test | 10 | 0.000823s | 0.000827s | 0.000812s | byte equality observed |
| variant_move_assign.test | 10 | 0.000793s | 0.000812s | 0.000778s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000816s | 0.000806s | 0.000820s | byte equality observed |
| variant_move_construct.test | 10 | 0.000803s | 0.000832s | 0.000799s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000827s | 0.000829s | 0.000789s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000819s | 0.000821s | 0.000823s | byte equality observed |
| variant_size.test | 10 | 0.000801s | 0.000811s | 0.000756s | byte equality observed |
| variant_special.test | 10 | 0.000826s | 0.000842s | 0.000802s | byte equality observed |
| variant_subset.test | 10 | 0.000813s | 0.000800s | 0.000810s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000797s | 0.000788s | 0.000803s | byte equality observed |
| variant_swap.test | 10 | 0.000803s | 0.000785s | 0.000785s | byte equality observed |
| variant_trivial.test | 10 | 0.000834s | 0.000836s | 0.000802s | byte equality observed |
| variant_value_assign.test | 10 | 0.000809s | 0.000795s | 0.000800s | byte equality observed |
| variant_value_construct.test | 10 | 0.000785s | 0.000812s | 0.000807s | byte equality observed |
| variant_valueless.test | 10 | 0.000797s | 0.000822s | 0.000828s | byte equality observed |
| variant_visit.test | 10 | 0.000790s | 0.000800s | 0.000796s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000779s | 0.000783s | 0.000798s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000818s | 0.000807s | 0.000812s | byte equality observed |
| variant_visit_r.test | 10 | 0.000778s | 0.000811s | 0.000734s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
