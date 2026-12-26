# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.134115 | 0.301510 | 0.373730 | 0.001700 | 0.000802 | 0.001624 |
| variant_size.test | RUN | 0.240565 | 0.728371 | 0.735577 | 0.001776 | 0.001782 | 0.001617 |
| variant_alternative.test | RUN | 0.297361 | 2.417518 | 1.308043 | 0.001660 | 0.001706 | 0.001621 |
| variant_holds_alternative.test | RUN | 0.222106 | 0.542351 | 0.755890 | 0.001689 | 0.001702 | 0.001907 |
| variant_holds_alternative_cx.test | COMPILE | 0.138982 | 0.314380 | 0.416160 | — | — | — |
| variant_get_by_index.test | RUN | 0.357277 | 2.654995 | 1.619093 | 0.001794 | 0.001924 | 0.001783 |
| variant_get_by_index_cx.test | COMPILE | 0.142832 | 0.334455 | 0.439845 | — | — | — |
| variant_get_by_type.test | RUN | 0.366198 | 2.823995 | 1.738181 | 0.001696 | 0.001743 | 0.001497 |
| variant_get_by_type_cx.test | COMPILE | 0.129727 | 0.287887 | 0.346417 | — | — | — |
| variant_default_construct.test | RUN | 0.344547 | 2.099361 | 1.413996 | 0.001544 | 0.001821 | 0.001736 |
| variant_default_construct_cx.test | COMPILE | 0.145371 | 0.320827 | 0.401067 | — | — | — |
| variant_copy_construct.test | RUN | 0.520577 | 3.502496 | 2.544735 | 0.001821 | 0.001806 | 0.001826 |
| variant_copy_construct_cx.test | COMPILE | 0.163152 | 0.357877 | 0.516491 | — | — | — |
| variant_move_construct.test | RUN | 0.491831 | 2.976023 | 2.345002 | 0.001574 | 0.001513 | 0.001632 |
| variant_move_construct_cx.test | COMPILE | 0.129770 | 0.289324 | 0.367365 | — | — | — |
| variant_value_construct.test | RUN | 0.268303 | 0.743090 | 0.964478 | 0.001846 | 0.001801 | 0.001765 |
| variant_value_construct_cx.test | COMPILE | 0.146827 | 0.336789 | 0.425247 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.269351 | 0.751730 | 0.974136 | 0.001734 | 0.001595 | 0.001750 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.143337 | 0.332193 | 0.443145 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.274198 | 0.748718 | 0.927891 | 0.001575 | 0.001611 | 0.001672 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.145202 | 0.329247 | 0.444249 | — | — | — |
| variant_copy_assign.test | RUN | 0.359923 | 2.390507 | 1.530706 | 0.001618 | 0.001688 | 0.001733 |
| variant_copy_assign_cx.test | COMPILE | 0.126965 | 0.299893 | 0.339797 | — | — | — |
| variant_move_assign.test | RUN | 0.355550 | 2.391727 | 1.533562 | 0.001452 | 0.001743 | 0.001703 |
| variant_move_assign_cx.test | COMPILE | 0.128628 | 0.286719 | 0.368504 | — | — | — |
| variant_value_assign.test | RUN | 0.275361 | 0.822255 | 1.052480 | 0.001624 | 0.001791 | 0.001499 |
| variant_value_assign_cx.test | COMPILE | 0.128702 | 0.287845 | 0.361881 | — | — | — |
| variant_emplace_index.test | RUN | 0.304873 | 0.966191 | 1.151712 | 0.001582 | 0.001735 | 0.001759 |
| variant_emplace_index_cx.test | COMPILE | 0.128657 | 0.289848 | 0.357589 | — | — | — |
| variant_emplace_type.test | RUN | 0.282517 | 0.840877 | 1.034315 | 0.001692 | 0.001796 | 0.001714 |
| variant_emplace_type_cx.test | COMPILE | 0.131458 | 0.284583 | 0.365116 | — | — | — |
| variant_swap.test | RUN | 0.290393 | 1.036793 | 1.111011 | 0.001743 | 0.001816 | 0.001524 |
| variant_eq_ne.test | RUN | 0.232522 | 0.635831 | 0.777977 | 0.001590 | 0.001644 | 0.001553 |
| variant_eq_ne_cx.test | COMPILE | 0.129541 | 0.282740 | 0.371472 | — | — | — |
| variant_lt_gt.test | RUN | 0.259267 | 0.711626 | 0.829139 | 0.001798 | 0.001768 | 0.001648 |
| variant_lt_gt_cx.test | COMPILE | 0.131298 | 0.292075 | 0.346694 | — | — | — |
| variant_destroy.test | RUN | 0.243573 | 0.703149 | 0.852502 | 0.001584 | 0.001790 | 0.001702 |
| variant_visit.test | RUN | 1.461868 | 5.110696 | 14.502827 | 0.001680 | 0.001504 | 0.001662 |
| variant_convert_construct.test | RUN | 0.315034 | 0.927348 | 1.189023 | 0.001720 | 0.001846 | 0.001687 |
| variant_subset.test | RUN | 0.331620 | 1.016352 | 1.265777 | 0.001724 | 0.001619 | 0.001682 |
| variant_valueless.test | RUN | 0.236069 | 0.628591 | 0.850613 | 0.001565 | 0.001521 | 0.001505 |
| variant_copy_construct_throw.test | RUN | 0.187350 | 0.475946 | 0.586309 | 0.001719 | 0.001920 | 0.001789 |
| variant_move_construct_throw.test | RUN | 0.181552 | 0.478187 | 0.593388 | 0.001730 | 0.001817 | 0.001874 |
| variant_convert_construct_throw.test | RUN | 0.191843 | 0.513004 | 0.630754 | 0.001624 | 0.001724 | 0.001519 |
| variant_copy_assign_throw.test | RUN | 0.179773 | 0.452991 | 0.597189 | 0.001776 | 0.001809 | 0.001774 |
| variant_move_assign_throw.test | RUN | 0.183721 | 0.453138 | 0.592584 | 0.001590 | 0.001872 | 0.001803 |
| variant_get_by_index_nx.test | RUN | 0.402741 | 2.272406 | 1.544901 | 0.001742 | 0.001780 | 0.001745 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.143891 | 0.321674 | 0.433406 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.421767 | 2.448529 | 1.681671 | 0.001817 | 0.001788 | 0.001503 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.129047 | 0.292239 | 0.364102 | — | — | — |
| variant_subset_nx.test | RUN | 0.334780 | 0.974077 | 1.263119 | 0.001427 | 0.001643 | 0.001678 |
| variant_hash.test | RUN | 0.327902 | 1.118049 | 1.176354 | 0.001688 | 0.001615 | 0.001642 |
| variant_trivial.test | RUN | 1.880346 | 6.015640 | 8.482062 | 0.001626 | 0.001774 | 0.001688 |
| variant_special.test | RUN | 1.818444 | 6.487495 | 9.083270 | 0.002014 | 0.001886 | 0.001726 |
| variant_visit_derived.test | RUN | 0.221662 | 0.584557 | 0.863462 | 0.001714 | 0.001469 | 0.001665 |
| variant_many_types.test | RUN | 1.842609 | 8.227451 | 12.326031 | 0.001562 | 0.001775 | 0.001612 |
| variant_visit_r.test | RUN | 0.766507 | 2.756267 | 4.871776 | 0.001702 | 0.001659 | 0.001740 |
| variant_derived_construct.test | COMPILE | 0.132913 | 0.274525 | 0.373069 | — | — | — |
| variant_visit_by_index.test | RUN | 0.298180 | 0.735121 | 1.142458 | 0.001455 | 0.001603 | 0.001706 |
| variant_ostream_insert.test | RUN | 0.223593 | 0.658816 | 0.705725 | 0.001679 | 0.001867 | 0.001764 |
| is_output_streamable.test | RUN | 0.259086 | 1.288477 | 1.014388 | 0.001545 | 0.001529 | 0.001686 |
| variant_json_value_from.test | RUN | 0.406529 | 1.023425 | 1.302525 | 0.001746 | 0.001823 | 0.001702 |
| variant_json_value_to.test | RUN | 0.510465 | 1.413884 | 1.761417 | 0.001734 | 0.001612 | 0.001624 |
| variant_uses_double_storage.test | COMPILE | 0.139582 | 0.301737 | 0.427309 | — | — | — |
| variant_derived_construct2.test | RUN | 0.194568 | 0.492922 | 0.633367 | 0.001601 | 0.001765 | 0.001647 |
| variant_visit_cx.test | COMPILE | 0.128421 | 0.292715 | 0.332190 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.127421 | 0.282674 | 0.355876 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.128796 | 0.285271 | 0.338616 | — | — | — |
| variant_index_type_126.test | RUN | 1.128329 | 2.694955 | 5.286527 | 0.001668 | 0.001754 | 0.001809 |
| variant_index_type_127.test | RUN | 1.135875 | 2.742622 | 5.451819 | 0.001598 | 0.001478 | 0.001612 |
| variant_index_type_128.test | RUN | 1.170792 | 2.650671 | 5.527259 | 0.001505 | 0.001706 | 0.001696 |
| variant_index_type_129.test | RUN | 1.162557 | 2.774551 | 5.445006 | 0.001685 | 0.001681 | 0.001660 |
| variant_index_type_254.test | RUN | 4.100848 | 10.243011 | 16.935516 | 0.001652 | 0.001860 | 0.001766 |
| variant_index_type_255.test | RUN | 4.063661 | 10.398007 | 17.089212 | 0.001545 | 0.001579 | 0.001624 |
| variant_index_type_256.test | RUN | 4.065924 | 10.372595 | 17.438944 | 0.001552 | 0.001744 | 0.001687 |
| variant_index_type_257.test | RUN | 4.073950 | 10.537502 | 17.105585 | 0.001558 | 0.001265 | 0.001729 |
| variant_default_construct_cx_2.test | COMPILE | 0.126699 | 0.298335 | 0.393437 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.126943 | 0.303675 | 0.356970 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.127899 | 0.286353 | 0.358384 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.127511 | 0.289236 | 0.342774 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.127234 | 0.288421 | 0.354933 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.118423 | 0.286599 | 0.352896 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.106768 | 0.278344 | 0.293967 | — | — | — |
| variant_issue_55.test | RUN | 0.163537 | 0.467059 | 0.564950 | 0.001320 | 0.001260 | 0.001240 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.992×, 0.989× | 1.001× |
| clang | 0.994× | 0.994×, 0.995× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001205s | 0.001208s | 0.001195s | byte equality observed |
| quick.test | 10 | 0.001188s | 0.000549s | 0.001181s | byte equality observed |
| variant_alternative.test | 10 | 0.001201s | 0.001229s | 0.001207s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001226s | 0.001199s | 0.001198s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001232s | 0.001240s | 0.001228s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001223s | 0.001229s | 0.001211s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001229s | 0.001227s | 0.001238s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001212s | 0.001228s | 0.001202s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001251s | 0.001229s | 0.001223s | byte equality observed |
| variant_default_construct.test | 10 | 0.001220s | 0.001207s | 0.001198s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001208s | 0.001176s | 0.001205s | byte equality observed |
| variant_destroy.test | 10 | 0.001209s | 0.001252s | 0.001218s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001224s | 0.001198s | 0.001210s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001212s | 0.001230s | 0.001237s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001191s | 0.001209s | 0.001197s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001272s | 0.001293s | 0.001250s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001216s | 0.001181s | 0.001214s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001266s | 0.001281s | 0.001228s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001196s | 0.001211s | 0.001207s | byte equality observed |
| variant_hash.test | 10 | 0.001228s | 0.001184s | 0.001195s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001204s | 0.001229s | 0.001196s | byte equality observed |
| variant_in_place_index_construct.test | 8 | 0.001213s | 0.001211s | 0.001204s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001220s | 0.001226s | 0.001224s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001207s | 0.001183s | 0.001176s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001231s | 0.001187s | 0.001182s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001196s | 0.001205s | 0.001208s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001199s | 0.001187s | 0.001210s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001219s | 0.001163s | 0.001208s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001225s | 0.001192s | 0.001200s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001214s | 0.001197s | 0.001214s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001185s | 0.001209s | 0.001191s | byte equality observed |
| variant_issue_55.test | 10 | 0.001216s | 0.001231s | 0.001216s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001249s | 0.001245s | 0.001221s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001238s | 0.001236s | 0.001217s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001217s | 0.001216s | 0.001207s | byte equality observed |
| variant_many_types.test | 10 | 0.001257s | 0.001254s | 0.001232s | byte equality observed |
| variant_move_assign.test | 10 | 0.001200s | 0.001192s | 0.001200s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001233s | 0.001231s | 0.001224s | byte equality observed |
| variant_move_construct.test | 10 | 0.001211s | 0.001214s | 0.001210s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001233s | 0.001221s | 0.001240s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001238s | 0.001241s | 0.001228s | byte equality observed |
| variant_size.test | 10 | 0.001204s | 0.001216s | 0.001224s | byte equality observed |
| variant_special.test | 10 | 0.001268s | 0.001254s | 0.001272s | byte equality observed |
| variant_subset.test | 10 | 0.001255s | 0.001226s | 0.001271s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001192s | 0.001185s | 0.001204s | byte equality observed |
| variant_swap.test | 10 | 0.001219s | 0.001222s | 0.001220s | byte equality observed |
| variant_trivial.test | 9 | 0.001226s | 0.001238s | 0.001196s | byte equality observed |
| variant_value_assign.test | 10 | 0.001191s | 0.001227s | 0.001203s | byte equality observed |
| variant_value_construct.test | 10 | 0.001206s | 0.001223s | 0.001192s | byte equality observed |
| variant_valueless.test | 10 | 0.001245s | 0.001264s | 0.001252s | byte equality observed |
| variant_visit.test | 10 | 0.001209s | 0.001230s | 0.001204s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001193s | 0.001171s | 0.001193s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001215s | 0.001196s | 0.001205s | byte equality observed |
| variant_visit_r.test | 10 | 0.001232s | 0.001201s | 0.001211s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
