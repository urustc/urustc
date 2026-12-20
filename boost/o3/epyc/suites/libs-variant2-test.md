# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.126924 | 0.249950 | 0.389560 | 0.001664 | 0.000809 | 0.001761 |
| variant_size.test | RUN | 0.203769 | 0.629278 | 0.707956 | 0.001784 | 0.001914 | 0.001678 |
| variant_alternative.test | RUN | 0.267892 | 1.921478 | 1.209556 | 0.001802 | 0.001883 | 0.001661 |
| variant_holds_alternative.test | RUN | 0.207517 | 0.478442 | 0.685954 | 0.001619 | 0.001726 | 0.001550 |
| variant_holds_alternative_cx.test | COMPILE | 0.128914 | 0.274240 | 0.391858 | — | — | — |
| variant_get_by_index.test | RUN | 0.307422 | 2.096252 | 1.412376 | 0.001888 | 0.001868 | 0.001962 |
| variant_get_by_index_cx.test | COMPILE | 0.130033 | 0.289162 | 0.412974 | — | — | — |
| variant_get_by_type.test | RUN | 0.315003 | 2.217536 | 1.567165 | 0.001904 | 0.001681 | 0.001856 |
| variant_get_by_type_cx.test | COMPILE | 0.126827 | 0.247030 | 0.367124 | — | — | — |
| variant_default_construct.test | RUN | 0.306330 | 1.660426 | 1.238940 | 0.001824 | 0.001756 | 0.001558 |
| variant_default_construct_cx.test | COMPILE | 0.137086 | 0.271512 | 0.420983 | — | — | — |
| variant_copy_construct.test | RUN | 0.452287 | 2.765682 | 2.280905 | 0.001553 | 0.001700 | 0.001766 |
| variant_copy_construct_cx.test | COMPILE | 0.146907 | 0.309923 | 0.461749 | — | — | — |
| variant_move_construct.test | RUN | 0.424544 | 2.400709 | 2.048447 | 0.001242 | 0.001682 | 0.001722 |
| variant_move_construct_cx.test | COMPILE | 0.120452 | 0.250957 | 0.363882 | — | — | — |
| variant_value_construct.test | RUN | 0.228246 | 0.626467 | 0.904552 | 0.001586 | 0.001756 | 0.001776 |
| variant_value_construct_cx.test | COMPILE | 0.124761 | 0.292448 | 0.424839 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.238798 | 0.647636 | 0.859579 | 0.001798 | 0.001884 | 0.001560 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.135253 | 0.277267 | 0.421471 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.240945 | 0.627095 | 0.896194 | 0.001697 | 0.001644 | 0.001515 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.134674 | 0.275383 | 0.442146 | — | — | — |
| variant_copy_assign.test | RUN | 0.316275 | 1.919492 | 1.377445 | 0.001762 | 0.001750 | 0.001774 |
| variant_copy_assign_cx.test | COMPILE | 0.120388 | 0.255402 | 0.360977 | — | — | — |
| variant_move_assign.test | RUN | 0.310687 | 1.906506 | 1.366173 | 0.001780 | 0.001621 | 0.001725 |
| variant_move_assign_cx.test | COMPILE | 0.115659 | 0.246434 | 0.359773 | — | — | — |
| variant_value_assign.test | RUN | 0.246682 | 0.680930 | 0.997799 | 0.001508 | 0.001668 | 0.001640 |
| variant_value_assign_cx.test | COMPILE | 0.117686 | 0.238742 | 0.354204 | — | — | — |
| variant_emplace_index.test | RUN | 0.272353 | 0.807434 | 1.072047 | 0.001714 | 0.001720 | 0.001856 |
| variant_emplace_index_cx.test | COMPILE | 0.120886 | 0.258859 | 0.361472 | — | — | — |
| variant_emplace_type.test | RUN | 0.246020 | 0.677620 | 0.957029 | 0.001874 | 0.001888 | 0.001743 |
| variant_emplace_type_cx.test | COMPILE | 0.114774 | 0.244973 | 0.356214 | — | — | — |
| variant_swap.test | RUN | 0.253905 | 0.841809 | 1.024045 | 0.001738 | 0.001738 | 0.001586 |
| variant_eq_ne.test | RUN | 0.206676 | 0.507186 | 0.723311 | 0.001614 | 0.001766 | 0.001470 |
| variant_eq_ne_cx.test | COMPILE | 0.118781 | 0.255156 | 0.356129 | — | — | — |
| variant_lt_gt.test | RUN | 0.214924 | 0.586891 | 0.780506 | 0.001777 | 0.001762 | 0.001810 |
| variant_lt_gt_cx.test | COMPILE | 0.114499 | 0.246691 | 0.363067 | — | — | — |
| variant_destroy.test | RUN | 0.217537 | 0.578081 | 0.814079 | 0.001800 | 0.001990 | 0.001733 |
| variant_visit.test | RUN | 1.296115 | 4.518560 | 12.571756 | 0.001747 | 0.001742 | 0.001728 |
| variant_convert_construct.test | RUN | 0.264264 | 0.765814 | 1.100036 | 0.001839 | 0.001797 | 0.001849 |
| variant_subset.test | RUN | 0.289409 | 0.838234 | 1.174939 | 0.001671 | 0.001886 | 0.001551 |
| variant_valueless.test | RUN | 0.201202 | 0.532760 | 0.801407 | 0.001566 | 0.001758 | 0.001766 |
| variant_copy_construct_throw.test | RUN | 0.164563 | 0.377169 | 0.547364 | 0.001869 | 0.001742 | 0.001882 |
| variant_move_construct_throw.test | RUN | 0.166687 | 0.399901 | 0.538220 | 0.001528 | 0.001670 | 0.001746 |
| variant_convert_construct_throw.test | RUN | 0.176774 | 0.442342 | 0.599289 | 0.001531 | 0.001779 | 0.001681 |
| variant_copy_assign_throw.test | RUN | 0.164943 | 0.379782 | 0.541991 | 0.001823 | 0.001880 | 0.001842 |
| variant_move_assign_throw.test | RUN | 0.167939 | 0.375979 | 0.574149 | 0.001588 | 0.001749 | 0.001826 |
| variant_get_by_index_nx.test | RUN | 0.377102 | 1.809890 | 1.378592 | 0.001716 | 0.001820 | 0.001617 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.139760 | 0.295457 | 0.433470 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.382782 | 2.004464 | 1.533686 | 0.001819 | 0.001578 | 0.001829 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.113918 | 0.250719 | 0.342869 | — | — | — |
| variant_subset_nx.test | RUN | 0.302960 | 0.804913 | 1.204844 | 0.001719 | 0.001776 | 0.001621 |
| variant_hash.test | RUN | 0.286298 | 0.910817 | 1.097852 | 0.001818 | 0.001617 | 0.001777 |
| variant_trivial.test | RUN | 1.737706 | 5.019348 | 8.134086 | 0.001882 | 0.001886 | 0.001810 |
| variant_special.test | RUN | 1.676284 | 5.464764 | 8.750185 | 0.001916 | 0.001845 | 0.001885 |
| variant_visit_derived.test | RUN | 0.212481 | 0.480269 | 0.807310 | 0.001958 | 0.001652 | 0.001725 |
| variant_many_types.test | RUN | 1.633919 | 7.375279 | 11.548746 | 0.001802 | 0.001854 | 0.001776 |
| variant_visit_r.test | RUN | 0.748549 | 2.304295 | 4.347629 | 0.001857 | 0.001691 | 0.001915 |
| variant_derived_construct.test | COMPILE | 0.114493 | 0.237319 | 0.375956 | — | — | — |
| variant_visit_by_index.test | RUN | 0.264202 | 0.614008 | 1.026044 | 0.001810 | 0.001742 | 0.001764 |
| variant_ostream_insert.test | RUN | 0.183161 | 0.495641 | 0.713847 | 0.001532 | 0.001920 | 0.001774 |
| is_output_streamable.test | RUN | 0.231909 | 1.028267 | 0.945718 | 0.001517 | 0.001300 | 0.001938 |
| variant_json_value_from.test | RUN | 0.370618 | 0.925510 | 1.251454 | 0.001866 | 0.001725 | 0.001843 |
| variant_json_value_to.test | RUN | 0.448521 | 1.156563 | 1.690329 | 0.001896 | 0.001872 | 0.001842 |
| variant_uses_double_storage.test | COMPILE | 0.126449 | 0.277072 | 0.377199 | — | — | — |
| variant_derived_construct2.test | RUN | 0.171545 | 0.424514 | 0.600866 | 0.001511 | 0.001844 | 0.001728 |
| variant_visit_cx.test | COMPILE | 0.117345 | 0.244685 | 0.357084 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.118991 | 0.255750 | 0.361370 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.118076 | 0.247588 | 0.331185 | — | — | — |
| variant_index_type_126.test | RUN | 1.090441 | 2.447922 | 5.175397 | 0.001700 | 0.001584 | 0.001844 |
| variant_index_type_127.test | RUN | 1.055341 | 2.410914 | 5.211837 | 0.001788 | 0.001821 | 0.001828 |
| variant_index_type_128.test | RUN | 1.093342 | 2.518398 | 5.304384 | 0.001590 | 0.001714 | 0.001815 |
| variant_index_type_129.test | RUN | 1.069798 | 2.530534 | 5.309920 | 0.001773 | 0.001848 | 0.001803 |
| variant_index_type_254.test | RUN | 3.604425 | 9.054193 | 15.753847 | 0.001731 | 0.001952 | 0.001882 |
| variant_index_type_255.test | RUN | 3.801682 | 9.127873 | 15.983155 | 0.001644 | 0.001795 | 0.001825 |
| variant_index_type_256.test | RUN | 3.718106 | 9.124351 | 16.118304 | 0.001484 | 0.001642 | 0.001461 |
| variant_index_type_257.test | RUN | 3.769611 | 9.352765 | 16.039112 | 0.001432 | 0.001326 | 0.001752 |
| variant_default_construct_cx_2.test | COMPILE | 0.107555 | 0.267567 | 0.376020 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.114064 | 0.267851 | 0.338094 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.116636 | 0.237443 | 0.289721 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.117338 | 0.272845 | 0.315920 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.119599 | 0.239163 | 0.357699 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.115035 | 0.246245 | 0.356090 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.097077 | 0.164841 | 0.285919 | — | — | — |
| variant_issue_55.test | RUN | 0.170537 | 0.470187 | 0.491794 | 0.001276 | 0.001286 | 0.001298 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.987×, 0.986× | 0.999× |
| clang | 0.991× | 0.993×, 0.989× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001121s | 0.001129s | 0.001080s | byte equality observed |
| quick.test | 10 | 0.001098s | 0.000523s | 0.001077s | byte equality observed |
| variant_alternative.test | 10 | 0.001117s | 0.001115s | 0.001099s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001152s | 0.001127s | 0.001104s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001160s | 0.001161s | 0.001136s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001128s | 0.001139s | 0.001093s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001145s | 0.001180s | 0.001137s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001116s | 0.001142s | 0.001115s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001140s | 0.001119s | 0.001143s | byte equality observed |
| variant_default_construct.test | 10 | 0.001120s | 0.001123s | 0.001094s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001121s | 0.001102s | 0.001120s | byte equality observed |
| variant_destroy.test | 10 | 0.001109s | 0.001088s | 0.001110s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001134s | 0.001120s | 0.001130s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001138s | 0.001125s | 0.001094s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001117s | 0.001105s | 0.001125s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001169s | 0.001193s | 0.001202s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001140s | 0.001126s | 0.001145s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001171s | 0.001223s | 0.001157s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001103s | 0.001127s | 0.001114s | byte equality observed |
| variant_hash.test | 10 | 0.001122s | 0.001130s | 0.001112s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001126s | 0.001123s | 0.001119s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001144s | 0.001159s | 0.001130s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001131s | 0.001137s | 0.001105s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001117s | 0.001096s | 0.001115s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001109s | 0.001101s | 0.001119s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001106s | 0.001105s | 0.001102s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001131s | 0.001097s | 0.001115s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001149s | 0.001104s | 0.001107s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001133s | 0.001042s | 0.001111s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001118s | 0.001064s | 0.001128s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001118s | 0.001112s | 0.001104s | byte equality observed |
| variant_issue_55.test | 10 | 0.001129s | 0.001139s | 0.001100s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001167s | 0.001177s | 0.001165s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001160s | 0.001172s | 0.001133s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001114s | 0.001130s | 0.001095s | byte equality observed |
| variant_many_types.test | 10 | 0.001152s | 0.001174s | 0.001150s | byte equality observed |
| variant_move_assign.test | 10 | 0.001121s | 0.001126s | 0.001113s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001142s | 0.001122s | 0.001112s | byte equality observed |
| variant_move_construct.test | 10 | 0.001122s | 0.001086s | 0.001109s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001148s | 0.001152s | 0.001132s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001156s | 0.001126s | 0.001119s | byte equality observed |
| variant_size.test | 10 | 0.001135s | 0.001118s | 0.001087s | byte equality observed |
| variant_special.test | 10 | 0.001195s | 0.001187s | 0.001189s | byte equality observed |
| variant_subset.test | 10 | 0.001168s | 0.001147s | 0.001152s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001137s | 0.001124s | 0.001133s | byte equality observed |
| variant_swap.test | 10 | 0.001134s | 0.001146s | 0.001126s | byte equality observed |
| variant_trivial.test | 10 | 0.001175s | 0.001167s | 0.001131s | byte equality observed |
| variant_value_assign.test | 10 | 0.001138s | 0.001120s | 0.001135s | byte equality observed |
| variant_value_construct.test | 10 | 0.001118s | 0.001109s | 0.001112s | byte equality observed |
| variant_valueless.test | 10 | 0.001166s | 0.001198s | 0.001168s | byte equality observed |
| variant_visit.test | 10 | 0.001137s | 0.001160s | 0.001138s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001080s | 0.001079s | 0.001114s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001131s | 0.001068s | 0.001126s | byte equality observed |
| variant_visit_r.test | 10 | 0.001149s | 0.001107s | 0.001106s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
