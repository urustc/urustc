# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.119268 | 0.246957 | 0.358574 | 0.001758 | 0.000802 | 0.001646 |
| variant_size.test | RUN | 0.216703 | 0.603069 | 0.674218 | 0.001767 | 0.001738 | 0.001735 |
| variant_alternative.test | RUN | 0.263891 | 1.912735 | 1.156274 | 0.001638 | 0.001918 | 0.001478 |
| variant_holds_alternative.test | RUN | 0.202068 | 0.474258 | 0.700898 | 0.001668 | 0.001746 | 0.001772 |
| variant_holds_alternative_cx.test | COMPILE | 0.128181 | 0.271402 | 0.405200 | — | — | — |
| variant_get_by_index.test | RUN | 0.320593 | 2.086082 | 1.426454 | 0.001870 | 0.001858 | 0.001862 |
| variant_get_by_index_cx.test | COMPILE | 0.128389 | 0.279505 | 0.421488 | — | — | — |
| variant_get_by_type.test | RUN | 0.313246 | 2.231934 | 1.517543 | 0.001851 | 0.001516 | 0.001518 |
| variant_get_by_type_cx.test | COMPILE | 0.121226 | 0.252340 | 0.322024 | — | — | — |
| variant_default_construct.test | RUN | 0.295029 | 1.632741 | 1.271010 | 0.001708 | 0.001854 | 0.001513 |
| variant_default_construct_cx.test | COMPILE | 0.133679 | 0.265796 | 0.363554 | — | — | — |
| variant_copy_construct.test | RUN | 0.468447 | 2.753311 | 2.240412 | 0.001591 | 0.001537 | 0.001712 |
| variant_copy_construct_cx.test | COMPILE | 0.141386 | 0.314625 | 0.492672 | — | — | — |
| variant_move_construct.test | RUN | 0.441480 | 2.397061 | 2.014542 | 0.001616 | 0.001645 | 0.001702 |
| variant_move_construct_cx.test | COMPILE | 0.113452 | 0.255182 | 0.352673 | — | — | — |
| variant_value_construct.test | RUN | 0.239328 | 0.610736 | 0.866616 | 0.001481 | 0.001720 | 0.001673 |
| variant_value_construct_cx.test | COMPILE | 0.133540 | 0.281133 | 0.411484 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.240071 | 0.610361 | 0.881763 | 0.001599 | 0.001558 | 0.001704 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.133295 | 0.282706 | 0.395903 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.241857 | 0.621217 | 0.871835 | 0.001647 | 0.001417 | 0.001732 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.133556 | 0.289247 | 0.413219 | — | — | — |
| variant_copy_assign.test | RUN | 0.311371 | 1.905423 | 1.376361 | 0.001823 | 0.001548 | 0.001776 |
| variant_copy_assign_cx.test | COMPILE | 0.114674 | 0.250390 | 0.358347 | — | — | — |
| variant_move_assign.test | RUN | 0.315705 | 1.903313 | 1.323883 | 0.001787 | 0.001837 | 0.001742 |
| variant_move_assign_cx.test | COMPILE | 0.117133 | 0.247394 | 0.359810 | — | — | — |
| variant_value_assign.test | RUN | 0.248249 | 0.680603 | 0.935418 | 0.001609 | 0.001711 | 0.001525 |
| variant_value_assign_cx.test | COMPILE | 0.118233 | 0.237824 | 0.353999 | — | — | — |
| variant_emplace_index.test | RUN | 0.268513 | 0.791370 | 1.053367 | 0.001539 | 0.001685 | 0.001734 |
| variant_emplace_index_cx.test | COMPILE | 0.120818 | 0.236691 | 0.303835 | — | — | — |
| variant_emplace_type.test | RUN | 0.255543 | 0.678575 | 0.943052 | 0.001788 | 0.001854 | 0.001394 |
| variant_emplace_type_cx.test | COMPILE | 0.117133 | 0.239665 | 0.347603 | — | — | — |
| variant_swap.test | RUN | 0.266529 | 0.840107 | 1.028335 | 0.001722 | 0.001685 | 0.001690 |
| variant_eq_ne.test | RUN | 0.209411 | 0.505730 | 0.737721 | 0.001636 | 0.001803 | 0.001611 |
| variant_eq_ne_cx.test | COMPILE | 0.115361 | 0.254035 | 0.312516 | — | — | — |
| variant_lt_gt.test | RUN | 0.229431 | 0.587717 | 0.782941 | 0.001668 | 0.001783 | 0.001482 |
| variant_lt_gt_cx.test | COMPILE | 0.119003 | 0.246104 | 0.335346 | — | — | — |
| variant_destroy.test | RUN | 0.219217 | 0.565594 | 0.787696 | 0.001842 | 0.001826 | 0.001624 |
| variant_visit.test | RUN | 1.279161 | 4.555738 | 12.327852 | 0.001558 | 0.001867 | 0.001734 |
| variant_convert_construct.test | RUN | 0.287876 | 0.785858 | 1.092915 | 0.002234 | 0.001866 | 0.001701 |
| variant_subset.test | RUN | 0.280435 | 0.812783 | 1.119179 | 0.001887 | 0.001564 | 0.001697 |
| variant_valueless.test | RUN | 0.227255 | 0.542746 | 0.797138 | 0.001842 | 0.001796 | 0.001708 |
| variant_copy_construct_throw.test | RUN | 0.164316 | 0.414550 | 0.555668 | 0.001802 | 0.001633 | 0.001720 |
| variant_move_construct_throw.test | RUN | 0.167174 | 0.401827 | 0.532866 | 0.001792 | 0.001813 | 0.001611 |
| variant_convert_construct_throw.test | RUN | 0.168771 | 0.439935 | 0.535178 | 0.001650 | 0.001901 | 0.001743 |
| variant_copy_assign_throw.test | RUN | 0.172065 | 0.372844 | 0.574939 | 0.001823 | 0.001920 | 0.001697 |
| variant_move_assign_throw.test | RUN | 0.168830 | 0.378712 | 0.541955 | 0.001515 | 0.001838 | 0.001710 |
| variant_get_by_index_nx.test | RUN | 0.386768 | 1.779645 | 1.386458 | 0.001660 | 0.001749 | 0.001678 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.130901 | 0.296959 | 0.391206 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.390695 | 1.988333 | 1.468642 | 0.001798 | 0.001731 | 0.001648 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.115226 | 0.260481 | 0.360558 | — | — | — |
| variant_subset_nx.test | RUN | 0.296329 | 0.786214 | 1.136661 | 0.001549 | 0.001792 | 0.001593 |
| variant_hash.test | RUN | 0.288687 | 0.899492 | 1.089371 | 0.001748 | 0.001807 | 0.001323 |
| variant_trivial.test | RUN | 1.676524 | 5.007387 | 8.082487 | 0.001873 | 0.001862 | 0.001703 |
| variant_special.test | RUN | 1.606308 | 5.298645 | 8.336430 | 0.001781 | 0.001782 | 0.001846 |
| variant_visit_derived.test | RUN | 0.208577 | 0.506774 | 0.765714 | 0.001798 | 0.001811 | 0.001604 |
| variant_many_types.test | RUN | 1.593939 | 7.272596 | 10.887789 | 0.001382 | 0.001714 | 0.001589 |
| variant_visit_r.test | RUN | 0.725821 | 2.260919 | 4.163640 | 0.001758 | 0.001736 | 0.001494 |
| variant_derived_construct.test | COMPILE | 0.116965 | 0.258164 | 0.383042 | — | — | — |
| variant_visit_by_index.test | RUN | 0.275222 | 0.664345 | 0.949353 | 0.001754 | 0.001699 | 0.001485 |
| variant_ostream_insert.test | RUN | 0.184494 | 0.511772 | 0.711410 | 0.001784 | 0.001773 | 0.001376 |
| is_output_streamable.test | RUN | 0.231362 | 1.021895 | 0.966370 | 0.001619 | 0.001776 | 0.001732 |
| variant_json_value_from.test | RUN | 0.370041 | 0.918282 | 1.251382 | 0.001831 | 0.001854 | 0.001702 |
| variant_json_value_to.test | RUN | 0.443605 | 1.158443 | 1.591891 | 0.001786 | 0.002009 | 0.001685 |
| variant_uses_double_storage.test | COMPILE | 0.127159 | 0.258855 | 0.420380 | — | — | — |
| variant_derived_construct2.test | RUN | 0.172755 | 0.407070 | 0.567561 | 0.001611 | 0.001780 | 0.001539 |
| variant_visit_cx.test | COMPILE | 0.113264 | 0.253472 | 0.349065 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.118977 | 0.257277 | 0.344143 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.112469 | 0.248721 | 0.348536 | — | — | — |
| variant_index_type_126.test | RUN | 1.048228 | 2.423339 | 5.095240 | 0.001738 | 0.001557 | 0.001700 |
| variant_index_type_127.test | RUN | 1.086252 | 2.427980 | 5.168600 | 0.001272 | 0.001623 | 0.001508 |
| variant_index_type_128.test | RUN | 1.090230 | 2.504429 | 5.214237 | 0.001758 | 0.001660 | 0.001663 |
| variant_index_type_129.test | RUN | 1.084707 | 2.492540 | 5.199232 | 0.001752 | 0.001672 | 0.001702 |
| variant_index_type_254.test | RUN | 3.715470 | 8.999634 | 15.537965 | 0.001701 | 0.001690 | 0.001786 |
| variant_index_type_255.test | RUN | 3.807122 | 8.913808 | 15.613920 | 0.001684 | 0.001779 | 0.001779 |
| variant_index_type_256.test | RUN | 3.649425 | 9.157444 | 15.726212 | 0.001671 | 0.001818 | 0.001462 |
| variant_index_type_257.test | RUN | 3.787323 | 9.212825 | 15.774123 | 0.001642 | 0.001292 | 0.001431 |
| variant_default_construct_cx_2.test | COMPILE | 0.114089 | 0.261406 | 0.357476 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.119155 | 0.260364 | 0.337814 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.113369 | 0.263519 | 0.349126 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.113594 | 0.238322 | 0.348870 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.115071 | 0.241227 | 0.321471 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.114335 | 0.247134 | 0.349041 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.115410 | 0.234741 | 0.344346 | — | — | — |
| variant_issue_55.test | RUN | 0.150000 | 0.410324 | 0.520973 | 0.001295 | 0.001282 | 0.001196 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.985×, 0.984× | 0.996× |
| clang | 1.001× | 0.995×, 1.006× | 0.975× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001132s | 0.001146s | 0.001131s | byte equality observed |
| quick.test | 10 | 0.001112s | 0.000516s | 0.001087s | byte equality observed |
| variant_alternative.test | 10 | 0.001122s | 0.001133s | 0.001122s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001140s | 0.001120s | 0.001135s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001160s | 0.001155s | 0.001135s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001111s | 0.001152s | 0.001112s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001128s | 0.001173s | 0.001144s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001113s | 0.001150s | 0.001141s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001147s | 0.001177s | 0.001134s | byte equality observed |
| variant_default_construct.test | 10 | 0.001116s | 0.001135s | 0.001114s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001116s | 0.001120s | 0.001138s | byte equality observed |
| variant_destroy.test | 10 | 0.001099s | 0.001134s | 0.001121s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001131s | 0.001134s | 0.001136s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001134s | 0.001155s | 0.001126s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001142s | 0.001130s | 0.001127s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001201s | 0.001216s | 0.001187s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001128s | 0.001145s | 0.001134s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001191s | 0.001185s | 0.001162s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001136s | 0.001151s | 0.001133s | byte equality observed |
| variant_hash.test | 10 | 0.001129s | 0.001113s | 0.001116s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001131s | 0.001122s | 0.001127s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001145s | 0.001139s | 0.001146s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001130s | 0.001144s | 0.001100s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001129s | 0.001076s | 0.001112s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001113s | 0.001140s | 0.001089s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001127s | 0.001116s | 0.001129s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001130s | 0.001117s | 0.001112s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001137s | 0.001122s | 0.001122s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001128s | 0.001110s | 0.001117s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001117s | 0.001111s | 0.001126s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001139s | 0.001121s | 0.001129s | byte equality observed |
| variant_issue_55.test | 10 | 0.001124s | 0.001141s | 0.001115s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001176s | 0.001176s | 0.001146s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001158s | 0.001167s | 0.001134s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001127s | 0.001105s | 0.001117s | byte equality observed |
| variant_many_types.test | 10 | 0.001160s | 0.001126s | 0.001145s | byte equality observed |
| variant_move_assign.test | 10 | 0.001118s | 0.001132s | 0.001120s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001137s | 0.001169s | 0.001136s | byte equality observed |
| variant_move_construct.test | 10 | 0.001123s | 0.001122s | 0.001131s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001153s | 0.001138s | 0.001148s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001150s | 0.001147s | 0.001140s | byte equality observed |
| variant_size.test | 10 | 0.001128s | 0.001123s | 0.001128s | byte equality observed |
| variant_special.test | 10 | 0.001213s | 0.001173s | 0.001154s | byte equality observed |
| variant_subset.test | 10 | 0.001191s | 0.001162s | 0.001137s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001146s | 0.001130s | 0.001135s | byte equality observed |
| variant_swap.test | 10 | 0.001143s | 0.001122s | 0.001127s | byte equality observed |
| variant_trivial.test | 10 | 0.001189s | 0.001153s | 0.001120s | byte equality observed |
| variant_value_assign.test | 10 | 0.001143s | 0.001148s | 0.001100s | byte equality observed |
| variant_value_construct.test | 10 | 0.001115s | 0.001129s | 0.001119s | byte equality observed |
| variant_valueless.test | 10 | 0.001168s | 0.001192s | 0.001165s | byte equality observed |
| variant_visit.test | 10 | 0.001135s | 0.001137s | 0.001121s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001139s | 0.001112s | 0.001140s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001134s | 0.001128s | 0.001134s | byte equality observed |
| variant_visit_r.test | 10 | 0.001147s | 0.001134s | 0.001149s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
