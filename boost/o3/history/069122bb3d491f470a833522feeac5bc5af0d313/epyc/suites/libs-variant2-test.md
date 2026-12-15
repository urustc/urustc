# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.130710 | 0.270083 | 0.390350 | 0.001846 | 0.000766 | 0.001736 |
| variant_size.test | RUN | 0.203905 | 0.610744 | 0.713918 | 0.001948 | 0.001815 | 0.001808 |
| variant_alternative.test | RUN | 0.281445 | 1.936106 | 1.178095 | 0.001638 | 0.001730 | 0.001638 |
| variant_holds_alternative.test | RUN | 0.194913 | 0.463665 | 0.691537 | 0.001567 | 0.001756 | 0.001811 |
| variant_holds_alternative_cx.test | COMPILE | 0.125647 | 0.280990 | 0.402495 | — | — | — |
| variant_get_by_index.test | RUN | 0.310291 | 2.079918 | 1.431432 | 0.001850 | 0.001847 | 0.002059 |
| variant_get_by_index_cx.test | COMPILE | 0.132485 | 0.285387 | 0.431394 | — | — | — |
| variant_get_by_type.test | RUN | 0.313586 | 2.225362 | 1.528640 | 0.001602 | 0.001966 | 0.001632 |
| variant_get_by_type_cx.test | COMPILE | 0.120667 | 0.249183 | 0.356520 | — | — | — |
| variant_default_construct.test | RUN | 0.309082 | 1.626480 | 1.240317 | 0.001774 | 0.001668 | 0.001618 |
| variant_default_construct_cx.test | COMPILE | 0.124951 | 0.264026 | 0.422887 | — | — | — |
| variant_copy_construct.test | RUN | 0.446009 | 2.736910 | 2.204877 | 0.001656 | 0.001654 | 0.001816 |
| variant_copy_construct_cx.test | COMPILE | 0.145226 | 0.312998 | 0.493743 | — | — | — |
| variant_move_construct.test | RUN | 0.430078 | 2.385753 | 2.020107 | 0.001565 | 0.001669 | 0.001657 |
| variant_move_construct_cx.test | COMPILE | 0.122089 | 0.249690 | 0.360748 | — | — | — |
| variant_value_construct.test | RUN | 0.236686 | 0.622811 | 0.888088 | 0.001510 | 0.001685 | 0.001662 |
| variant_value_construct_cx.test | COMPILE | 0.138287 | 0.291598 | 0.403564 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.238245 | 0.629625 | 0.898119 | 0.001673 | 0.001564 | 0.001656 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.132721 | 0.279482 | 0.431122 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.237219 | 0.621424 | 0.826690 | 0.001591 | 0.001742 | 0.001855 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.133998 | 0.279233 | 0.427369 | — | — | — |
| variant_copy_assign.test | RUN | 0.311478 | 1.904306 | 1.410349 | 0.001764 | 0.001589 | 0.001473 |
| variant_copy_assign_cx.test | COMPILE | 0.116760 | 0.249034 | 0.324200 | — | — | — |
| variant_move_assign.test | RUN | 0.315638 | 1.897893 | 1.367415 | 0.001513 | 0.001749 | 0.001695 |
| variant_move_assign_cx.test | COMPILE | 0.121752 | 0.247898 | 0.352817 | — | — | — |
| variant_value_assign.test | RUN | 0.246493 | 0.683502 | 0.960147 | 0.001554 | 0.001602 | 0.001624 |
| variant_value_assign_cx.test | COMPILE | 0.118273 | 0.241186 | 0.366015 | — | — | — |
| variant_emplace_index.test | RUN | 0.268873 | 0.806073 | 1.081698 | 0.001675 | 0.001744 | 0.001724 |
| variant_emplace_index_cx.test | COMPILE | 0.119578 | 0.255317 | 0.365692 | — | — | — |
| variant_emplace_type.test | RUN | 0.246536 | 0.683593 | 0.949993 | 0.001823 | 0.001840 | 0.001728 |
| variant_emplace_type_cx.test | COMPILE | 0.118420 | 0.257336 | 0.357831 | — | — | — |
| variant_swap.test | RUN | 0.252124 | 0.842090 | 0.982568 | 0.001709 | 0.001702 | 0.001659 |
| variant_eq_ne.test | RUN | 0.207702 | 0.503722 | 0.757644 | 0.001575 | 0.001814 | 0.001802 |
| variant_eq_ne_cx.test | COMPILE | 0.116567 | 0.260621 | 0.351439 | — | — | — |
| variant_lt_gt.test | RUN | 0.214374 | 0.581400 | 0.780046 | 0.001732 | 0.001780 | 0.001822 |
| variant_lt_gt_cx.test | COMPILE | 0.116572 | 0.244070 | 0.337730 | — | — | — |
| variant_destroy.test | RUN | 0.212896 | 0.581942 | 0.790605 | 0.001836 | 0.001868 | 0.001712 |
| variant_visit.test | RUN | 1.310675 | 4.528621 | 12.362859 | 0.001601 | 0.001665 | 0.001850 |
| variant_convert_construct.test | RUN | 0.278163 | 0.751130 | 1.102445 | 0.001716 | 0.001842 | 0.001876 |
| variant_subset.test | RUN | 0.281893 | 0.841564 | 1.142488 | 0.001789 | 0.001775 | 0.001469 |
| variant_valueless.test | RUN | 0.215902 | 0.523284 | 0.820684 | 0.001517 | 0.001850 | 0.001524 |
| variant_copy_construct_throw.test | RUN | 0.172720 | 0.391274 | 0.562863 | 0.001870 | 0.001830 | 0.001804 |
| variant_move_construct_throw.test | RUN | 0.164947 | 0.366950 | 0.551948 | 0.001779 | 0.001754 | 0.001417 |
| variant_convert_construct_throw.test | RUN | 0.170815 | 0.425093 | 0.584933 | 0.001464 | 0.001797 | 0.001822 |
| variant_copy_assign_throw.test | RUN | 0.166356 | 0.392887 | 0.538681 | 0.001885 | 0.001818 | 0.001799 |
| variant_move_assign_throw.test | RUN | 0.164755 | 0.372724 | 0.570870 | 0.001830 | 0.001671 | 0.001807 |
| variant_get_by_index_nx.test | RUN | 0.368005 | 1.808241 | 1.342789 | 0.001755 | 0.001644 | 0.001696 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.126874 | 0.269573 | 0.402344 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.363113 | 1.983760 | 1.471951 | 0.001957 | 0.001926 | 0.001780 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.120999 | 0.256748 | 0.356296 | — | — | — |
| variant_subset_nx.test | RUN | 0.292847 | 0.817988 | 1.140151 | 0.001706 | 0.001754 | 0.001697 |
| variant_hash.test | RUN | 0.298946 | 0.907248 | 1.091270 | 0.001890 | 0.001883 | 0.001444 |
| variant_trivial.test | RUN | 1.754137 | 5.013464 | 8.136637 | 0.001902 | 0.001788 | 0.001657 |
| variant_special.test | RUN | 1.733670 | 5.387800 | 8.509703 | 0.001834 | 0.001862 | 0.001816 |
| variant_visit_derived.test | RUN | 0.193748 | 0.474315 | 0.762109 | 0.001800 | 0.001791 | 0.001749 |
| variant_many_types.test | RUN | 1.670739 | 7.277202 | 10.811145 | 0.001808 | 0.001794 | 0.001765 |
| variant_visit_r.test | RUN | 0.691697 | 2.259146 | 4.167293 | 0.001663 | 0.001660 | 0.001693 |
| variant_derived_construct.test | COMPILE | 0.130095 | 0.238270 | 0.381355 | — | — | — |
| variant_visit_by_index.test | RUN | 0.277339 | 0.602709 | 0.991423 | 0.001674 | 0.001724 | 0.001776 |
| variant_ostream_insert.test | RUN | 0.196328 | 0.502748 | 0.701737 | 0.001570 | 0.001693 | 0.001619 |
| is_output_streamable.test | RUN | 0.234878 | 1.016448 | 0.954433 | 0.001684 | 0.001654 | 0.001726 |
| variant_json_value_from.test | RUN | 0.371424 | 0.892141 | 1.283588 | 0.001838 | 0.001902 | 0.001784 |
| variant_json_value_to.test | RUN | 0.444988 | 1.154072 | 1.635938 | 0.002272 | 0.001900 | 0.001744 |
| variant_uses_double_storage.test | COMPILE | 0.127701 | 0.270276 | 0.421025 | — | — | — |
| variant_derived_construct2.test | RUN | 0.164367 | 0.425746 | 0.546161 | 0.001674 | 0.001774 | 0.001780 |
| variant_visit_cx.test | COMPILE | 0.120600 | 0.250360 | 0.355304 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.118084 | 0.251870 | 0.321860 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.121669 | 0.244210 | 0.355298 | — | — | — |
| variant_index_type_126.test | RUN | 1.126601 | 2.489114 | 5.125418 | 0.001867 | 0.001746 | 0.001532 |
| variant_index_type_127.test | RUN | 1.076768 | 2.415059 | 5.188978 | 0.001586 | 0.001799 | 0.001464 |
| variant_index_type_128.test | RUN | 1.113123 | 2.476059 | 5.204226 | 0.001774 | 0.001402 | 0.001760 |
| variant_index_type_129.test | RUN | 1.130440 | 2.532088 | 5.184395 | 0.001580 | 0.001702 | 0.001668 |
| variant_index_type_254.test | RUN | 3.844673 | 8.985608 | 15.549098 | 0.001858 | 0.001685 | 0.001534 |
| variant_index_type_255.test | RUN | 3.729249 | 9.058735 | 15.598564 | 0.001721 | 0.001478 | 0.001404 |
| variant_index_type_256.test | RUN | 3.806764 | 9.122312 | 15.956831 | 0.001562 | 0.001944 | 0.001602 |
| variant_index_type_257.test | RUN | 3.833590 | 9.303240 | 15.861475 | 0.001833 | 0.001796 | 0.001667 |
| variant_default_construct_cx_2.test | COMPILE | 0.118603 | 0.270262 | 0.342414 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.117669 | 0.245537 | 0.340883 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.121772 | 0.246516 | 0.344347 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.116860 | 0.241304 | 0.346759 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.118748 | 0.250044 | 0.338823 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.116440 | 0.242477 | 0.306288 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.095418 | 0.217617 | 0.313704 | — | — | — |
| variant_issue_55.test | RUN | 0.175052 | 0.401550 | 0.485717 | 0.001384 | 0.001265 | 0.001198 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.986×, 0.993× | 0.990× |
| clang | 1.000× | 1.000×, 1.000× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001129s | 0.001144s | 0.001123s | byte equality observed |
| quick.test | 10 | 0.001099s | 0.000516s | 0.001116s | byte equality observed |
| variant_alternative.test | 10 | 0.001131s | 0.001143s | 0.001117s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001125s | 0.001114s | 0.001140s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001145s | 0.001169s | 0.001158s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001130s | 0.001130s | 0.001136s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001146s | 0.001153s | 0.001145s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001143s | 0.001150s | 0.001121s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001140s | 0.001156s | 0.001149s | byte equality observed |
| variant_default_construct.test | 10 | 0.001139s | 0.001149s | 0.001132s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001135s | 0.001120s | 0.001127s | byte equality observed |
| variant_destroy.test | 10 | 0.001129s | 0.001111s | 0.001117s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001140s | 0.001142s | 0.001126s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001127s | 0.001126s | 0.001128s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001120s | 0.001128s | 0.001131s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001188s | 0.001233s | 0.001184s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001123s | 0.001132s | 0.001124s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001177s | 0.001189s | 0.001172s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001132s | 0.001127s | 0.001135s | byte equality observed |
| variant_hash.test | 10 | 0.001130s | 0.001113s | 0.001156s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001118s | 0.001122s | 0.001109s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001142s | 0.001145s | 0.001131s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001133s | 0.001139s | 0.001101s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001119s | 0.001127s | 0.001137s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001134s | 0.001112s | 0.001141s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001127s | 0.001105s | 0.001112s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001115s | 0.001107s | 0.001118s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001124s | 0.001122s | 0.001123s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001125s | 0.001114s | 0.001130s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001127s | 0.001097s | 0.001117s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001119s | 0.001107s | 0.001134s | byte equality observed |
| variant_issue_55.test | 10 | 0.001126s | 0.001139s | 0.001138s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001165s | 0.001164s | 0.001159s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001158s | 0.001171s | 0.001161s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001113s | 0.001105s | 0.001137s | byte equality observed |
| variant_many_types.test | 10 | 0.001167s | 0.001156s | 0.001150s | byte equality observed |
| variant_move_assign.test | 10 | 0.001117s | 0.001142s | 0.001155s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001151s | 0.001133s | 0.001162s | byte equality observed |
| variant_move_construct.test | 10 | 0.001115s | 0.001129s | 0.001115s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001158s | 0.001158s | 0.001156s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001151s | 0.001138s | 0.001147s | byte equality observed |
| variant_size.test | 10 | 0.001112s | 0.001127s | 0.001133s | byte equality observed |
| variant_special.test | 10 | 0.001193s | 0.001201s | 0.001179s | byte equality observed |
| variant_subset.test | 10 | 0.001161s | 0.001139s | 0.001155s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001116s | 0.001111s | 0.001110s | byte equality observed |
| variant_swap.test | 10 | 0.001137s | 0.001126s | 0.001147s | byte equality observed |
| variant_trivial.test | 10 | 0.001165s | 0.001157s | 0.001166s | byte equality observed |
| variant_value_assign.test | 10 | 0.001135s | 0.001118s | 0.001121s | byte equality observed |
| variant_value_construct.test | 10 | 0.001136s | 0.001120s | 0.001132s | byte equality observed |
| variant_valueless.test | 10 | 0.001173s | 0.001169s | 0.001166s | byte equality observed |
| variant_visit.test | 10 | 0.001147s | 0.001152s | 0.001145s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001120s | 0.001130s | 0.001130s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001118s | 0.001116s | 0.001137s | byte equality observed |
| variant_visit_r.test | 10 | 0.001142s | 0.001119s | 0.001127s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
