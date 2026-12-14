# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.178543 | 0.356499 | 0.592215 | 0.001796 | 0.000935 | 0.002050 |
| variant_size.test | RUN | 0.289057 | 0.874645 | 1.109477 | 0.002074 | 0.002032 | 0.002008 |
| variant_alternative.test | RUN | 0.371775 | 2.662865 | 1.750983 | 0.001918 | 0.002058 | 0.001399 |
| variant_holds_alternative.test | RUN | 0.272102 | 0.666402 | 1.084444 | 0.001902 | 0.001997 | 0.001893 |
| variant_holds_alternative_cx.test | COMPILE | 0.177355 | 0.383267 | 0.623303 | — | — | — |
| variant_get_by_index.test | RUN | 0.422152 | 2.887462 | 2.137675 | 0.002096 | 0.002084 | 0.002261 |
| variant_get_by_index_cx.test | COMPILE | 0.189406 | 0.399658 | 0.666082 | — | — | — |
| variant_get_by_type.test | RUN | 0.421480 | 3.068434 | 2.304400 | 0.002209 | 0.002044 | 0.002062 |
| variant_get_by_type_cx.test | COMPILE | 0.169370 | 0.356492 | 0.539370 | — | — | — |
| variant_default_construct.test | RUN | 0.437278 | 2.269438 | 1.881400 | 0.001888 | 0.002229 | 0.001927 |
| variant_default_construct_cx.test | COMPILE | 0.178007 | 0.378876 | 0.656817 | — | — | — |
| variant_copy_construct.test | RUN | 0.640211 | 3.751908 | 3.296633 | 0.001763 | 0.002214 | 0.002019 |
| variant_copy_construct_cx.test | COMPILE | 0.194777 | 0.433743 | 0.753251 | — | — | — |
| variant_move_construct.test | RUN | 0.589937 | 3.278246 | 3.053838 | 0.001924 | 0.001806 | 0.002086 |
| variant_move_construct_cx.test | COMPILE | 0.169884 | 0.356034 | 0.562916 | — | — | — |
| variant_value_construct.test | RUN | 0.328184 | 0.871919 | 1.367287 | 0.001842 | 0.002036 | 0.002058 |
| variant_value_construct_cx.test | COMPILE | 0.171066 | 0.407313 | 0.631681 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.334291 | 0.886501 | 1.333885 | 0.001880 | 0.001946 | 0.002130 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.170997 | 0.391564 | 0.639699 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.325625 | 0.876411 | 1.410321 | 0.001899 | 0.002059 | 0.002023 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.174792 | 0.406331 | 0.616527 | — | — | — |
| variant_copy_assign.test | RUN | 0.431755 | 2.662479 | 2.096137 | 0.001750 | 0.002016 | 0.001996 |
| variant_copy_assign_cx.test | COMPILE | 0.155533 | 0.344280 | 0.544314 | — | — | — |
| variant_move_assign.test | RUN | 0.446054 | 2.615539 | 2.086760 | 0.001828 | 0.002112 | 0.001923 |
| variant_move_assign_cx.test | COMPILE | 0.154165 | 0.351297 | 0.559950 | — | — | — |
| variant_value_assign.test | RUN | 0.345025 | 0.955293 | 1.515571 | 0.001999 | 0.002148 | 0.002090 |
| variant_value_assign_cx.test | COMPILE | 0.162199 | 0.336034 | 0.530968 | — | — | — |
| variant_emplace_index.test | RUN | 0.379486 | 1.117666 | 1.607020 | 0.002128 | 0.002174 | 0.001984 |
| variant_emplace_index_cx.test | COMPILE | 0.166804 | 0.363859 | 0.506621 | — | — | — |
| variant_emplace_type.test | RUN | 0.331498 | 0.964765 | 1.500688 | 0.002072 | 0.002150 | 0.002120 |
| variant_emplace_type_cx.test | COMPILE | 0.162028 | 0.368622 | 0.563190 | — | — | — |
| variant_swap.test | RUN | 0.358190 | 1.183765 | 1.550621 | 0.001924 | 0.001938 | 0.002086 |
| variant_eq_ne.test | RUN | 0.303293 | 0.710776 | 1.118248 | 0.001885 | 0.002102 | 0.002164 |
| variant_eq_ne_cx.test | COMPILE | 0.151485 | 0.360917 | 0.505400 | — | — | — |
| variant_lt_gt.test | RUN | 0.283465 | 0.828591 | 1.207969 | 0.002062 | 0.002164 | 0.001878 |
| variant_lt_gt_cx.test | COMPILE | 0.165655 | 0.335872 | 0.511419 | — | — | — |
| variant_destroy.test | RUN | 0.304406 | 0.806525 | 1.238030 | 0.001898 | 0.002200 | 0.002158 |
| variant_visit.test | RUN | 1.864714 | 6.096689 | 18.206470 | 0.002109 | 0.002186 | 0.002209 |
| variant_convert_construct.test | RUN | 0.376195 | 1.078388 | 1.711356 | 0.002006 | 0.002144 | 0.002060 |
| variant_subset.test | RUN | 0.408023 | 1.142956 | 1.730698 | 0.001898 | 0.001894 | 0.002086 |
| variant_valueless.test | RUN | 0.295638 | 0.775610 | 1.242803 | 0.001944 | 0.001961 | 0.002102 |
| variant_copy_construct_throw.test | RUN | 0.245441 | 0.573622 | 0.870725 | 0.001984 | 0.001825 | 0.001967 |
| variant_move_construct_throw.test | RUN | 0.229464 | 0.556532 | 0.812687 | 0.002014 | 0.002046 | 0.002103 |
| variant_convert_construct_throw.test | RUN | 0.238540 | 0.610313 | 0.894187 | 0.001943 | 0.002228 | 0.002143 |
| variant_copy_assign_throw.test | RUN | 0.221692 | 0.527129 | 0.899419 | 0.002038 | 0.002182 | 0.002134 |
| variant_move_assign_throw.test | RUN | 0.219052 | 0.543904 | 0.834261 | 0.002085 | 0.002142 | 0.002096 |
| variant_get_by_index_nx.test | RUN | 0.499731 | 2.450182 | 2.145636 | 0.002064 | 0.001946 | 0.002024 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.177919 | 0.395034 | 0.636066 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.524107 | 2.818256 | 2.247232 | 0.001910 | 0.002066 | 0.002148 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.156806 | 0.368346 | 0.572856 | — | — | — |
| variant_subset_nx.test | RUN | 0.423930 | 1.134398 | 1.818370 | 0.001746 | 0.002066 | 0.002054 |
| variant_hash.test | RUN | 0.404846 | 1.274517 | 1.677464 | 0.002210 | 0.002212 | 0.002120 |
| variant_trivial.test | RUN | 2.295553 | 6.923810 | 12.048612 | 0.002164 | 0.002284 | 0.001995 |
| variant_special.test | RUN | 2.361210 | 7.250521 | 12.447894 | 0.002194 | 0.002168 | 0.002207 |
| variant_visit_derived.test | RUN | 0.279800 | 0.695001 | 1.239940 | 0.002276 | 0.002128 | 0.002130 |
| variant_many_types.test | RUN | 2.401583 | 9.686736 | 16.657311 | 0.002078 | 0.002298 | 0.001918 |
| variant_visit_r.test | RUN | 1.076523 | 3.040208 | 6.140696 | 0.002302 | 0.002083 | 0.002046 |
| variant_derived_construct.test | COMPILE | 0.173122 | 0.353218 | 0.553712 | — | — | — |
| variant_visit_by_index.test | RUN | 0.373390 | 0.935527 | 1.568013 | 0.001857 | 0.002134 | 0.001934 |
| variant_ostream_insert.test | RUN | 0.247471 | 0.730435 | 1.049097 | 0.001904 | 0.002218 | 0.002176 |
| is_output_streamable.test | RUN | 0.320258 | 1.532720 | 1.433160 | 0.001850 | 0.002050 | 0.002074 |
| variant_json_value_from.test | RUN | 0.504529 | 1.158814 | 1.904115 | 0.001858 | 0.002248 | 0.002207 |
| variant_json_value_to.test | RUN | 0.607458 | 1.636028 | 2.501053 | 0.002054 | 0.002166 | 0.002162 |
| variant_uses_double_storage.test | COMPILE | 0.173923 | 0.357001 | 0.596785 | — | — | — |
| variant_derived_construct2.test | RUN | 0.223014 | 0.569272 | 0.928541 | 0.001976 | 0.002162 | 0.002093 |
| variant_visit_cx.test | COMPILE | 0.170354 | 0.348710 | 0.551291 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.157960 | 0.334708 | 0.501519 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.163070 | 0.333704 | 0.540486 | — | — | — |
| variant_index_type_126.test | RUN | 1.485715 | 3.289497 | 7.803370 | 0.001877 | 0.002189 | 0.002034 |
| variant_index_type_127.test | RUN | 1.482759 | 3.315574 | 7.788079 | 0.001954 | 0.002058 | 0.002072 |
| variant_index_type_128.test | RUN | 1.516865 | 3.464522 | 7.967106 | 0.002016 | 0.001917 | 0.002057 |
| variant_index_type_129.test | RUN | 1.501337 | 3.386651 | 7.995718 | 0.002016 | 0.001565 | 0.001820 |
| variant_index_type_254.test | RUN | 5.149863 | 11.880620 | 22.543900 | 0.002012 | 0.002000 | 0.002055 |
| variant_index_type_255.test | RUN | 4.957820 | 11.769965 | 22.904771 | 0.001851 | 0.001880 | 0.001928 |
| variant_index_type_256.test | RUN | 5.301362 | 11.963108 | 22.391238 | 0.001745 | 0.001965 | 0.001986 |
| variant_index_type_257.test | RUN | 5.181015 | 12.152548 | 22.753747 | 0.001952 | 0.002030 | 0.001774 |
| variant_default_construct_cx_2.test | COMPILE | 0.159499 | 0.339111 | 0.538377 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.160601 | 0.348196 | 0.511555 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.160586 | 0.343786 | 0.512677 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.160944 | 0.350852 | 0.548566 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.157833 | 0.334151 | 0.548939 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.158422 | 0.331706 | 0.533294 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.136781 | 0.292134 | 0.503927 | — | — | — |
| variant_issue_55.test | RUN | 0.220347 | 0.519864 | 0.866699 | 0.001578 | 0.001669 | 0.001432 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.986×, 0.987× | 1.000× |
| clang | 1.001× | 1.001×, 1.002× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001440s | 0.001467s | 0.001484s | byte equality observed |
| quick.test | 9 | 0.001405s | 0.000637s | 0.001402s | byte equality observed |
| variant_alternative.test | 10 | 0.001450s | 0.001479s | 0.001468s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001463s | 0.001452s | 0.001448s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001513s | 0.001466s | 0.001471s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001462s | 0.001433s | 0.001491s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001487s | 0.001465s | 0.001465s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001456s | 0.001426s | 0.001457s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001488s | 0.001472s | 0.001515s | byte equality observed |
| variant_default_construct.test | 10 | 0.001433s | 0.001456s | 0.001438s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001481s | 0.001429s | 0.001451s | byte equality observed |
| variant_destroy.test | 10 | 0.001451s | 0.001436s | 0.001445s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001476s | 0.001435s | 0.001480s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001459s | 0.001451s | 0.001458s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001458s | 0.001430s | 0.001437s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001503s | 0.001514s | 0.001551s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001464s | 0.001453s | 0.001489s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001525s | 0.001524s | 0.001535s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001469s | 0.001482s | 0.001475s | byte equality observed |
| variant_hash.test | 10 | 0.001464s | 0.001415s | 0.001448s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001420s | 0.001444s | 0.001443s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001475s | 0.001446s | 0.001462s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001447s | 0.001493s | 0.001431s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001449s | 0.001452s | 0.001459s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001446s | 0.001442s | 0.001432s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001469s | 0.001473s | 0.001475s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001477s | 0.001432s | 0.001481s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001439s | 0.001428s | 0.001474s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001462s | 0.001437s | 0.001464s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001451s | 0.001477s | 0.001478s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001472s | 0.001440s | 0.001472s | byte equality observed |
| variant_issue_55.test | 10 | 0.001456s | 0.001461s | 0.001482s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001492s | 0.001474s | 0.001478s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001520s | 0.001501s | 0.001439s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001447s | 0.001435s | 0.001445s | byte equality observed |
| variant_many_types.test | 10 | 0.001474s | 0.001473s | 0.001482s | byte equality observed |
| variant_move_assign.test | 10 | 0.001438s | 0.001439s | 0.001461s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001481s | 0.001500s | 0.001506s | byte equality observed |
| variant_move_construct.test | 10 | 0.001482s | 0.001479s | 0.001468s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001493s | 0.001483s | 0.001485s | byte equality observed |
| variant_ostream_insert.test | 9 | 0.001480s | 0.001475s | 0.001484s | byte equality observed |
| variant_size.test | 10 | 0.001453s | 0.001429s | 0.001461s | byte equality observed |
| variant_special.test | 10 | 0.001526s | 0.001481s | 0.001503s | byte equality observed |
| variant_subset.test | 10 | 0.001490s | 0.001501s | 0.001492s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001445s | 0.001425s | 0.001452s | byte equality observed |
| variant_swap.test | 10 | 0.001441s | 0.001458s | 0.001478s | byte equality observed |
| variant_trivial.test | 10 | 0.001465s | 0.001485s | 0.001483s | byte equality observed |
| variant_value_assign.test | 10 | 0.001463s | 0.001497s | 0.001461s | byte equality observed |
| variant_value_construct.test | 10 | 0.001453s | 0.001477s | 0.001457s | byte equality observed |
| variant_valueless.test | 10 | 0.001504s | 0.001518s | 0.001518s | byte equality observed |
| variant_visit.test | 10 | 0.001476s | 0.001445s | 0.001453s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001462s | 0.001435s | 0.001469s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001452s | 0.001431s | 0.001445s | byte equality observed |
| variant_visit_r.test | 10 | 0.001452s | 0.001423s | 0.001454s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
