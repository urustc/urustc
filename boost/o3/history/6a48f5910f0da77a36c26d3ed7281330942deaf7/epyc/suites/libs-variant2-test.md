# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.179058 | 0.356339 | 0.601682 | 0.001935 | 0.001009 | 0.001994 |
| variant_size.test | RUN | 0.275565 | 0.852288 | 1.060988 | 0.002158 | 0.002174 | 0.002032 |
| variant_alternative.test | RUN | 0.380862 | 2.605597 | 1.801033 | 0.002080 | 0.002113 | 0.001992 |
| variant_holds_alternative.test | RUN | 0.272349 | 0.649565 | 1.049831 | 0.001890 | 0.002038 | 0.001902 |
| variant_holds_alternative_cx.test | COMPILE | 0.181911 | 0.390661 | 0.623458 | — | — | — |
| variant_get_by_index.test | RUN | 0.407774 | 2.913299 | 2.140144 | 0.002042 | 0.001944 | 0.002074 |
| variant_get_by_index_cx.test | COMPILE | 0.184368 | 0.390620 | 0.667813 | — | — | — |
| variant_get_by_type.test | RUN | 0.454563 | 3.062171 | 2.290987 | 0.001949 | 0.002060 | 0.002047 |
| variant_get_by_type_cx.test | COMPILE | 0.158867 | 0.357495 | 0.550667 | — | — | — |
| variant_default_construct.test | RUN | 0.402233 | 2.310306 | 1.870498 | 0.002154 | 0.002016 | 0.001966 |
| variant_default_construct_cx.test | COMPILE | 0.178598 | 0.348166 | 0.643259 | — | — | — |
| variant_copy_construct.test | RUN | 0.642822 | 3.870619 | 3.300130 | 0.001738 | 0.002148 | 0.002148 |
| variant_copy_construct_cx.test | COMPILE | 0.198528 | 0.424434 | 0.761981 | — | — | — |
| variant_move_construct.test | RUN | 0.605750 | 3.328728 | 3.018972 | 0.002043 | 0.001866 | 0.001898 |
| variant_move_construct_cx.test | COMPILE | 0.161583 | 0.365034 | 0.551176 | — | — | — |
| variant_value_construct.test | RUN | 0.332696 | 0.889082 | 1.364029 | 0.001840 | 0.001982 | 0.002069 |
| variant_value_construct_cx.test | COMPILE | 0.197898 | 0.399583 | 0.626201 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.323861 | 0.854730 | 1.382395 | 0.001729 | 0.001915 | 0.001930 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.180469 | 0.398997 | 0.676037 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.322923 | 0.875167 | 1.329887 | 0.001958 | 0.002006 | 0.002130 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.183751 | 0.401756 | 0.602148 | — | — | — |
| variant_copy_assign.test | RUN | 0.431947 | 2.676670 | 2.081355 | 0.001881 | 0.002076 | 0.002015 |
| variant_copy_assign_cx.test | COMPILE | 0.165076 | 0.357638 | 0.526710 | — | — | — |
| variant_move_assign.test | RUN | 0.436412 | 2.633335 | 2.076181 | 0.001919 | 0.002194 | 0.002110 |
| variant_move_assign_cx.test | COMPILE | 0.160914 | 0.351803 | 0.543594 | — | — | — |
| variant_value_assign.test | RUN | 0.341785 | 0.979863 | 1.483325 | 0.002041 | 0.001950 | 0.002003 |
| variant_value_assign_cx.test | COMPILE | 0.162022 | 0.345367 | 0.553419 | — | — | — |
| variant_emplace_index.test | RUN | 0.372524 | 1.134095 | 1.642775 | 0.001658 | 0.001935 | 0.002002 |
| variant_emplace_index_cx.test | COMPILE | 0.175825 | 0.339400 | 0.540844 | — | — | — |
| variant_emplace_type.test | RUN | 0.329501 | 0.970106 | 1.389096 | 0.001940 | 0.002078 | 0.002053 |
| variant_emplace_type_cx.test | COMPILE | 0.159368 | 0.341169 | 0.562642 | — | — | — |
| variant_swap.test | RUN | 0.343319 | 1.188981 | 1.596005 | 0.002052 | 0.001982 | 0.001805 |
| variant_eq_ne.test | RUN | 0.290310 | 0.732999 | 1.169552 | 0.001706 | 0.002222 | 0.001733 |
| variant_eq_ne_cx.test | COMPILE | 0.160954 | 0.347316 | 0.508618 | — | — | — |
| variant_lt_gt.test | RUN | 0.309695 | 0.842956 | 1.228518 | 0.001918 | 0.002018 | 0.002092 |
| variant_lt_gt_cx.test | COMPILE | 0.158342 | 0.334957 | 0.569816 | — | — | — |
| variant_destroy.test | RUN | 0.311972 | 0.821268 | 1.251747 | 0.002024 | 0.002126 | 0.002022 |
| variant_visit.test | RUN | 1.830260 | 6.126510 | 18.525590 | 0.001936 | 0.002166 | 0.002027 |
| variant_convert_construct.test | RUN | 0.388304 | 1.069375 | 1.688863 | 0.001914 | 0.002080 | 0.002069 |
| variant_subset.test | RUN | 0.402271 | 1.150737 | 1.740223 | 0.001944 | 0.001921 | 0.002148 |
| variant_valueless.test | RUN | 0.302718 | 0.789764 | 1.228700 | 0.001959 | 0.002196 | 0.001935 |
| variant_copy_construct_throw.test | RUN | 0.219876 | 0.541664 | 0.816851 | 0.001947 | 0.002246 | 0.001962 |
| variant_move_construct_throw.test | RUN | 0.228345 | 0.534604 | 0.814586 | 0.001884 | 0.002102 | 0.002072 |
| variant_convert_construct_throw.test | RUN | 0.240560 | 0.597624 | 0.951867 | 0.001850 | 0.002259 | 0.001980 |
| variant_copy_assign_throw.test | RUN | 0.228348 | 0.546174 | 0.810253 | 0.002000 | 0.002163 | 0.002128 |
| variant_move_assign_throw.test | RUN | 0.224198 | 0.541654 | 0.823765 | 0.001900 | 0.002070 | 0.002024 |
| variant_get_by_index_nx.test | RUN | 0.504307 | 2.530400 | 2.175736 | 0.002138 | 0.002035 | 0.002115 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.176022 | 0.438508 | 0.606534 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.521055 | 2.770140 | 2.257271 | 0.001910 | 0.002078 | 0.002094 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.162242 | 0.352312 | 0.554985 | — | — | — |
| variant_subset_nx.test | RUN | 0.423159 | 1.141697 | 1.819508 | 0.001732 | 0.001993 | 0.002050 |
| variant_hash.test | RUN | 0.421117 | 1.284994 | 1.656639 | 0.002156 | 0.002094 | 0.001922 |
| variant_trivial.test | RUN | 2.364860 | 6.867309 | 12.263866 | 0.001992 | 0.002091 | 0.001923 |
| variant_special.test | RUN | 2.306187 | 7.811270 | 12.314733 | 0.002100 | 0.002120 | 0.001759 |
| variant_visit_derived.test | RUN | 0.274385 | 0.695424 | 1.185889 | 0.002106 | 0.001932 | 0.001815 |
| variant_many_types.test | RUN | 2.262339 | 9.775427 | 16.028190 | 0.001890 | 0.002226 | 0.002170 |
| variant_visit_r.test | RUN | 1.054369 | 3.092558 | 6.162834 | 0.002106 | 0.002154 | 0.001932 |
| variant_derived_construct.test | COMPILE | 0.154599 | 0.381073 | 0.514663 | — | — | — |
| variant_visit_by_index.test | RUN | 0.360506 | 0.906009 | 1.605838 | 0.001670 | 0.002030 | 0.002128 |
| variant_ostream_insert.test | RUN | 0.264901 | 0.736645 | 1.087071 | 0.002008 | 0.002163 | 0.002089 |
| is_output_streamable.test | RUN | 0.315399 | 1.443723 | 1.425783 | 0.001733 | 0.002100 | 0.002066 |
| variant_json_value_from.test | RUN | 0.504826 | 1.258819 | 1.885359 | 0.001979 | 0.002104 | 0.002211 |
| variant_json_value_to.test | RUN | 0.622066 | 1.615609 | 2.471640 | 0.002229 | 0.002169 | 0.001947 |
| variant_uses_double_storage.test | COMPILE | 0.176029 | 0.362869 | 0.593627 | — | — | — |
| variant_derived_construct2.test | RUN | 0.235539 | 0.585624 | 0.955559 | 0.001684 | 0.001952 | 0.002003 |
| variant_visit_cx.test | COMPILE | 0.170273 | 0.356375 | 0.476590 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.156998 | 0.371370 | 0.529287 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.156746 | 0.355910 | 0.540290 | — | — | — |
| variant_index_type_126.test | RUN | 1.435464 | 3.347921 | 7.737562 | 0.002070 | 0.001867 | 0.001923 |
| variant_index_type_127.test | RUN | 1.464489 | 3.398150 | 7.888327 | 0.001886 | 0.002008 | 0.002160 |
| variant_index_type_128.test | RUN | 1.493388 | 3.448867 | 7.973016 | 0.002009 | 0.002116 | 0.002140 |
| variant_index_type_129.test | RUN | 1.474805 | 3.425701 | 7.973065 | 0.002065 | 0.001886 | 0.002036 |
| variant_index_type_254.test | RUN | 4.844004 | 12.040817 | 22.513696 | 0.001987 | 0.002168 | 0.002054 |
| variant_index_type_255.test | RUN | 5.052808 | 11.983756 | 22.575437 | 0.001732 | 0.002123 | 0.002054 |
| variant_index_type_256.test | RUN | 5.044002 | 12.285510 | 22.831184 | 0.001781 | 0.002040 | 0.001960 |
| variant_index_type_257.test | RUN | 4.989871 | 12.423990 | 22.961485 | 0.001764 | 0.002162 | 0.001831 |
| variant_default_construct_cx_2.test | COMPILE | 0.149743 | 0.390192 | 0.472224 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.152802 | 0.347262 | 0.545911 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.149704 | 0.390783 | 0.546059 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.160436 | 0.339769 | 0.532307 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.160882 | 0.355055 | 0.549529 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.159001 | 0.322472 | 0.553770 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.143525 | 0.325633 | 0.351081 | — | — | — |
| variant_issue_55.test | RUN | 0.186293 | 0.585746 | 0.706862 | 0.001465 | 0.001561 | 0.001508 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.991×, 0.990× | 0.999× |
| clang | 0.995× | 0.990×, 1.000× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001445s | 0.001478s | 0.001494s | byte equality observed |
| quick.test | 10 | 0.001416s | 0.000658s | 0.001437s | byte equality observed |
| variant_alternative.test | 10 | 0.001436s | 0.001470s | 0.001400s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001456s | 0.001483s | 0.001448s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001472s | 0.001487s | 0.001507s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001476s | 0.001469s | 0.001426s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001481s | 0.001516s | 0.001510s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001477s | 0.001467s | 0.001444s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001482s | 0.001514s | 0.001489s | byte equality observed |
| variant_default_construct.test | 10 | 0.001461s | 0.001451s | 0.001422s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001442s | 0.001433s | 0.001483s | byte equality observed |
| variant_destroy.test | 10 | 0.001463s | 0.001470s | 0.001450s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001466s | 0.001436s | 0.001416s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001439s | 0.001435s | 0.001437s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001445s | 0.001456s | 0.001431s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001538s | 0.001589s | 0.001539s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001484s | 0.001442s | 0.001412s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001543s | 0.001529s | 0.001521s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001470s | 0.001477s | 0.001437s | byte equality observed |
| variant_hash.test | 9 | 0.001469s | 0.001457s | 0.001411s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001443s | 0.001463s | 0.001517s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001458s | 0.001469s | 0.001471s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001477s | 0.001423s | 0.001439s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001464s | 0.001418s | 0.001426s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001460s | 0.001415s | 0.001468s | byte equality observed |
| variant_index_type_128.test | 8 | 0.001443s | 0.001432s | 0.001433s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001444s | 0.001429s | 0.001421s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001455s | 0.001452s | 0.001484s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001443s | 0.001446s | 0.001441s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001457s | 0.001439s | 0.001468s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001459s | 0.001503s | 0.001448s | byte equality observed |
| variant_issue_55.test | 8 | 0.001463s | 0.001437s | 0.001471s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001485s | 0.001497s | 0.001462s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001506s | 0.001507s | 0.001470s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001455s | 0.001466s | 0.001453s | byte equality observed |
| variant_many_types.test | 10 | 0.001514s | 0.001490s | 0.001509s | byte equality observed |
| variant_move_assign.test | 10 | 0.001501s | 0.001447s | 0.001452s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001488s | 0.001524s | 0.001477s | byte equality observed |
| variant_move_construct.test | 10 | 0.001458s | 0.001456s | 0.001434s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001478s | 0.001537s | 0.001498s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001517s | 0.001494s | 0.001485s | byte equality observed |
| variant_size.test | 10 | 0.001441s | 0.001435s | 0.001458s | byte equality observed |
| variant_special.test | 10 | 0.001542s | 0.001572s | 0.001520s | byte equality observed |
| variant_subset.test | 10 | 0.001518s | 0.001506s | 0.001508s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001441s | 0.001464s | 0.001480s | byte equality observed |
| variant_swap.test | 10 | 0.001456s | 0.001486s | 0.001452s | byte equality observed |
| variant_trivial.test | 10 | 0.001509s | 0.001533s | 0.001448s | byte equality observed |
| variant_value_assign.test | 10 | 0.001454s | 0.001473s | 0.001450s | byte equality observed |
| variant_value_construct.test | 10 | 0.001444s | 0.001446s | 0.001426s | byte equality observed |
| variant_valueless.test | 10 | 0.001513s | 0.001551s | 0.001537s | byte equality observed |
| variant_visit.test | 10 | 0.001477s | 0.001476s | 0.001442s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001459s | 0.001448s | 0.001430s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001445s | 0.001431s | 0.001448s | byte equality observed |
| variant_visit_r.test | 10 | 0.001457s | 0.001453s | 0.001459s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
