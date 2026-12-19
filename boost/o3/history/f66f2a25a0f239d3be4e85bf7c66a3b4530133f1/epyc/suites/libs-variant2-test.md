# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.119214 | 0.252182 | 0.360184 | 0.001668 | 0.000818 | 0.001615 |
| variant_size.test | RUN | 0.213964 | 0.608066 | 0.670848 | 0.001822 | 0.001931 | 0.001725 |
| variant_alternative.test | RUN | 0.266466 | 1.913259 | 1.136484 | 0.001754 | 0.001892 | 0.001469 |
| variant_holds_alternative.test | RUN | 0.197874 | 0.468332 | 0.697221 | 0.001754 | 0.001802 | 0.001614 |
| variant_holds_alternative_cx.test | COMPILE | 0.130554 | 0.270020 | 0.399723 | — | — | — |
| variant_get_by_index.test | RUN | 0.291049 | 2.149190 | 1.430721 | 0.001779 | 0.001786 | 0.001695 |
| variant_get_by_index_cx.test | COMPILE | 0.132542 | 0.283367 | 0.409323 | — | — | — |
| variant_get_by_type.test | RUN | 0.304912 | 2.275223 | 1.528421 | 0.001874 | 0.001654 | 0.001598 |
| variant_get_by_type_cx.test | COMPILE | 0.119867 | 0.255876 | 0.363489 | — | — | — |
| variant_default_construct.test | RUN | 0.293142 | 1.706174 | 1.217663 | 0.001655 | 0.001677 | 0.001627 |
| variant_default_construct_cx.test | COMPILE | 0.133603 | 0.260875 | 0.406252 | — | — | — |
| variant_copy_construct.test | RUN | 0.442961 | 2.850641 | 2.219221 | 0.001780 | 0.001825 | 0.001678 |
| variant_copy_construct_cx.test | COMPILE | 0.146837 | 0.303304 | 0.483907 | — | — | — |
| variant_move_construct.test | RUN | 0.431625 | 2.395348 | 2.031042 | 0.001524 | 0.001849 | 0.001678 |
| variant_move_construct_cx.test | COMPILE | 0.122093 | 0.254754 | 0.350749 | — | — | — |
| variant_value_construct.test | RUN | 0.238717 | 0.639201 | 0.875463 | 0.001580 | 0.001814 | 0.001723 |
| variant_value_construct_cx.test | COMPILE | 0.131416 | 0.285782 | 0.420957 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.243344 | 0.614391 | 0.852077 | 0.001754 | 0.001786 | 0.001720 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.134775 | 0.305496 | 0.387760 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.244035 | 0.618872 | 0.853312 | 0.001579 | 0.001606 | 0.001718 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.133439 | 0.291093 | 0.432663 | — | — | — |
| variant_copy_assign.test | RUN | 0.313044 | 1.957330 | 1.393700 | 0.001728 | 0.001868 | 0.001662 |
| variant_copy_assign_cx.test | COMPILE | 0.117089 | 0.244943 | 0.358422 | — | — | — |
| variant_move_assign.test | RUN | 0.316272 | 1.917985 | 1.320442 | 0.001618 | 0.001972 | 0.001542 |
| variant_move_assign_cx.test | COMPILE | 0.116874 | 0.255439 | 0.357807 | — | — | — |
| variant_value_assign.test | RUN | 0.244606 | 0.702933 | 0.955400 | 0.001598 | 0.001798 | 0.001460 |
| variant_value_assign_cx.test | COMPILE | 0.113888 | 0.252815 | 0.349132 | — | — | — |
| variant_emplace_index.test | RUN | 0.261569 | 0.805728 | 1.032924 | 0.001585 | 0.001684 | 0.001622 |
| variant_emplace_index_cx.test | COMPILE | 0.117414 | 0.252911 | 0.309440 | — | — | — |
| variant_emplace_type.test | RUN | 0.244013 | 0.683922 | 0.928676 | 0.001658 | 0.001862 | 0.001628 |
| variant_emplace_type_cx.test | COMPILE | 0.113121 | 0.245590 | 0.335872 | — | — | — |
| variant_swap.test | RUN | 0.248924 | 0.850543 | 1.025987 | 0.001597 | 0.001720 | 0.001436 |
| variant_eq_ne.test | RUN | 0.211309 | 0.518799 | 0.758763 | 0.001780 | 0.001862 | 0.001810 |
| variant_eq_ne_cx.test | COMPILE | 0.117687 | 0.258226 | 0.319422 | — | — | — |
| variant_lt_gt.test | RUN | 0.206035 | 0.591497 | 0.783163 | 0.001686 | 0.001857 | 0.001700 |
| variant_lt_gt_cx.test | COMPILE | 0.115335 | 0.239511 | 0.339676 | — | — | — |
| variant_destroy.test | RUN | 0.217745 | 0.591446 | 0.764830 | 0.001669 | 0.001847 | 0.001702 |
| variant_visit.test | RUN | 1.270529 | 4.575577 | 12.385418 | 0.001654 | 0.001758 | 0.001742 |
| variant_convert_construct.test | RUN | 0.271927 | 0.771662 | 1.092765 | 0.001904 | 0.001902 | 0.001732 |
| variant_subset.test | RUN | 0.269468 | 0.842442 | 1.121354 | 0.001696 | 0.001802 | 0.001606 |
| variant_valueless.test | RUN | 0.205502 | 0.535720 | 0.790619 | 0.001723 | 0.001961 | 0.001467 |
| variant_copy_construct_throw.test | RUN | 0.174080 | 0.399316 | 0.573457 | 0.001737 | 0.001683 | 0.001703 |
| variant_move_construct_throw.test | RUN | 0.170109 | 0.372333 | 0.512854 | 0.001706 | 0.001832 | 0.001825 |
| variant_convert_construct_throw.test | RUN | 0.175787 | 0.429418 | 0.611907 | 0.001570 | 0.001949 | 0.001753 |
| variant_copy_assign_throw.test | RUN | 0.161033 | 0.392564 | 0.495464 | 0.001751 | 0.001866 | 0.001706 |
| variant_move_assign_throw.test | RUN | 0.170390 | 0.383640 | 0.575231 | 0.001775 | 0.001882 | 0.001758 |
| variant_get_by_index_nx.test | RUN | 0.362785 | 1.843302 | 1.357069 | 0.001786 | 0.001786 | 0.001377 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.129935 | 0.295119 | 0.427709 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.368254 | 2.053071 | 1.495261 | 0.001768 | 0.001461 | 0.001698 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.114247 | 0.252571 | 0.325744 | — | — | — |
| variant_subset_nx.test | RUN | 0.289185 | 0.821971 | 1.171129 | 0.001504 | 0.001798 | 0.001722 |
| variant_hash.test | RUN | 0.289989 | 0.924393 | 1.068318 | 0.001768 | 0.001836 | 0.001774 |
| variant_trivial.test | RUN | 1.717440 | 5.120083 | 7.939352 | 0.001807 | 0.001974 | 0.001776 |
| variant_special.test | RUN | 1.692620 | 5.693051 | 8.273063 | 0.001692 | 0.001924 | 0.001765 |
| variant_visit_derived.test | RUN | 0.192176 | 0.501591 | 0.798428 | 0.001804 | 0.001844 | 0.001699 |
| variant_many_types.test | RUN | 1.544950 | 7.243898 | 11.042029 | 0.001708 | 0.001932 | 0.001791 |
| variant_visit_r.test | RUN | 0.680106 | 2.227128 | 4.232847 | 0.001780 | 0.001683 | 0.001762 |
| variant_derived_construct.test | COMPILE | 0.128562 | 0.262056 | 0.377505 | — | — | — |
| variant_visit_by_index.test | RUN | 0.262688 | 0.652288 | 1.073452 | 0.001555 | 0.001836 | 0.001540 |
| variant_ostream_insert.test | RUN | 0.188935 | 0.541428 | 0.623252 | 0.001751 | 0.001911 | 0.001690 |
| is_output_streamable.test | RUN | 0.230475 | 1.028516 | 0.936297 | 0.001579 | 0.001626 | 0.001706 |
| variant_json_value_from.test | RUN | 0.359794 | 0.916923 | 1.234447 | 0.001796 | 0.001752 | 0.001760 |
| variant_json_value_to.test | RUN | 0.437932 | 1.184607 | 1.619909 | 0.001840 | 0.001847 | 0.001748 |
| variant_uses_double_storage.test | COMPILE | 0.123202 | 0.264650 | 0.416975 | — | — | — |
| variant_derived_construct2.test | RUN | 0.162638 | 0.423721 | 0.594290 | 0.001575 | 0.001868 | 0.001673 |
| variant_visit_cx.test | COMPILE | 0.117817 | 0.256824 | 0.354097 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.115732 | 0.248738 | 0.346230 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.112767 | 0.240362 | 0.297444 | — | — | — |
| variant_index_type_126.test | RUN | 1.032726 | 2.494610 | 5.150442 | 0.001707 | 0.001691 | 0.001516 |
| variant_index_type_127.test | RUN | 1.039949 | 2.470510 | 5.260842 | 0.001730 | 0.001870 | 0.001803 |
| variant_index_type_128.test | RUN | 1.064472 | 2.513555 | 5.280755 | 0.001600 | 0.001858 | 0.001477 |
| variant_index_type_129.test | RUN | 1.063353 | 2.562424 | 5.260019 | 0.001782 | 0.001744 | 0.001679 |
| variant_index_type_254.test | RUN | 3.754027 | 9.162067 | 15.442507 | 0.001534 | 0.002014 | 0.001671 |
| variant_index_type_255.test | RUN | 3.684782 | 9.074565 | 15.641352 | 0.001710 | 0.001926 | 0.001739 |
| variant_index_type_256.test | RUN | 3.664469 | 9.223288 | 15.982053 | 0.001568 | 0.001749 | 0.001490 |
| variant_index_type_257.test | RUN | 3.740004 | 9.397506 | 15.835362 | 0.001668 | 0.001498 | 0.001751 |
| variant_default_construct_cx_2.test | COMPILE | 0.114314 | 0.269687 | 0.374418 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.105156 | 0.240342 | 0.339902 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.116101 | 0.250281 | 0.291042 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.114172 | 0.235496 | 0.330155 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.113971 | 0.239597 | 0.358952 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.107089 | 0.247624 | 0.342275 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.094454 | 0.169353 | 0.291395 | — | — | — |
| variant_issue_55.test | RUN | 0.149629 | 0.405908 | 0.470213 | 0.001284 | 0.001319 | 0.001215 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.984× | 0.989×, 0.979× | 0.995× |
| clang | 0.998× | 1.002×, 0.994× | 1.023× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001121s | 0.001130s | 0.001114s | byte equality observed |
| quick.test | 10 | 0.001084s | 0.000517s | 0.001104s | byte equality observed |
| variant_alternative.test | 10 | 0.001107s | 0.001140s | 0.001122s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001125s | 0.001120s | 0.001130s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001140s | 0.001139s | 0.001145s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001127s | 0.001139s | 0.001103s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001158s | 0.001150s | 0.001148s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001125s | 0.001116s | 0.001090s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001149s | 0.001145s | 0.001139s | byte equality observed |
| variant_default_construct.test | 10 | 0.001130s | 0.001122s | 0.001108s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001128s | 0.001107s | 0.001112s | byte equality observed |
| variant_destroy.test | 10 | 0.001119s | 0.001103s | 0.001107s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001117s | 0.001119s | 0.001129s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001129s | 0.001126s | 0.001098s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001109s | 0.001083s | 0.001111s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001166s | 0.001202s | 0.001164s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001120s | 0.001128s | 0.001119s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001167s | 0.001193s | 0.001140s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001139s | 0.001141s | 0.001117s | byte equality observed |
| variant_hash.test | 10 | 0.001122s | 0.001124s | 0.001093s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001131s | 0.001112s | 0.001104s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001137s | 0.001137s | 0.001126s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001127s | 0.001106s | 0.001128s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001105s | 0.001112s | 0.001104s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001107s | 0.001111s | 0.001114s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001128s | 0.001118s | 0.001101s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001110s | 0.001100s | 0.001092s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001115s | 0.001137s | 0.001124s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001119s | 0.001111s | 0.001120s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001133s | 0.001101s | 0.001115s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001125s | 0.001106s | 0.001128s | byte equality observed |
| variant_issue_55.test | 10 | 0.001123s | 0.001144s | 0.001127s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001141s | 0.001151s | 0.001151s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001168s | 0.001171s | 0.001149s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001106s | 0.001101s | 0.001113s | byte equality observed |
| variant_many_types.test | 10 | 0.001173s | 0.001151s | 0.001138s | byte equality observed |
| variant_move_assign.test | 10 | 0.001139s | 0.001126s | 0.001124s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001154s | 0.001156s | 0.001141s | byte equality observed |
| variant_move_construct.test | 10 | 0.001139s | 0.001128s | 0.001136s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001161s | 0.001148s | 0.001138s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001144s | 0.001155s | 0.001149s | byte equality observed |
| variant_size.test | 10 | 0.001100s | 0.001114s | 0.001118s | byte equality observed |
| variant_special.test | 10 | 0.001194s | 0.001186s | 0.001142s | byte equality observed |
| variant_subset.test | 10 | 0.001156s | 0.001144s | 0.001130s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001119s | 0.001121s | 0.001128s | byte equality observed |
| variant_swap.test | 10 | 0.001118s | 0.001112s | 0.001124s | byte equality observed |
| variant_trivial.test | 10 | 0.001144s | 0.001152s | 0.001128s | byte equality observed |
| variant_value_assign.test | 10 | 0.001131s | 0.001109s | 0.001104s | byte equality observed |
| variant_value_construct.test | 10 | 0.001129s | 0.001099s | 0.001107s | byte equality observed |
| variant_valueless.test | 10 | 0.001154s | 0.001176s | 0.001171s | byte equality observed |
| variant_visit.test | 10 | 0.001117s | 0.001139s | 0.001129s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001117s | 0.001113s | 0.001118s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001102s | 0.001103s | 0.001113s | byte equality observed |
| variant_visit_r.test | 10 | 0.001137s | 0.001083s | 0.001145s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
