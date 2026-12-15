# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.478052 | 0.949076 | 1.609637 | 0.002116 | 0.001763 | 0.001954 |
| any.test | RUN | 0.480414 | 0.894896 | 1.477784 | 0.001822 | 0.001753 | 0.001692 |
| clear.test | RUN | 0.341439 | 0.863578 | 1.233302 | 0.001877 | 0.001938 | 0.002276 |
| copy.test | RUN | 0.285259 | 0.660942 | 0.965353 | 0.001857 | 0.002012 | 0.002160 |
| count.test | RUN | 0.332444 | 0.726219 | 1.129437 | 0.001844 | 0.002068 | 0.002016 |
| count_if.test | RUN | 0.310171 | 0.671695 | 1.032984 | 0.001780 | 0.002200 | 0.002012 |
| erase.test | RUN | 0.444739 | 1.168797 | 1.615182 | 0.001736 | 0.002226 | 0.001920 |
| erase_key.test | RUN | 0.424583 | 1.209377 | 1.513408 | 0.001618 | 0.002242 | 0.001691 |
| filter.test | RUN | 0.379654 | 0.992014 | 1.397009 | 0.002032 | 0.002064 | 0.002155 |
| filter_if.test | RUN | 0.423162 | 1.139803 | 1.664695 | 0.001812 | 0.002064 | 0.002156 |
| find.test | RUN | 0.370719 | 0.845140 | 1.255729 | 0.001791 | 0.002008 | 0.001762 |
| find_if.test | RUN | 0.357861 | 0.794585 | 1.166611 | 0.001794 | 0.001783 | 0.001780 |
| fold.test | RUN | 0.389948 | 0.917637 | 1.473301 | 0.001862 | 0.001955 | 0.002140 |
| for_each.test | RUN | 0.349254 | 0.837878 | 1.258677 | 0.001806 | 0.002173 | 0.002112 |
| insert.test | RUN | 0.490314 | 1.484303 | 1.959176 | 0.001955 | 0.002056 | 0.001994 |
| insert_range.test | RUN | 0.488092 | 1.489263 | 1.989343 | 0.001760 | 0.001808 | 0.001914 |
| iter_fold.test | RUN | 0.589018 | 1.450449 | 2.371044 | 0.002248 | 0.002231 | 0.002134 |
| move.test | RUN | 0.296419 | 0.702806 | 1.021433 | 0.002095 | 0.001964 | 0.002395 |
| none.test | RUN | 0.493363 | 0.990725 | 1.555502 | 0.001860 | 0.001942 | 0.002162 |
| pop_back.test | RUN | 0.453988 | 1.274390 | 1.754500 | 0.001652 | 0.002046 | 0.002065 |
| pop_front.test | RUN | 0.386261 | 1.038989 | 1.411018 | 0.002032 | 0.002268 | 0.001871 |
| push_back.test | RUN | 0.486905 | 1.498551 | 1.871029 | 0.002106 | 0.002090 | 0.002245 |
| push_front.test | RUN | 0.453171 | 1.238318 | 1.609695 | 0.002039 | 0.002192 | 0.002196 |
| remove.test | RUN | 0.478535 | 1.419307 | 1.914497 | 0.001733 | 0.002088 | 0.002000 |
| remove_if.test | RUN | 0.425439 | 1.212720 | 1.635572 | 0.001890 | 0.001866 | 0.002250 |
| replace.test | RUN | 0.416026 | 1.120354 | 1.528023 | 0.002096 | 0.002053 | 0.002112 |
| replace_if.test | RUN | 0.406089 | 1.115962 | 1.447989 | 0.002160 | 0.002164 | 0.001911 |
| reverse_fold.test | RUN | 0.628907 | 1.675115 | 2.557799 | 0.002028 | 0.002111 | 0.002230 |
| reverse_iter_fold.test | RUN | 0.678453 | 1.676132 | 2.738403 | 0.001950 | 0.002155 | 0.002072 |
| reverse.test | RUN | 0.423320 | 1.186737 | 1.540082 | 0.002194 | 0.002090 | 0.001922 |
| segmented_for_each.test | RUN | 0.699724 | 2.238130 | 3.102381 | 0.001505 | 0.001822 | 0.002232 |
| segmented_find.test | RUN | 0.440087 | 1.230417 | 1.757419 | 0.001980 | 0.001860 | 0.002275 |
| segmented_find_if.test | RUN | 0.457321 | 1.182068 | 1.702428 | 0.001877 | 0.001950 | 0.002150 |
| segmented_fold.test | RUN | 0.564566 | 1.570168 | 2.222858 | 0.002194 | 0.002217 | 0.002127 |
| transform.test | RUN | 0.433750 | 1.238454 | 1.591584 | 0.002004 | 0.002155 | 0.002102 |
| join.test | RUN | 0.328573 | 0.749907 | 1.142019 | 0.001968 | 0.001994 | 0.002068 |
| zip.test | RUN | 0.561521 | 1.421294 | 2.142532 | 0.001935 | 0.002205 | 0.002242 |
| zip2.test | RUN | 0.566932 | 1.399505 | 2.047416 | 0.001912 | 0.001859 | 0.001918 |
| zip_ignore.test | RUN | 0.444923 | 0.987793 | 1.405396 | 0.001630 | 0.001739 | 0.001828 |
| flatten.test | RUN | 0.377319 | 1.063212 | 1.425247 | 0.001965 | 0.002212 | 0.002098 |
| ticket-5490.test | COMPILE | 0.197472 | 0.468219 | 0.660995 | — | — | — |
| as_deque.test | RUN | 0.386467 | 0.995782 | 1.504396 | 0.001944 | 0.001954 | 0.002150 |
| as_list.test | RUN | 0.430535 | 1.238449 | 1.629403 | 0.001968 | 0.001970 | 0.002190 |
| as_map.test | RUN | 0.423873 | 1.166311 | 1.607974 | 0.001832 | 0.001975 | 0.002346 |
| as_map_assoc.test | RUN | 0.420888 | 1.138738 | 1.523294 | 0.002033 | 0.001982 | 0.002256 |
| as_set.test | RUN | 0.485489 | 1.406685 | 1.901136 | 0.001770 | 0.001972 | 0.001627 |
| as_vector.test | RUN | 0.439526 | 1.279595 | 1.640956 | 0.001785 | 0.002168 | 0.002045 |
| boost_tuple.test | RUN | 0.425229 | 1.211455 | 1.630693 | 0.001886 | 0.001818 | 0.002055 |
| boost_tuple_iterator.test | RUN | 0.295477 | 0.759441 | 1.021007 | 0.001972 | 0.001942 | 0.002114 |
| cons.test | RUN | 0.556005 | 1.418091 | 1.988165 | 0.001812 | 0.002089 | 0.001916 |
| convert_boost_tuple.test | RUN | 0.353349 | 1.079971 | 1.294736 | 0.001763 | 0.002124 | 0.001849 |
| convert_deque.test | RUN | 0.354280 | 1.058424 | 1.302544 | 0.001886 | 0.001708 | 0.001769 |
| convert_list.test | RUN | 0.353929 | 1.079113 | 1.324513 | 0.001920 | 0.001717 | 0.001961 |
| convert_std_pair.test | RUN | 0.363045 | 1.061680 | 1.314040 | 0.001801 | 0.002084 | 0.001727 |
| convert_std_tuple.test | RUN | 0.346044 | 1.034222 | 1.260792 | 0.001690 | 0.001716 | 0.001976 |
| convert_vector.test | RUN | 0.351674 | 1.051269 | 1.252483 | 0.001893 | 0.001816 | 0.002120 |
| filter_view.test | RUN | 0.415574 | 1.116506 | 1.477365 | 0.001940 | 0.001946 | 0.002220 |
| hash.test | RUN | 0.430507 | 0.979645 | 1.532727 | 0.001748 | 0.002067 | 0.002558 |
| io.test | RUN | 0.433917 | 1.390588 | 1.745592 | 0.001892 | 0.002478 | 0.002288 |
| iterator_range.test | RUN | 0.403770 | 1.076258 | 1.409563 | 0.001804 | 0.001796 | 0.001932 |
| joint_view.test | RUN | 0.531121 | 1.762605 | 2.154174 | 0.002096 | 0.001896 | 0.001661 |
| list_comparison.test | RUN | 0.313203 | 0.748870 | 1.039737 | 0.002056 | 0.001777 | 0.001973 |
| list_construction.test | RUN | 0.299738 | 0.717945 | 1.048823 | 0.001792 | 0.001823 | 0.001635 |
| list_copy.test | RUN | 0.454509 | 1.297807 | 1.783881 | 0.001934 | 0.002315 | 0.001896 |
| list_iterator.test | RUN | 0.301483 | 0.753249 | 0.998650 | 0.002024 | 0.002030 | 0.001955 |
| list_hash.test | RUN | 0.410878 | 1.362026 | 1.506784 | 0.001755 | 0.002144 | 0.002174 |
| list_make.test | RUN | 0.322266 | 0.788430 | 1.094462 | 0.002102 | 0.001910 | 0.002081 |
| list_misc.test | RUN | 0.417840 | 0.917422 | 1.394296 | 0.001679 | 0.002072 | 0.002148 |
| list_mutate.test | RUN | 0.285005 | 0.637752 | 0.916078 | 0.001765 | 0.001844 | 0.002079 |
| list_nest.test | RUN | 0.560528 | 1.784233 | 2.454477 | 0.001721 | 0.002160 | 0.002114 |
| list_tie.test | RUN | 0.313558 | 0.729474 | 1.071256 | 0.001848 | 0.002151 | 0.002118 |
| list_value_at.test | RUN | 0.295511 | 0.677855 | 0.916609 | 0.001856 | 0.001984 | 0.002230 |
| deque_comparison.test | RUN | 0.309956 | 0.746618 | 1.119034 | 0.001679 | 0.001972 | 0.001778 |
| deque_construction.test | RUN | 0.311475 | 0.716490 | 0.997879 | 0.001938 | 0.002146 | 0.002000 |
| deque_copy.test | RUN | 0.442989 | 1.222268 | 1.632390 | 0.001866 | 0.001846 | 0.002242 |
| deque_iterator.test | RUN | 0.308829 | 0.762726 | 1.031511 | 0.002060 | 0.001750 | 0.002251 |
| deque_hash.test | RUN | 0.427502 | 1.328484 | 1.501048 | 0.001711 | 0.002112 | 0.002144 |
| deque_is_constructible.test | COMPILE | 0.158882 | 0.331093 | 0.491626 | — | — | — |
| deque_make.test | RUN | 0.311116 | 0.759425 | 1.058996 | 0.001856 | 0.002168 | 0.002109 |
| deque_misc.test | RUN | 0.399096 | 0.953652 | 1.303089 | 0.001730 | 0.001973 | 0.001770 |
| deque_move.test | RUN | 0.314039 | 0.763778 | 1.061849 | 0.001960 | 0.002030 | 0.001897 |
| deque_mutate.test | RUN | 0.287245 | 0.643290 | 0.903247 | 0.001728 | 0.002095 | 0.002068 |
| deque_nest.test | RUN | 0.844758 | 2.734293 | 3.855362 | 0.001967 | 0.002116 | 0.002164 |
| deque_tie.test | RUN | 0.290164 | 0.698384 | 1.040626 | 0.001738 | 0.001930 | 0.002124 |
| deque_value_at.test | RUN | 0.299116 | 0.668207 | 0.952743 | 0.001880 | 0.001896 | 0.002462 |
| front_extended_deque.test | RUN | 0.406730 | 1.012874 | 1.412348 | 0.002123 | 0.002228 | 0.002284 |
| back_extended_deque.test | RUN | 0.411682 | 0.974281 | 1.472513 | 0.001847 | 0.002113 | 0.002140 |
| make_list.test | RUN | 0.325759 | 0.783890 | 1.109930 | 0.001917 | 0.002142 | 0.002089 |
| make_vector.test | RUN | 0.308049 | 0.778634 | 1.098000 | 0.001756 | 0.001793 | 0.002154 |
| map.test | RUN | 0.422932 | 1.180147 | 1.550434 | 0.001827 | 0.002121 | 0.001732 |
| map_comparison.test | RUN | 0.322802 | 0.758901 | 1.088358 | 0.001727 | 0.002203 | 0.002079 |
| map_construction.test | RUN | 0.323536 | 0.729184 | 1.065606 | 0.001746 | 0.002010 | 0.002030 |
| map_copy.test | RUN | 0.384543 | 0.930204 | 1.320782 | 0.001878 | 0.002122 | 0.002178 |
| map_misc.test | RUN | 0.396828 | 0.948155 | 1.307090 | 0.001620 | 0.001957 | 0.001824 |
| map_move.test | RUN | 0.320413 | 0.799109 | 1.076516 | 0.002026 | 0.001980 | 0.001814 |
| map_mutate.test | RUN | 0.284975 | 0.670035 | 0.952849 | 0.001636 | 0.002051 | 0.001396 |
| map_tie.test | RUN | 0.298866 | 0.645420 | 0.931828 | 0.001960 | 0.002128 | 0.002047 |
| nil.test | RUN | 0.207057 | 0.459816 | 0.680850 | 0.002025 | 0.001992 | 0.001940 |
| nview.test | RUN | 0.393149 | 0.936190 | 1.368857 | 0.002004 | 0.002334 | 0.002121 |
| reverse_view.test | RUN | 0.511861 | 1.486921 | 2.006848 | 0.001980 | 0.002109 | 0.002139 |
| segmented_iterator_range.test | RUN | 0.617064 | 1.758749 | 2.468505 | 0.002120 | 0.001932 | 0.001759 |
| set.test | RUN | 0.391085 | 1.048105 | 1.441001 | 0.002100 | 0.001996 | 0.002088 |
| single_view.test | RUN | 0.344923 | 0.900843 | 1.243611 | 0.002246 | 0.001926 | 0.001905 |
| std_pair.test | RUN | 0.440471 | 1.171955 | 1.595769 | 0.001963 | 0.001837 | 0.002052 |
| boost_array.test | RUN | 0.376791 | 0.824678 | 1.227503 | 0.002100 | 0.001981 | 0.001880 |
| array.test | RUN | 0.375151 | 0.866576 | 1.190958 | 0.001811 | 0.001544 | 0.002046 |
| std_array.test | RUN | 0.369854 | 0.834156 | 1.205885 | 0.002014 | 0.002056 | 0.001934 |
| tuple_comparison.test | RUN | 0.336885 | 0.787007 | 1.097072 | 0.002070 | 0.002166 | 0.002126 |
| tuple_construction.test | RUN | 0.339510 | 0.826293 | 1.142773 | 0.002154 | 0.001944 | 0.002040 |
| tuple_conversion.test | RUN | 0.713022 | 2.395054 | 3.655854 | 0.001851 | 0.001846 | 0.001823 |
| tuple_copy.test | RUN | 0.495002 | 1.414802 | 1.966476 | 0.001732 | 0.002154 | 0.001794 |
| tuple_element.test | RUN | 0.333649 | 0.691147 | 1.081639 | 0.001782 | 0.002268 | 0.001850 |
| tuple_make.test | RUN | 0.337398 | 0.843420 | 1.180181 | 0.001907 | 0.001996 | 0.001675 |
| tuple_misc.test | RUN | 0.433160 | 1.051702 | 1.479929 | 0.002026 | 0.002000 | 0.001882 |
| tuple_mutate.test | RUN | 0.302787 | 0.677030 | 1.014900 | 0.001972 | 0.002120 | 0.002186 |
| tuple_nest.test | RUN | 1.169449 | 4.774841 | 6.671110 | 0.001950 | 0.002134 | 0.002312 |
| tuple_hash.test | RUN | 0.469315 | 1.344592 | 1.626756 | 0.002115 | 0.001906 | 0.001916 |
| tuple_tie.test | RUN | 0.317191 | 0.789718 | 1.105746 | 0.001742 | 0.002178 | 0.001870 |
| tuple_traits__maybe_variadic.test | RUN | 0.346303 | 0.909478 | 1.169183 | 0.001826 | 0.001733 | 0.001868 |
| tuple_traits__no_variadic.test | RUN | 0.405257 | 0.925406 | 1.303219 | 0.002000 | 0.002162 | 0.001982 |
| transform_view.test | RUN | 0.493075 | 1.488958 | 1.955610 | 0.001857 | 0.001780 | 0.001726 |
| identity_view.test | RUN | 0.479310 | 1.447362 | 1.820776 | 0.001871 | 0.002052 | 0.001732 |
| vector_comparison.test | RUN | 0.315556 | 0.791921 | 1.131945 | 0.001740 | 0.001768 | 0.002122 |
| vector_construction.test | RUN | 0.311510 | 0.717352 | 1.038407 | 0.002021 | 0.002140 | 0.002103 |
| vector_conversion.test | RUN | 0.863446 | 3.130591 | 4.440544 | 0.001997 | 0.002352 | 0.002143 |
| vector_copy.test | RUN | 0.459117 | 1.387951 | 1.963177 | 0.002148 | 0.002144 | 0.002244 |
| vector_iterator.test | RUN | 0.299727 | 0.780220 | 0.975844 | 0.001866 | 0.001880 | 0.001511 |
| vector_make.test | RUN | 0.355740 | 0.806605 | 1.076210 | 0.001948 | 0.002226 | 0.002034 |
| vector_misc.test | RUN | 0.405276 | 0.963070 | 1.346962 | 0.001808 | 0.001854 | 0.001715 |
| vector_move.test | RUN | 0.315489 | 0.800014 | 1.068023 | 0.001858 | 0.001604 | 0.001644 |
| vector_mutate.test | RUN | 0.290307 | 0.671847 | 0.966621 | 0.001791 | 0.001942 | 0.001753 |
| vector_n.test | RUN | 0.355092 | 0.801851 | 1.267573 | 0.002019 | 0.002186 | 0.002226 |
| vector_nest.test | RUN | 1.209335 | 4.944763 | 6.631837 | 0.002070 | 0.001752 | 0.002018 |
| vector_hash.test | RUN | 0.422880 | 1.370867 | 1.418822 | 0.001711 | 0.002058 | 0.002312 |
| vector_tie.test | RUN | 0.302390 | 0.708579 | 1.030341 | 0.001980 | 0.002097 | 0.001699 |
| vector_traits__maybe_variadic.test | RUN | 0.351193 | 0.840489 | 1.116119 | 0.002220 | 0.001976 | 0.001609 |
| vector_traits__no_variadic.test | RUN | 0.347887 | 0.908779 | 1.103055 | 0.001852 | 0.001889 | 0.001649 |
| vector_value_at.test | RUN | 0.291012 | 0.644925 | 0.979688 | 0.001700 | 0.001980 | 0.001651 |
| zip_view.test | RUN | 0.622400 | 1.684801 | 2.452044 | 0.001820 | 0.001842 | 0.001889 |
| zip_view2.test | RUN | 0.495917 | 1.200576 | 1.821382 | 0.001711 | 0.002141 | 0.001976 |
| zip_view_ignore.test | RUN | 0.465287 | 1.108544 | 1.650587 | 0.001737 | 0.001740 | 0.001831 |
| repetitive_view.test | RUN | 0.768467 | 2.036952 | 3.182546 | 0.001516 | 0.002212 | 0.001936 |
| deduce_sequence.test | RUN | 0.400251 | 0.862024 | 1.263683 | 0.001584 | 0.001900 | 0.001882 |
| adapt_adt_named.test | RUN | 0.426862 | 1.215856 | 1.558354 | 0.001804 | 0.002176 | 0.002102 |
| adapt_adt_named_empty.test | RUN | 0.376464 | 0.972197 | 1.334600 | 0.002012 | 0.002206 | 0.002000 |
| adapt_adt.test | RUN | 0.473908 | 1.599687 | 1.815439 | 0.001940 | 0.002140 | 0.002046 |
| adapt_adt_empty.test | RUN | 0.374344 | 0.984197 | 1.299092 | 0.002026 | 0.002080 | 0.002087 |
| adapt_assoc_adt_named.test | RUN | 0.477949 | 1.242779 | 1.728505 | 0.001968 | 0.002082 | 0.002255 |
| adapt_assoc_adt_named_empty.test | RUN | 0.378618 | 0.954749 | 1.316271 | 0.001764 | 0.002140 | 0.002066 |
| adapt_assoc_adt.test | RUN | 0.497032 | 1.322475 | 1.772649 | 0.001743 | 0.001957 | 0.001965 |
| adapt_assoc_adt_empty.test | RUN | 0.378164 | 0.966752 | 1.307038 | 0.001924 | 0.002024 | 0.002149 |
| adapt_assoc_struct_named.test | RUN | 0.477905 | 1.241184 | 1.681462 | 0.001834 | 0.002146 | 0.001968 |
| adapt_assoc_struct_named_empty.test | RUN | 0.377429 | 0.957552 | 1.301048 | 0.001960 | 0.001638 | 0.002019 |
| adapt_assoc_struct.test | RUN | 0.425774 | 1.189149 | 1.559525 | 0.001758 | 0.001928 | 0.002123 |
| adapt_assoc_struct_empty.test | RUN | 0.370916 | 0.966496 | 1.304919 | 0.001723 | 0.001914 | 0.001616 |
| adapt_assoc_tpl_adt.test | RUN | 0.506753 | 1.382511 | 1.846808 | 0.001838 | 0.002180 | 0.001867 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.373838 | 1.005129 | 1.312169 | 0.001985 | 0.002309 | 0.002154 |
| adapt_assoc_tpl_struct.test | RUN | 0.423369 | 1.129064 | 1.521893 | 0.001952 | 0.002056 | 0.001986 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.369380 | 0.975476 | 1.339354 | 0.001942 | 0.001868 | 0.001953 |
| adapt_struct_named.test | RUN | 0.439619 | 1.201473 | 1.566232 | 0.001970 | 0.001990 | 0.002001 |
| adapt_struct_named_empty.test | RUN | 0.379399 | 1.015967 | 1.326438 | 0.001731 | 0.001813 | 0.002028 |
| adapt_struct.test | RUN | 0.455543 | 1.330811 | 1.739028 | 0.001782 | 0.002070 | 0.002269 |
| adapt_struct_empty.test | RUN | 0.382635 | 0.970216 | 1.314839 | 0.002150 | 0.001944 | 0.002106 |
| adapt_tpl_adt.test | RUN | 0.479496 | 1.520001 | 1.811350 | 0.001551 | 0.001976 | 0.001817 |
| adapt_tpl_adt_empty.test | RUN | 0.382192 | 0.972420 | 1.308119 | 0.001889 | 0.002062 | 0.001864 |
| adapt_tpl_struct.test | RUN | 0.403022 | 1.061180 | 1.436399 | 0.002032 | 0.002166 | 0.001730 |
| adapt_tpl_struct_empty.test | RUN | 0.375949 | 1.016761 | 1.295423 | 0.001660 | 0.001791 | 0.001932 |
| adt_attribute_proxy.test | RUN | 0.425370 | 0.970087 | 1.408129 | 0.001944 | 0.002137 | 0.001586 |
| define_struct.test | RUN | 0.525716 | 1.346745 | 1.862296 | 0.001897 | 0.002168 | 0.002313 |
| define_struct_empty.test | RUN | 0.457623 | 1.124337 | 1.557603 | 0.002016 | 0.002000 | 0.002123 |
| define_struct_move.test | RUN | 0.291383 | 0.650608 | 0.925798 | 0.001996 | 0.001902 | 0.001578 |
| define_struct_inline.test | RUN | 0.539627 | 1.613086 | 2.069557 | 0.002030 | 0.002012 | 0.002194 |
| define_struct_inline_empty.test | RUN | 0.457967 | 1.088725 | 1.561170 | 0.001916 | 0.001808 | 0.002044 |
| define_struct_inline_move.test | RUN | 0.300155 | 0.664910 | 0.931973 | 0.002036 | 0.001978 | 0.002208 |
| define_assoc_struct.test | RUN | 0.507582 | 1.306972 | 1.755606 | 0.002064 | 0.001842 | 0.001907 |
| define_assoc_struct_empty.test | RUN | 0.453713 | 1.099141 | 1.533499 | 0.001964 | 0.002074 | 0.002152 |
| define_assoc_struct_move.test | RUN | 0.294189 | 0.612732 | 0.908220 | 0.001760 | 0.002102 | 0.002190 |
| define_tpl_struct.test | RUN | 0.504609 | 1.311811 | 1.715231 | 0.002085 | 0.002086 | 0.001803 |
| define_tpl_struct_empty.test | RUN | 0.472505 | 1.155036 | 1.542678 | 0.001731 | 0.001948 | 0.001918 |
| define_tpl_struct_move.test | RUN | 0.295721 | 0.634882 | 0.957860 | 0.001959 | 0.001788 | 0.001770 |
| define_tpl_struct_inline.test | RUN | 0.518490 | 1.483114 | 1.928456 | 0.002028 | 0.002162 | 0.001900 |
| define_tpl_struct_inline_empty.test | RUN | 0.449447 | 1.084913 | 1.505006 | 0.001938 | 0.001860 | 0.002114 |
| define_tpl_struct_inline_move.test | RUN | 0.297086 | 0.674402 | 0.952079 | 0.002422 | 0.002091 | 0.002167 |
| define_assoc_tpl_struct.test | RUN | 0.503044 | 1.324796 | 1.789551 | 0.002110 | 0.002138 | 0.002034 |
| define_assoc_tpl_struct_empty.test | RUN | 0.446301 | 1.097218 | 1.526458 | 0.001791 | 0.001930 | 0.001930 |
| define_assoc_tpl_struct_move.test | RUN | 0.290960 | 0.642521 | 0.931769 | 0.001802 | 0.002180 | 0.002138 |
| std_tuple.test | RUN | 0.304853 | 0.701707 | 1.036711 | 0.001894 | 0.002094 | 0.002150 |
| std_tuple_iterator.test | RUN | 0.308508 | 0.745691 | 1.041754 | 0.001992 | 0.001674 | 0.001998 |
| ref_vector.test | RUN | 0.345268 | 0.754913 | 1.133907 | 0.002144 | 0.002042 | 0.002168 |
| flatten_view.test | RUN | 0.366634 | 0.923298 | 1.300971 | 0.001824 | 0.002028 | 0.002152 |
| github-159.test | COMPILE | 0.162079 | 0.342923 | 0.497664 | — | — | — |
| github-176.test | RUN | 0.338690 | 0.837037 | 1.111087 | 0.002042 | 0.002112 | 0.002184 |
| size.test | COMPILE | 0.288542 | 0.589853 | 0.875491 | — | — | — |
| fused.test | RUN | 0.402016 | 0.892089 | 1.313802 | 0.001680 | 0.002203 | 0.002134 |
| fused_function_object.test | RUN | 0.299947 | 0.703592 | 0.989583 | 0.001862 | 0.002075 | 0.002146 |
| fused_procedure.test | RUN | 0.383651 | 0.861629 | 1.258466 | 0.001944 | 0.001982 | 0.001827 |
| unfused.test | RUN | 0.319069 | 0.699401 | 0.963595 | 0.002059 | 0.002188 | 0.001890 |
| unfused_typed.test | RUN | 0.322031 | 0.768329 | 1.045638 | 0.001873 | 0.001978 | 0.002122 |
| make_fused.test | RUN | 0.401438 | 0.897979 | 1.297509 | 0.002044 | 0.001870 | 0.001808 |
| make_fused_function_object.test | RUN | 0.310297 | 0.706566 | 1.006851 | 0.001748 | 0.001783 | 0.001688 |
| make_fused_procedure.test | RUN | 0.403417 | 0.858475 | 1.314300 | 0.001830 | 0.001949 | 0.002090 |
| make_unfused.test | RUN | 0.316182 | 0.731537 | 1.024145 | 0.001946 | 0.002076 | 0.002040 |
| invoke.test | RUN | 0.776961 | 2.430134 | 3.340706 | 0.001682 | 0.002088 | 0.002055 |
| invoke_function_object.test | RUN | 0.384158 | 0.891958 | 1.330667 | 0.002156 | 0.002185 | 0.002086 |
| invoke_procedure.test | RUN | 0.615986 | 1.850856 | 2.490583 | 0.001878 | 0.001993 | 0.001862 |
| swap.test | RUN | 0.478667 | 1.178090 | 1.664003 | 0.001770 | 0.001847 | 0.001849 |
| is_sequence.test | COMPILE | 0.076183 | 0.165829 | 0.200457 | — | — | — |
| is_view.test | COMPILE | 0.075675 | 0.163030 | 0.204272 | — | — | — |
| pair_deque.test | COMPILE | 0.172988 | 0.381986 | 0.503956 | — | — | — |
| pair_list.test | COMPILE | 0.167379 | 0.361595 | 0.453143 | — | — | — |
| pair_map.test | COMPILE | 0.174029 | 0.372412 | 0.516410 | — | — | — |
| pair_set.test | COMPILE | 0.174337 | 0.361777 | 0.477781 | — | — | — |
| pair_vector.test | COMPILE | 0.176936 | 0.361499 | 0.487912 | — | — | — |
| pair_nest.test | COMPILE | 0.072082 | 0.149306 | 0.206992 | — | — | — |
| index_sequence.test | COMPILE | 0.056574 | 0.108812 | 0.141584 | — | — | — |
| and.test | COMPILE | 0.039972 | 0.075396 | 0.094749 | — | — | — |
| tag_of.test | COMPILE | 0.075846 | 0.157217 | 0.189512 | — | — | — |
| unused.test | COMPILE | 0.045041 | 0.103516 | 0.112502 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.079119 | 0.113780 | 0.151651 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.058371 | 0.136340 | 0.178310 | — | — | — |
| quick.test | RUN | 0.210390 | 0.476309 | 0.622401 | 0.000621 | 0.001633 | 0.001541 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.999×, 0.990× | 0.974× |
| clang | 0.997× | 0.996×, 0.998× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001254s | 0.001225s | 0.001218s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001273s | 0.001207s | 0.001232s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001282s | 0.001250s | 0.001244s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001248s | 0.001262s | 0.001233s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001255s | 0.001315s | 0.001267s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001245s | 0.001278s | 0.001261s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001276s | 0.001206s | 0.001258s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001302s | 0.001234s | 0.001306s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001243s | 0.001261s | 0.001275s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001273s | 0.001249s | 0.001249s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001243s | 0.001253s | 0.001295s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001298s | 0.001285s | 0.001236s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001289s | 0.001259s | 0.001231s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001277s | 0.001254s | 0.001216s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001293s | 0.001264s | 0.001260s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001254s | 0.001261s | 0.001191s | byte equality observed |
| adapt_struct.test | 10 | 0.001290s | 0.001276s | 0.001319s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001280s | 0.001207s | 0.001233s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001276s | 0.001265s | 0.001243s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001230s | 0.001227s | 0.001294s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001279s | 0.001256s | 0.001198s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001291s | 0.001270s | 0.001237s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001248s | 0.001268s | 0.001301s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001271s | 0.001255s | 0.001252s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001248s | 0.001199s | 0.001282s | byte equality observed |
| all.test | 10 | 0.001272s | 0.001260s | 0.001247s | byte equality observed |
| any.test | 10 | 0.001227s | 0.001257s | 0.001240s | byte equality observed |
| array.test | 10 | 0.001243s | 0.001172s | 0.001257s | byte equality observed |
| as_deque.test | 10 | 0.001222s | 0.001231s | 0.001200s | byte equality observed |
| as_list.test | 10 | 0.001240s | 0.001251s | 0.001264s | byte equality observed |
| as_map.test | 10 | 0.001283s | 0.001267s | 0.001276s | byte equality observed |
| as_map_assoc.test | 10 | 0.001293s | 0.001266s | 0.001219s | byte equality observed |
| as_set.test | 10 | 0.001287s | 0.001266s | 0.001252s | byte equality observed |
| as_vector.test | 10 | 0.001283s | 0.001230s | 0.001266s | byte equality observed |
| back_extended_deque.test | 10 | 0.001262s | 0.001241s | 0.001182s | byte equality observed |
| boost_array.test | 10 | 0.001247s | 0.001202s | 0.001230s | byte equality observed |
| boost_tuple.test | 10 | 0.001245s | 0.001258s | 0.001220s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001211s | 0.001256s | 0.001196s | byte equality observed |
| clear.test | 10 | 0.001241s | 0.001282s | 0.001200s | byte equality observed |
| cons.test | 10 | 0.001291s | 0.001274s | 0.001214s | byte equality observed |
| convert_boost_tuple.test | 9 | 0.001248s | 0.001264s | 0.001198s | byte equality observed |
| convert_deque.test | 10 | 0.001230s | 0.001263s | 0.001202s | byte equality observed |
| convert_list.test | 10 | 0.001280s | 0.001252s | 0.001199s | byte equality observed |
| convert_std_pair.test | 10 | 0.001223s | 0.001235s | 0.001231s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001262s | 0.001221s | 0.001198s | byte equality observed |
| convert_vector.test | 10 | 0.001246s | 0.001249s | 0.001234s | byte equality observed |
| copy.test | 10 | 0.001226s | 0.001195s | 0.001199s | byte equality observed |
| count.test | 10 | 0.001263s | 0.001207s | 0.001188s | byte equality observed |
| count_if.test | 10 | 0.001241s | 0.001193s | 0.001226s | byte equality observed |
| deduce_sequence.test | 10 | 0.001204s | 0.001197s | 0.001268s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001260s | 0.001269s | 0.001308s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001298s | 0.001231s | 0.001303s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001220s | 0.001232s | 0.001228s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001248s | 0.001250s | 0.001194s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001256s | 0.001274s | 0.001200s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001211s | 0.001210s | 0.001243s | byte equality observed |
| define_struct.test | 10 | 0.001236s | 0.001253s | 0.001278s | byte equality observed |
| define_struct_empty.test | 10 | 0.001209s | 0.001260s | 0.001264s | byte equality observed |
| define_struct_inline.test | 10 | 0.001301s | 0.001275s | 0.001309s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001251s | 0.001237s | 0.001267s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001232s | 0.001274s | 0.001209s | byte equality observed |
| define_struct_move.test | 10 | 0.001199s | 0.001243s | 0.001202s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001238s | 0.001306s | 0.001244s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001265s | 0.001254s | 0.001280s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001311s | 0.001298s | 0.001279s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001266s | 0.001264s | 0.001274s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001234s | 0.001242s | 0.001179s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001231s | 0.001250s | 0.001183s | byte equality observed |
| deque_comparison.test | 10 | 0.001262s | 0.001255s | 0.001192s | byte equality observed |
| deque_construction.test | 9 | 0.001257s | 0.001253s | 0.001241s | byte equality observed |
| deque_copy.test | 10 | 0.001214s | 0.001230s | 0.001196s | byte equality observed |
| deque_hash.test | 10 | 0.001204s | 0.001291s | 0.001205s | byte equality observed |
| deque_iterator.test | 10 | 0.001244s | 0.001240s | 0.001218s | byte equality observed |
| deque_make.test | 10 | 0.001229s | 0.001233s | 0.001268s | byte equality observed |
| deque_misc.test | 10 | 0.001285s | 0.001298s | 0.001197s | byte equality observed |
| deque_move.test | 10 | 0.001259s | 0.001280s | 0.001240s | byte equality observed |
| deque_mutate.test | 10 | 0.001320s | 0.001191s | 0.001264s | byte equality observed |
| deque_nest.test | 10 | 0.001229s | 0.001187s | 0.001185s | byte equality observed |
| deque_tie.test | 10 | 0.001233s | 0.001261s | 0.001222s | byte equality observed |
| deque_value_at.test | 10 | 0.001259s | 0.001208s | 0.001284s | byte equality observed |
| erase.test | 9 | 0.001284s | 0.001262s | 0.001267s | byte equality observed |
| erase_key.test | 10 | 0.001300s | 0.001294s | 0.001312s | byte equality observed |
| filter.test | 10 | 0.001261s | 0.001276s | 0.001252s | byte equality observed |
| filter_if.test | 10 | 0.001244s | 0.001286s | 0.001268s | byte equality observed |
| filter_view.test | 10 | 0.001253s | 0.001311s | 0.001235s | byte equality observed |
| find.test | 10 | 0.001264s | 0.001273s | 0.001238s | byte equality observed |
| find_if.test | 10 | 0.001279s | 0.001278s | 0.001220s | byte equality observed |
| flatten.test | 10 | 0.001249s | 0.001219s | 0.001264s | byte equality observed |
| flatten_view.test | 10 | 0.001252s | 0.001251s | 0.001201s | byte equality observed |
| fold.test | 10 | 0.001286s | 0.001280s | 0.001323s | byte equality observed |
| for_each.test | 10 | 0.001309s | 0.001242s | 0.001237s | byte equality observed |
| front_extended_deque.test | 10 | 0.001213s | 0.001232s | 0.001243s | byte equality observed |
| fused.test | 10 | 0.001226s | 0.001221s | 0.001237s | byte equality observed |
| fused_function_object.test | 10 | 0.001232s | 0.001179s | 0.001198s | byte equality observed |
| fused_procedure.test | 10 | 0.001254s | 0.001228s | 0.001247s | byte equality observed |
| github-176.test | 10 | 0.001233s | 0.001251s | 0.001275s | byte equality observed |
| hash.test | 10 | 0.001203s | 0.001187s | 0.001245s | byte equality observed |
| identity_view.test | 10 | 0.001285s | 0.001266s | 0.001285s | byte equality observed |
| insert.test | 10 | 0.001302s | 0.001278s | 0.001324s | byte equality observed |
| insert_range.test | 10 | 0.001302s | 0.001268s | 0.001243s | byte equality observed |
| invoke.test | 10 | 0.001244s | 0.001216s | 0.001233s | byte equality observed |
| invoke_function_object.test | 10 | 0.001205s | 0.001225s | 0.001249s | byte equality observed |
| invoke_procedure.test | 10 | 0.001208s | 0.001177s | 0.001232s | byte equality observed |
| io.test | 10 | 0.001401s | 0.001391s | 0.001380s | byte equality observed |
| iter_fold.test | 10 | 0.001240s | 0.001273s | 0.001245s | byte equality observed |
| iterator_range.test | 10 | 0.001298s | 0.001238s | 0.001252s | byte equality observed |
| join.test | 10 | 0.001213s | 0.001212s | 0.001196s | byte equality observed |
| joint_view.test | 10 | 0.001302s | 0.001275s | 0.001270s | byte equality observed |
| list_comparison.test | 10 | 0.001213s | 0.001184s | 0.001271s | byte equality observed |
| list_construction.test | 10 | 0.001221s | 0.001209s | 0.001203s | byte equality observed |
| list_copy.test | 8 | 0.001237s | 0.001192s | 0.001256s | byte equality observed |
| list_hash.test | 10 | 0.001239s | 0.001244s | 0.001213s | byte equality observed |
| list_iterator.test | 10 | 0.001250s | 0.001249s | 0.001233s | byte equality observed |
| list_make.test | 10 | 0.001222s | 0.001223s | 0.001253s | byte equality observed |
| list_misc.test | 10 | 0.001209s | 0.001289s | 0.001232s | byte equality observed |
| list_mutate.test | 8 | 0.001244s | 0.001199s | 0.001263s | byte equality observed |
| list_nest.test | 9 | 0.001201s | 0.001215s | 0.001257s | byte equality observed |
| list_tie.test | 10 | 0.001177s | 0.001180s | 0.001239s | byte equality observed |
| list_value_at.test | 10 | 0.001213s | 0.001213s | 0.001226s | byte equality observed |
| make_fused.test | 10 | 0.001202s | 0.001184s | 0.001204s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001211s | 0.001162s | 0.001253s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001260s | 0.001204s | 0.001177s | byte equality observed |
| make_list.test | 10 | 0.001252s | 0.001202s | 0.001187s | byte equality observed |
| make_unfused.test | 10 | 0.001266s | 0.001265s | 0.001237s | byte equality observed |
| make_vector.test | 10 | 0.001282s | 0.001224s | 0.001225s | byte equality observed |
| map.test | 10 | 0.001231s | 0.001225s | 0.001255s | byte equality observed |
| map_comparison.test | 10 | 0.001240s | 0.001196s | 0.001254s | byte equality observed |
| map_construction.test | 10 | 0.001274s | 0.001221s | 0.001218s | byte equality observed |
| map_copy.test | 10 | 0.001223s | 0.001216s | 0.001234s | byte equality observed |
| map_misc.test | 10 | 0.001251s | 0.001230s | 0.001256s | byte equality observed |
| map_move.test | 10 | 0.001248s | 0.001231s | 0.001240s | byte equality observed |
| map_mutate.test | 10 | 0.001246s | 0.001232s | 0.001229s | byte equality observed |
| map_tie.test | 10 | 0.001205s | 0.001251s | 0.001219s | byte equality observed |
| move.test | 10 | 0.001255s | 0.001192s | 0.001267s | byte equality observed |
| nil.test | 10 | 0.001216s | 0.001230s | 0.001244s | byte equality observed |
| none.test | 10 | 0.001201s | 0.001235s | 0.001210s | byte equality observed |
| nview.test | 9 | 0.001252s | 0.001259s | 0.001185s | byte equality observed |
| pop_back.test | 10 | 0.001297s | 0.001322s | 0.001321s | byte equality observed |
| pop_front.test | 10 | 0.001299s | 0.001255s | 0.001258s | byte equality observed |
| push_back.test | 10 | 0.001312s | 0.001284s | 0.001303s | byte equality observed |
| push_front.test | 10 | 0.001305s | 0.001225s | 0.001319s | byte equality observed |
| quick.test | 10 | 0.000594s | 0.001164s | 0.001219s | byte equality observed |
| ref_vector.test | 10 | 0.001237s | 0.001240s | 0.001211s | byte equality observed |
| remove.test | 8 | 0.001263s | 0.001316s | 0.001301s | byte equality observed |
| remove_if.test | 10 | 0.001272s | 0.001258s | 0.001267s | byte equality observed |
| repetitive_view.test | 10 | 0.001255s | 0.001225s | 0.001260s | byte equality observed |
| replace.test | 9 | 0.001301s | 0.001241s | 0.001210s | byte equality observed |
| replace_if.test | 10 | 0.001241s | 0.001261s | 0.001247s | byte equality observed |
| reverse.test | 10 | 0.001292s | 0.001339s | 0.001286s | byte equality observed |
| reverse_fold.test | 10 | 0.001282s | 0.001249s | 0.001277s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001302s | 0.001290s | 0.001268s | byte equality observed |
| reverse_view.test | 10 | 0.001289s | 0.001274s | 0.001221s | byte equality observed |
| segmented_find.test | 10 | 0.001216s | 0.001228s | 0.001269s | byte equality observed |
| segmented_find_if.test | 10 | 0.001235s | 0.001190s | 0.001196s | byte equality observed |
| segmented_fold.test | 10 | 0.001262s | 0.001284s | 0.001212s | byte equality observed |
| segmented_for_each.test | 10 | 0.001261s | 0.001260s | 0.001255s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001289s | 0.001285s | 0.001288s | byte equality observed |
| set.test | 9 | 0.001277s | 0.001267s | 0.001229s | byte equality observed |
| single_view.test | 10 | 0.001257s | 0.001278s | 0.001256s | byte equality observed |
| std_array.test | 10 | 0.001235s | 0.001193s | 0.001293s | byte equality observed |
| std_pair.test | 10 | 0.001273s | 0.001238s | 0.001252s | byte equality observed |
| std_tuple.test | 10 | 0.001237s | 0.001314s | 0.001279s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001201s | 0.001243s | 0.001208s | byte equality observed |
| swap.test | 10 | 0.001210s | 0.001250s | 0.001215s | byte equality observed |
| transform.test | 10 | 0.001230s | 0.001231s | 0.001240s | byte equality observed |
| transform_view.test | 10 | 0.001268s | 0.001301s | 0.001237s | byte equality observed |
| tuple_comparison.test | 10 | 0.001216s | 0.001293s | 0.001239s | byte equality observed |
| tuple_construction.test | 10 | 0.001254s | 0.001263s | 0.001201s | byte equality observed |
| tuple_conversion.test | 10 | 0.001230s | 0.001202s | 0.001228s | byte equality observed |
| tuple_copy.test | 10 | 0.001249s | 0.001239s | 0.001204s | byte equality observed |
| tuple_element.test | 10 | 0.001226s | 0.001253s | 0.001208s | byte equality observed |
| tuple_hash.test | 10 | 0.001270s | 0.001240s | 0.001240s | byte equality observed |
| tuple_make.test | 10 | 0.001260s | 0.001243s | 0.001234s | byte equality observed |
| tuple_misc.test | 10 | 0.001272s | 0.001280s | 0.001249s | byte equality observed |
| tuple_mutate.test | 10 | 0.001276s | 0.001215s | 0.001223s | byte equality observed |
| tuple_nest.test | 10 | 0.001258s | 0.001219s | 0.001267s | byte equality observed |
| tuple_tie.test | 10 | 0.001213s | 0.001215s | 0.001214s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001240s | 0.001281s | 0.001209s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001281s | 0.001211s | 0.001232s | byte equality observed |
| unfused.test | 10 | 0.001240s | 0.001230s | 0.001253s | byte equality observed |
| unfused_typed.test | 10 | 0.001231s | 0.001233s | 0.001225s | byte equality observed |
| vector_comparison.test | 10 | 0.001263s | 0.001258s | 0.001228s | byte equality observed |
| vector_construction.test | 10 | 0.001263s | 0.001287s | 0.001237s | byte equality observed |
| vector_conversion.test | 10 | 0.001245s | 0.001251s | 0.001247s | byte equality observed |
| vector_copy.test | 10 | 0.001233s | 0.001243s | 0.001225s | byte equality observed |
| vector_hash.test | 10 | 0.001281s | 0.001245s | 0.001217s | byte equality observed |
| vector_iterator.test | 10 | 0.001247s | 0.001273s | 0.001247s | byte equality observed |
| vector_make.test | 10 | 0.001270s | 0.001228s | 0.001229s | byte equality observed |
| vector_misc.test | 10 | 0.001259s | 0.001287s | 0.001178s | byte equality observed |
| vector_move.test | 10 | 0.001239s | 0.001247s | 0.001235s | byte equality observed |
| vector_mutate.test | 10 | 0.001200s | 0.001230s | 0.001212s | byte equality observed |
| vector_n.test | 10 | 0.001238s | 0.001265s | 0.001260s | byte equality observed |
| vector_nest.test | 10 | 0.001254s | 0.001227s | 0.001220s | byte equality observed |
| vector_tie.test | 7 | 0.001201s | 0.001236s | 0.001234s | byte equality observed |
| vector_traits__maybe_variadic.test | 9 | 0.001229s | 0.001255s | 0.001218s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001207s | 0.001227s | 0.001216s | byte equality observed |
| vector_value_at.test | 10 | 0.001249s | 0.001258s | 0.001206s | byte equality observed |
| zip.test | 10 | 0.001234s | 0.001272s | 0.001276s | byte equality observed |
| zip2.test | 10 | 0.001230s | 0.001225s | 0.001247s | byte equality observed |
| zip_ignore.test | 10 | 0.001278s | 0.001220s | 0.001223s | byte equality observed |
| zip_view.test | 10 | 0.001226s | 0.001219s | 0.001215s | byte equality observed |
| zip_view2.test | 10 | 0.001205s | 0.001163s | 0.001220s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001179s | 0.001178s | 0.001174s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
