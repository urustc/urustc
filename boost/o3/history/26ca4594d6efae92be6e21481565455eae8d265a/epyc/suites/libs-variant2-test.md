# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.183704 | 0.355442 | 0.576862 | 0.002005 | 0.000959 | 0.002008 |
| variant_size.test | RUN | 0.291137 | 0.867574 | 1.069132 | 0.002208 | 0.002220 | 0.002133 |
| variant_alternative.test | RUN | 0.387107 | 2.707156 | 1.766746 | 0.001972 | 0.002236 | 0.001670 |
| variant_holds_alternative.test | RUN | 0.286774 | 0.660886 | 1.088799 | 0.001880 | 0.002136 | 0.001866 |
| variant_holds_alternative_cx.test | COMPILE | 0.179217 | 0.404683 | 0.639773 | — | — | — |
| variant_get_by_index.test | RUN | 0.455605 | 2.911163 | 2.146412 | 0.002106 | 0.002600 | 0.002057 |
| variant_get_by_index_cx.test | COMPILE | 0.182646 | 0.407647 | 0.660099 | — | — | — |
| variant_get_by_type.test | RUN | 0.460174 | 3.058955 | 2.350335 | 0.002149 | 0.002222 | 0.001987 |
| variant_get_by_type_cx.test | COMPILE | 0.170584 | 0.348887 | 0.562608 | — | — | — |
| variant_default_construct.test | RUN | 0.431996 | 2.332720 | 1.887911 | 0.002106 | 0.002079 | 0.002113 |
| variant_default_construct_cx.test | COMPILE | 0.193183 | 0.383330 | 0.653526 | — | — | — |
| variant_copy_construct.test | RUN | 0.645693 | 3.837793 | 3.288380 | 0.001896 | 0.002102 | 0.002062 |
| variant_copy_construct_cx.test | COMPILE | 0.207615 | 0.427200 | 0.764419 | — | — | — |
| variant_move_construct.test | RUN | 0.631596 | 3.372213 | 3.060627 | 0.002042 | 0.002011 | 0.001926 |
| variant_move_construct_cx.test | COMPILE | 0.173641 | 0.364468 | 0.564741 | — | — | — |
| variant_value_construct.test | RUN | 0.352296 | 0.906801 | 1.357079 | 0.001972 | 0.002233 | 0.002072 |
| variant_value_construct_cx.test | COMPILE | 0.193400 | 0.397497 | 0.629715 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.350781 | 0.862694 | 1.418730 | 0.002164 | 0.001787 | 0.002070 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.186067 | 0.398608 | 0.675969 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.346347 | 0.869035 | 1.307717 | 0.002032 | 0.001926 | 0.001975 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.188382 | 0.407151 | 0.658778 | — | — | — |
| variant_copy_assign.test | RUN | 0.460282 | 2.641853 | 2.127676 | 0.002190 | 0.002130 | 0.001949 |
| variant_copy_assign_cx.test | COMPILE | 0.163387 | 0.357564 | 0.504956 | — | — | — |
| variant_move_assign.test | RUN | 0.447378 | 2.642270 | 2.085131 | 0.002116 | 0.002297 | 0.002014 |
| variant_move_assign_cx.test | COMPILE | 0.160735 | 0.357932 | 0.528107 | — | — | — |
| variant_value_assign.test | RUN | 0.357828 | 0.976481 | 1.503102 | 0.001748 | 0.002020 | 0.002179 |
| variant_value_assign_cx.test | COMPILE | 0.165783 | 0.335433 | 0.552492 | — | — | — |
| variant_emplace_index.test | RUN | 0.392672 | 1.141064 | 1.586283 | 0.002032 | 0.002218 | 0.002074 |
| variant_emplace_index_cx.test | COMPILE | 0.170676 | 0.367780 | 0.499470 | — | — | — |
| variant_emplace_type.test | RUN | 0.360946 | 0.960630 | 1.467451 | 0.002104 | 0.002214 | 0.001688 |
| variant_emplace_type_cx.test | COMPILE | 0.161828 | 0.352753 | 0.570890 | — | — | — |
| variant_swap.test | RUN | 0.375145 | 1.205411 | 1.584958 | 0.002044 | 0.002254 | 0.002138 |
| variant_eq_ne.test | RUN | 0.291552 | 0.727376 | 1.116317 | 0.001922 | 0.002250 | 0.002158 |
| variant_eq_ne_cx.test | COMPILE | 0.173644 | 0.365856 | 0.553941 | — | — | — |
| variant_lt_gt.test | RUN | 0.332804 | 0.840638 | 1.201363 | 0.001788 | 0.002292 | 0.001973 |
| variant_lt_gt_cx.test | COMPILE | 0.158004 | 0.333951 | 0.494704 | — | — | — |
| variant_destroy.test | RUN | 0.311059 | 0.832150 | 1.225290 | 0.002175 | 0.002257 | 0.002032 |
| variant_visit.test | RUN | 1.850226 | 6.330771 | 18.110843 | 0.001932 | 0.001601 | 0.001976 |
| variant_convert_construct.test | RUN | 0.407713 | 1.082994 | 1.700495 | 0.002077 | 0.002296 | 0.002058 |
| variant_subset.test | RUN | 0.404345 | 1.192303 | 1.712249 | 0.001711 | 0.002020 | 0.002029 |
| variant_valueless.test | RUN | 0.313550 | 0.753190 | 1.228252 | 0.001870 | 0.002224 | 0.002002 |
| variant_copy_construct_throw.test | RUN | 0.252496 | 0.550453 | 0.865235 | 0.002162 | 0.002309 | 0.002041 |
| variant_move_construct_throw.test | RUN | 0.228565 | 0.560270 | 0.844346 | 0.001958 | 0.001876 | 0.002112 |
| variant_convert_construct_throw.test | RUN | 0.240505 | 0.559341 | 0.890198 | 0.001934 | 0.001879 | 0.002199 |
| variant_copy_assign_throw.test | RUN | 0.222420 | 0.543586 | 0.888544 | 0.002102 | 0.002291 | 0.002037 |
| variant_move_assign_throw.test | RUN | 0.225714 | 0.539996 | 0.840362 | 0.002023 | 0.002260 | 0.001932 |
| variant_get_by_index_nx.test | RUN | 0.520400 | 2.545035 | 2.166280 | 0.002048 | 0.002069 | 0.002002 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.170596 | 0.437820 | 0.654397 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.555768 | 2.764294 | 2.201455 | 0.002128 | 0.002032 | 0.002113 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.162603 | 0.367487 | 0.544162 | — | — | — |
| variant_subset_nx.test | RUN | 0.432335 | 1.142531 | 1.850811 | 0.002077 | 0.001930 | 0.002004 |
| variant_hash.test | RUN | 0.396132 | 1.317470 | 1.674758 | 0.002016 | 0.002206 | 0.001976 |
| variant_trivial.test | RUN | 2.501009 | 6.956101 | 12.055420 | 0.002150 | 0.001924 | 0.002122 |
| variant_special.test | RUN | 2.482621 | 7.833501 | 12.581803 | 0.002235 | 0.002073 | 0.002155 |
| variant_visit_derived.test | RUN | 0.313804 | 0.705608 | 1.143603 | 0.002028 | 0.002232 | 0.001911 |
| variant_many_types.test | RUN | 2.215171 | 9.955779 | 16.375186 | 0.001799 | 0.002030 | 0.001998 |
| variant_visit_r.test | RUN | 0.998761 | 3.122896 | 6.175030 | 0.002262 | 0.002258 | 0.001852 |
| variant_derived_construct.test | COMPILE | 0.174359 | 0.375222 | 0.561379 | — | — | — |
| variant_visit_by_index.test | RUN | 0.370570 | 0.901682 | 1.524348 | 0.001952 | 0.002178 | 0.001967 |
| variant_ostream_insert.test | RUN | 0.260451 | 0.760073 | 1.110008 | 0.002061 | 0.002226 | 0.001938 |
| is_output_streamable.test | RUN | 0.337350 | 1.566851 | 1.402436 | 0.002058 | 0.002010 | 0.002068 |
| variant_json_value_from.test | RUN | 0.514675 | 1.163023 | 1.919636 | 0.002196 | 0.002036 | 0.002247 |
| variant_json_value_to.test | RUN | 0.633119 | 1.605652 | 2.460913 | 0.002120 | 0.002124 | 0.001561 |
| variant_uses_double_storage.test | COMPILE | 0.180258 | 0.373512 | 0.610224 | — | — | — |
| variant_derived_construct2.test | RUN | 0.244728 | 0.604373 | 0.939687 | 0.002006 | 0.002193 | 0.002106 |
| variant_visit_cx.test | COMPILE | 0.165367 | 0.362636 | 0.558839 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.171833 | 0.367549 | 0.539843 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.161402 | 0.353669 | 0.549673 | — | — | — |
| variant_index_type_126.test | RUN | 1.481620 | 3.390490 | 7.627993 | 0.001915 | 0.002032 | 0.001882 |
| variant_index_type_127.test | RUN | 1.548113 | 3.442169 | 7.806086 | 0.002010 | 0.002161 | 0.002108 |
| variant_index_type_128.test | RUN | 1.522133 | 3.513833 | 7.851447 | 0.001841 | 0.002178 | 0.002112 |
| variant_index_type_129.test | RUN | 1.515583 | 3.469048 | 7.805046 | 0.001973 | 0.001882 | 0.002106 |
| variant_index_type_254.test | RUN | 5.012315 | 12.167319 | 22.731070 | 0.001956 | 0.001900 | 0.001967 |
| variant_index_type_255.test | RUN | 4.890587 | 12.203473 | 23.127071 | 0.001809 | 0.002000 | 0.001752 |
| variant_index_type_256.test | RUN | 4.925217 | 12.317022 | 23.162582 | 0.001779 | 0.001918 | 0.001970 |
| variant_index_type_257.test | RUN | 5.044141 | 12.408133 | 23.610277 | 0.001810 | 0.002162 | 0.001928 |
| variant_default_construct_cx_2.test | COMPILE | 0.159297 | 0.339841 | 0.542742 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.156845 | 0.347801 | 0.533955 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.150551 | 0.347100 | 0.547884 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.160120 | 0.364967 | 0.565902 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.158281 | 0.351337 | 0.529571 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.166511 | 0.342535 | 0.547853 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.150740 | 0.263183 | 0.405913 | — | — | — |
| variant_issue_55.test | RUN | 0.200453 | 0.588845 | 0.709338 | 0.001501 | 0.001529 | 0.001325 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.993×, 0.993× | 1.013× |
| clang | 0.996× | 1.002×, 0.990× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001444s | 0.001489s | 0.001435s | byte equality observed |
| quick.test | 10 | 0.001415s | 0.000667s | 0.001451s | byte equality observed |
| variant_alternative.test | 10 | 0.001479s | 0.001502s | 0.001476s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001455s | 0.001458s | 0.001455s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001501s | 0.001504s | 0.001465s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001463s | 0.001463s | 0.001451s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001441s | 0.001496s | 0.001504s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001453s | 0.001491s | 0.001455s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001477s | 0.001502s | 0.001492s | byte equality observed |
| variant_default_construct.test | 10 | 0.001443s | 0.001479s | 0.001424s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001443s | 0.001491s | 0.001416s | byte equality observed |
| variant_destroy.test | 10 | 0.001446s | 0.001449s | 0.001460s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001480s | 0.001489s | 0.001450s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001486s | 0.001453s | 0.001461s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001456s | 0.001458s | 0.001448s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001570s | 0.001583s | 0.001581s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001457s | 0.001471s | 0.001464s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001520s | 0.001541s | 0.001522s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001447s | 0.001471s | 0.001465s | byte equality observed |
| variant_hash.test | 10 | 0.001466s | 0.001510s | 0.001448s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001436s | 0.001498s | 0.001496s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001460s | 0.001488s | 0.001436s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001461s | 0.001498s | 0.001464s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001466s | 0.001462s | 0.001422s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001480s | 0.001451s | 0.001440s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001439s | 0.001445s | 0.001453s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001458s | 0.001462s | 0.001428s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001473s | 0.001450s | 0.001433s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001486s | 0.001419s | 0.001473s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001451s | 0.001460s | 0.001488s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001465s | 0.001441s | 0.001432s | byte equality observed |
| variant_issue_55.test | 10 | 0.001476s | 0.001452s | 0.001475s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001523s | 0.001494s | 0.001477s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001501s | 0.001497s | 0.001542s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001460s | 0.001480s | 0.001446s | byte equality observed |
| variant_many_types.test | 10 | 0.001517s | 0.001511s | 0.001492s | byte equality observed |
| variant_move_assign.test | 10 | 0.001468s | 0.001450s | 0.001485s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001491s | 0.001507s | 0.001471s | byte equality observed |
| variant_move_construct.test | 10 | 0.001479s | 0.001467s | 0.001446s | byte equality observed |
| variant_move_construct_throw.test | 7 | 0.001493s | 0.001529s | 0.001484s | byte equality observed |
| variant_ostream_insert.test | 9 | 0.001473s | 0.001478s | 0.001509s | byte equality observed |
| variant_size.test | 10 | 0.001448s | 0.001494s | 0.001478s | byte equality observed |
| variant_special.test | 10 | 0.001556s | 0.001491s | 0.001518s | byte equality observed |
| variant_subset.test | 10 | 0.001499s | 0.001509s | 0.001477s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001475s | 0.001453s | 0.001461s | byte equality observed |
| variant_swap.test | 10 | 0.001472s | 0.001491s | 0.001447s | byte equality observed |
| variant_trivial.test | 10 | 0.001526s | 0.001478s | 0.001471s | byte equality observed |
| variant_value_assign.test | 10 | 0.001469s | 0.001463s | 0.001432s | byte equality observed |
| variant_value_construct.test | 10 | 0.001460s | 0.001504s | 0.001445s | byte equality observed |
| variant_valueless.test | 10 | 0.001514s | 0.001545s | 0.001492s | byte equality observed |
| variant_visit.test | 10 | 0.001484s | 0.001473s | 0.001434s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001451s | 0.001439s | 0.001408s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001435s | 0.001418s | 0.001461s | byte equality observed |
| variant_visit_r.test | 10 | 0.001482s | 0.001408s | 0.001480s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
