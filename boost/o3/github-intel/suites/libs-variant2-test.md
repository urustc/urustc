# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.094529 | 0.211011 | 0.285330 | 0.001252 | 0.000545 | 0.001150 |
| variant_size.test | RUN | 0.166602 | 0.531247 | 0.542181 | 0.001207 | 0.001241 | 0.001172 |
| variant_alternative.test | RUN | 0.214766 | 1.747603 | 0.962136 | 0.001295 | 0.001287 | 0.001176 |
| variant_holds_alternative.test | RUN | 0.155698 | 0.394267 | 0.533550 | 0.001243 | 0.001359 | 0.001144 |
| variant_holds_alternative_cx.test | COMPILE | 0.098039 | 0.227292 | 0.304203 | — | — | — |
| variant_get_by_index.test | RUN | 0.256987 | 1.922589 | 1.174579 | 0.001311 | 0.001457 | 0.001376 |
| variant_get_by_index_cx.test | COMPILE | 0.103671 | 0.241015 | 0.314636 | — | — | — |
| variant_get_by_type.test | RUN | 0.264364 | 2.085393 | 1.261327 | 0.001318 | 0.001191 | 0.001206 |
| variant_get_by_type_cx.test | COMPILE | 0.092536 | 0.203369 | 0.256190 | — | — | — |
| variant_default_construct.test | RUN | 0.246162 | 1.514839 | 1.029003 | 0.001346 | 0.001290 | 0.001184 |
| variant_default_construct_cx.test | COMPILE | 0.102468 | 0.228956 | 0.292375 | — | — | — |
| variant_copy_construct.test | RUN | 0.384862 | 2.565071 | 1.822155 | 0.001251 | 0.001256 | 0.001157 |
| variant_copy_construct_cx.test | COMPILE | 0.116454 | 0.261660 | 0.360677 | — | — | — |
| variant_move_construct.test | RUN | 0.354303 | 2.185245 | 1.680229 | 0.001338 | 0.001304 | 0.001256 |
| variant_move_construct_cx.test | COMPILE | 0.092146 | 0.209446 | 0.256234 | — | — | — |
| variant_value_construct.test | RUN | 0.192952 | 0.533170 | 0.685604 | 0.001274 | 0.001280 | 0.001145 |
| variant_value_construct_cx.test | COMPILE | 0.104765 | 0.240751 | 0.307606 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.196652 | 0.549818 | 0.706354 | 0.001274 | 0.001352 | 0.001133 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.103504 | 0.241063 | 0.314781 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.201133 | 0.543538 | 0.677214 | 0.001263 | 0.001358 | 0.001125 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.107916 | 0.231945 | 0.319122 | — | — | — |
| variant_copy_assign.test | RUN | 0.264774 | 1.759413 | 1.101362 | 0.001225 | 0.001330 | 0.001244 |
| variant_copy_assign_cx.test | COMPILE | 0.093545 | 0.210218 | 0.248921 | — | — | — |
| variant_move_assign.test | RUN | 0.260921 | 1.770316 | 1.093879 | 0.001441 | 0.001281 | 0.001130 |
| variant_move_assign_cx.test | COMPILE | 0.094910 | 0.208472 | 0.257713 | — | — | — |
| variant_value_assign.test | RUN | 0.202609 | 0.604853 | 0.751812 | 0.001164 | 0.001419 | 0.001171 |
| variant_value_assign_cx.test | COMPILE | 0.095360 | 0.209631 | 0.262382 | — | — | — |
| variant_emplace_index.test | RUN | 0.224398 | 0.704827 | 0.843204 | 0.001230 | 0.001359 | 0.001133 |
| variant_emplace_index_cx.test | COMPILE | 0.092576 | 0.212774 | 0.262708 | — | — | — |
| variant_emplace_type.test | RUN | 0.204614 | 0.604510 | 0.747695 | 0.001218 | 0.001498 | 0.001126 |
| variant_emplace_type_cx.test | COMPILE | 0.093481 | 0.205070 | 0.262429 | — | — | — |
| variant_swap.test | RUN | 0.213421 | 0.758117 | 0.804053 | 0.001367 | 0.001270 | 0.001151 |
| variant_eq_ne.test | RUN | 0.167595 | 0.451397 | 0.570091 | 0.001337 | 0.001276 | 0.001142 |
| variant_eq_ne_cx.test | COMPILE | 0.092047 | 0.207768 | 0.267423 | — | — | — |
| variant_lt_gt.test | RUN | 0.190904 | 0.520060 | 0.591404 | 0.001318 | 0.001307 | 0.001111 |
| variant_lt_gt_cx.test | COMPILE | 0.091106 | 0.205488 | 0.247489 | — | — | — |
| variant_destroy.test | RUN | 0.178352 | 0.514212 | 0.605649 | 0.001356 | 0.001278 | 0.001187 |
| variant_visit.test | RUN | 1.066868 | 3.979917 | 10.689484 | 0.001262 | 0.001380 | 0.001220 |
| variant_convert_construct.test | RUN | 0.229485 | 0.680964 | 0.849466 | 0.001334 | 0.001282 | 0.001202 |
| variant_subset.test | RUN | 0.233609 | 0.726628 | 0.906633 | 0.001255 | 0.001321 | 0.001315 |
| variant_valueless.test | RUN | 0.172304 | 0.477779 | 0.615117 | 0.001591 | 0.001420 | 0.001418 |
| variant_copy_construct_throw.test | RUN | 0.138205 | 0.341229 | 0.419788 | 0.001337 | 0.001440 | 0.001226 |
| variant_move_construct_throw.test | RUN | 0.135714 | 0.346519 | 0.431676 | 0.001585 | 0.001327 | 0.001141 |
| variant_convert_construct_throw.test | RUN | 0.138069 | 0.377043 | 0.452923 | 0.001328 | 0.001422 | 0.001130 |
| variant_copy_assign_throw.test | RUN | 0.134325 | 0.327497 | 0.425109 | 0.001307 | 0.001170 | 0.001227 |
| variant_move_assign_throw.test | RUN | 0.131572 | 0.337926 | 0.419176 | 0.001229 | 0.001476 | 0.001162 |
| variant_get_by_index_nx.test | RUN | 0.293406 | 1.643881 | 1.105589 | 0.001347 | 0.001298 | 0.001217 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.102508 | 0.245250 | 0.301281 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.305421 | 1.828666 | 1.210502 | 0.001342 | 0.001385 | 0.001203 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.090778 | 0.206924 | 0.259367 | — | — | — |
| variant_subset_nx.test | RUN | 0.241659 | 0.704047 | 0.923268 | 0.001338 | 0.001143 | 0.001183 |
| variant_hash.test | RUN | 0.235011 | 0.831197 | 0.823512 | 0.001314 | 0.001428 | 0.001250 |
| variant_trivial.test | RUN | 1.399726 | 4.674166 | 6.035720 | 0.001262 | 0.001514 | 0.001272 |
| variant_special.test | RUN | 1.367671 | 4.963642 | 6.492384 | 0.001540 | 0.001428 | 0.001367 |
| variant_visit_derived.test | RUN | 0.159093 | 0.427245 | 0.629093 | 0.001378 | 0.001279 | 0.001283 |
| variant_many_types.test | RUN | 1.373145 | 6.375363 | 9.012593 | 0.001164 | 0.001458 | 0.001053 |
| variant_visit_r.test | RUN | 0.565675 | 2.014057 | 3.537552 | 0.001598 | 0.001243 | 0.001143 |
| variant_derived_construct.test | COMPILE | 0.096604 | 0.195983 | 0.271552 | — | — | — |
| variant_visit_by_index.test | RUN | 0.217252 | 0.531438 | 0.813750 | 0.001239 | 0.001539 | 0.001239 |
| variant_ostream_insert.test | RUN | 0.153348 | 0.460172 | 0.505579 | 0.001261 | 0.001317 | 0.001232 |
| is_output_streamable.test | RUN | 0.192627 | 0.954988 | 0.766480 | 0.001274 | 0.001237 | 0.001320 |
| variant_json_value_from.test | RUN | 0.300549 | 0.741941 | 0.978060 | 0.001436 | 0.001554 | 0.001226 |
| variant_json_value_to.test | RUN | 0.367733 | 1.039951 | 1.307101 | 0.001381 | 0.001433 | 0.001120 |
| variant_uses_double_storage.test | COMPILE | 0.099978 | 0.218481 | 0.297229 | — | — | — |
| variant_derived_construct2.test | RUN | 0.137990 | 0.362447 | 0.448735 | 0.001300 | 0.001353 | 0.001029 |
| variant_visit_cx.test | COMPILE | 0.092808 | 0.210383 | 0.260834 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.091440 | 0.214420 | 0.251700 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.093994 | 0.206094 | 0.245623 | — | — | — |
| variant_index_type_126.test | RUN | 0.840643 | 2.031777 | 3.714485 | 0.001319 | 0.001447 | 0.001306 |
| variant_index_type_127.test | RUN | 0.848086 | 2.018409 | 3.784269 | 0.001188 | 0.001410 | 0.001143 |
| variant_index_type_128.test | RUN | 0.859651 | 2.055227 | 3.895963 | 0.001311 | 0.001439 | 0.000855 |
| variant_index_type_129.test | RUN | 0.867105 | 2.086644 | 3.867344 | 0.001270 | 0.001254 | 0.001072 |
| variant_index_type_254.test | RUN | 3.031198 | 7.923690 | 12.328326 | 0.001137 | 0.001378 | 0.001282 |
| variant_index_type_255.test | RUN | 3.055220 | 7.953444 | 12.498713 | 0.001129 | 0.001426 | 0.001192 |
| variant_index_type_256.test | RUN | 3.081903 | 8.301179 | 12.729746 | 0.001252 | 0.001352 | 0.001130 |
| variant_index_type_257.test | RUN | 3.135587 | 8.285559 | 12.808413 | 0.001293 | 0.000944 | 0.001066 |
| variant_default_construct_cx_2.test | COMPILE | 0.095521 | 0.199148 | 0.246651 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.090009 | 0.220335 | 0.258146 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.093483 | 0.215797 | 0.255312 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.091261 | 0.201969 | 0.256245 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.090888 | 0.217198 | 0.258006 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.090743 | 0.202597 | 0.229226 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.084079 | 0.205439 | 0.182168 | — | — | — |
| variant_issue_55.test | RUN | 0.139905 | 0.422275 | 0.389379 | 0.000940 | 0.000940 | 0.000813 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.003×, 0.996× | 1.000× |
| clang | 0.997× | 0.989×, 1.005× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000819s | 0.000850s | 0.000802s | byte equality observed |
| quick.test | 10 | 0.000829s | 0.000386s | 0.000765s | byte equality observed |
| variant_alternative.test | 10 | 0.000795s | 0.000799s | 0.000793s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000831s | 0.000804s | 0.000811s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000829s | 0.000812s | 0.000825s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000818s | 0.000814s | 0.000810s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000831s | 0.000816s | 0.000833s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000815s | 0.000836s | 0.000837s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000834s | 0.000852s | 0.000830s | byte equality observed |
| variant_default_construct.test | 10 | 0.000812s | 0.000867s | 0.000831s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000796s | 0.000810s | 0.000794s | byte equality observed |
| variant_destroy.test | 10 | 0.000804s | 0.000797s | 0.000840s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000820s | 0.000818s | 0.000827s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000841s | 0.000846s | 0.000816s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000821s | 0.000799s | 0.000804s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000867s | 0.000845s | 0.000859s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000798s | 0.000826s | 0.000811s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000843s | 0.000835s | 0.000837s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000812s | 0.000809s | 0.000816s | byte equality observed |
| variant_hash.test | 10 | 0.000806s | 0.000810s | 0.000837s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000803s | 0.000839s | 0.000831s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000833s | 0.000819s | 0.000827s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000835s | 0.000807s | 0.000829s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000836s | 0.000804s | 0.000796s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000829s | 0.000815s | 0.000820s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000830s | 0.000842s | 0.000829s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000836s | 0.000852s | 0.000839s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000835s | 0.000847s | 0.000808s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000843s | 0.000839s | 0.000815s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000795s | 0.000801s | 0.000838s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000816s | 0.000815s | 0.000810s | byte equality observed |
| variant_issue_55.test | 10 | 0.000815s | 0.000818s | 0.000819s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000846s | 0.000850s | 0.000827s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000869s | 0.000854s | 0.000798s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000842s | 0.000831s | 0.000781s | byte equality observed |
| variant_many_types.test | 10 | 0.000818s | 0.000863s | 0.000812s | byte equality observed |
| variant_move_assign.test | 10 | 0.000807s | 0.000838s | 0.000819s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000843s | 0.000855s | 0.000824s | byte equality observed |
| variant_move_construct.test | 10 | 0.000834s | 0.000853s | 0.000795s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000830s | 0.000862s | 0.000810s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000832s | 0.000843s | 0.000831s | byte equality observed |
| variant_size.test | 10 | 0.000823s | 0.000838s | 0.000783s | byte equality observed |
| variant_special.test | 10 | 0.000852s | 0.000902s | 0.000843s | byte equality observed |
| variant_subset.test | 10 | 0.000827s | 0.000862s | 0.000824s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000792s | 0.000832s | 0.000806s | byte equality observed |
| variant_swap.test | 10 | 0.000812s | 0.000845s | 0.000812s | byte equality observed |
| variant_trivial.test | 10 | 0.000825s | 0.000887s | 0.000831s | byte equality observed |
| variant_value_assign.test | 10 | 0.000819s | 0.000857s | 0.000818s | byte equality observed |
| variant_value_construct.test | 10 | 0.000803s | 0.000833s | 0.000841s | byte equality observed |
| variant_valueless.test | 10 | 0.000834s | 0.000878s | 0.000858s | byte equality observed |
| variant_visit.test | 10 | 0.000814s | 0.000840s | 0.000831s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000805s | 0.000831s | 0.000799s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000802s | 0.000833s | 0.000820s | byte equality observed |
| variant_visit_r.test | 10 | 0.000773s | 0.000805s | 0.000780s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
