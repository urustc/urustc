# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.091258 | 0.214870 | 0.267151 | 0.001112 | 0.000601 | 0.001042 |
| variant_size.test | RUN | 0.158792 | 0.532446 | 0.518664 | 0.001285 | 0.001334 | 0.001082 |
| variant_alternative.test | RUN | 0.209770 | 1.772786 | 0.922228 | 0.001218 | 0.001274 | 0.001018 |
| variant_holds_alternative.test | RUN | 0.151937 | 0.395754 | 0.514034 | 0.001139 | 0.001401 | 0.001087 |
| variant_holds_alternative_cx.test | COMPILE | 0.097437 | 0.229008 | 0.288045 | — | — | — |
| variant_get_by_index.test | RUN | 0.249454 | 1.952605 | 1.130934 | 0.001322 | 0.001506 | 0.001189 |
| variant_get_by_index_cx.test | COMPILE | 0.100373 | 0.241452 | 0.301453 | — | — | — |
| variant_get_by_type.test | RUN | 0.260764 | 2.067562 | 1.214848 | 0.001404 | 0.001383 | 0.001100 |
| variant_get_by_type_cx.test | COMPILE | 0.087814 | 0.205137 | 0.255983 | — | — | — |
| variant_default_construct.test | RUN | 0.241358 | 1.518730 | 0.964739 | 0.001165 | 0.001250 | 0.001161 |
| variant_default_construct_cx.test | COMPILE | 0.100710 | 0.233711 | 0.299095 | — | — | — |
| variant_copy_construct.test | RUN | 0.379371 | 2.566639 | 1.756688 | 0.001196 | 0.001195 | 0.001105 |
| variant_copy_construct_cx.test | COMPILE | 0.114207 | 0.262927 | 0.355546 | — | — | — |
| variant_move_construct.test | RUN | 0.344701 | 2.173904 | 1.604355 | 0.001235 | 0.001294 | 0.001296 |
| variant_move_construct_cx.test | COMPILE | 0.089180 | 0.205292 | 0.262135 | — | — | — |
| variant_value_construct.test | RUN | 0.187107 | 0.533996 | 0.669904 | 0.001205 | 0.001323 | 0.001087 |
| variant_value_construct_cx.test | COMPILE | 0.100295 | 0.238973 | 0.307076 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.190499 | 0.540149 | 0.667912 | 0.001304 | 0.001343 | 0.000910 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.101977 | 0.239213 | 0.296345 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.192578 | 0.533868 | 0.664265 | 0.001246 | 0.001202 | 0.001024 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.101754 | 0.241204 | 0.307029 | — | — | — |
| variant_copy_assign.test | RUN | 0.253099 | 1.753482 | 1.072521 | 0.001218 | 0.001207 | 0.001023 |
| variant_copy_assign_cx.test | COMPILE | 0.089062 | 0.202663 | 0.246642 | — | — | — |
| variant_move_assign.test | RUN | 0.254844 | 1.749460 | 1.070241 | 0.001351 | 0.001256 | 0.001010 |
| variant_move_assign_cx.test | COMPILE | 0.089732 | 0.205044 | 0.250026 | — | — | — |
| variant_value_assign.test | RUN | 0.195132 | 0.602530 | 0.732006 | 0.001053 | 0.001508 | 0.001089 |
| variant_value_assign_cx.test | COMPILE | 0.089131 | 0.206835 | 0.251167 | — | — | — |
| variant_emplace_index.test | RUN | 0.218190 | 0.703793 | 0.795320 | 0.001345 | 0.001406 | 0.001025 |
| variant_emplace_index_cx.test | COMPILE | 0.089307 | 0.202029 | 0.241328 | — | — | — |
| variant_emplace_type.test | RUN | 0.202553 | 0.600086 | 0.718570 | 0.001418 | 0.001470 | 0.000961 |
| variant_emplace_type_cx.test | COMPILE | 0.087591 | 0.209514 | 0.244096 | — | — | — |
| variant_swap.test | RUN | 0.208147 | 0.753145 | 0.766844 | 0.001267 | 0.001232 | 0.001019 |
| variant_eq_ne.test | RUN | 0.167017 | 0.440418 | 0.552290 | 0.001212 | 0.001438 | 0.001006 |
| variant_eq_ne_cx.test | COMPILE | 0.090939 | 0.206562 | 0.238538 | — | — | — |
| variant_lt_gt.test | RUN | 0.179384 | 0.519900 | 0.584382 | 0.001180 | 0.001425 | 0.001024 |
| variant_lt_gt_cx.test | COMPILE | 0.088942 | 0.205418 | 0.249150 | — | — | — |
| variant_destroy.test | RUN | 0.174462 | 0.509807 | 0.602472 | 0.001232 | 0.001447 | 0.001054 |
| variant_visit.test | RUN | 1.021638 | 3.939902 | 10.250222 | 0.001384 | 0.001276 | 0.001047 |
| variant_convert_construct.test | RUN | 0.220430 | 0.683527 | 0.831112 | 0.001298 | 0.001295 | 0.001075 |
| variant_subset.test | RUN | 0.225761 | 0.722436 | 0.883697 | 0.001314 | 0.001276 | 0.001044 |
| variant_valueless.test | RUN | 0.165382 | 0.465383 | 0.582840 | 0.001503 | 0.001317 | 0.001148 |
| variant_copy_construct_throw.test | RUN | 0.131162 | 0.349287 | 0.403054 | 0.001217 | 0.001236 | 0.001087 |
| variant_move_construct_throw.test | RUN | 0.131588 | 0.348905 | 0.401142 | 0.001230 | 0.001498 | 0.001091 |
| variant_convert_construct_throw.test | RUN | 0.134511 | 0.379074 | 0.440129 | 0.001246 | 0.001401 | 0.001101 |
| variant_copy_assign_throw.test | RUN | 0.125211 | 0.325630 | 0.400888 | 0.001288 | 0.001290 | 0.000975 |
| variant_move_assign_throw.test | RUN | 0.129106 | 0.325815 | 0.402756 | 0.001235 | 0.001382 | 0.001043 |
| variant_get_by_index_nx.test | RUN | 0.279463 | 1.630218 | 1.069274 | 0.001218 | 0.001252 | 0.001033 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.100110 | 0.243459 | 0.290269 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.297690 | 1.818521 | 1.178364 | 0.001339 | 0.001444 | 0.001124 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.089698 | 0.208015 | 0.249430 | — | — | — |
| variant_subset_nx.test | RUN | 0.237734 | 0.687336 | 0.895526 | 0.001151 | 0.001205 | 0.001007 |
| variant_hash.test | RUN | 0.230613 | 0.794962 | 0.802357 | 0.001169 | 0.001375 | 0.001026 |
| variant_trivial.test | RUN | 1.382009 | 4.691908 | 5.859455 | 0.001245 | 0.001587 | 0.001218 |
| variant_special.test | RUN | 1.342741 | 5.003399 | 6.257871 | 0.001398 | 0.001412 | 0.001108 |
| variant_visit_derived.test | RUN | 0.157403 | 0.425843 | 0.605466 | 0.001258 | 0.001338 | 0.001177 |
| variant_many_types.test | RUN | 1.298344 | 6.166317 | 8.679344 | 0.001319 | 0.001189 | 0.001085 |
| variant_visit_r.test | RUN | 0.550067 | 1.895074 | 3.424853 | 0.001215 | 0.001415 | 0.001184 |
| variant_derived_construct.test | COMPILE | 0.093681 | 0.211407 | 0.258424 | — | — | — |
| variant_visit_by_index.test | RUN | 0.212188 | 0.558409 | 0.759318 | 0.001141 | 0.001238 | 0.001106 |
| variant_ostream_insert.test | RUN | 0.152232 | 0.448647 | 0.530788 | 0.001167 | 0.001269 | 0.001154 |
| is_output_streamable.test | RUN | 0.179128 | 0.943939 | 0.748377 | 0.001109 | 0.001204 | 0.001288 |
| variant_json_value_from.test | RUN | 0.288199 | 0.746560 | 0.918184 | 0.001265 | 0.001476 | 0.001086 |
| variant_json_value_to.test | RUN | 0.360191 | 1.025902 | 1.279114 | 0.001300 | 0.001289 | 0.001063 |
| variant_uses_double_storage.test | COMPILE | 0.096991 | 0.221696 | 0.298413 | — | — | — |
| variant_derived_construct2.test | RUN | 0.133509 | 0.362949 | 0.439432 | 0.001196 | 0.001189 | 0.001130 |
| variant_visit_cx.test | COMPILE | 0.088151 | 0.205544 | 0.248242 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.088375 | 0.206351 | 0.251688 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.089915 | 0.200723 | 0.251852 | — | — | — |
| variant_index_type_126.test | RUN | 0.821848 | 2.001597 | 3.710042 | 0.001180 | 0.001382 | 0.001146 |
| variant_index_type_127.test | RUN | 0.833058 | 2.020220 | 3.711550 | 0.001416 | 0.001107 | 0.001075 |
| variant_index_type_128.test | RUN | 0.834135 | 2.052853 | 3.810151 | 0.001258 | 0.001285 | 0.001057 |
| variant_index_type_129.test | RUN | 0.832100 | 2.057559 | 3.739192 | 0.001170 | 0.001269 | 0.001068 |
| variant_index_type_254.test | RUN | 2.972842 | 7.727222 | 12.231468 | 0.001134 | 0.001349 | 0.001112 |
| variant_index_type_255.test | RUN | 3.005815 | 8.106539 | 12.131073 | 0.001337 | 0.001178 | 0.001263 |
| variant_index_type_256.test | RUN | 3.032287 | 8.185695 | 12.329115 | 0.001400 | 0.001154 | 0.001175 |
| variant_index_type_257.test | RUN | 3.082774 | 8.073184 | 12.494666 | 0.001270 | 0.001134 | 0.001211 |
| variant_default_construct_cx_2.test | COMPILE | 0.091100 | 0.216475 | 0.258205 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.084875 | 0.213870 | 0.248492 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.089676 | 0.199316 | 0.231797 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.089665 | 0.204022 | 0.245589 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.087436 | 0.202316 | 0.247047 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.083083 | 0.195195 | 0.252993 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.087339 | 0.195786 | 0.250121 | — | — | — |
| variant_issue_55.test | RUN | 0.134419 | 0.379733 | 0.383832 | 0.000957 | 0.000908 | 0.000865 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.994×, 0.999× | 1.001× |
| clang | 1.004× | 0.999×, 1.010× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000791s | 0.000791s | 0.000769s | byte equality observed |
| quick.test | 10 | 0.000804s | 0.000362s | 0.000755s | byte equality observed |
| variant_alternative.test | 10 | 0.000780s | 0.000801s | 0.000770s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000795s | 0.000773s | 0.000791s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000843s | 0.000834s | 0.000838s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000803s | 0.000794s | 0.000810s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000796s | 0.000802s | 0.000831s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000779s | 0.000805s | 0.000802s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000793s | 0.000792s | 0.000825s | byte equality observed |
| variant_default_construct.test | 10 | 0.000784s | 0.000830s | 0.000823s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000780s | 0.000805s | 0.000788s | byte equality observed |
| variant_destroy.test | 10 | 0.000793s | 0.000826s | 0.000827s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000777s | 0.000821s | 0.000769s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000803s | 0.000793s | 0.000791s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000790s | 0.000800s | 0.000799s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000820s | 0.000835s | 0.000814s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000788s | 0.000790s | 0.000821s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000800s | 0.000839s | 0.000828s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000774s | 0.000798s | 0.000789s | byte equality observed |
| variant_hash.test | 10 | 0.000776s | 0.000769s | 0.000806s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000789s | 0.000820s | 0.000786s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000776s | 0.000817s | 0.000801s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000785s | 0.000810s | 0.000803s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000790s | 0.000790s | 0.000803s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000808s | 0.000781s | 0.000819s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000793s | 0.000803s | 0.000784s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000796s | 0.000822s | 0.000795s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000767s | 0.000818s | 0.000810s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000774s | 0.000805s | 0.000782s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000768s | 0.000797s | 0.000787s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000785s | 0.000777s | 0.000824s | byte equality observed |
| variant_issue_55.test | 10 | 0.000795s | 0.000806s | 0.000809s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000840s | 0.000824s | 0.000805s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000846s | 0.000832s | 0.000790s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000789s | 0.000782s | 0.000765s | byte equality observed |
| variant_many_types.test | 10 | 0.000793s | 0.000804s | 0.000803s | byte equality observed |
| variant_move_assign.test | 10 | 0.000803s | 0.000809s | 0.000774s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000820s | 0.000797s | 0.000809s | byte equality observed |
| variant_move_construct.test | 10 | 0.000773s | 0.000820s | 0.000780s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000806s | 0.000843s | 0.000815s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000807s | 0.000835s | 0.000822s | byte equality observed |
| variant_size.test | 10 | 0.000791s | 0.000818s | 0.000785s | byte equality observed |
| variant_special.test | 10 | 0.000845s | 0.000839s | 0.000832s | byte equality observed |
| variant_subset.test | 10 | 0.000817s | 0.000790s | 0.000819s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000806s | 0.000778s | 0.000791s | byte equality observed |
| variant_swap.test | 10 | 0.000799s | 0.000794s | 0.000780s | byte equality observed |
| variant_trivial.test | 10 | 0.000836s | 0.000826s | 0.000789s | byte equality observed |
| variant_value_assign.test | 10 | 0.000781s | 0.000774s | 0.000803s | byte equality observed |
| variant_value_construct.test | 10 | 0.000780s | 0.000788s | 0.000777s | byte equality observed |
| variant_valueless.test | 10 | 0.000837s | 0.000822s | 0.000809s | byte equality observed |
| variant_visit.test | 10 | 0.000815s | 0.000773s | 0.000803s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000805s | 0.000782s | 0.000799s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000778s | 0.000782s | 0.000777s | byte equality observed |
| variant_visit_r.test | 10 | 0.000768s | 0.000784s | 0.000770s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
