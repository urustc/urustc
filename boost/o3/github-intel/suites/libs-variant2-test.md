# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.091065 | 0.219838 | 0.279774 | 0.001216 | 0.000534 | 0.001153 |
| variant_size.test | RUN | 0.167379 | 0.532406 | 0.539527 | 0.001242 | 0.001248 | 0.001229 |
| variant_alternative.test | RUN | 0.219017 | 1.761270 | 0.943576 | 0.001219 | 0.001351 | 0.001146 |
| variant_holds_alternative.test | RUN | 0.158277 | 0.396720 | 0.534597 | 0.001320 | 0.001328 | 0.001222 |
| variant_holds_alternative_cx.test | COMPILE | 0.097032 | 0.227340 | 0.299893 | — | — | — |
| variant_get_by_index.test | RUN | 0.259778 | 1.917556 | 1.161577 | 0.001339 | 0.001361 | 0.001279 |
| variant_get_by_index_cx.test | COMPILE | 0.098828 | 0.235547 | 0.318520 | — | — | — |
| variant_get_by_type.test | RUN | 0.264715 | 2.096801 | 1.251426 | 0.001202 | 0.001260 | 0.001354 |
| variant_get_by_type_cx.test | COMPILE | 0.092504 | 0.208653 | 0.257408 | — | — | — |
| variant_default_construct.test | RUN | 0.247009 | 1.532740 | 1.046858 | 0.001125 | 0.001307 | 0.001215 |
| variant_default_construct_cx.test | COMPILE | 0.100896 | 0.222862 | 0.295082 | — | — | — |
| variant_copy_construct.test | RUN | 0.388410 | 2.507440 | 1.840501 | 0.001412 | 0.001230 | 0.001250 |
| variant_copy_construct_cx.test | COMPILE | 0.112511 | 0.253294 | 0.365991 | — | — | — |
| variant_move_construct.test | RUN | 0.366712 | 2.190088 | 1.679564 | 0.001295 | 0.001110 | 0.001220 |
| variant_move_construct_cx.test | COMPILE | 0.088599 | 0.207790 | 0.278560 | — | — | — |
| variant_value_construct.test | RUN | 0.193344 | 0.538120 | 0.709920 | 0.001212 | 0.001254 | 0.001256 |
| variant_value_construct_cx.test | COMPILE | 0.103673 | 0.240496 | 0.333818 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.201113 | 0.544447 | 0.697651 | 0.001340 | 0.001323 | 0.001257 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.104724 | 0.239843 | 0.316632 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.196594 | 0.536917 | 0.694843 | 0.001258 | 0.001320 | 0.001290 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.103362 | 0.237382 | 0.320303 | — | — | — |
| variant_copy_assign.test | RUN | 0.266040 | 1.761025 | 1.101334 | 0.001192 | 0.001175 | 0.001192 |
| variant_copy_assign_cx.test | COMPILE | 0.092097 | 0.205381 | 0.262927 | — | — | — |
| variant_move_assign.test | RUN | 0.259147 | 1.750471 | 1.115708 | 0.001192 | 0.001273 | 0.001234 |
| variant_move_assign_cx.test | COMPILE | 0.091047 | 0.203318 | 0.263073 | — | — | — |
| variant_value_assign.test | RUN | 0.201023 | 0.588521 | 0.761764 | 0.001292 | 0.001230 | 0.001231 |
| variant_value_assign_cx.test | COMPILE | 0.090821 | 0.201340 | 0.269898 | — | — | — |
| variant_emplace_index.test | RUN | 0.221607 | 0.679194 | 0.832456 | 0.001252 | 0.001316 | 0.001326 |
| variant_emplace_index_cx.test | COMPILE | 0.088886 | 0.209139 | 0.261970 | — | — | — |
| variant_emplace_type.test | RUN | 0.203412 | 0.586746 | 0.732400 | 0.001161 | 0.001224 | 0.001254 |
| variant_emplace_type_cx.test | COMPILE | 0.087878 | 0.206547 | 0.264864 | — | — | — |
| variant_swap.test | RUN | 0.216259 | 0.732467 | 0.799549 | 0.001268 | 0.001122 | 0.001297 |
| variant_eq_ne.test | RUN | 0.163060 | 0.438936 | 0.571654 | 0.001104 | 0.001317 | 0.001229 |
| variant_eq_ne_cx.test | COMPILE | 0.090092 | 0.202075 | 0.258505 | — | — | — |
| variant_lt_gt.test | RUN | 0.181670 | 0.508074 | 0.607909 | 0.001292 | 0.001328 | 0.001354 |
| variant_lt_gt_cx.test | COMPILE | 0.089495 | 0.198520 | 0.267072 | — | — | — |
| variant_destroy.test | RUN | 0.179539 | 0.504348 | 0.634552 | 0.001230 | 0.001212 | 0.001315 |
| variant_visit.test | RUN | 1.067688 | 3.845934 | 10.531848 | 0.001221 | 0.001274 | 0.001306 |
| variant_convert_construct.test | RUN | 0.225722 | 0.669129 | 0.886373 | 0.001265 | 0.001380 | 0.001388 |
| variant_subset.test | RUN | 0.226811 | 0.712916 | 0.943144 | 0.001240 | 0.001168 | 0.001238 |
| variant_valueless.test | RUN | 0.169015 | 0.458411 | 0.601120 | 0.001215 | 0.001187 | 0.001336 |
| variant_copy_construct_throw.test | RUN | 0.132255 | 0.340321 | 0.433921 | 0.001252 | 0.001232 | 0.001296 |
| variant_move_construct_throw.test | RUN | 0.129672 | 0.347261 | 0.423148 | 0.001307 | 0.001217 | 0.001094 |
| variant_convert_construct_throw.test | RUN | 0.134192 | 0.372954 | 0.447685 | 0.001200 | 0.001269 | 0.001205 |
| variant_copy_assign_throw.test | RUN | 0.128382 | 0.318565 | 0.423675 | 0.001291 | 0.001291 | 0.001317 |
| variant_move_assign_throw.test | RUN | 0.124782 | 0.322149 | 0.423467 | 0.001259 | 0.001463 | 0.001332 |
| variant_get_by_index_nx.test | RUN | 0.330563 | 1.611653 | 1.114478 | 0.001196 | 0.001230 | 0.001200 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.094394 | 0.232976 | 0.315447 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.337179 | 1.837277 | 1.170510 | 0.001140 | 0.001255 | 0.001323 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.087725 | 0.206901 | 0.261513 | — | — | — |
| variant_subset_nx.test | RUN | 0.239162 | 0.695198 | 0.923555 | 0.001287 | 0.001200 | 0.001349 |
| variant_hash.test | RUN | 0.228430 | 0.800027 | 0.847818 | 0.001251 | 0.000945 | 0.001147 |
| variant_trivial.test | RUN | 1.363466 | 4.505020 | 6.196588 | 0.001221 | 0.001261 | 0.001322 |
| variant_special.test | RUN | 1.312721 | 4.825786 | 6.696849 | 0.001454 | 0.001428 | 0.001266 |
| variant_visit_derived.test | RUN | 0.157395 | 0.410365 | 0.626222 | 0.001348 | 0.001199 | 0.001312 |
| variant_many_types.test | RUN | 1.356302 | 6.213292 | 8.766091 | 0.001208 | 0.001320 | 0.001285 |
| variant_visit_r.test | RUN | 0.584479 | 1.950730 | 3.494927 | 0.001341 | 0.001116 | 0.001308 |
| variant_derived_construct.test | COMPILE | 0.090679 | 0.189896 | 0.278081 | — | — | — |
| variant_visit_by_index.test | RUN | 0.212936 | 0.525428 | 0.811055 | 0.001286 | 0.001334 | 0.001051 |
| variant_ostream_insert.test | RUN | 0.163566 | 0.462561 | 0.493668 | 0.001153 | 0.001423 | 0.001302 |
| is_output_streamable.test | RUN | 0.188199 | 0.916180 | 0.789834 | 0.001248 | 0.001279 | 0.001348 |
| variant_json_value_from.test | RUN | 0.290787 | 0.743005 | 0.949450 | 0.001401 | 0.001303 | 0.001162 |
| variant_json_value_to.test | RUN | 0.372034 | 1.019926 | 1.304197 | 0.001275 | 0.001273 | 0.001272 |
| variant_uses_double_storage.test | COMPILE | 0.097750 | 0.212731 | 0.298794 | — | — | — |
| variant_derived_construct2.test | RUN | 0.137155 | 0.359662 | 0.454026 | 0.001197 | 0.001256 | 0.001201 |
| variant_visit_cx.test | COMPILE | 0.090145 | 0.202494 | 0.261596 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.088920 | 0.204194 | 0.257381 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.088910 | 0.201389 | 0.270740 | — | — | — |
| variant_index_type_126.test | RUN | 0.828929 | 1.989063 | 3.835536 | 0.001272 | 0.001190 | 0.001107 |
| variant_index_type_127.test | RUN | 0.827244 | 2.047597 | 3.877209 | 0.001243 | 0.001394 | 0.001143 |
| variant_index_type_128.test | RUN | 0.839678 | 2.073621 | 3.970668 | 0.001166 | 0.001262 | 0.001100 |
| variant_index_type_129.test | RUN | 0.852562 | 2.066628 | 3.943437 | 0.001171 | 0.001251 | 0.001393 |
| variant_index_type_254.test | RUN | 2.983722 | 7.561423 | 12.425045 | 0.001246 | 0.001362 | 0.001215 |
| variant_index_type_255.test | RUN | 2.978135 | 7.815801 | 12.756983 | 0.001228 | 0.001336 | 0.001108 |
| variant_index_type_256.test | RUN | 3.025469 | 7.816030 | 12.654138 | 0.001162 | 0.001166 | 0.001132 |
| variant_index_type_257.test | RUN | 3.057791 | 8.030490 | 12.704574 | 0.001282 | 0.000869 | 0.001133 |
| variant_default_construct_cx_2.test | COMPILE | 0.086616 | 0.213271 | 0.273402 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.086422 | 0.204447 | 0.256755 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.086627 | 0.216130 | 0.245363 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.091472 | 0.197430 | 0.259867 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.085912 | 0.196536 | 0.248602 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.088846 | 0.205944 | 0.259893 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.078730 | 0.195932 | 0.222285 | — | — | — |
| variant_issue_55.test | RUN | 0.121520 | 0.362359 | 0.395805 | 0.000874 | 0.000923 | 0.000905 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.986×, 0.995× | 1.003× |
| clang | 0.997× | 0.993×, 1.001× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.000791s | 0.000800s | 0.000783s | byte equality observed |
| quick.test | 10 | 0.000798s | 0.000365s | 0.000748s | byte equality observed |
| variant_alternative.test | 10 | 0.000788s | 0.000815s | 0.000785s | byte equality observed |
| variant_convert_construct.test | 10 | 0.000809s | 0.000802s | 0.000784s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.000813s | 0.000838s | 0.000834s | byte equality observed |
| variant_copy_assign.test | 10 | 0.000804s | 0.000835s | 0.000828s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.000845s | 0.000844s | 0.000834s | byte equality observed |
| variant_copy_construct.test | 10 | 0.000837s | 0.000812s | 0.000811s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.000814s | 0.000832s | 0.000819s | byte equality observed |
| variant_default_construct.test | 10 | 0.000819s | 0.000811s | 0.000788s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.000786s | 0.000777s | 0.000784s | byte equality observed |
| variant_destroy.test | 10 | 0.000805s | 0.000807s | 0.000812s | byte equality observed |
| variant_emplace_index.test | 10 | 0.000799s | 0.000790s | 0.000810s | byte equality observed |
| variant_emplace_type.test | 10 | 0.000793s | 0.000825s | 0.000777s | byte equality observed |
| variant_eq_ne.test | 10 | 0.000792s | 0.000796s | 0.000790s | byte equality observed |
| variant_get_by_index.test | 10 | 0.000842s | 0.000832s | 0.000826s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.000787s | 0.000805s | 0.000815s | byte equality observed |
| variant_get_by_type.test | 10 | 0.000815s | 0.000820s | 0.000843s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.000793s | 0.000797s | 0.000770s | byte equality observed |
| variant_hash.test | 10 | 0.000793s | 0.000796s | 0.000779s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.000794s | 0.000795s | 0.000775s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.000805s | 0.000797s | 0.000778s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.000811s | 0.000797s | 0.000807s | byte equality observed |
| variant_index_type_126.test | 10 | 0.000812s | 0.000797s | 0.000794s | byte equality observed |
| variant_index_type_127.test | 10 | 0.000804s | 0.000811s | 0.000790s | byte equality observed |
| variant_index_type_128.test | 10 | 0.000804s | 0.000805s | 0.000797s | byte equality observed |
| variant_index_type_129.test | 10 | 0.000809s | 0.000807s | 0.000803s | byte equality observed |
| variant_index_type_254.test | 10 | 0.000826s | 0.000812s | 0.000811s | byte equality observed |
| variant_index_type_255.test | 10 | 0.000809s | 0.000816s | 0.000821s | byte equality observed |
| variant_index_type_256.test | 10 | 0.000813s | 0.000777s | 0.000833s | byte equality observed |
| variant_index_type_257.test | 10 | 0.000792s | 0.000790s | 0.000826s | byte equality observed |
| variant_issue_55.test | 10 | 0.000792s | 0.000831s | 0.000833s | byte equality observed |
| variant_json_value_from.test | 10 | 0.000819s | 0.000828s | 0.000837s | byte equality observed |
| variant_json_value_to.test | 10 | 0.000824s | 0.000809s | 0.000825s | byte equality observed |
| variant_lt_gt.test | 10 | 0.000812s | 0.000792s | 0.000808s | byte equality observed |
| variant_many_types.test | 10 | 0.000815s | 0.000817s | 0.000841s | byte equality observed |
| variant_move_assign.test | 10 | 0.000812s | 0.000814s | 0.000802s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.000816s | 0.000818s | 0.000819s | byte equality observed |
| variant_move_construct.test | 10 | 0.000808s | 0.000831s | 0.000815s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.000814s | 0.000827s | 0.000821s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.000812s | 0.000798s | 0.000808s | byte equality observed |
| variant_size.test | 10 | 0.000787s | 0.000786s | 0.000803s | byte equality observed |
| variant_special.test | 10 | 0.000847s | 0.000860s | 0.000853s | byte equality observed |
| variant_subset.test | 10 | 0.000827s | 0.000845s | 0.000829s | byte equality observed |
| variant_subset_nx.test | 10 | 0.000800s | 0.000831s | 0.000824s | byte equality observed |
| variant_swap.test | 10 | 0.000814s | 0.000803s | 0.000799s | byte equality observed |
| variant_trivial.test | 10 | 0.000828s | 0.000839s | 0.000809s | byte equality observed |
| variant_value_assign.test | 10 | 0.000818s | 0.000782s | 0.000797s | byte equality observed |
| variant_value_construct.test | 10 | 0.000817s | 0.000798s | 0.000779s | byte equality observed |
| variant_valueless.test | 10 | 0.000841s | 0.000826s | 0.000823s | byte equality observed |
| variant_visit.test | 10 | 0.000798s | 0.000831s | 0.000810s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.000787s | 0.000809s | 0.000774s | byte equality observed |
| variant_visit_derived.test | 10 | 0.000780s | 0.000800s | 0.000774s | byte equality observed |
| variant_visit_r.test | 9 | 0.000787s | 0.000788s | 0.000811s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
