# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.119641 | 0.269651 | 0.369139 | 0.001657 | 0.000749 | 0.001486 |
| variant_size.test | RUN | 0.216596 | 0.610192 | 0.698849 | 0.001715 | 0.001760 | 0.001646 |
| variant_alternative.test | RUN | 0.272424 | 1.940363 | 1.179865 | 0.001862 | 0.001869 | 0.001536 |
| variant_holds_alternative.test | RUN | 0.210297 | 0.460260 | 0.679332 | 0.001643 | 0.001770 | 0.001590 |
| variant_holds_alternative_cx.test | COMPILE | 0.129180 | 0.280544 | 0.395107 | — | — | — |
| variant_get_by_index.test | RUN | 0.323414 | 2.097535 | 1.400030 | 0.001625 | 0.001777 | 0.001800 |
| variant_get_by_index_cx.test | COMPILE | 0.130069 | 0.290212 | 0.411508 | — | — | — |
| variant_get_by_type.test | RUN | 0.319963 | 2.215178 | 1.524802 | 0.001891 | 0.001719 | 0.001553 |
| variant_get_by_type_cx.test | COMPILE | 0.122300 | 0.249754 | 0.356477 | — | — | — |
| variant_default_construct.test | RUN | 0.304858 | 1.669886 | 1.215728 | 0.001764 | 0.001662 | 0.001408 |
| variant_default_construct_cx.test | COMPILE | 0.133662 | 0.266172 | 0.412698 | — | — | — |
| variant_copy_construct.test | RUN | 0.471593 | 2.814025 | 2.187027 | 0.001654 | 0.001781 | 0.001686 |
| variant_copy_construct_cx.test | COMPILE | 0.141274 | 0.298817 | 0.457968 | — | — | — |
| variant_move_construct.test | RUN | 0.443868 | 2.389296 | 1.970888 | 0.001618 | 0.001626 | 0.001637 |
| variant_move_construct_cx.test | COMPILE | 0.115392 | 0.256025 | 0.352253 | — | — | — |
| variant_value_construct.test | RUN | 0.240856 | 0.639659 | 0.876435 | 0.001353 | 0.001688 | 0.001669 |
| variant_value_construct_cx.test | COMPILE | 0.137462 | 0.278925 | 0.395772 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.249262 | 0.604785 | 0.885643 | 0.001769 | 0.001461 | 0.001725 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.131247 | 0.286713 | 0.425082 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.247173 | 0.621510 | 0.858219 | 0.001713 | 0.001630 | 0.001696 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.137437 | 0.284682 | 0.381321 | — | — | — |
| variant_copy_assign.test | RUN | 0.328379 | 1.923249 | 1.348834 | 0.001767 | 0.001763 | 0.001668 |
| variant_copy_assign_cx.test | COMPILE | 0.114704 | 0.250989 | 0.332358 | — | — | — |
| variant_move_assign.test | RUN | 0.324143 | 1.916869 | 1.383872 | 0.001568 | 0.001661 | 0.001610 |
| variant_move_assign_cx.test | COMPILE | 0.116207 | 0.243038 | 0.348814 | — | — | — |
| variant_value_assign.test | RUN | 0.247286 | 0.693492 | 0.982070 | 0.001578 | 0.001518 | 0.001519 |
| variant_value_assign_cx.test | COMPILE | 0.120210 | 0.242649 | 0.330883 | — | — | — |
| variant_emplace_index.test | RUN | 0.271674 | 0.814026 | 1.038310 | 0.001556 | 0.001720 | 0.001700 |
| variant_emplace_index_cx.test | COMPILE | 0.115572 | 0.260649 | 0.302265 | — | — | — |
| variant_emplace_type.test | RUN | 0.253456 | 0.682274 | 0.938891 | 0.001810 | 0.001828 | 0.001443 |
| variant_emplace_type_cx.test | COMPILE | 0.119135 | 0.243326 | 0.354293 | — | — | — |
| variant_swap.test | RUN | 0.267760 | 0.846079 | 0.999592 | 0.001665 | 0.001682 | 0.001398 |
| variant_eq_ne.test | RUN | 0.206247 | 0.526544 | 0.706681 | 0.001743 | 0.001557 | 0.001642 |
| variant_eq_ne_cx.test | COMPILE | 0.115737 | 0.237114 | 0.358929 | — | — | — |
| variant_lt_gt.test | RUN | 0.232856 | 0.593924 | 0.756372 | 0.001653 | 0.001859 | 0.001657 |
| variant_lt_gt_cx.test | COMPILE | 0.121581 | 0.252655 | 0.348888 | — | — | — |
| variant_destroy.test | RUN | 0.222135 | 0.583926 | 0.795662 | 0.001784 | 0.001816 | 0.001462 |
| variant_visit.test | RUN | 1.296821 | 4.521825 | 12.230073 | 0.001872 | 0.001528 | 0.001787 |
| variant_convert_construct.test | RUN | 0.286013 | 0.774807 | 1.113553 | 0.001970 | 0.001840 | 0.001626 |
| variant_subset.test | RUN | 0.300278 | 0.830869 | 1.133595 | 0.001672 | 0.001792 | 0.001705 |
| variant_valueless.test | RUN | 0.211834 | 0.543956 | 0.779546 | 0.001441 | 0.001867 | 0.001746 |
| variant_copy_construct_throw.test | RUN | 0.168480 | 0.391681 | 0.525072 | 0.001819 | 0.001876 | 0.001712 |
| variant_move_construct_throw.test | RUN | 0.168403 | 0.360999 | 0.566666 | 0.001633 | 0.001750 | 0.001692 |
| variant_convert_construct_throw.test | RUN | 0.172125 | 0.427539 | 0.554794 | 0.001521 | 0.001858 | 0.001681 |
| variant_copy_assign_throw.test | RUN | 0.165058 | 0.374297 | 0.567089 | 0.001804 | 0.001841 | 0.001688 |
| variant_move_assign_throw.test | RUN | 0.166641 | 0.393315 | 0.538469 | 0.001562 | 0.001737 | 0.001728 |
| variant_get_by_index_nx.test | RUN | 0.386449 | 1.762670 | 1.383686 | 0.001896 | 0.001681 | 0.001483 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.128994 | 0.294228 | 0.393728 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.398934 | 1.978112 | 1.467750 | 0.001806 | 0.001725 | 0.001684 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.117354 | 0.245730 | 0.355197 | — | — | — |
| variant_subset_nx.test | RUN | 0.308642 | 0.787819 | 1.180925 | 0.001586 | 0.001681 | 0.001535 |
| variant_hash.test | RUN | 0.294147 | 0.898186 | 1.037142 | 0.001756 | 0.001792 | 0.001724 |
| variant_trivial.test | RUN | 1.721647 | 4.944506 | 8.177765 | 0.001777 | 0.001822 | 0.001714 |
| variant_special.test | RUN | 1.687218 | 5.325952 | 8.159369 | 0.001739 | 0.002008 | 0.001809 |
| variant_visit_derived.test | RUN | 0.210965 | 0.476912 | 0.793686 | 0.001816 | 0.001786 | 0.001770 |
| variant_many_types.test | RUN | 1.640487 | 7.238121 | 11.184043 | 0.001806 | 0.001756 | 0.001664 |
| variant_visit_r.test | RUN | 0.723773 | 2.251759 | 4.121902 | 0.002004 | 0.001644 | 0.001588 |
| variant_derived_construct.test | COMPILE | 0.115194 | 0.234015 | 0.369695 | — | — | — |
| variant_visit_by_index.test | RUN | 0.271937 | 0.596142 | 0.963402 | 0.001433 | 0.001682 | 0.001588 |
| variant_ostream_insert.test | RUN | 0.196450 | 0.497952 | 0.697734 | 0.001755 | 0.001747 | 0.001613 |
| is_output_streamable.test | RUN | 0.228435 | 1.038789 | 0.929446 | 0.001241 | 0.001702 | 0.001672 |
| variant_json_value_from.test | RUN | 0.372342 | 0.859894 | 1.262098 | 0.001932 | 0.001887 | 0.001746 |
| variant_json_value_to.test | RUN | 0.443452 | 1.150191 | 1.536027 | 0.001819 | 0.001832 | 0.001687 |
| variant_uses_double_storage.test | COMPILE | 0.126205 | 0.255312 | 0.427264 | — | — | — |
| variant_derived_construct2.test | RUN | 0.170908 | 0.417098 | 0.590719 | 0.001575 | 0.001806 | 0.001645 |
| variant_visit_cx.test | COMPILE | 0.113613 | 0.242511 | 0.348429 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.115661 | 0.252606 | 0.311787 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.115958 | 0.248833 | 0.342277 | — | — | — |
| variant_index_type_126.test | RUN | 1.034517 | 2.470579 | 5.029697 | 0.001734 | 0.001760 | 0.001726 |
| variant_index_type_127.test | RUN | 1.068299 | 2.405962 | 5.092943 | 0.001416 | 0.001656 | 0.001688 |
| variant_index_type_128.test | RUN | 1.084280 | 2.435052 | 5.129740 | 0.002244 | 0.001792 | 0.001381 |
| variant_index_type_129.test | RUN | 1.067824 | 2.497108 | 5.152660 | 0.001637 | 0.001677 | 0.001621 |
| variant_index_type_254.test | RUN | 3.746868 | 8.980000 | 15.354027 | 0.001820 | 0.001732 | 0.001710 |
| variant_index_type_255.test | RUN | 3.644082 | 9.081334 | 15.850131 | 0.001661 | 0.001802 | 0.001573 |
| variant_index_type_256.test | RUN | 3.758518 | 9.175585 | 15.806143 | 0.001458 | 0.001775 | 0.001472 |
| variant_index_type_257.test | RUN | 3.710398 | 9.163542 | 15.724373 | 0.001566 | 0.001474 | 0.001427 |
| variant_default_construct_cx_2.test | COMPILE | 0.112515 | 0.239649 | 0.363209 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.118154 | 0.243160 | 0.294032 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.120641 | 0.242290 | 0.347316 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.112428 | 0.248187 | 0.351740 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.116608 | 0.239458 | 0.345312 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.115629 | 0.244069 | 0.332833 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.082718 | 0.196161 | 0.304289 | — | — | — |
| variant_issue_55.test | RUN | 0.150351 | 0.397808 | 0.564215 | 0.001294 | 0.001267 | 0.001204 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.995×, 0.988× | 1.006× |
| clang | 1.000× | 1.001×, 0.999× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001116s | 0.001137s | 0.001126s | byte equality observed |
| quick.test | 10 | 0.001085s | 0.000513s | 0.001105s | byte equality observed |
| variant_alternative.test | 10 | 0.001115s | 0.001133s | 0.001124s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001110s | 0.001140s | 0.001117s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001145s | 0.001146s | 0.001155s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001099s | 0.001150s | 0.001113s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001132s | 0.001132s | 0.001158s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001137s | 0.001124s | 0.001118s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001162s | 0.001147s | 0.001136s | byte equality observed |
| variant_default_construct.test | 10 | 0.001122s | 0.001134s | 0.001110s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001116s | 0.001118s | 0.001111s | byte equality observed |
| variant_destroy.test | 10 | 0.001107s | 0.001126s | 0.001101s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001121s | 0.001112s | 0.001123s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001120s | 0.001124s | 0.001129s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001115s | 0.001113s | 0.001087s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001182s | 0.001213s | 0.001185s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001110s | 0.001133s | 0.001115s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001151s | 0.001186s | 0.001144s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001131s | 0.001103s | 0.001104s | byte equality observed |
| variant_hash.test | 10 | 0.001115s | 0.001140s | 0.001128s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001128s | 0.001113s | 0.001122s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001123s | 0.001126s | 0.001104s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001142s | 0.001118s | 0.001131s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001112s | 0.001105s | 0.001115s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001119s | 0.001098s | 0.001113s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001115s | 0.001126s | 0.001109s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001129s | 0.001118s | 0.001108s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001115s | 0.001128s | 0.001110s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001109s | 0.001119s | 0.001128s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001123s | 0.001122s | 0.001119s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001123s | 0.001104s | 0.001105s | byte equality observed |
| variant_issue_55.test | 10 | 0.001125s | 0.001126s | 0.001098s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001147s | 0.001161s | 0.001144s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001172s | 0.001169s | 0.001135s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001123s | 0.001119s | 0.001103s | byte equality observed |
| variant_many_types.test | 10 | 0.001152s | 0.001124s | 0.001135s | byte equality observed |
| variant_move_assign.test | 10 | 0.001116s | 0.001133s | 0.001118s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001138s | 0.001149s | 0.001130s | byte equality observed |
| variant_move_construct.test | 10 | 0.001136s | 0.001138s | 0.001135s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001132s | 0.001161s | 0.001142s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001142s | 0.001127s | 0.001152s | byte equality observed |
| variant_size.test | 10 | 0.001111s | 0.001112s | 0.001101s | byte equality observed |
| variant_special.test | 10 | 0.001202s | 0.001171s | 0.001173s | byte equality observed |
| variant_subset.test | 10 | 0.001137s | 0.001149s | 0.001129s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001124s | 0.001138s | 0.001135s | byte equality observed |
| variant_swap.test | 10 | 0.001113s | 0.001123s | 0.001097s | byte equality observed |
| variant_trivial.test | 10 | 0.001173s | 0.001167s | 0.001125s | byte equality observed |
| variant_value_assign.test | 10 | 0.001123s | 0.001116s | 0.001113s | byte equality observed |
| variant_value_construct.test | 10 | 0.001117s | 0.001127s | 0.001118s | byte equality observed |
| variant_valueless.test | 10 | 0.001162s | 0.001170s | 0.001150s | byte equality observed |
| variant_visit.test | 10 | 0.001129s | 0.001133s | 0.001124s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001104s | 0.001109s | 0.001122s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001110s | 0.001100s | 0.001126s | byte equality observed |
| variant_visit_r.test | 10 | 0.001131s | 0.001104s | 0.001106s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
