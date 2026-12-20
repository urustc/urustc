# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.477719 | 1.034312 | 1.614045 | 0.001934 | 0.001722 | 0.001781 |
| any.test | RUN | 0.474049 | 0.972655 | 1.538710 | 0.001792 | 0.002108 | 0.001825 |
| clear.test | RUN | 0.341836 | 0.875391 | 1.148050 | 0.001768 | 0.001844 | 0.002148 |
| copy.test | RUN | 0.288395 | 0.660193 | 0.953093 | 0.001806 | 0.002097 | 0.001818 |
| count.test | RUN | 0.330170 | 0.723267 | 1.089492 | 0.002270 | 0.002000 | 0.001976 |
| count_if.test | RUN | 0.309766 | 0.673033 | 1.001789 | 0.001925 | 0.002044 | 0.001661 |
| erase.test | RUN | 0.428725 | 1.187512 | 1.617903 | 0.001789 | 0.002184 | 0.001904 |
| erase_key.test | RUN | 0.420924 | 1.198216 | 1.532605 | 0.001923 | 0.001726 | 0.002136 |
| filter.test | RUN | 0.381128 | 1.030509 | 1.378367 | 0.002086 | 0.002226 | 0.002118 |
| filter_if.test | RUN | 0.425441 | 1.189864 | 1.671151 | 0.001807 | 0.001932 | 0.002043 |
| find.test | RUN | 0.374334 | 0.823088 | 1.233222 | 0.001738 | 0.001762 | 0.001877 |
| find_if.test | RUN | 0.353891 | 0.758630 | 1.161376 | 0.001870 | 0.002074 | 0.002012 |
| fold.test | RUN | 0.397008 | 0.962544 | 1.422535 | 0.002120 | 0.002104 | 0.002030 |
| for_each.test | RUN | 0.348597 | 0.895622 | 1.214136 | 0.001851 | 0.002194 | 0.001936 |
| insert.test | RUN | 0.493399 | 1.466242 | 1.942725 | 0.001919 | 0.001767 | 0.001842 |
| insert_range.test | RUN | 0.494592 | 1.491392 | 1.975107 | 0.001870 | 0.001963 | 0.002072 |
| iter_fold.test | RUN | 0.611729 | 1.464066 | 2.354277 | 0.001828 | 0.002117 | 0.001839 |
| move.test | RUN | 0.300774 | 0.693906 | 1.066773 | 0.001962 | 0.001885 | 0.001580 |
| none.test | RUN | 0.510070 | 0.995714 | 1.637762 | 0.001685 | 0.001979 | 0.001887 |
| pop_back.test | RUN | 0.458551 | 1.304416 | 1.794604 | 0.001848 | 0.002130 | 0.002140 |
| pop_front.test | RUN | 0.410838 | 1.060679 | 1.450279 | 0.002104 | 0.001954 | 0.001830 |
| push_back.test | RUN | 0.498131 | 1.526434 | 1.926498 | 0.001883 | 0.002150 | 0.002246 |
| push_front.test | RUN | 0.426890 | 1.231763 | 1.634375 | 0.001864 | 0.002096 | 0.002129 |
| remove.test | RUN | 0.503324 | 1.444376 | 1.975228 | 0.001890 | 0.001944 | 0.002207 |
| remove_if.test | RUN | 0.439249 | 1.212912 | 1.643386 | 0.001859 | 0.001854 | 0.002143 |
| replace.test | RUN | 0.423346 | 1.174518 | 1.535799 | 0.002090 | 0.001559 | 0.001931 |
| replace_if.test | RUN | 0.409161 | 1.150119 | 1.490749 | 0.001871 | 0.001984 | 0.002208 |
| reverse_fold.test | RUN | 0.638467 | 1.617168 | 2.623294 | 0.002035 | 0.001798 | 0.001903 |
| reverse_iter_fold.test | RUN | 0.674300 | 1.686333 | 2.729726 | 0.002079 | 0.001868 | 0.001895 |
| reverse.test | RUN | 0.416991 | 1.179080 | 1.576297 | 0.002138 | 0.002107 | 0.002092 |
| segmented_for_each.test | RUN | 0.703575 | 2.234481 | 3.127037 | 0.001955 | 0.001832 | 0.002195 |
| segmented_find.test | RUN | 0.449027 | 1.181503 | 1.755820 | 0.001930 | 0.001972 | 0.001561 |
| segmented_find_if.test | RUN | 0.443845 | 1.207164 | 1.790397 | 0.001960 | 0.001497 | 0.002161 |
| segmented_fold.test | RUN | 0.574161 | 1.546570 | 2.242240 | 0.001781 | 0.002157 | 0.002058 |
| transform.test | RUN | 0.457854 | 1.238152 | 1.626402 | 0.001744 | 0.002036 | 0.001994 |
| join.test | RUN | 0.327928 | 0.783773 | 1.164915 | 0.001949 | 0.002010 | 0.002134 |
| zip.test | RUN | 0.582579 | 1.437626 | 2.149926 | 0.002034 | 0.002150 | 0.001894 |
| zip2.test | RUN | 0.557855 | 1.441111 | 2.098347 | 0.001577 | 0.001845 | 0.002040 |
| zip_ignore.test | RUN | 0.416171 | 0.929622 | 1.432076 | 0.001822 | 0.002218 | 0.001860 |
| flatten.test | RUN | 0.384452 | 1.082053 | 1.457109 | 0.001806 | 0.002109 | 0.002139 |
| ticket-5490.test | COMPILE | 0.207771 | 0.461054 | 0.625567 | — | — | — |
| as_deque.test | RUN | 0.392775 | 1.008150 | 1.506883 | 0.001826 | 0.002083 | 0.001996 |
| as_list.test | RUN | 0.438065 | 1.217056 | 1.645118 | 0.001618 | 0.002098 | 0.001868 |
| as_map.test | RUN | 0.427517 | 1.218416 | 1.647201 | 0.001886 | 0.001918 | 0.001799 |
| as_map_assoc.test | RUN | 0.434992 | 1.143655 | 1.539417 | 0.001974 | 0.002185 | 0.002200 |
| as_set.test | RUN | 0.489721 | 1.374219 | 1.872905 | 0.002040 | 0.002140 | 0.002070 |
| as_vector.test | RUN | 0.443908 | 1.239733 | 1.712183 | 0.001686 | 0.001764 | 0.001834 |
| boost_tuple.test | RUN | 0.438176 | 1.232567 | 1.679700 | 0.001585 | 0.001952 | 0.002050 |
| boost_tuple_iterator.test | RUN | 0.310953 | 0.760012 | 1.062151 | 0.001651 | 0.001877 | 0.001968 |
| cons.test | RUN | 0.560440 | 1.389278 | 1.970485 | 0.002062 | 0.001724 | 0.002158 |
| convert_boost_tuple.test | RUN | 0.352045 | 1.066878 | 1.274285 | 0.001778 | 0.001796 | 0.001835 |
| convert_deque.test | RUN | 0.356156 | 1.068180 | 1.290696 | 0.001656 | 0.001750 | 0.001695 |
| convert_list.test | RUN | 0.351011 | 1.086834 | 1.330432 | 0.001742 | 0.001872 | 0.001960 |
| convert_std_pair.test | RUN | 0.368200 | 1.066791 | 1.286434 | 0.001889 | 0.001918 | 0.001659 |
| convert_std_tuple.test | RUN | 0.356179 | 1.039606 | 1.310061 | 0.001690 | 0.001750 | 0.001753 |
| convert_vector.test | RUN | 0.356225 | 1.043080 | 1.314106 | 0.001948 | 0.001853 | 0.001887 |
| filter_view.test | RUN | 0.437109 | 1.109648 | 1.552849 | 0.001977 | 0.001929 | 0.002188 |
| hash.test | RUN | 0.432739 | 1.013684 | 1.543031 | 0.001623 | 0.002037 | 0.001664 |
| io.test | RUN | 0.453495 | 1.398067 | 1.731505 | 0.001884 | 0.002156 | 0.002420 |
| iterator_range.test | RUN | 0.407914 | 1.076699 | 1.460939 | 0.001910 | 0.002029 | 0.001894 |
| joint_view.test | RUN | 0.531763 | 1.818213 | 2.186944 | 0.002214 | 0.002086 | 0.001815 |
| list_comparison.test | RUN | 0.309900 | 0.775537 | 1.054088 | 0.001674 | 0.001780 | 0.001785 |
| list_construction.test | RUN | 0.304793 | 0.702347 | 1.076381 | 0.001827 | 0.001966 | 0.001751 |
| list_copy.test | RUN | 0.459374 | 1.297616 | 1.803173 | 0.001884 | 0.002092 | 0.002078 |
| list_iterator.test | RUN | 0.303990 | 0.718517 | 1.034983 | 0.002018 | 0.002026 | 0.001926 |
| list_hash.test | RUN | 0.416447 | 1.353078 | 1.512397 | 0.001967 | 0.002118 | 0.001864 |
| list_make.test | RUN | 0.321458 | 0.804681 | 1.154678 | 0.001847 | 0.001807 | 0.002018 |
| list_misc.test | RUN | 0.423929 | 0.956542 | 1.340176 | 0.001796 | 0.002122 | 0.001558 |
| list_mutate.test | RUN | 0.299390 | 0.641133 | 0.948620 | 0.001978 | 0.001882 | 0.001694 |
| list_nest.test | RUN | 0.566504 | 1.725626 | 2.487130 | 0.001713 | 0.001658 | 0.002010 |
| list_tie.test | RUN | 0.317470 | 0.699525 | 1.092767 | 0.001998 | 0.002159 | 0.002110 |
| list_value_at.test | RUN | 0.292908 | 0.700001 | 0.981556 | 0.001724 | 0.002136 | 0.001685 |
| deque_comparison.test | RUN | 0.312708 | 0.758864 | 1.066315 | 0.001791 | 0.001878 | 0.001964 |
| deque_construction.test | RUN | 0.294265 | 0.720270 | 1.078015 | 0.001992 | 0.001852 | 0.001818 |
| deque_copy.test | RUN | 0.435824 | 1.210313 | 1.647923 | 0.001816 | 0.001866 | 0.002024 |
| deque_iterator.test | RUN | 0.299931 | 0.806001 | 1.058480 | 0.001833 | 0.001776 | 0.002014 |
| deque_hash.test | RUN | 0.428518 | 1.291005 | 1.507168 | 0.001713 | 0.002112 | 0.001784 |
| deque_is_constructible.test | COMPILE | 0.171309 | 0.350951 | 0.483350 | — | — | — |
| deque_make.test | RUN | 0.314593 | 0.738631 | 1.096450 | 0.001818 | 0.002026 | 0.001896 |
| deque_misc.test | RUN | 0.404630 | 0.963388 | 1.304287 | 0.001741 | 0.002093 | 0.001728 |
| deque_move.test | RUN | 0.317303 | 0.762149 | 1.068293 | 0.001822 | 0.001826 | 0.001955 |
| deque_mutate.test | RUN | 0.293557 | 0.658678 | 0.904734 | 0.001691 | 0.001923 | 0.001938 |
| deque_nest.test | RUN | 0.839877 | 2.761157 | 3.898693 | 0.002062 | 0.002090 | 0.001823 |
| deque_tie.test | RUN | 0.313224 | 0.654489 | 0.975936 | 0.001892 | 0.002021 | 0.001772 |
| deque_value_at.test | RUN | 0.287082 | 0.697015 | 0.961380 | 0.001945 | 0.002098 | 0.002017 |
| front_extended_deque.test | RUN | 0.413991 | 0.953748 | 1.491859 | 0.001939 | 0.002104 | 0.002017 |
| back_extended_deque.test | RUN | 0.413502 | 0.994209 | 1.431382 | 0.001982 | 0.001896 | 0.001970 |
| make_list.test | RUN | 0.322302 | 0.796796 | 1.146393 | 0.001844 | 0.001991 | 0.001752 |
| make_vector.test | RUN | 0.323454 | 0.788096 | 1.164135 | 0.001832 | 0.001904 | 0.001916 |
| map.test | RUN | 0.424250 | 1.214779 | 1.525669 | 0.002192 | 0.001750 | 0.001894 |
| map_comparison.test | RUN | 0.316882 | 0.788360 | 1.108063 | 0.002101 | 0.002059 | 0.001874 |
| map_construction.test | RUN | 0.318149 | 0.741885 | 1.117536 | 0.001875 | 0.002056 | 0.001851 |
| map_copy.test | RUN | 0.384245 | 0.930138 | 1.339845 | 0.001851 | 0.002174 | 0.001962 |
| map_misc.test | RUN | 0.399936 | 0.956849 | 1.336482 | 0.002049 | 0.001882 | 0.001704 |
| map_move.test | RUN | 0.319904 | 0.780994 | 1.108524 | 0.001727 | 0.001753 | 0.001698 |
| map_mutate.test | RUN | 0.302436 | 0.631255 | 0.943495 | 0.001732 | 0.001805 | 0.001974 |
| map_tie.test | RUN | 0.288805 | 0.651144 | 0.967727 | 0.001938 | 0.001970 | 0.002123 |
| nil.test | RUN | 0.204736 | 0.449950 | 0.686194 | 0.001966 | 0.002086 | 0.002151 |
| nview.test | RUN | 0.392446 | 0.942963 | 1.369973 | 0.001914 | 0.002156 | 0.002012 |
| reverse_view.test | RUN | 0.521518 | 1.536815 | 1.989689 | 0.002072 | 0.001944 | 0.001704 |
| segmented_iterator_range.test | RUN | 0.616502 | 1.837552 | 2.467893 | 0.001969 | 0.002048 | 0.002044 |
| set.test | RUN | 0.399375 | 1.060815 | 1.401265 | 0.001856 | 0.001990 | 0.002106 |
| single_view.test | RUN | 0.351508 | 0.979167 | 1.288624 | 0.002003 | 0.002024 | 0.002078 |
| std_pair.test | RUN | 0.449296 | 1.180629 | 1.623090 | 0.002028 | 0.001876 | 0.002142 |
| boost_array.test | RUN | 0.391818 | 0.864924 | 1.242245 | 0.001767 | 0.002057 | 0.002021 |
| array.test | RUN | 0.385757 | 0.826578 | 1.240175 | 0.001695 | 0.001902 | 0.001510 |
| std_array.test | RUN | 0.380010 | 0.843519 | 1.164529 | 0.002115 | 0.002006 | 0.002010 |
| tuple_comparison.test | RUN | 0.341359 | 0.788257 | 1.130482 | 0.001945 | 0.002102 | 0.001998 |
| tuple_construction.test | RUN | 0.349738 | 0.813693 | 1.183251 | 0.002114 | 0.002126 | 0.002068 |
| tuple_conversion.test | RUN | 0.733887 | 2.373675 | 3.578997 | 0.002014 | 0.002045 | 0.001740 |
| tuple_copy.test | RUN | 0.491149 | 1.394882 | 1.953298 | 0.002106 | 0.002004 | 0.001566 |
| tuple_element.test | RUN | 0.337924 | 0.741006 | 1.084067 | 0.001732 | 0.002140 | 0.001896 |
| tuple_make.test | RUN | 0.346516 | 0.824609 | 1.207819 | 0.001823 | 0.001898 | 0.002034 |
| tuple_misc.test | RUN | 0.442367 | 1.012815 | 1.419458 | 0.001899 | 0.002118 | 0.001677 |
| tuple_mutate.test | RUN | 0.314536 | 0.706340 | 1.004201 | 0.002002 | 0.001956 | 0.002066 |
| tuple_nest.test | RUN | 1.169250 | 4.750393 | 6.846609 | 0.001930 | 0.002018 | 0.002143 |
| tuple_hash.test | RUN | 0.449758 | 1.367431 | 1.648775 | 0.001990 | 0.002034 | 0.002100 |
| tuple_tie.test | RUN | 0.340361 | 0.760338 | 1.093737 | 0.002066 | 0.001817 | 0.001852 |
| tuple_traits__maybe_variadic.test | RUN | 0.345389 | 0.957068 | 1.161654 | 0.002012 | 0.001991 | 0.002042 |
| tuple_traits__no_variadic.test | RUN | 0.397123 | 0.950446 | 1.273935 | 0.001899 | 0.001536 | 0.002066 |
| transform_view.test | RUN | 0.514840 | 1.522427 | 1.971058 | 0.001898 | 0.001968 | 0.001864 |
| identity_view.test | RUN | 0.486910 | 1.442119 | 1.909021 | 0.001963 | 0.001944 | 0.002059 |
| vector_comparison.test | RUN | 0.328572 | 0.794418 | 1.065417 | 0.001692 | 0.001741 | 0.002176 |
| vector_construction.test | RUN | 0.325606 | 0.724021 | 1.041800 | 0.002054 | 0.002131 | 0.002128 |
| vector_conversion.test | RUN | 0.834845 | 3.143230 | 4.790942 | 0.002234 | 0.001909 | 0.002040 |
| vector_copy.test | RUN | 0.475628 | 1.360673 | 1.916634 | 0.001770 | 0.002117 | 0.001904 |
| vector_iterator.test | RUN | 0.303242 | 0.792339 | 1.087479 | 0.002018 | 0.001725 | 0.001914 |
| vector_make.test | RUN | 0.335430 | 0.779450 | 1.169065 | 0.001939 | 0.001934 | 0.001990 |
| vector_misc.test | RUN | 0.409960 | 0.953541 | 1.375260 | 0.001888 | 0.001962 | 0.001952 |
| vector_move.test | RUN | 0.327239 | 0.850438 | 1.043505 | 0.001545 | 0.001904 | 0.002070 |
| vector_mutate.test | RUN | 0.299816 | 0.658718 | 0.903688 | 0.001410 | 0.001914 | 0.002116 |
| vector_n.test | RUN | 0.352560 | 0.833393 | 1.279973 | 0.002318 | 0.002146 | 0.002221 |
| vector_nest.test | RUN | 1.231756 | 4.950851 | 6.714016 | 0.002022 | 0.001868 | 0.002066 |
| vector_hash.test | RUN | 0.428822 | 1.321771 | 1.578994 | 0.001859 | 0.002234 | 0.002084 |
| vector_tie.test | RUN | 0.311505 | 0.726479 | 1.001831 | 0.001815 | 0.001797 | 0.001988 |
| vector_traits__maybe_variadic.test | RUN | 0.352028 | 0.884502 | 1.084800 | 0.002094 | 0.002102 | 0.002031 |
| vector_traits__no_variadic.test | RUN | 0.354329 | 0.896895 | 1.171311 | 0.002047 | 0.001747 | 0.001905 |
| vector_value_at.test | RUN | 0.300353 | 0.655897 | 0.991871 | 0.001762 | 0.002142 | 0.001622 |
| zip_view.test | RUN | 0.622981 | 1.594264 | 2.509524 | 0.002104 | 0.001681 | 0.001629 |
| zip_view2.test | RUN | 0.492834 | 1.277813 | 1.850623 | 0.001766 | 0.001884 | 0.001740 |
| zip_view_ignore.test | RUN | 0.462168 | 1.231653 | 1.676123 | 0.001838 | 0.001815 | 0.001876 |
| repetitive_view.test | RUN | 0.801528 | 2.091635 | 3.209943 | 0.001854 | 0.001957 | 0.002016 |
| deduce_sequence.test | RUN | 0.371836 | 0.897956 | 1.289590 | 0.001754 | 0.001742 | 0.002064 |
| adapt_adt_named.test | RUN | 0.459420 | 1.217430 | 1.511910 | 0.001880 | 0.001944 | 0.002082 |
| adapt_adt_named_empty.test | RUN | 0.391202 | 0.981263 | 1.371035 | 0.001933 | 0.001944 | 0.002228 |
| adapt_adt.test | RUN | 0.485990 | 1.542490 | 1.855742 | 0.001841 | 0.002167 | 0.001682 |
| adapt_adt_empty.test | RUN | 0.376236 | 0.981968 | 1.342025 | 0.001984 | 0.001944 | 0.001727 |
| adapt_assoc_adt_named.test | RUN | 0.486519 | 1.285554 | 1.724393 | 0.001774 | 0.001902 | 0.001834 |
| adapt_assoc_adt_named_empty.test | RUN | 0.379501 | 1.007178 | 1.329181 | 0.001802 | 0.001997 | 0.001642 |
| adapt_assoc_adt.test | RUN | 0.492782 | 1.311640 | 1.799583 | 0.001713 | 0.001960 | 0.002106 |
| adapt_assoc_adt_empty.test | RUN | 0.383734 | 0.981352 | 1.341961 | 0.002056 | 0.002076 | 0.001976 |
| adapt_assoc_struct_named.test | RUN | 0.476647 | 1.246461 | 1.666745 | 0.001687 | 0.002026 | 0.002092 |
| adapt_assoc_struct_named_empty.test | RUN | 0.373977 | 0.990878 | 1.336037 | 0.001719 | 0.002172 | 0.002088 |
| adapt_assoc_struct.test | RUN | 0.433036 | 1.154989 | 1.566404 | 0.001792 | 0.001912 | 0.001958 |
| adapt_assoc_struct_empty.test | RUN | 0.373267 | 0.976820 | 1.336290 | 0.001755 | 0.001742 | 0.002052 |
| adapt_assoc_tpl_adt.test | RUN | 0.513558 | 1.390503 | 1.814026 | 0.001900 | 0.001758 | 0.002209 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.378185 | 0.996978 | 1.313233 | 0.002036 | 0.002116 | 0.002037 |
| adapt_assoc_tpl_struct.test | RUN | 0.422507 | 1.121906 | 1.559109 | 0.001684 | 0.002036 | 0.001332 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.376365 | 1.001732 | 1.356542 | 0.001867 | 0.001956 | 0.001928 |
| adapt_struct_named.test | RUN | 0.433915 | 1.203611 | 1.504005 | 0.001851 | 0.002042 | 0.002138 |
| adapt_struct_named_empty.test | RUN | 0.380708 | 0.979637 | 1.311917 | 0.001684 | 0.001963 | 0.001877 |
| adapt_struct.test | RUN | 0.460733 | 1.358896 | 1.728575 | 0.002042 | 0.002168 | 0.001875 |
| adapt_struct_empty.test | RUN | 0.369862 | 1.008688 | 1.313528 | 0.001873 | 0.002062 | 0.001998 |
| adapt_tpl_adt.test | RUN | 0.475833 | 1.562107 | 1.860967 | 0.001887 | 0.001814 | 0.001807 |
| adapt_tpl_adt_empty.test | RUN | 0.380458 | 0.966625 | 1.308173 | 0.001838 | 0.002390 | 0.002000 |
| adapt_tpl_struct.test | RUN | 0.400079 | 1.136919 | 1.454642 | 0.001976 | 0.001911 | 0.001988 |
| adapt_tpl_struct_empty.test | RUN | 0.382544 | 0.994864 | 1.341158 | 0.001954 | 0.001872 | 0.001935 |
| adt_attribute_proxy.test | RUN | 0.430251 | 0.968854 | 1.417901 | 0.001768 | 0.002148 | 0.001770 |
| define_struct.test | RUN | 0.521287 | 1.352592 | 1.839009 | 0.001973 | 0.002056 | 0.001960 |
| define_struct_empty.test | RUN | 0.444170 | 1.114462 | 1.502043 | 0.001701 | 0.001961 | 0.002025 |
| define_struct_move.test | RUN | 0.288815 | 0.640997 | 0.953303 | 0.001832 | 0.002096 | 0.002064 |
| define_struct_inline.test | RUN | 0.539162 | 1.627299 | 2.078538 | 0.001932 | 0.002178 | 0.002012 |
| define_struct_inline_empty.test | RUN | 0.454604 | 1.134150 | 1.490224 | 0.001843 | 0.002132 | 0.001849 |
| define_struct_inline_move.test | RUN | 0.299049 | 0.613282 | 0.945767 | 0.002020 | 0.001920 | 0.001699 |
| define_assoc_struct.test | RUN | 0.504455 | 1.278931 | 1.759228 | 0.001934 | 0.002152 | 0.001926 |
| define_assoc_struct_empty.test | RUN | 0.459863 | 1.078488 | 1.530332 | 0.002046 | 0.002197 | 0.002012 |
| define_assoc_struct_move.test | RUN | 0.294906 | 0.611657 | 0.915162 | 0.001768 | 0.002100 | 0.002096 |
| define_tpl_struct.test | RUN | 0.509254 | 1.312611 | 1.737440 | 0.002167 | 0.002040 | 0.001594 |
| define_tpl_struct_empty.test | RUN | 0.475732 | 1.113559 | 1.474492 | 0.001783 | 0.002220 | 0.001942 |
| define_tpl_struct_move.test | RUN | 0.296207 | 0.661306 | 0.954042 | 0.001835 | 0.001875 | 0.001659 |
| define_tpl_struct_inline.test | RUN | 0.512552 | 1.520533 | 1.919066 | 0.002012 | 0.002120 | 0.001975 |
| define_tpl_struct_inline_empty.test | RUN | 0.459212 | 1.099395 | 1.538913 | 0.002368 | 0.001837 | 0.002043 |
| define_tpl_struct_inline_move.test | RUN | 0.295945 | 0.627437 | 0.938242 | 0.001872 | 0.002263 | 0.002038 |
| define_assoc_tpl_struct.test | RUN | 0.511220 | 1.307884 | 1.775533 | 0.002008 | 0.002155 | 0.002160 |
| define_assoc_tpl_struct_empty.test | RUN | 0.455727 | 1.101486 | 1.509534 | 0.001867 | 0.001825 | 0.002006 |
| define_assoc_tpl_struct_move.test | RUN | 0.303120 | 0.647612 | 0.937791 | 0.001713 | 0.001924 | 0.002038 |
| std_tuple.test | RUN | 0.299221 | 0.735291 | 1.020054 | 0.001748 | 0.001816 | 0.001936 |
| std_tuple_iterator.test | RUN | 0.314492 | 0.751616 | 1.064552 | 0.001864 | 0.002022 | 0.001910 |
| ref_vector.test | RUN | 0.343021 | 0.799961 | 1.052892 | 0.001986 | 0.001965 | 0.002073 |
| flatten_view.test | RUN | 0.366528 | 0.953879 | 1.336413 | 0.002049 | 0.002056 | 0.002122 |
| github-159.test | COMPILE | 0.163291 | 0.344913 | 0.477865 | — | — | — |
| github-176.test | RUN | 0.344773 | 0.863597 | 1.134702 | 0.001962 | 0.002098 | 0.001859 |
| size.test | COMPILE | 0.292623 | 0.589515 | 0.855492 | — | — | — |
| fused.test | RUN | 0.403385 | 0.906185 | 1.360146 | 0.001663 | 0.002094 | 0.002026 |
| fused_function_object.test | RUN | 0.303006 | 0.676478 | 1.004458 | 0.001859 | 0.002036 | 0.001982 |
| fused_procedure.test | RUN | 0.389372 | 0.883715 | 1.270456 | 0.001830 | 0.001901 | 0.001992 |
| unfused.test | RUN | 0.311420 | 0.705143 | 1.030975 | 0.002032 | 0.001898 | 0.001974 |
| unfused_typed.test | RUN | 0.317699 | 0.761328 | 1.015227 | 0.001966 | 0.001893 | 0.001882 |
| make_fused.test | RUN | 0.401565 | 0.873867 | 1.322562 | 0.001852 | 0.001936 | 0.001656 |
| make_fused_function_object.test | RUN | 0.311763 | 0.698910 | 1.022703 | 0.001820 | 0.001942 | 0.001746 |
| make_fused_procedure.test | RUN | 0.395433 | 0.881914 | 1.260473 | 0.002018 | 0.002003 | 0.001988 |
| make_unfused.test | RUN | 0.311473 | 0.681749 | 1.049720 | 0.002362 | 0.002074 | 0.001718 |
| invoke.test | RUN | 0.789668 | 2.481005 | 3.436273 | 0.001754 | 0.001753 | 0.002076 |
| invoke_function_object.test | RUN | 0.371489 | 0.915244 | 1.254100 | 0.001928 | 0.001907 | 0.002077 |
| invoke_procedure.test | RUN | 0.634525 | 1.900947 | 2.549089 | 0.001822 | 0.002068 | 0.002082 |
| swap.test | RUN | 0.468261 | 1.098348 | 1.704641 | 0.001935 | 0.002142 | 0.001753 |
| is_sequence.test | COMPILE | 0.078467 | 0.168294 | 0.206534 | — | — | — |
| is_view.test | COMPILE | 0.085833 | 0.166736 | 0.207064 | — | — | — |
| pair_deque.test | COMPILE | 0.171948 | 0.363106 | 0.520686 | — | — | — |
| pair_list.test | COMPILE | 0.166833 | 0.356535 | 0.526100 | — | — | — |
| pair_map.test | COMPILE | 0.175799 | 0.384312 | 0.477840 | — | — | — |
| pair_set.test | COMPILE | 0.175758 | 0.376165 | 0.477127 | — | — | — |
| pair_vector.test | COMPILE | 0.175529 | 0.366660 | 0.486154 | — | — | — |
| pair_nest.test | COMPILE | 0.062790 | 0.150672 | 0.208522 | — | — | — |
| index_sequence.test | COMPILE | 0.061431 | 0.101323 | 0.134490 | — | — | — |
| and.test | COMPILE | 0.045229 | 0.083385 | 0.096651 | — | — | — |
| tag_of.test | COMPILE | 0.078555 | 0.157497 | 0.192308 | — | — | — |
| unused.test | COMPILE | 0.042552 | 0.102149 | 0.115597 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.079207 | 0.159229 | 0.202339 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.062948 | 0.124509 | 0.198712 | — | — | — |
| quick.test | RUN | 0.199276 | 0.466238 | 0.582615 | 0.000718 | 0.001696 | 0.001340 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.009×, 0.993× | 1.010× |
| clang | 1.003× | 0.996×, 1.010× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001269s | 0.001331s | 0.001267s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001241s | 0.001241s | 0.001299s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001256s | 0.001233s | 0.001316s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001248s | 0.001307s | 0.001267s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001252s | 0.001231s | 0.001244s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001239s | 0.001210s | 0.001265s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001260s | 0.001240s | 0.001284s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001250s | 0.001237s | 0.001278s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001217s | 0.001308s | 0.001251s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001235s | 0.001247s | 0.001300s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001242s | 0.001276s | 0.001264s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001262s | 0.001262s | 0.001261s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001255s | 0.001333s | 0.001234s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001283s | 0.001260s | 0.001205s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001241s | 0.001224s | 0.001267s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001214s | 0.001208s | 0.001249s | byte equality observed |
| adapt_struct.test | 10 | 0.001295s | 0.001264s | 0.001306s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001249s | 0.001321s | 0.001272s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001205s | 0.001288s | 0.001265s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001209s | 0.001311s | 0.001276s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001236s | 0.001284s | 0.001281s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001207s | 0.001263s | 0.001336s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001226s | 0.001274s | 0.001305s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001239s | 0.001254s | 0.001270s | byte equality observed |
| adt_attribute_proxy.test | 9 | 0.001216s | 0.001175s | 0.001210s | byte equality observed |
| all.test | 10 | 0.001263s | 0.001201s | 0.001209s | byte equality observed |
| any.test | 10 | 0.001229s | 0.001204s | 0.001275s | byte equality observed |
| array.test | 10 | 0.001257s | 0.001187s | 0.001277s | byte equality observed |
| as_deque.test | 10 | 0.001243s | 0.001226s | 0.001239s | byte equality observed |
| as_list.test | 10 | 0.001248s | 0.001204s | 0.001287s | byte equality observed |
| as_map.test | 10 | 0.001296s | 0.001260s | 0.001236s | byte equality observed |
| as_map_assoc.test | 10 | 0.001278s | 0.001290s | 0.001231s | byte equality observed |
| as_set.test | 10 | 0.001271s | 0.001250s | 0.001302s | byte equality observed |
| as_vector.test | 10 | 0.001280s | 0.001251s | 0.001248s | byte equality observed |
| back_extended_deque.test | 10 | 0.001233s | 0.001220s | 0.001231s | byte equality observed |
| boost_array.test | 10 | 0.001261s | 0.001221s | 0.001230s | byte equality observed |
| boost_tuple.test | 10 | 0.001259s | 0.001270s | 0.001239s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001207s | 0.001231s | 0.001271s | byte equality observed |
| clear.test | 10 | 0.001263s | 0.001262s | 0.001290s | byte equality observed |
| cons.test | 9 | 0.001240s | 0.001277s | 0.001302s | byte equality observed |
| convert_boost_tuple.test | 8 | 0.001209s | 0.001237s | 0.001276s | byte equality observed |
| convert_deque.test | 10 | 0.001222s | 0.001288s | 0.001214s | byte equality observed |
| convert_list.test | 10 | 0.001256s | 0.001279s | 0.001272s | byte equality observed |
| convert_std_pair.test | 10 | 0.001232s | 0.001291s | 0.001304s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001237s | 0.001244s | 0.001208s | byte equality observed |
| convert_vector.test | 10 | 0.001271s | 0.001304s | 0.001249s | byte equality observed |
| copy.test | 10 | 0.001223s | 0.001212s | 0.001240s | byte equality observed |
| count.test | 10 | 0.001204s | 0.001242s | 0.001202s | byte equality observed |
| count_if.test | 10 | 0.001250s | 0.001233s | 0.001206s | byte equality observed |
| deduce_sequence.test | 10 | 0.001223s | 0.001234s | 0.001279s | byte equality observed |
| define_assoc_struct.test | 9 | 0.001275s | 0.001268s | 0.001243s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001239s | 0.001213s | 0.001247s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001210s | 0.001244s | 0.001270s | byte equality observed |
| define_assoc_tpl_struct.test | 8 | 0.001241s | 0.001200s | 0.001219s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001261s | 0.001236s | 0.001258s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001196s | 0.001231s | 0.001230s | byte equality observed |
| define_struct.test | 10 | 0.001249s | 0.001239s | 0.001239s | byte equality observed |
| define_struct_empty.test | 10 | 0.001267s | 0.001249s | 0.001231s | byte equality observed |
| define_struct_inline.test | 10 | 0.001316s | 0.001286s | 0.001232s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001265s | 0.001221s | 0.001253s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001199s | 0.001221s | 0.001252s | byte equality observed |
| define_struct_move.test | 10 | 0.001203s | 0.001170s | 0.001199s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001240s | 0.001245s | 0.001298s | byte equality observed |
| define_tpl_struct_empty.test | 9 | 0.001255s | 0.001237s | 0.001299s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001278s | 0.001237s | 0.001238s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001220s | 0.001238s | 0.001254s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001213s | 0.001237s | 0.001249s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001247s | 0.001222s | 0.001231s | byte equality observed |
| deque_comparison.test | 10 | 0.001211s | 0.001206s | 0.001262s | byte equality observed |
| deque_construction.test | 10 | 0.001248s | 0.001224s | 0.001213s | byte equality observed |
| deque_copy.test | 10 | 0.001240s | 0.001206s | 0.001214s | byte equality observed |
| deque_hash.test | 10 | 0.001238s | 0.001293s | 0.001272s | byte equality observed |
| deque_iterator.test | 10 | 0.001287s | 0.001208s | 0.001247s | byte equality observed |
| deque_make.test | 9 | 0.001246s | 0.001227s | 0.001265s | byte equality observed |
| deque_misc.test | 10 | 0.001201s | 0.001218s | 0.001189s | byte equality observed |
| deque_move.test | 10 | 0.001255s | 0.001238s | 0.001209s | byte equality observed |
| deque_mutate.test | 10 | 0.001228s | 0.001200s | 0.001183s | byte equality observed |
| deque_nest.test | 10 | 0.001229s | 0.001237s | 0.001247s | byte equality observed |
| deque_tie.test | 9 | 0.001204s | 0.001185s | 0.001273s | byte equality observed |
| deque_value_at.test | 10 | 0.001251s | 0.001215s | 0.001245s | byte equality observed |
| erase.test | 10 | 0.001254s | 0.001212s | 0.001267s | byte equality observed |
| erase_key.test | 10 | 0.001296s | 0.001242s | 0.001279s | byte equality observed |
| filter.test | 10 | 0.001315s | 0.001237s | 0.001201s | byte equality observed |
| filter_if.test | 10 | 0.001295s | 0.001253s | 0.001289s | byte equality observed |
| filter_view.test | 10 | 0.001290s | 0.001262s | 0.001274s | byte equality observed |
| find.test | 9 | 0.001253s | 0.001238s | 0.001321s | byte equality observed |
| find_if.test | 10 | 0.001234s | 0.001217s | 0.001204s | byte equality observed |
| flatten.test | 10 | 0.001268s | 0.001238s | 0.001234s | byte equality observed |
| flatten_view.test | 10 | 0.001279s | 0.001193s | 0.001221s | byte equality observed |
| fold.test | 10 | 0.001268s | 0.001233s | 0.001258s | byte equality observed |
| for_each.test | 10 | 0.001242s | 0.001256s | 0.001257s | byte equality observed |
| front_extended_deque.test | 10 | 0.001201s | 0.001200s | 0.001362s | byte equality observed |
| fused.test | 10 | 0.001224s | 0.001227s | 0.001200s | byte equality observed |
| fused_function_object.test | 10 | 0.001240s | 0.001239s | 0.001224s | byte equality observed |
| fused_procedure.test | 10 | 0.001190s | 0.001173s | 0.001205s | byte equality observed |
| github-176.test | 9 | 0.001213s | 0.001239s | 0.001278s | byte equality observed |
| hash.test | 10 | 0.001239s | 0.001282s | 0.001179s | byte equality observed |
| identity_view.test | 10 | 0.001279s | 0.001214s | 0.001273s | byte equality observed |
| insert.test | 10 | 0.001279s | 0.001341s | 0.001246s | byte equality observed |
| insert_range.test | 10 | 0.001306s | 0.001332s | 0.001315s | byte equality observed |
| invoke.test | 10 | 0.001252s | 0.001238s | 0.001211s | byte equality observed |
| invoke_function_object.test | 10 | 0.001217s | 0.001211s | 0.001201s | byte equality observed |
| invoke_procedure.test | 10 | 0.001251s | 0.001264s | 0.001204s | byte equality observed |
| io.test | 10 | 0.001376s | 0.001401s | 0.001379s | byte equality observed |
| iter_fold.test | 10 | 0.001304s | 0.001240s | 0.001260s | byte equality observed |
| iterator_range.test | 10 | 0.001295s | 0.001260s | 0.001291s | byte equality observed |
| join.test | 10 | 0.001221s | 0.001191s | 0.001180s | byte equality observed |
| joint_view.test | 10 | 0.001271s | 0.001307s | 0.001283s | byte equality observed |
| list_comparison.test | 10 | 0.001248s | 0.001193s | 0.001214s | byte equality observed |
| list_construction.test | 10 | 0.001231s | 0.001207s | 0.001187s | byte equality observed |
| list_copy.test | 10 | 0.001260s | 0.001272s | 0.001192s | byte equality observed |
| list_hash.test | 10 | 0.001239s | 0.001232s | 0.001245s | byte equality observed |
| list_iterator.test | 10 | 0.001221s | 0.001242s | 0.001207s | byte equality observed |
| list_make.test | 10 | 0.001194s | 0.001249s | 0.001294s | byte equality observed |
| list_misc.test | 10 | 0.001251s | 0.001244s | 0.001262s | byte equality observed |
| list_mutate.test | 10 | 0.001222s | 0.001199s | 0.001238s | byte equality observed |
| list_nest.test | 10 | 0.001236s | 0.001216s | 0.001252s | byte equality observed |
| list_tie.test | 10 | 0.001240s | 0.001252s | 0.001218s | byte equality observed |
| list_value_at.test | 10 | 0.001206s | 0.001276s | 0.001212s | byte equality observed |
| make_fused.test | 10 | 0.001242s | 0.001211s | 0.001212s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001195s | 0.001241s | 0.001244s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001223s | 0.001238s | 0.001242s | byte equality observed |
| make_list.test | 10 | 0.001226s | 0.001266s | 0.001235s | byte equality observed |
| make_unfused.test | 8 | 0.001222s | 0.001264s | 0.001253s | byte equality observed |
| make_vector.test | 10 | 0.001218s | 0.001342s | 0.001317s | byte equality observed |
| map.test | 10 | 0.001245s | 0.001246s | 0.001255s | byte equality observed |
| map_comparison.test | 10 | 0.001180s | 0.001206s | 0.001258s | byte equality observed |
| map_construction.test | 10 | 0.001228s | 0.001248s | 0.001252s | byte equality observed |
| map_copy.test | 10 | 0.001224s | 0.001226s | 0.001260s | byte equality observed |
| map_misc.test | 10 | 0.001252s | 0.001241s | 0.001258s | byte equality observed |
| map_move.test | 10 | 0.001241s | 0.001243s | 0.001221s | byte equality observed |
| map_mutate.test | 10 | 0.001195s | 0.001217s | 0.001215s | byte equality observed |
| map_tie.test | 10 | 0.001223s | 0.001203s | 0.001214s | byte equality observed |
| move.test | 10 | 0.001252s | 0.001189s | 0.001193s | byte equality observed |
| nil.test | 10 | 0.001225s | 0.001219s | 0.001260s | byte equality observed |
| none.test | 10 | 0.001258s | 0.001177s | 0.001230s | byte equality observed |
| nview.test | 10 | 0.001182s | 0.001263s | 0.001262s | byte equality observed |
| pop_back.test | 10 | 0.001248s | 0.001236s | 0.001235s | byte equality observed |
| pop_front.test | 10 | 0.001308s | 0.001300s | 0.001227s | byte equality observed |
| push_back.test | 10 | 0.001295s | 0.001277s | 0.001233s | byte equality observed |
| push_front.test | 10 | 0.001272s | 0.001235s | 0.001232s | byte equality observed |
| quick.test | 10 | 0.000573s | 0.001199s | 0.001210s | byte equality observed |
| ref_vector.test | 8 | 0.001229s | 0.001214s | 0.001258s | byte equality observed |
| remove.test | 10 | 0.001222s | 0.001262s | 0.001255s | byte equality observed |
| remove_if.test | 10 | 0.001243s | 0.001267s | 0.001265s | byte equality observed |
| repetitive_view.test | 10 | 0.001207s | 0.001203s | 0.001235s | byte equality observed |
| replace.test | 10 | 0.001273s | 0.001266s | 0.001223s | byte equality observed |
| replace_if.test | 10 | 0.001276s | 0.001288s | 0.001315s | byte equality observed |
| reverse.test | 8 | 0.001256s | 0.001288s | 0.001324s | byte equality observed |
| reverse_fold.test | 10 | 0.001275s | 0.001273s | 0.001283s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001254s | 0.001311s | 0.001249s | byte equality observed |
| reverse_view.test | 10 | 0.001232s | 0.001252s | 0.001234s | byte equality observed |
| segmented_find.test | 10 | 0.001243s | 0.001219s | 0.001248s | byte equality observed |
| segmented_find_if.test | 8 | 0.001219s | 0.001227s | 0.001207s | byte equality observed |
| segmented_fold.test | 10 | 0.001280s | 0.001255s | 0.001229s | byte equality observed |
| segmented_for_each.test | 10 | 0.001299s | 0.001263s | 0.001261s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001303s | 0.001311s | 0.001231s | byte equality observed |
| set.test | 10 | 0.001240s | 0.001277s | 0.001260s | byte equality observed |
| single_view.test | 10 | 0.001272s | 0.001264s | 0.001214s | byte equality observed |
| std_array.test | 10 | 0.001219s | 0.001219s | 0.001184s | byte equality observed |
| std_pair.test | 10 | 0.001241s | 0.001228s | 0.001205s | byte equality observed |
| std_tuple.test | 10 | 0.001268s | 0.001181s | 0.001171s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001224s | 0.001229s | 0.001216s | byte equality observed |
| swap.test | 10 | 0.001198s | 0.001182s | 0.001212s | byte equality observed |
| transform.test | 10 | 0.001248s | 0.001225s | 0.001212s | byte equality observed |
| transform_view.test | 10 | 0.001240s | 0.001267s | 0.001249s | byte equality observed |
| tuple_comparison.test | 10 | 0.001200s | 0.001209s | 0.001194s | byte equality observed |
| tuple_construction.test | 10 | 0.001235s | 0.001222s | 0.001237s | byte equality observed |
| tuple_conversion.test | 10 | 0.001224s | 0.001208s | 0.001205s | byte equality observed |
| tuple_copy.test | 10 | 0.001236s | 0.001244s | 0.001210s | byte equality observed |
| tuple_element.test | 10 | 0.001211s | 0.001195s | 0.001217s | byte equality observed |
| tuple_hash.test | 10 | 0.001260s | 0.001258s | 0.001171s | byte equality observed |
| tuple_make.test | 10 | 0.001237s | 0.001314s | 0.001194s | byte equality observed |
| tuple_misc.test | 10 | 0.001217s | 0.001229s | 0.001265s | byte equality observed |
| tuple_mutate.test | 10 | 0.001213s | 0.001187s | 0.001230s | byte equality observed |
| tuple_nest.test | 10 | 0.001204s | 0.001194s | 0.001247s | byte equality observed |
| tuple_tie.test | 10 | 0.001223s | 0.001289s | 0.001248s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001232s | 0.001209s | 0.001216s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001262s | 0.001214s | 0.001201s | byte equality observed |
| unfused.test | 10 | 0.001223s | 0.001248s | 0.001216s | byte equality observed |
| unfused_typed.test | 10 | 0.001271s | 0.001242s | 0.001250s | byte equality observed |
| vector_comparison.test | 10 | 0.001257s | 0.001246s | 0.001221s | byte equality observed |
| vector_construction.test | 10 | 0.001230s | 0.001233s | 0.001198s | byte equality observed |
| vector_conversion.test | 10 | 0.001270s | 0.001231s | 0.001200s | byte equality observed |
| vector_copy.test | 10 | 0.001208s | 0.001269s | 0.001209s | byte equality observed |
| vector_hash.test | 10 | 0.001231s | 0.001206s | 0.001254s | byte equality observed |
| vector_iterator.test | 10 | 0.001240s | 0.001228s | 0.001294s | byte equality observed |
| vector_make.test | 10 | 0.001281s | 0.001220s | 0.001251s | byte equality observed |
| vector_misc.test | 10 | 0.001203s | 0.001207s | 0.001242s | byte equality observed |
| vector_move.test | 10 | 0.001221s | 0.001231s | 0.001206s | byte equality observed |
| vector_mutate.test | 10 | 0.001199s | 0.001206s | 0.001266s | byte equality observed |
| vector_n.test | 10 | 0.001215s | 0.001237s | 0.001241s | byte equality observed |
| vector_nest.test | 10 | 0.001187s | 0.001205s | 0.001279s | byte equality observed |
| vector_tie.test | 10 | 0.001243s | 0.001209s | 0.001204s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001211s | 0.001220s | 0.001230s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001213s | 0.001199s | 0.001196s | byte equality observed |
| vector_value_at.test | 10 | 0.001243s | 0.001189s | 0.001195s | byte equality observed |
| zip.test | 10 | 0.001199s | 0.001237s | 0.001228s | byte equality observed |
| zip2.test | 10 | 0.001275s | 0.001240s | 0.001241s | byte equality observed |
| zip_ignore.test | 8 | 0.001201s | 0.001221s | 0.001200s | byte equality observed |
| zip_view.test | 8 | 0.001191s | 0.001212s | 0.001199s | byte equality observed |
| zip_view2.test | 10 | 0.001206s | 0.001283s | 0.001251s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001179s | 0.001190s | 0.001178s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
