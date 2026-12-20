# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.129563 | 0.254175 | 0.378567 | 0.001855 | 0.000807 | 0.001743 |
| variant_size.test | RUN | 0.211471 | 0.632221 | 0.696225 | 0.001798 | 0.001850 | 0.001812 |
| variant_alternative.test | RUN | 0.272804 | 1.970461 | 1.179543 | 0.001808 | 0.001875 | 0.001666 |
| variant_holds_alternative.test | RUN | 0.207861 | 0.476046 | 0.727140 | 0.001600 | 0.001804 | 0.001678 |
| variant_holds_alternative_cx.test | COMPILE | 0.129006 | 0.265102 | 0.416258 | — | — | — |
| variant_get_by_index.test | RUN | 0.324957 | 2.121528 | 1.476128 | 0.001950 | 0.001829 | 0.001920 |
| variant_get_by_index_cx.test | COMPILE | 0.131222 | 0.293775 | 0.421407 | — | — | — |
| variant_get_by_type.test | RUN | 0.328693 | 2.114419 | 1.578291 | 0.001634 | 0.001929 | 0.002176 |
| variant_get_by_type_cx.test | COMPILE | 0.126844 | 0.257339 | 0.374887 | — | — | — |
| variant_default_construct.test | RUN | 0.316583 | 1.653121 | 1.261028 | 0.001800 | 0.001482 | 0.001584 |
| variant_default_construct_cx.test | COMPILE | 0.137498 | 0.263622 | 0.421661 | — | — | — |
| variant_copy_construct.test | RUN | 0.469958 | 2.726538 | 2.305084 | 0.001727 | 0.001683 | 0.001708 |
| variant_copy_construct_cx.test | COMPILE | 0.146133 | 0.311173 | 0.471892 | — | — | — |
| variant_move_construct.test | RUN | 0.435296 | 2.392871 | 2.139386 | 0.001243 | 0.001706 | 0.001806 |
| variant_move_construct_cx.test | COMPILE | 0.123554 | 0.252493 | 0.361404 | — | — | — |
| variant_value_construct.test | RUN | 0.249296 | 0.621278 | 0.920632 | 0.001318 | 0.001780 | 0.001833 |
| variant_value_construct_cx.test | COMPILE | 0.132971 | 0.296763 | 0.453354 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.250279 | 0.645677 | 0.899097 | 0.001778 | 0.001696 | 0.001892 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.132397 | 0.286156 | 0.412722 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.250942 | 0.625864 | 0.919277 | 0.001494 | 0.001776 | 0.001796 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.139062 | 0.275867 | 0.459113 | — | — | — |
| variant_copy_assign.test | RUN | 0.322212 | 1.906139 | 1.451421 | 0.001798 | 0.001682 | 0.001745 |
| variant_copy_assign_cx.test | COMPILE | 0.120142 | 0.253363 | 0.367675 | — | — | — |
| variant_move_assign.test | RUN | 0.325536 | 1.894906 | 1.378236 | 0.001564 | 0.001760 | 0.001666 |
| variant_move_assign_cx.test | COMPILE | 0.125910 | 0.247341 | 0.373658 | — | — | — |
| variant_value_assign.test | RUN | 0.262257 | 0.680312 | 1.003595 | 0.001749 | 0.001820 | 0.001788 |
| variant_value_assign_cx.test | COMPILE | 0.122040 | 0.238689 | 0.369984 | — | — | — |
| variant_emplace_index.test | RUN | 0.276025 | 0.805483 | 1.066022 | 0.001838 | 0.001771 | 0.001874 |
| variant_emplace_index_cx.test | COMPILE | 0.117619 | 0.243248 | 0.347308 | — | — | — |
| variant_emplace_type.test | RUN | 0.249807 | 0.681246 | 0.995202 | 0.001733 | 0.001630 | 0.001744 |
| variant_emplace_type_cx.test | COMPILE | 0.115993 | 0.243174 | 0.368837 | — | — | — |
| variant_swap.test | RUN | 0.266060 | 0.845469 | 1.063538 | 0.001724 | 0.001772 | 0.001824 |
| variant_eq_ne.test | RUN | 0.218018 | 0.520344 | 0.697601 | 0.001592 | 0.001706 | 0.001556 |
| variant_eq_ne_cx.test | COMPILE | 0.116193 | 0.236104 | 0.381818 | — | — | — |
| variant_lt_gt.test | RUN | 0.240290 | 0.593985 | 0.802438 | 0.001816 | 0.001664 | 0.001752 |
| variant_lt_gt_cx.test | COMPILE | 0.118006 | 0.254971 | 0.323015 | — | — | — |
| variant_destroy.test | RUN | 0.226270 | 0.573209 | 0.810889 | 0.001859 | 0.001838 | 0.001920 |
| variant_visit.test | RUN | 1.314333 | 4.551919 | 12.867902 | 0.001781 | 0.001727 | 0.001652 |
| variant_convert_construct.test | RUN | 0.292220 | 0.753325 | 1.131400 | 0.001822 | 0.001877 | 0.001903 |
| variant_subset.test | RUN | 0.287495 | 0.847988 | 1.148275 | 0.001830 | 0.001836 | 0.001804 |
| variant_valueless.test | RUN | 0.228409 | 0.531717 | 0.844621 | 0.001492 | 0.001807 | 0.001447 |
| variant_copy_construct_throw.test | RUN | 0.170229 | 0.385889 | 0.577875 | 0.001849 | 0.001866 | 0.001834 |
| variant_move_construct_throw.test | RUN | 0.171554 | 0.385887 | 0.564753 | 0.001709 | 0.001814 | 0.001687 |
| variant_convert_construct_throw.test | RUN | 0.177811 | 0.426185 | 0.579530 | 0.001458 | 0.001681 | 0.001853 |
| variant_copy_assign_throw.test | RUN | 0.168738 | 0.376519 | 0.574803 | 0.001804 | 0.001840 | 0.001830 |
| variant_move_assign_throw.test | RUN | 0.168796 | 0.377182 | 0.560774 | 0.001636 | 0.001865 | 0.001791 |
| variant_get_by_index_nx.test | RUN | 0.389312 | 1.754022 | 1.413432 | 0.001649 | 0.001805 | 0.001760 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.132022 | 0.304490 | 0.413814 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.393196 | 1.994751 | 1.501806 | 0.001836 | 0.001826 | 0.001817 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.118986 | 0.263476 | 0.369313 | — | — | — |
| variant_subset_nx.test | RUN | 0.311732 | 0.793293 | 1.157614 | 0.001783 | 0.001760 | 0.001616 |
| variant_hash.test | RUN | 0.300974 | 0.909859 | 1.121055 | 0.001781 | 0.001808 | 0.001490 |
| variant_trivial.test | RUN | 1.795686 | 5.060947 | 8.604726 | 0.002034 | 0.001895 | 0.001811 |
| variant_special.test | RUN | 1.791508 | 5.468246 | 8.485049 | 0.001862 | 0.002030 | 0.001834 |
| variant_visit_derived.test | RUN | 0.200663 | 0.466099 | 0.828716 | 0.001887 | 0.001838 | 0.001813 |
| variant_many_types.test | RUN | 1.590412 | 7.340777 | 11.515334 | 0.001633 | 0.001811 | 0.001436 |
| variant_visit_r.test | RUN | 0.683669 | 2.259648 | 4.392829 | 0.001877 | 0.001670 | 0.001822 |
| variant_derived_construct.test | COMPILE | 0.120486 | 0.236670 | 0.371777 | — | — | — |
| variant_visit_by_index.test | RUN | 0.272041 | 0.598111 | 1.059541 | 0.001634 | 0.001616 | 0.001702 |
| variant_ostream_insert.test | RUN | 0.194567 | 0.529924 | 0.635476 | 0.001627 | 0.001926 | 0.001768 |
| is_output_streamable.test | RUN | 0.236623 | 1.028125 | 0.945393 | 0.001783 | 0.001599 | 0.001826 |
| variant_json_value_from.test | RUN | 0.382536 | 0.921030 | 1.233577 | 0.001874 | 0.001884 | 0.001994 |
| variant_json_value_to.test | RUN | 0.469105 | 1.150679 | 1.624870 | 0.001862 | 0.001831 | 0.001792 |
| variant_uses_double_storage.test | COMPILE | 0.127673 | 0.254877 | 0.397430 | — | — | — |
| variant_derived_construct2.test | RUN | 0.182913 | 0.415574 | 0.633710 | 0.001780 | 0.001767 | 0.001851 |
| variant_visit_cx.test | COMPILE | 0.117135 | 0.253156 | 0.306608 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.122717 | 0.251140 | 0.368004 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.122875 | 0.244786 | 0.366572 | — | — | — |
| variant_index_type_126.test | RUN | 1.055197 | 2.428377 | 5.302582 | 0.001705 | 0.001794 | 0.001626 |
| variant_index_type_127.test | RUN | 1.069385 | 2.383934 | 5.332052 | 0.001812 | 0.001720 | 0.001609 |
| variant_index_type_128.test | RUN | 1.126460 | 2.497991 | 5.376045 | 0.001712 | 0.001812 | 0.001630 |
| variant_index_type_129.test | RUN | 1.108329 | 2.514528 | 5.411770 | 0.001792 | 0.001891 | 0.001818 |
| variant_index_type_254.test | RUN | 3.666131 | 8.880733 | 15.939726 | 0.001614 | 0.001501 | 0.001785 |
| variant_index_type_255.test | RUN | 3.686684 | 8.998158 | 16.321457 | 0.001626 | 0.001693 | 0.001553 |
| variant_index_type_256.test | RUN | 3.858883 | 9.206826 | 16.332533 | 0.001610 | 0.001472 | 0.001854 |
| variant_index_type_257.test | RUN | 3.815772 | 9.195228 | 16.348769 | 0.001550 | 0.001280 | 0.001461 |
| variant_default_construct_cx_2.test | COMPILE | 0.111134 | 0.253545 | 0.347205 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.113971 | 0.264639 | 0.344646 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.116553 | 0.232821 | 0.289770 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.118447 | 0.262674 | 0.360120 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.118406 | 0.238010 | 0.360889 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.116652 | 0.242497 | 0.353002 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.087195 | 0.209471 | 0.350280 | — | — | — |
| variant_issue_55.test | RUN | 0.177905 | 0.412683 | 0.495238 | 0.001364 | 0.001318 | 0.001298 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.984× | 0.983×, 0.986× | 0.988× |
| clang | 1.002× | 1.001×, 1.002× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001128s | 0.001142s | 0.001141s | byte equality observed |
| quick.test | 10 | 0.001111s | 0.000520s | 0.001122s | byte equality observed |
| variant_alternative.test | 10 | 0.001129s | 0.001144s | 0.001139s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001139s | 0.001144s | 0.001132s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001162s | 0.001142s | 0.001147s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001143s | 0.001115s | 0.001142s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001155s | 0.001124s | 0.001155s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001140s | 0.001115s | 0.001152s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001143s | 0.001150s | 0.001152s | byte equality observed |
| variant_default_construct.test | 10 | 0.001130s | 0.001108s | 0.001135s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001124s | 0.001115s | 0.001131s | byte equality observed |
| variant_destroy.test | 10 | 0.001118s | 0.001118s | 0.001130s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001127s | 0.001122s | 0.001139s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001140s | 0.001129s | 0.001126s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001122s | 0.001119s | 0.001152s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001190s | 0.001196s | 0.001216s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001139s | 0.001127s | 0.001115s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001184s | 0.001196s | 0.001170s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001146s | 0.001143s | 0.001129s | byte equality observed |
| variant_hash.test | 10 | 0.001148s | 0.001136s | 0.001127s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001142s | 0.001137s | 0.001123s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001132s | 0.001151s | 0.001129s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001141s | 0.001142s | 0.001114s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001118s | 0.001127s | 0.001145s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001140s | 0.001130s | 0.001106s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001138s | 0.001137s | 0.001140s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001128s | 0.001107s | 0.001140s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001126s | 0.001134s | 0.001135s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001126s | 0.001137s | 0.001148s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001135s | 0.001138s | 0.001142s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001129s | 0.001135s | 0.001136s | byte equality observed |
| variant_issue_55.test | 10 | 0.001144s | 0.001151s | 0.001151s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001187s | 0.001181s | 0.001160s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001191s | 0.001172s | 0.001155s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001132s | 0.001148s | 0.001135s | byte equality observed |
| variant_many_types.test | 10 | 0.001178s | 0.001156s | 0.001164s | byte equality observed |
| variant_move_assign.test | 10 | 0.001138s | 0.001138s | 0.001121s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001146s | 0.001171s | 0.001161s | byte equality observed |
| variant_move_construct.test | 10 | 0.001131s | 0.001134s | 0.001118s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001150s | 0.001162s | 0.001173s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001170s | 0.001138s | 0.001149s | byte equality observed |
| variant_size.test | 10 | 0.001142s | 0.001146s | 0.001130s | byte equality observed |
| variant_special.test | 10 | 0.001194s | 0.001196s | 0.001184s | byte equality observed |
| variant_subset.test | 10 | 0.001158s | 0.001157s | 0.001171s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001128s | 0.001117s | 0.001108s | byte equality observed |
| variant_swap.test | 10 | 0.001140s | 0.001139s | 0.001127s | byte equality observed |
| variant_trivial.test | 10 | 0.001183s | 0.001144s | 0.001155s | byte equality observed |
| variant_value_assign.test | 10 | 0.001145s | 0.001136s | 0.001148s | byte equality observed |
| variant_value_construct.test | 10 | 0.001140s | 0.001129s | 0.001139s | byte equality observed |
| variant_valueless.test | 10 | 0.001172s | 0.001174s | 0.001170s | byte equality observed |
| variant_visit.test | 10 | 0.001141s | 0.001169s | 0.001147s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001129s | 0.001131s | 0.001135s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001117s | 0.001121s | 0.001132s | byte equality observed |
| variant_visit_r.test | 10 | 0.001158s | 0.001123s | 0.001128s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
