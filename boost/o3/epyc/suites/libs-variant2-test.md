# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.120598 | 0.268994 | 0.380561 | 0.001801 | 0.000826 | 0.001840 |
| variant_size.test | RUN | 0.218835 | 0.612701 | 0.727968 | 0.001786 | 0.001915 | 0.001814 |
| variant_alternative.test | RUN | 0.267335 | 1.856234 | 1.184927 | 0.001711 | 0.001916 | 0.001585 |
| variant_holds_alternative.test | RUN | 0.209868 | 0.468411 | 0.702201 | 0.001689 | 0.001890 | 0.001849 |
| variant_holds_alternative_cx.test | COMPILE | 0.130356 | 0.285811 | 0.420042 | — | — | — |
| variant_get_by_index.test | RUN | 0.323845 | 2.146306 | 1.443419 | 0.001937 | 0.001790 | 0.001992 |
| variant_get_by_index_cx.test | COMPILE | 0.130936 | 0.274864 | 0.433616 | — | — | — |
| variant_get_by_type.test | RUN | 0.323259 | 2.258542 | 1.537675 | 0.001569 | 0.001944 | 0.001609 |
| variant_get_by_type_cx.test | COMPILE | 0.116461 | 0.249007 | 0.362792 | — | — | — |
| variant_default_construct.test | RUN | 0.310384 | 1.718713 | 1.260451 | 0.001755 | 0.001770 | 0.001609 |
| variant_default_construct_cx.test | COMPILE | 0.118072 | 0.255156 | 0.426486 | — | — | — |
| variant_copy_construct.test | RUN | 0.422705 | 2.797812 | 2.316229 | 0.001660 | 0.001788 | 0.001771 |
| variant_copy_construct_cx.test | COMPILE | 0.143024 | 0.321201 | 0.497312 | — | — | — |
| variant_move_construct.test | RUN | 0.430581 | 2.447089 | 2.106359 | 0.001506 | 0.001757 | 0.001950 |
| variant_move_construct_cx.test | COMPILE | 0.122340 | 0.254519 | 0.350523 | — | — | — |
| variant_value_construct.test | RUN | 0.242498 | 0.630411 | 0.884750 | 0.001950 | 0.001745 | 0.001491 |
| variant_value_construct_cx.test | COMPILE | 0.133495 | 0.287073 | 0.427103 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.247869 | 0.634110 | 0.910631 | 0.001632 | 0.001674 | 0.001923 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.122301 | 0.297983 | 0.413708 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.248681 | 0.618341 | 0.897093 | 0.001745 | 0.001748 | 0.001806 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.134460 | 0.297127 | 0.413395 | — | — | — |
| variant_copy_assign.test | RUN | 0.309547 | 1.943240 | 1.420828 | 0.001746 | 0.001928 | 0.001602 |
| variant_copy_assign_cx.test | COMPILE | 0.115243 | 0.242656 | 0.367717 | — | — | — |
| variant_move_assign.test | RUN | 0.325554 | 1.943284 | 1.354046 | 0.001862 | 0.001872 | 0.001846 |
| variant_move_assign_cx.test | COMPILE | 0.117912 | 0.245813 | 0.370396 | — | — | — |
| variant_value_assign.test | RUN | 0.254599 | 0.717565 | 0.957975 | 0.001440 | 0.001761 | 0.001698 |
| variant_value_assign_cx.test | COMPILE | 0.115671 | 0.255445 | 0.359911 | — | — | — |
| variant_emplace_index.test | RUN | 0.274772 | 0.827792 | 1.068228 | 0.001746 | 0.001538 | 0.001688 |
| variant_emplace_index_cx.test | COMPILE | 0.120029 | 0.263729 | 0.315849 | — | — | — |
| variant_emplace_type.test | RUN | 0.249990 | 0.688278 | 0.959670 | 0.001787 | 0.001906 | 0.001804 |
| variant_emplace_type_cx.test | COMPILE | 0.115868 | 0.242494 | 0.351575 | — | — | — |
| variant_swap.test | RUN | 0.262965 | 0.869625 | 1.060218 | 0.001675 | 0.001644 | 0.001479 |
| variant_eq_ne.test | RUN | 0.209897 | 0.526388 | 0.771795 | 0.001570 | 0.001832 | 0.001910 |
| variant_eq_ne_cx.test | COMPILE | 0.119354 | 0.251123 | 0.310876 | — | — | — |
| variant_lt_gt.test | RUN | 0.231380 | 0.599323 | 0.776264 | 0.001711 | 0.001748 | 0.001868 |
| variant_lt_gt_cx.test | COMPILE | 0.112833 | 0.223159 | 0.356522 | — | — | — |
| variant_destroy.test | RUN | 0.223448 | 0.598045 | 0.825880 | 0.001667 | 0.001942 | 0.001878 |
| variant_visit.test | RUN | 1.320844 | 4.785722 | 12.686026 | 0.001781 | 0.001942 | 0.001780 |
| variant_convert_construct.test | RUN | 0.278148 | 0.786164 | 1.118501 | 0.001783 | 0.002000 | 0.001806 |
| variant_subset.test | RUN | 0.304669 | 0.858576 | 1.188746 | 0.001685 | 0.001994 | 0.001773 |
| variant_valueless.test | RUN | 0.210048 | 0.571099 | 0.781568 | 0.001410 | 0.002004 | 0.001782 |
| variant_copy_construct_throw.test | RUN | 0.169806 | 0.404952 | 0.533178 | 0.001781 | 0.002256 | 0.001816 |
| variant_move_construct_throw.test | RUN | 0.169989 | 0.397650 | 0.533813 | 0.001931 | 0.001971 | 0.001820 |
| variant_convert_construct_throw.test | RUN | 0.174518 | 0.483855 | 0.615149 | 0.001756 | 0.001911 | 0.001826 |
| variant_copy_assign_throw.test | RUN | 0.181833 | 0.393780 | 0.514326 | 0.001680 | 0.001874 | 0.001822 |
| variant_move_assign_throw.test | RUN | 0.168842 | 0.402452 | 0.589197 | 0.001621 | 0.001992 | 0.001820 |
| variant_get_by_index_nx.test | RUN | 0.386471 | 1.860598 | 1.397445 | 0.001750 | 0.001908 | 0.001794 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.132604 | 0.300472 | 0.433394 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.407235 | 2.087980 | 1.516469 | 0.001774 | 0.001473 | 0.001780 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.115057 | 0.255289 | 0.364655 | — | — | — |
| variant_subset_nx.test | RUN | 0.307412 | 0.863260 | 1.168191 | 0.001474 | 0.001900 | 0.001803 |
| variant_hash.test | RUN | 0.287373 | 0.946678 | 1.083664 | 0.002253 | 0.001910 | 0.001730 |
| variant_trivial.test | RUN | 1.787828 | 5.441279 | 8.350909 | 0.002247 | 0.001904 | 0.001761 |
| variant_special.test | RUN | 1.701757 | 5.926688 | 8.460786 | 0.001666 | 0.002025 | 0.001698 |
| variant_visit_derived.test | RUN | 0.201430 | 0.501790 | 0.784677 | 0.001860 | 0.001895 | 0.001766 |
| variant_many_types.test | RUN | 1.591504 | 7.444955 | 11.525115 | 0.001690 | 0.001862 | 0.001458 |
| variant_visit_r.test | RUN | 0.709345 | 2.316250 | 4.264636 | 0.001794 | 0.002234 | 0.001897 |
| variant_derived_construct.test | COMPILE | 0.132166 | 0.269800 | 0.370029 | — | — | — |
| variant_visit_by_index.test | RUN | 0.268598 | 0.660995 | 0.985036 | 0.001758 | 0.001824 | 0.001537 |
| variant_ostream_insert.test | RUN | 0.188386 | 0.546615 | 0.708572 | 0.001869 | 0.001822 | 0.001842 |
| is_output_streamable.test | RUN | 0.234716 | 1.096146 | 0.940005 | 0.001624 | 0.001891 | 0.001740 |
| variant_json_value_from.test | RUN | 0.372653 | 0.841861 | 1.312073 | 0.001830 | 0.001888 | 0.001670 |
| variant_json_value_to.test | RUN | 0.456392 | 1.174540 | 1.603531 | 0.001885 | 0.001780 | 0.001798 |
| variant_uses_double_storage.test | COMPILE | 0.126879 | 0.262745 | 0.432344 | — | — | — |
| variant_derived_construct2.test | RUN | 0.165437 | 0.436851 | 0.609965 | 0.001555 | 0.001838 | 0.001654 |
| variant_visit_cx.test | COMPILE | 0.121246 | 0.258801 | 0.324335 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.117106 | 0.264142 | 0.314094 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.118971 | 0.246785 | 0.358182 | — | — | — |
| variant_index_type_126.test | RUN | 1.044342 | 2.467487 | 5.218759 | 0.001678 | 0.001712 | 0.001637 |
| variant_index_type_127.test | RUN | 1.109808 | 2.489542 | 5.307247 | 0.001555 | 0.001630 | 0.001796 |
| variant_index_type_128.test | RUN | 1.124766 | 2.536493 | 5.346248 | 0.001784 | 0.001722 | 0.001858 |
| variant_index_type_129.test | RUN | 1.100355 | 2.550498 | 5.350511 | 0.001850 | 0.001710 | 0.001842 |
| variant_index_type_254.test | RUN | 3.677456 | 9.133743 | 15.884750 | 0.001782 | 0.001916 | 0.001835 |
| variant_index_type_255.test | RUN | 3.818404 | 9.118739 | 16.162596 | 0.001663 | 0.001932 | 0.001832 |
| variant_index_type_256.test | RUN | 3.643663 | 9.289696 | 16.198262 | 0.001636 | 0.001678 | 0.001505 |
| variant_index_type_257.test | RUN | 3.857284 | 9.347131 | 16.375346 | 0.001528 | 0.001598 | 0.001419 |
| variant_default_construct_cx_2.test | COMPILE | 0.108939 | 0.269836 | 0.367811 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.118323 | 0.248090 | 0.380757 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.106619 | 0.248121 | 0.340523 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.114515 | 0.239709 | 0.355585 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.117238 | 0.243592 | 0.289601 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.105457 | 0.233134 | 0.342938 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.094979 | 0.171664 | 0.309741 | — | — | — |
| variant_issue_55.test | RUN | 0.151663 | 0.416917 | 0.494514 | 0.001409 | 0.001303 | 0.001265 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.997×, 0.998× | 0.999× |
| clang | 1.000× | 0.998×, 1.002× | 0.983× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001124s | 0.001157s | 0.001143s | byte equality observed |
| quick.test | 10 | 0.001109s | 0.000500s | 0.001125s | byte equality observed |
| variant_alternative.test | 10 | 0.001137s | 0.001128s | 0.001147s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001140s | 0.001124s | 0.001120s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001162s | 0.001171s | 0.001147s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001134s | 0.001152s | 0.001148s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001155s | 0.001175s | 0.001170s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001151s | 0.001146s | 0.001138s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001166s | 0.001167s | 0.001145s | byte equality observed |
| variant_default_construct.test | 10 | 0.001131s | 0.001148s | 0.001142s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001149s | 0.001132s | 0.001136s | byte equality observed |
| variant_destroy.test | 10 | 0.001139s | 0.001146s | 0.001123s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001132s | 0.001148s | 0.001106s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001105s | 0.001157s | 0.001104s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001100s | 0.001138s | 0.001149s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001169s | 0.001217s | 0.001155s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001146s | 0.001145s | 0.001117s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001171s | 0.001205s | 0.001181s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001131s | 0.001120s | 0.001146s | byte equality observed |
| variant_hash.test | 10 | 0.001140s | 0.001130s | 0.001134s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001140s | 0.001131s | 0.001146s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001159s | 0.001147s | 0.001138s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001144s | 0.001156s | 0.001118s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001126s | 0.001140s | 0.001125s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001153s | 0.001142s | 0.001097s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001131s | 0.001114s | 0.001124s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001145s | 0.001138s | 0.001130s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001134s | 0.001116s | 0.001111s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001118s | 0.001142s | 0.001143s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001123s | 0.001157s | 0.001121s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001132s | 0.001126s | 0.001144s | byte equality observed |
| variant_issue_55.test | 10 | 0.001123s | 0.001154s | 0.001124s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001177s | 0.001185s | 0.001153s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001169s | 0.001202s | 0.001166s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001141s | 0.001134s | 0.001132s | byte equality observed |
| variant_many_types.test | 10 | 0.001181s | 0.001156s | 0.001155s | byte equality observed |
| variant_move_assign.test | 10 | 0.001146s | 0.001144s | 0.001115s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001173s | 0.001153s | 0.001148s | byte equality observed |
| variant_move_construct.test | 10 | 0.001141s | 0.001154s | 0.001105s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001174s | 0.001182s | 0.001111s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001159s | 0.001167s | 0.001152s | byte equality observed |
| variant_size.test | 10 | 0.001128s | 0.001135s | 0.001110s | byte equality observed |
| variant_special.test | 10 | 0.001209s | 0.001197s | 0.001168s | byte equality observed |
| variant_subset.test | 10 | 0.001124s | 0.001154s | 0.001168s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001085s | 0.001125s | 0.001150s | byte equality observed |
| variant_swap.test | 10 | 0.001125s | 0.001136s | 0.001150s | byte equality observed |
| variant_trivial.test | 10 | 0.001175s | 0.001171s | 0.001138s | byte equality observed |
| variant_value_assign.test | 10 | 0.001137s | 0.001158s | 0.001136s | byte equality observed |
| variant_value_construct.test | 10 | 0.001156s | 0.001148s | 0.001123s | byte equality observed |
| variant_valueless.test | 10 | 0.001142s | 0.001194s | 0.001181s | byte equality observed |
| variant_visit.test | 10 | 0.001146s | 0.001184s | 0.001141s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001134s | 0.001131s | 0.001137s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001122s | 0.001118s | 0.001159s | byte equality observed |
| variant_visit_r.test | 10 | 0.001137s | 0.001112s | 0.001131s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
