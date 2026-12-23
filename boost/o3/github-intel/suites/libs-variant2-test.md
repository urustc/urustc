# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.095177 | 0.210859 | 0.267309 | 0.001334 | 0.000545 | 0.001132 |
| variant_size.test | RUN | 0.161540 | 0.523424 | 0.521890 | 0.001277 | 0.001274 | 0.001282 |
| variant_alternative.test | RUN | 0.218475 | 1.727506 | 0.927816 | 0.001230 | 0.001271 | 0.001057 |
| variant_holds_alternative.test | RUN | 0.160617 | 0.383966 | 0.529774 | 0.001265 | 0.001294 | 0.001072 |
| variant_holds_alternative_cx.test | COMPILE | 0.098970 | 0.222580 | 0.290740 | — | — | — |
| variant_get_by_index.test | RUN | 0.259779 | 1.902209 | 1.152665 | 0.001351 | 0.001401 | 0.001251 |
| variant_get_by_index_cx.test | COMPILE | 0.102290 | 0.236779 | 0.301631 | — | — | — |
| variant_get_by_type.test | RUN | 0.268559 | 2.061370 | 1.237479 | 0.001243 | 0.001243 | 0.001270 |
| variant_get_by_type_cx.test | COMPILE | 0.092789 | 0.203559 | 0.258397 | — | — | — |
| variant_default_construct.test | RUN | 0.251647 | 1.506887 | 0.994683 | 0.001296 | 0.001185 | 0.001338 |
| variant_default_construct_cx.test | COMPILE | 0.101285 | 0.228725 | 0.306940 | — | — | — |
| variant_copy_construct.test | RUN | 0.382376 | 2.531975 | 1.804901 | 0.001069 | 0.001337 | 0.001242 |
| variant_copy_construct_cx.test | COMPILE | 0.113997 | 0.260607 | 0.366992 | — | — | — |
| variant_move_construct.test | RUN | 0.356685 | 2.145603 | 1.642769 | 0.001222 | 0.001324 | 0.001385 |
| variant_move_construct_cx.test | COMPILE | 0.088398 | 0.209577 | 0.269832 | — | — | — |
| variant_value_construct.test | RUN | 0.194776 | 0.527650 | 0.681689 | 0.001265 | 0.001431 | 0.001267 |
| variant_value_construct_cx.test | COMPILE | 0.101812 | 0.239521 | 0.320007 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.199284 | 0.543754 | 0.690713 | 0.001172 | 0.001156 | 0.001155 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.100393 | 0.238244 | 0.307596 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.195686 | 0.536981 | 0.684266 | 0.001214 | 0.001400 | 0.001136 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.102313 | 0.232247 | 0.311174 | — | — | — |
| variant_copy_assign.test | RUN | 0.261962 | 1.735445 | 1.094537 | 0.001186 | 0.001317 | 0.001199 |
| variant_copy_assign_cx.test | COMPILE | 0.089202 | 0.206755 | 0.255340 | — | — | — |
| variant_move_assign.test | RUN | 0.258172 | 1.729528 | 1.075396 | 0.001135 | 0.001352 | 0.001035 |
| variant_move_assign_cx.test | COMPILE | 0.092057 | 0.204479 | 0.258928 | — | — | — |
| variant_value_assign.test | RUN | 0.199253 | 0.596125 | 0.751561 | 0.001138 | 0.001553 | 0.001117 |
| variant_value_assign_cx.test | COMPILE | 0.087398 | 0.203315 | 0.264140 | — | — | — |
| variant_emplace_index.test | RUN | 0.221741 | 0.703226 | 0.818855 | 0.001422 | 0.001305 | 0.001240 |
| variant_emplace_index_cx.test | COMPILE | 0.089651 | 0.196060 | 0.259968 | — | — | — |
| variant_emplace_type.test | RUN | 0.204817 | 0.598345 | 0.730123 | 0.001334 | 0.001240 | 0.001220 |
| variant_emplace_type_cx.test | COMPILE | 0.088089 | 0.206107 | 0.256481 | — | — | — |
| variant_swap.test | RUN | 0.210870 | 0.740938 | 0.788915 | 0.001325 | 0.001364 | 0.001210 |
| variant_eq_ne.test | RUN | 0.165456 | 0.442589 | 0.558653 | 0.001208 | 0.001343 | 0.001284 |
| variant_eq_ne_cx.test | COMPILE | 0.090777 | 0.206256 | 0.265024 | — | — | — |
| variant_lt_gt.test | RUN | 0.184592 | 0.517411 | 0.580101 | 0.001324 | 0.001101 | 0.001268 |
| variant_lt_gt_cx.test | COMPILE | 0.088944 | 0.202819 | 0.253812 | — | — | — |
| variant_destroy.test | RUN | 0.174639 | 0.504066 | 0.614762 | 0.001252 | 0.001240 | 0.001159 |
| variant_visit.test | RUN | 1.047850 | 3.891268 | 10.435786 | 0.001280 | 0.001259 | 0.001321 |
| variant_convert_construct.test | RUN | 0.226292 | 0.673597 | 0.849617 | 0.001217 | 0.001426 | 0.001177 |
| variant_subset.test | RUN | 0.233082 | 0.713806 | 0.899502 | 0.001275 | 0.001316 | 0.001122 |
| variant_valueless.test | RUN | 0.167840 | 0.460701 | 0.606483 | 0.001130 | 0.001248 | 0.001215 |
| variant_copy_construct_throw.test | RUN | 0.129347 | 0.350629 | 0.419881 | 0.001278 | 0.001282 | 0.001338 |
| variant_move_construct_throw.test | RUN | 0.129122 | 0.344448 | 0.419082 | 0.001356 | 0.001350 | 0.001220 |
| variant_convert_construct_throw.test | RUN | 0.135128 | 0.374740 | 0.445279 | 0.001226 | 0.001188 | 0.001164 |
| variant_copy_assign_throw.test | RUN | 0.127862 | 0.325928 | 0.420856 | 0.001127 | 0.001144 | 0.001179 |
| variant_move_assign_throw.test | RUN | 0.124474 | 0.328470 | 0.418013 | 0.001131 | 0.001328 | 0.001292 |
| variant_get_by_index_nx.test | RUN | 0.323025 | 1.605023 | 1.094021 | 0.001332 | 0.001258 | 0.001325 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.098670 | 0.234113 | 0.303184 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.328096 | 1.799228 | 1.187181 | 0.001195 | 0.001220 | 0.001302 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.085841 | 0.203401 | 0.257249 | — | — | — |
| variant_subset_nx.test | RUN | 0.238767 | 0.689781 | 0.921275 | 0.001214 | 0.001204 | 0.001138 |
| variant_hash.test | RUN | 0.229691 | 0.789321 | 0.827922 | 0.001264 | 0.001362 | 0.001305 |
| variant_trivial.test | RUN | 1.338740 | 4.637266 | 6.146520 | 0.001406 | 0.001490 | 0.001229 |
| variant_special.test | RUN | 1.308190 | 4.934386 | 6.539919 | 0.001250 | 0.001319 | 0.001203 |
| variant_visit_derived.test | RUN | 0.164036 | 0.423175 | 0.628196 | 0.001327 | 0.001239 | 0.001350 |
| variant_many_types.test | RUN | 1.327410 | 6.088578 | 8.700318 | 0.001174 | 0.001145 | 0.001285 |
| variant_visit_r.test | RUN | 0.578531 | 1.884101 | 3.511159 | 0.001304 | 0.001351 | 0.001126 |
| variant_derived_construct.test | COMPILE | 0.092931 | 0.211637 | 0.278685 | — | — | — |
| variant_visit_by_index.test | RUN | 0.208980 | 0.550712 | 0.808388 | 0.001163 | 0.001207 | 0.001162 |
| variant_ostream_insert.test | RUN | 0.150519 | 0.441509 | 0.489717 | 0.001414 | 0.001139 | 0.001309 |
| is_output_streamable.test | RUN | 0.181250 | 0.923637 | 0.773841 | 0.001207 | 0.001145 | 0.001306 |
| variant_json_value_from.test | RUN | 0.290279 | 0.734484 | 0.945516 | 0.001240 | 0.001397 | 0.001216 |
| variant_json_value_to.test | RUN | 0.366496 | 1.012738 | 1.284433 | 0.001236 | 0.001358 | 0.001118 |
| variant_uses_double_storage.test | COMPILE | 0.096929 | 0.212107 | 0.294525 | — | — | — |
| variant_derived_construct2.test | RUN | 0.134100 | 0.347929 | 0.433200 | 0.001228 | 0.001314 | 0.001250 |
| variant_visit_cx.test | COMPILE | 0.085312 | 0.204062 | 0.261032 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.082999 | 0.199157 | 0.249633 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.088054 | 0.199303 | 0.248684 | — | — | — |
| variant_index_type_126.test | RUN | 0.808747 | 1.908416 | 3.748555 | 0.000917 | 0.001008 | 0.001257 |
| variant_index_type_127.test | RUN | 0.826867 | 1.956428 | 3.811032 | 0.001182 | 0.001314 | 0.001190 |
| variant_index_type_128.test | RUN | 0.834051 | 1.971261 | 3.949530 | 0.001292 | 0.001143 | 0.001004 |
| variant_index_type_129.test | RUN | 0.835676 | 2.003553 | 3.911487 | 0.001224 | 0.001163 | 0.001166 |
| variant_index_type_254.test | RUN | 2.955872 | 7.720805 | 12.242677 | 0.001389 | 0.001396 | 0.001250 |
| variant_index_type_255.test | RUN | 2.989532 | 7.808305 | 12.226369 | 0.001202 | 0.001300 | 0.001264 |
| variant_index_type_256.test | RUN | 3.004952 | 8.091195 | 12.700867 | 0.001173 | 0.001027 | 0.001196 |
| variant_index_type_257.test | RUN | 3.028479 | 8.116987 | 12.763632 | 0.001282 | 0.001216 | 0.001247 |
| variant_default_construct_cx_2.test | COMPILE | 0.089390 | 0.195440 | 0.255201 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.082642 | 0.201685 | 0.255441 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.088420 | 0.208346 | 0.254438 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.086874 | 0.205240 | 0.255732 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.083177 | 0.204769 | 0.255334 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.076782 | 0.161791 | 0.234958 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.083083 | 0.182430 | 0.194118 | — | — | — |
| variant_issue_55.test | RUN | 0.127846 | 0.372138 | 0.408858 | 0.000887 | 0.000884 | 0.000837 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.992×, 0.991× | 1.007× |
| clang | 0.994× | 0.994×, 0.994× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000789s | 0.000814s | 0.000784s | byte equality observed |
| quick.test | 10 | 0.000767s | 0.000362s | 0.000765s | byte equality observed |
| variant_alternative.test | 10 | 0.000771s | 0.000776s | 0.000796s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000821s | 0.000791s | 0.000800s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000817s | 0.000813s | 0.000804s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000808s | 0.000801s | 0.000816s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000814s | 0.000801s | 0.000836s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000805s | 0.000793s | 0.000794s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000812s | 0.000805s | 0.000793s | byte equality observed |
| variant_default_construct.test | 10 | 0.000812s | 0.000774s | 0.000774s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000792s | 0.000783s | 0.000796s | byte equality observed |
| variant_destroy.test | 10 | 0.000798s | 0.000780s | 0.000798s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000788s | 0.000826s | 0.000795s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000793s | 0.000828s | 0.000782s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000787s | 0.000779s | 0.000788s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000843s | 0.000838s | 0.000838s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000785s | 0.000766s | 0.000773s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000822s | 0.000807s | 0.000818s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000796s | 0.000782s | 0.000803s | byte equality observed |
| variant_hash.test | 10 | 0.000783s | 0.000818s | 0.000794s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000777s | 0.000801s | 0.000800s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000802s | 0.000797s | 0.000785s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000802s | 0.000799s | 0.000792s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000817s | 0.000763s | 0.000787s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000804s | 0.000768s | 0.000792s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000787s | 0.000780s | 0.000793s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000798s | 0.000780s | 0.000780s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000804s | 0.000797s | 0.000807s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000788s | 0.000789s | 0.000811s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000804s | 0.000778s | 0.000805s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000799s | 0.000792s | 0.000799s | byte equality observed |
| variant_issue_55.test | 10 | 0.000799s | 0.000793s | 0.000806s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000841s | 0.000841s | 0.000824s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000811s | 0.000842s | 0.000838s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000799s | 0.000794s | 0.000806s | byte equality observed |
| variant_many_types.test | 10 | 0.000834s | 0.000832s | 0.000804s | byte equality observed |
| variant_move_assign.test | 10 | 0.000803s | 0.000793s | 0.000792s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000794s | 0.000832s | 0.000789s | byte equality observed |
| variant_move_construct.test | 10 | 0.000799s | 0.000817s | 0.000768s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000786s | 0.000802s | 0.000809s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000816s | 0.000807s | 0.000794s | byte equality observed |
| variant_size.test | 10 | 0.000793s | 0.000781s | 0.000785s | byte equality observed |
| variant_special.test | 10 | 0.000841s | 0.000832s | 0.000816s | byte equality observed |
| variant_subset.test | 10 | 0.000815s | 0.000806s | 0.000801s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000801s | 0.000790s | 0.000794s | byte equality observed |
| variant_swap.test | 10 | 0.000769s | 0.000800s | 0.000774s | byte equality observed |
| variant_trivial.test | 10 | 0.000825s | 0.000857s | 0.000802s | byte equality observed |
| variant_value_assign.test | 10 | 0.000820s | 0.000788s | 0.000790s | byte equality observed |
| variant_value_construct.test | 10 | 0.000773s | 0.000789s | 0.000783s | byte equality observed |
| variant_valueless.test | 10 | 0.000810s | 0.000812s | 0.000837s | byte equality observed |
| variant_visit.test | 10 | 0.000788s | 0.000779s | 0.000816s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000768s | 0.000774s | 0.000775s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000799s | 0.000796s | 0.000782s | byte equality observed |
| variant_visit_r.test | 10 | 0.000783s | 0.000764s | 0.000765s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
