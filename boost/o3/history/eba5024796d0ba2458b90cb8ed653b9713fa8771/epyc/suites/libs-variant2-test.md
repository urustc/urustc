# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.171809 | 0.344740 | 0.577955 | 0.001772 | 0.000831 | 0.001934 |
| variant_size.test | RUN | 0.281179 | 0.836872 | 1.045931 | 0.002038 | 0.002140 | 0.002068 |
| variant_alternative.test | RUN | 0.373904 | 2.597841 | 1.794480 | 0.002014 | 0.002124 | 0.001936 |
| variant_holds_alternative.test | RUN | 0.281991 | 0.633126 | 1.055433 | 0.002007 | 0.001940 | 0.001784 |
| variant_holds_alternative_cx.test | COMPILE | 0.175591 | 0.370073 | 0.603731 | — | — | — |
| variant_get_by_index.test | RUN | 0.438712 | 2.842689 | 2.101553 | 0.002108 | 0.002097 | 0.002070 |
| variant_get_by_index_cx.test | COMPILE | 0.173286 | 0.402742 | 0.648504 | — | — | — |
| variant_get_by_type.test | RUN | 0.438012 | 2.997867 | 2.279121 | 0.002075 | 0.002080 | 0.002096 |
| variant_get_by_type_cx.test | COMPILE | 0.164495 | 0.339357 | 0.554018 | — | — | — |
| variant_default_construct.test | RUN | 0.427340 | 2.263692 | 1.823940 | 0.001994 | 0.001641 | 0.001974 |
| variant_default_construct_cx.test | COMPILE | 0.168971 | 0.371025 | 0.635849 | — | — | — |
| variant_copy_construct.test | RUN | 0.619421 | 3.755550 | 3.251488 | 0.001866 | 0.002044 | 0.002118 |
| variant_copy_construct_cx.test | COMPILE | 0.200319 | 0.422424 | 0.709558 | — | — | — |
| variant_move_construct.test | RUN | 0.580280 | 3.275215 | 2.989550 | 0.001900 | 0.001869 | 0.002134 |
| variant_move_construct_cx.test | COMPILE | 0.158934 | 0.353001 | 0.550947 | — | — | — |
| variant_value_construct.test | RUN | 0.330446 | 0.866700 | 1.350925 | 0.001909 | 0.002014 | 0.002059 |
| variant_value_construct_cx.test | COMPILE | 0.196730 | 0.387605 | 0.622089 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.338089 | 0.827348 | 1.346501 | 0.001887 | 0.001890 | 0.002054 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.175323 | 0.398234 | 0.633196 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.339133 | 0.835886 | 1.328742 | 0.001952 | 0.001914 | 0.002068 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.181175 | 0.401582 | 0.609203 | — | — | — |
| variant_copy_assign.test | RUN | 0.433256 | 2.597334 | 2.017429 | 0.001694 | 0.001830 | 0.001637 |
| variant_copy_assign_cx.test | COMPILE | 0.169542 | 0.339682 | 0.518805 | — | — | — |
| variant_move_assign.test | RUN | 0.418897 | 2.630511 | 2.059377 | 0.002100 | 0.001810 | 0.001644 |
| variant_move_assign_cx.test | COMPILE | 0.162146 | 0.342138 | 0.548988 | — | — | — |
| variant_value_assign.test | RUN | 0.331346 | 0.963621 | 1.494330 | 0.001881 | 0.001786 | 0.001645 |
| variant_value_assign_cx.test | COMPILE | 0.156805 | 0.329987 | 0.497723 | — | — | — |
| variant_emplace_index.test | RUN | 0.382713 | 1.086843 | 1.607258 | 0.001714 | 0.001799 | 0.001962 |
| variant_emplace_index_cx.test | COMPILE | 0.161359 | 0.332163 | 0.559180 | — | — | — |
| variant_emplace_type.test | RUN | 0.349772 | 0.943420 | 1.453557 | 0.001768 | 0.002095 | 0.002036 |
| variant_emplace_type_cx.test | COMPILE | 0.152819 | 0.364059 | 0.536316 | — | — | — |
| variant_swap.test | RUN | 0.358184 | 1.171934 | 1.532807 | 0.001874 | 0.002152 | 0.002107 |
| variant_eq_ne.test | RUN | 0.286036 | 0.698294 | 1.102251 | 0.001734 | 0.001669 | 0.001975 |
| variant_eq_ne_cx.test | COMPILE | 0.157171 | 0.343383 | 0.515680 | — | — | — |
| variant_lt_gt.test | RUN | 0.316062 | 0.830837 | 1.181051 | 0.002058 | 0.002096 | 0.002023 |
| variant_lt_gt_cx.test | COMPILE | 0.157395 | 0.335860 | 0.543147 | — | — | — |
| variant_destroy.test | RUN | 0.303007 | 0.791447 | 1.209417 | 0.001838 | 0.002088 | 0.001920 |
| variant_visit.test | RUN | 1.787264 | 5.976065 | 18.214588 | 0.001774 | 0.002268 | 0.002002 |
| variant_convert_construct.test | RUN | 0.379150 | 1.061693 | 1.648638 | 0.001978 | 0.001928 | 0.001945 |
| variant_subset.test | RUN | 0.415310 | 1.127616 | 1.777567 | 0.001926 | 0.002102 | 0.002043 |
| variant_valueless.test | RUN | 0.292537 | 0.767512 | 1.153892 | 0.001792 | 0.002166 | 0.002026 |
| variant_copy_construct_throw.test | RUN | 0.233444 | 0.545426 | 0.823854 | 0.002015 | 0.001843 | 0.001942 |
| variant_move_construct_throw.test | RUN | 0.223541 | 0.509808 | 0.823365 | 0.002072 | 0.001932 | 0.002053 |
| variant_convert_construct_throw.test | RUN | 0.235494 | 0.592693 | 0.913337 | 0.001753 | 0.002030 | 0.001959 |
| variant_copy_assign_throw.test | RUN | 0.228769 | 0.522801 | 0.809552 | 0.001859 | 0.001908 | 0.001842 |
| variant_move_assign_throw.test | RUN | 0.229394 | 0.533275 | 0.867141 | 0.001796 | 0.001695 | 0.002009 |
| variant_get_by_index_nx.test | RUN | 0.473291 | 2.473247 | 2.112998 | 0.001971 | 0.001996 | 0.001948 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.187744 | 0.376913 | 0.607053 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.496257 | 2.743028 | 2.193726 | 0.001720 | 0.001850 | 0.002044 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.151404 | 0.357386 | 0.559253 | — | — | — |
| variant_subset_nx.test | RUN | 0.417813 | 1.110160 | 1.821587 | 0.001386 | 0.001992 | 0.001990 |
| variant_hash.test | RUN | 0.416140 | 1.282566 | 1.637335 | 0.002053 | 0.002098 | 0.001967 |
| variant_trivial.test | RUN | 2.377450 | 6.629554 | 12.128570 | 0.001983 | 0.002074 | 0.002045 |
| variant_special.test | RUN | 2.266332 | 7.461805 | 11.712371 | 0.001596 | 0.002262 | 0.002015 |
| variant_visit_derived.test | RUN | 0.300053 | 0.680360 | 1.213465 | 0.002125 | 0.002020 | 0.001676 |
| variant_many_types.test | RUN | 2.203107 | 9.575791 | 16.154855 | 0.001662 | 0.002194 | 0.001756 |
| variant_visit_r.test | RUN | 1.009643 | 2.997220 | 6.134870 | 0.002121 | 0.002084 | 0.002090 |
| variant_derived_construct.test | COMPILE | 0.165432 | 0.361486 | 0.562967 | — | — | — |
| variant_visit_by_index.test | RUN | 0.362813 | 0.878526 | 1.598991 | 0.001740 | 0.001909 | 0.002130 |
| variant_ostream_insert.test | RUN | 0.248644 | 0.727692 | 1.021842 | 0.001731 | 0.002059 | 0.001836 |
| is_output_streamable.test | RUN | 0.324838 | 1.511940 | 1.343908 | 0.001826 | 0.002045 | 0.002026 |
| variant_json_value_from.test | RUN | 0.503999 | 1.135285 | 1.908298 | 0.001964 | 0.001951 | 0.001908 |
| variant_json_value_to.test | RUN | 0.616379 | 1.567528 | 2.447704 | 0.002050 | 0.002173 | 0.002074 |
| variant_uses_double_storage.test | COMPILE | 0.173176 | 0.376876 | 0.670241 | — | — | — |
| variant_derived_construct2.test | RUN | 0.230754 | 0.586906 | 0.943595 | 0.001641 | 0.002057 | 0.001979 |
| variant_visit_cx.test | COMPILE | 0.166699 | 0.349512 | 0.485377 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.157142 | 0.354547 | 0.554581 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.148569 | 0.347226 | 0.472446 | — | — | — |
| variant_index_type_126.test | RUN | 1.466019 | 3.337364 | 7.624880 | 0.002040 | 0.001828 | 0.001601 |
| variant_index_type_127.test | RUN | 1.447385 | 3.276693 | 7.714151 | 0.001903 | 0.001916 | 0.001849 |
| variant_index_type_128.test | RUN | 1.476240 | 3.369242 | 7.768064 | 0.001920 | 0.002032 | 0.001830 |
| variant_index_type_129.test | RUN | 1.472128 | 3.418096 | 7.797126 | 0.002000 | 0.001832 | 0.001849 |
| variant_index_type_254.test | RUN | 4.742936 | 11.906688 | 22.318171 | 0.001838 | 0.001950 | 0.002012 |
| variant_index_type_255.test | RUN | 4.834561 | 11.896164 | 22.478488 | 0.001906 | 0.002026 | 0.002057 |
| variant_index_type_256.test | RUN | 4.839674 | 12.048720 | 22.763586 | 0.001848 | 0.001817 | 0.001733 |
| variant_index_type_257.test | RUN | 4.949268 | 12.301051 | 22.887656 | 0.001776 | 0.001449 | 0.002016 |
| variant_default_construct_cx_2.test | COMPILE | 0.154728 | 0.321559 | 0.451856 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.153857 | 0.381159 | 0.549127 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.157794 | 0.318700 | 0.524210 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.155783 | 0.316270 | 0.525999 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.157204 | 0.366927 | 0.502994 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.150193 | 0.321420 | 0.538950 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.150464 | 0.322039 | 0.521323 | — | — | — |
| variant_issue_55.test | RUN | 0.212477 | 0.553915 | 0.805971 | 0.001328 | 0.001519 | 0.001484 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.993×, 0.995× | 0.992× |
| clang | 0.993× | 0.995×, 0.991× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001418s | 0.001423s | 0.001410s | byte equality observed |
| quick.test | 10 | 0.001407s | 0.000654s | 0.001366s | byte equality observed |
| variant_alternative.test | 10 | 0.001435s | 0.001482s | 0.001455s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001460s | 0.001445s | 0.001436s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001489s | 0.001481s | 0.001462s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001449s | 0.001479s | 0.001426s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001474s | 0.001462s | 0.001492s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001434s | 0.001482s | 0.001431s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001473s | 0.001490s | 0.001487s | byte equality observed |
| variant_default_construct.test | 10 | 0.001430s | 0.001459s | 0.001427s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001441s | 0.001455s | 0.001385s | byte equality observed |
| variant_destroy.test | 10 | 0.001465s | 0.001433s | 0.001454s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001451s | 0.001437s | 0.001458s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001444s | 0.001465s | 0.001438s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001438s | 0.001450s | 0.001417s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001522s | 0.001571s | 0.001518s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001430s | 0.001417s | 0.001446s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001521s | 0.001509s | 0.001510s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001465s | 0.001476s | 0.001457s | byte equality observed |
| variant_hash.test | 10 | 0.001448s | 0.001422s | 0.001420s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001418s | 0.001414s | 0.001454s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001427s | 0.001446s | 0.001424s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001471s | 0.001472s | 0.001451s | byte equality observed |
| variant_index_type_126.test | 9 | 0.001467s | 0.001428s | 0.001415s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001414s | 0.001460s | 0.001402s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001435s | 0.001431s | 0.001451s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001433s | 0.001421s | 0.001418s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001433s | 0.001430s | 0.001413s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001431s | 0.001466s | 0.001437s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001452s | 0.001454s | 0.001452s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001435s | 0.001418s | 0.001440s | byte equality observed |
| variant_issue_55.test | 10 | 0.001482s | 0.001433s | 0.001453s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001490s | 0.001533s | 0.001432s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001466s | 0.001469s | 0.001480s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001417s | 0.001441s | 0.001428s | byte equality observed |
| variant_many_types.test | 10 | 0.001485s | 0.001478s | 0.001461s | byte equality observed |
| variant_move_assign.test | 10 | 0.001454s | 0.001481s | 0.001461s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001477s | 0.001459s | 0.001438s | byte equality observed |
| variant_move_construct.test | 10 | 0.001452s | 0.001468s | 0.001458s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001447s | 0.001481s | 0.001474s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001493s | 0.001502s | 0.001462s | byte equality observed |
| variant_size.test | 10 | 0.001406s | 0.001478s | 0.001430s | byte equality observed |
| variant_special.test | 10 | 0.001526s | 0.001516s | 0.001488s | byte equality observed |
| variant_subset.test | 9 | 0.001474s | 0.001465s | 0.001470s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001420s | 0.001457s | 0.001413s | byte equality observed |
| variant_swap.test | 10 | 0.001449s | 0.001462s | 0.001453s | byte equality observed |
| variant_trivial.test | 10 | 0.001490s | 0.001511s | 0.001457s | byte equality observed |
| variant_value_assign.test | 10 | 0.001448s | 0.001467s | 0.001446s | byte equality observed |
| variant_value_construct.test | 10 | 0.001453s | 0.001475s | 0.001435s | byte equality observed |
| variant_valueless.test | 10 | 0.001509s | 0.001504s | 0.001452s | byte equality observed |
| variant_visit.test | 10 | 0.001461s | 0.001413s | 0.001455s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001415s | 0.001398s | 0.001434s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001437s | 0.001411s | 0.001461s | byte equality observed |
| variant_visit_r.test | 10 | 0.001462s | 0.001436s | 0.001434s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
