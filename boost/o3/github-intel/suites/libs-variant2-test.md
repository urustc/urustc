# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.097479 | 0.210969 | 0.266132 | 0.001180 | 0.000486 | 0.001276 |
| variant_size.test | RUN | 0.158945 | 0.521634 | 0.517931 | 0.001173 | 0.001291 | 0.001169 |
| variant_alternative.test | RUN | 0.214483 | 1.736385 | 0.925830 | 0.001273 | 0.001268 | 0.001028 |
| variant_holds_alternative.test | RUN | 0.149774 | 0.390994 | 0.525973 | 0.001168 | 0.001154 | 0.001127 |
| variant_holds_alternative_cx.test | COMPILE | 0.099811 | 0.224178 | 0.288905 | — | — | — |
| variant_get_by_index.test | RUN | 0.245360 | 1.887947 | 1.149896 | 0.001228 | 0.001365 | 0.001192 |
| variant_get_by_index_cx.test | COMPILE | 0.101750 | 0.234325 | 0.302972 | — | — | — |
| variant_get_by_type.test | RUN | 0.250477 | 2.040223 | 1.234725 | 0.001311 | 0.001127 | 0.001259 |
| variant_get_by_type_cx.test | COMPILE | 0.090238 | 0.201557 | 0.257666 | — | — | — |
| variant_default_construct.test | RUN | 0.238739 | 1.484059 | 0.989185 | 0.001182 | 0.001115 | 0.001289 |
| variant_default_construct_cx.test | COMPILE | 0.098929 | 0.225483 | 0.307250 | — | — | — |
| variant_copy_construct.test | RUN | 0.372570 | 2.483324 | 1.791469 | 0.001330 | 0.001230 | 0.001121 |
| variant_copy_construct_cx.test | COMPILE | 0.112877 | 0.254278 | 0.364365 | — | — | — |
| variant_move_construct.test | RUN | 0.349816 | 2.148914 | 1.636506 | 0.001088 | 0.001212 | 0.001136 |
| variant_move_construct_cx.test | COMPILE | 0.087785 | 0.205612 | 0.273491 | — | — | — |
| variant_value_construct.test | RUN | 0.187782 | 0.529980 | 0.691451 | 0.001203 | 0.001184 | 0.001187 |
| variant_value_construct_cx.test | COMPILE | 0.100236 | 0.236539 | 0.320414 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.190561 | 0.534816 | 0.686296 | 0.001254 | 0.001254 | 0.001221 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.100192 | 0.235177 | 0.308605 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.187076 | 0.533276 | 0.673512 | 0.001152 | 0.001230 | 0.001088 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.099638 | 0.239052 | 0.307994 | — | — | — |
| variant_copy_assign.test | RUN | 0.254393 | 1.729501 | 1.101169 | 0.001163 | 0.001257 | 0.001155 |
| variant_copy_assign_cx.test | COMPILE | 0.085692 | 0.205558 | 0.257057 | — | — | — |
| variant_move_assign.test | RUN | 0.251195 | 1.728251 | 1.073685 | 0.001245 | 0.001280 | 0.001061 |
| variant_move_assign_cx.test | COMPILE | 0.088046 | 0.204235 | 0.253380 | — | — | — |
| variant_value_assign.test | RUN | 0.189311 | 0.595398 | 0.743974 | 0.001084 | 0.001309 | 0.001212 |
| variant_value_assign_cx.test | COMPILE | 0.087988 | 0.205193 | 0.258565 | — | — | — |
| variant_emplace_index.test | RUN | 0.217268 | 0.687954 | 0.814391 | 0.001154 | 0.001370 | 0.001196 |
| variant_emplace_index_cx.test | COMPILE | 0.083076 | 0.202949 | 0.256467 | — | — | — |
| variant_emplace_type.test | RUN | 0.186748 | 0.591121 | 0.728108 | 0.001146 | 0.001270 | 0.001234 |
| variant_emplace_type_cx.test | COMPILE | 0.083720 | 0.200879 | 0.262310 | — | — | — |
| variant_swap.test | RUN | 0.203806 | 0.736544 | 0.797169 | 0.001256 | 0.001303 | 0.001146 |
| variant_eq_ne.test | RUN | 0.160084 | 0.445208 | 0.543561 | 0.001114 | 0.001382 | 0.001225 |
| variant_eq_ne_cx.test | COMPILE | 0.085991 | 0.200845 | 0.255968 | — | — | — |
| variant_lt_gt.test | RUN | 0.168332 | 0.501857 | 0.586961 | 0.001192 | 0.001348 | 0.001208 |
| variant_lt_gt_cx.test | COMPILE | 0.088835 | 0.198195 | 0.255234 | — | — | — |
| variant_destroy.test | RUN | 0.175538 | 0.501928 | 0.601777 | 0.001256 | 0.001234 | 0.001154 |
| variant_visit.test | RUN | 1.049447 | 3.893503 | 10.390359 | 0.001346 | 0.001378 | 0.001140 |
| variant_convert_construct.test | RUN | 0.214502 | 0.657610 | 0.841104 | 0.001231 | 0.001376 | 0.001283 |
| variant_subset.test | RUN | 0.214865 | 0.730839 | 0.892400 | 0.001301 | 0.001162 | 0.001114 |
| variant_valueless.test | RUN | 0.160529 | 0.442954 | 0.604316 | 0.001352 | 0.001241 | 0.001332 |
| variant_copy_construct_throw.test | RUN | 0.128826 | 0.331216 | 0.414510 | 0.001211 | 0.001159 | 0.001227 |
| variant_move_construct_throw.test | RUN | 0.126754 | 0.341103 | 0.417416 | 0.001128 | 0.001276 | 0.001095 |
| variant_convert_construct_throw.test | RUN | 0.129235 | 0.373414 | 0.442344 | 0.001311 | 0.001214 | 0.001123 |
| variant_copy_assign_throw.test | RUN | 0.125279 | 0.324834 | 0.419515 | 0.001240 | 0.001282 | 0.001089 |
| variant_move_assign_throw.test | RUN | 0.125560 | 0.320718 | 0.414623 | 0.001195 | 0.001362 | 0.001230 |
| variant_get_by_index_nx.test | RUN | 0.306016 | 1.623312 | 1.106961 | 0.001120 | 0.001239 | 0.001134 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.100160 | 0.227757 | 0.294312 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.304150 | 1.793319 | 1.182162 | 0.001277 | 0.001402 | 0.001174 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.086606 | 0.200581 | 0.256146 | — | — | — |
| variant_subset_nx.test | RUN | 0.231071 | 0.687666 | 0.910534 | 0.001295 | 0.000971 | 0.001200 |
| variant_hash.test | RUN | 0.227283 | 0.792683 | 0.816204 | 0.001320 | 0.001256 | 0.001192 |
| variant_trivial.test | RUN | 1.312001 | 4.606172 | 6.051182 | 0.001227 | 0.001558 | 0.001119 |
| variant_special.test | RUN | 1.287186 | 4.912337 | 6.541925 | 0.001648 | 0.001351 | 0.001123 |
| variant_visit_derived.test | RUN | 0.159982 | 0.423995 | 0.611329 | 0.001289 | 0.001248 | 0.001115 |
| variant_many_types.test | RUN | 1.407296 | 6.080989 | 8.514665 | 0.001015 | 0.001246 | 0.001265 |
| variant_visit_r.test | RUN | 0.583678 | 1.863846 | 3.414444 | 0.001289 | 0.001225 | 0.001132 |
| variant_derived_construct.test | COMPILE | 0.090971 | 0.207719 | 0.263127 | — | — | — |
| variant_visit_by_index.test | RUN | 0.202719 | 0.543936 | 0.787236 | 0.001127 | 0.001267 | 0.001081 |
| variant_ostream_insert.test | RUN | 0.147869 | 0.437231 | 0.534466 | 0.001767 | 0.001139 | 0.001271 |
| is_output_streamable.test | RUN | 0.188719 | 0.924632 | 0.731053 | 0.001196 | 0.001184 | 0.001171 |
| variant_json_value_from.test | RUN | 0.282527 | 0.730814 | 0.919918 | 0.001196 | 0.001376 | 0.001185 |
| variant_json_value_to.test | RUN | 0.351550 | 1.017880 | 1.268316 | 0.001325 | 0.001260 | 0.001163 |
| variant_uses_double_storage.test | COMPILE | 0.097109 | 0.214448 | 0.297633 | — | — | — |
| variant_derived_construct2.test | RUN | 0.133573 | 0.342687 | 0.461372 | 0.001306 | 0.001248 | 0.001079 |
| variant_visit_cx.test | COMPILE | 0.090434 | 0.208428 | 0.250294 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.090594 | 0.198945 | 0.253164 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.090856 | 0.197393 | 0.251854 | — | — | — |
| variant_index_type_126.test | RUN | 0.832026 | 1.945692 | 3.674461 | 0.001248 | 0.001171 | 0.001088 |
| variant_index_type_127.test | RUN | 0.839601 | 1.948099 | 3.734936 | 0.001148 | 0.001184 | 0.001110 |
| variant_index_type_128.test | RUN | 0.865961 | 2.030557 | 3.763799 | 0.001254 | 0.001214 | 0.001026 |
| variant_index_type_129.test | RUN | 0.843840 | 1.998916 | 3.791987 | 0.001290 | 0.001235 | 0.001009 |
| variant_index_type_254.test | RUN | 2.979466 | 7.614679 | 12.037938 | 0.001236 | 0.001225 | 0.001353 |
| variant_index_type_255.test | RUN | 3.007449 | 7.782869 | 12.178849 | 0.001164 | 0.001200 | 0.001295 |
| variant_index_type_256.test | RUN | 3.053271 | 7.957388 | 12.414424 | 0.001210 | 0.001173 | 0.001039 |
| variant_index_type_257.test | RUN | 3.056023 | 7.883587 | 12.403290 | 0.001191 | 0.001096 | 0.001070 |
| variant_default_construct_cx_2.test | COMPILE | 0.082959 | 0.192403 | 0.290014 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.082428 | 0.200158 | 0.265612 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.087550 | 0.199539 | 0.231066 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.087715 | 0.201764 | 0.249884 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.087487 | 0.198944 | 0.254759 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.078713 | 0.184982 | 0.249788 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.071171 | 0.134531 | 0.223973 | — | — | — |
| variant_issue_55.test | RUN | 0.122489 | 0.381164 | 0.387821 | 0.000925 | 0.000901 | 0.000822 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.995×, 0.986× | 1.001× |
| clang | 0.992× | 0.995×, 0.990× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000770s | 0.000812s | 0.000775s | byte equality observed |
| quick.test | 10 | 0.000760s | 0.000363s | 0.000773s | byte equality observed |
| variant_alternative.test | 10 | 0.000768s | 0.000777s | 0.000757s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000798s | 0.000781s | 0.000782s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000804s | 0.000776s | 0.000775s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000807s | 0.000792s | 0.000761s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000822s | 0.000788s | 0.000808s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000810s | 0.000820s | 0.000798s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000835s | 0.000812s | 0.000819s | byte equality observed |
| variant_default_construct.test | 10 | 0.000787s | 0.000801s | 0.000800s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000776s | 0.000767s | 0.000795s | byte equality observed |
| variant_destroy.test | 10 | 0.000790s | 0.000794s | 0.000766s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000811s | 0.000816s | 0.000760s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000800s | 0.000805s | 0.000781s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000788s | 0.000774s | 0.000805s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000818s | 0.000872s | 0.000825s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000780s | 0.000777s | 0.000808s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000802s | 0.000826s | 0.000807s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000784s | 0.000776s | 0.000770s | byte equality observed |
| variant_hash.test | 10 | 0.000760s | 0.000803s | 0.000780s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000765s | 0.000764s | 0.000792s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000784s | 0.000820s | 0.000783s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000795s | 0.000824s | 0.000784s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000802s | 0.000795s | 0.000771s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000812s | 0.000763s | 0.000774s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000796s | 0.000789s | 0.000761s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000798s | 0.000793s | 0.000810s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000798s | 0.000785s | 0.000802s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000800s | 0.000766s | 0.000801s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000772s | 0.000803s | 0.000769s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000784s | 0.000805s | 0.000794s | byte equality observed |
| variant_issue_55.test | 10 | 0.000787s | 0.000790s | 0.000786s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000810s | 0.000819s | 0.000796s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000800s | 0.000820s | 0.000810s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000790s | 0.000816s | 0.000807s | byte equality observed |
| variant_many_types.test | 10 | 0.000816s | 0.000812s | 0.000798s | byte equality observed |
| variant_move_assign.test | 10 | 0.000802s | 0.000788s | 0.000806s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000797s | 0.000775s | 0.000816s | byte equality observed |
| variant_move_construct.test | 10 | 0.000777s | 0.000776s | 0.000823s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000828s | 0.000812s | 0.000814s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000824s | 0.000830s | 0.000829s | byte equality observed |
| variant_size.test | 10 | 0.000765s | 0.000756s | 0.000776s | byte equality observed |
| variant_special.test | 10 | 0.000833s | 0.000835s | 0.000840s | byte equality observed |
| variant_subset.test | 10 | 0.000808s | 0.000789s | 0.000840s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000796s | 0.000785s | 0.000765s | byte equality observed |
| variant_swap.test | 10 | 0.000797s | 0.000784s | 0.000806s | byte equality observed |
| variant_trivial.test | 10 | 0.000818s | 0.000848s | 0.000810s | byte equality observed |
| variant_value_assign.test | 10 | 0.000798s | 0.000812s | 0.000762s | byte equality observed |
| variant_value_construct.test | 10 | 0.000791s | 0.000800s | 0.000777s | byte equality observed |
| variant_valueless.test | 10 | 0.000848s | 0.000834s | 0.000805s | byte equality observed |
| variant_visit.test | 10 | 0.000824s | 0.000810s | 0.000769s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000793s | 0.000758s | 0.000770s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000775s | 0.000786s | 0.000773s | byte equality observed |
| variant_visit_r.test | 10 | 0.000753s | 0.000766s | 0.000758s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
