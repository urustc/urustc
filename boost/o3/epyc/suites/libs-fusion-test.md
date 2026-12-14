# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.482290 | 1.002007 | 1.557859 | 0.001758 | 0.001729 | 0.002130 |
| any.test | RUN | 0.466885 | 0.957812 | 1.594399 | 0.001950 | 0.001836 | 0.001719 |
| clear.test | RUN | 0.340806 | 0.865467 | 1.236532 | 0.001778 | 0.001938 | 0.002066 |
| copy.test | RUN | 0.292092 | 0.658390 | 0.992595 | 0.001831 | 0.002058 | 0.001955 |
| count.test | RUN | 0.326520 | 0.739575 | 1.089221 | 0.002120 | 0.001734 | 0.001919 |
| count_if.test | RUN | 0.312438 | 0.700549 | 1.006463 | 0.001911 | 0.001946 | 0.001889 |
| erase.test | RUN | 0.434006 | 1.186747 | 1.622858 | 0.001940 | 0.001914 | 0.002005 |
| erase_key.test | RUN | 0.426668 | 1.183018 | 1.533721 | 0.001708 | 0.001761 | 0.001756 |
| filter.test | RUN | 0.377477 | 0.998083 | 1.373414 | 0.002046 | 0.002258 | 0.002151 |
| filter_if.test | RUN | 0.426116 | 1.199648 | 1.651181 | 0.001933 | 0.001831 | 0.002134 |
| find.test | RUN | 0.370971 | 0.825872 | 1.268997 | 0.001847 | 0.002050 | 0.002096 |
| find_if.test | RUN | 0.340738 | 0.768965 | 1.164540 | 0.001846 | 0.001890 | 0.002074 |
| fold.test | RUN | 0.385627 | 0.916143 | 1.427020 | 0.002118 | 0.002254 | 0.001934 |
| for_each.test | RUN | 0.344058 | 0.856796 | 1.214487 | 0.001999 | 0.002228 | 0.002159 |
| insert.test | RUN | 0.496213 | 1.485621 | 1.956948 | 0.002002 | 0.002198 | 0.002145 |
| insert_range.test | RUN | 0.499980 | 1.516785 | 1.938043 | 0.001930 | 0.001864 | 0.002046 |
| iter_fold.test | RUN | 0.601602 | 1.445551 | 2.315354 | 0.002110 | 0.002080 | 0.002139 |
| move.test | RUN | 0.303384 | 0.696791 | 1.054050 | 0.002024 | 0.001531 | 0.001956 |
| none.test | RUN | 0.481835 | 0.999604 | 1.623043 | 0.002004 | 0.002188 | 0.001740 |
| pop_back.test | RUN | 0.472393 | 1.284550 | 1.802261 | 0.001758 | 0.001871 | 0.001705 |
| pop_front.test | RUN | 0.407439 | 1.063036 | 1.402969 | 0.002150 | 0.001890 | 0.001793 |
| push_back.test | RUN | 0.492119 | 1.513090 | 1.906724 | 0.002136 | 0.002110 | 0.002130 |
| push_front.test | RUN | 0.433543 | 1.255240 | 1.673758 | 0.001838 | 0.001971 | 0.002099 |
| remove.test | RUN | 0.484969 | 1.400192 | 1.930629 | 0.001930 | 0.002146 | 0.001967 |
| remove_if.test | RUN | 0.440655 | 1.182842 | 1.621443 | 0.002079 | 0.001887 | 0.002119 |
| replace.test | RUN | 0.425567 | 1.116181 | 1.505481 | 0.001921 | 0.002264 | 0.002027 |
| replace_if.test | RUN | 0.417494 | 1.122625 | 1.454052 | 0.002028 | 0.002077 | 0.002062 |
| reverse_fold.test | RUN | 0.667803 | 1.664813 | 2.614342 | 0.001718 | 0.002010 | 0.001702 |
| reverse_iter_fold.test | RUN | 0.698997 | 1.679736 | 2.705131 | 0.002040 | 0.002126 | 0.001679 |
| reverse.test | RUN | 0.410402 | 1.155517 | 1.543573 | 0.001802 | 0.002015 | 0.001714 |
| segmented_for_each.test | RUN | 0.727399 | 2.251636 | 3.084744 | 0.002191 | 0.002013 | 0.001817 |
| segmented_find.test | RUN | 0.447648 | 1.183843 | 1.788295 | 0.001967 | 0.002051 | 0.001679 |
| segmented_find_if.test | RUN | 0.448027 | 1.241851 | 1.793855 | 0.001797 | 0.001991 | 0.001705 |
| segmented_fold.test | RUN | 0.557810 | 1.553693 | 2.204944 | 0.002118 | 0.002232 | 0.002067 |
| transform.test | RUN | 0.425330 | 1.211458 | 1.590087 | 0.002040 | 0.001961 | 0.002050 |
| join.test | RUN | 0.342126 | 0.755317 | 1.170103 | 0.001914 | 0.002130 | 0.002040 |
| zip.test | RUN | 0.580569 | 1.422938 | 2.151886 | 0.002061 | 0.002183 | 0.002080 |
| zip2.test | RUN | 0.561751 | 1.380783 | 2.031775 | 0.001907 | 0.002127 | 0.002042 |
| zip_ignore.test | RUN | 0.444423 | 0.953510 | 1.367526 | 0.001800 | 0.002038 | 0.002058 |
| flatten.test | RUN | 0.407721 | 1.066733 | 1.380509 | 0.001828 | 0.001951 | 0.002114 |
| ticket-5490.test | COMPILE | 0.210380 | 0.455830 | 0.647738 | — | — | — |
| as_deque.test | RUN | 0.400481 | 1.013253 | 1.555471 | 0.002062 | 0.002028 | 0.002113 |
| as_list.test | RUN | 0.438864 | 1.255657 | 1.631120 | 0.001590 | 0.002104 | 0.001993 |
| as_map.test | RUN | 0.439049 | 1.189451 | 1.626464 | 0.002089 | 0.001924 | 0.001838 |
| as_map_assoc.test | RUN | 0.430649 | 1.143362 | 1.537205 | 0.001639 | 0.001960 | 0.001762 |
| as_set.test | RUN | 0.493412 | 1.404538 | 1.917902 | 0.001820 | 0.001753 | 0.001800 |
| as_vector.test | RUN | 0.437225 | 1.289317 | 1.695156 | 0.001850 | 0.001982 | 0.001778 |
| boost_tuple.test | RUN | 0.434361 | 1.180449 | 1.629757 | 0.001870 | 0.001874 | 0.002032 |
| boost_tuple_iterator.test | RUN | 0.319292 | 0.735795 | 1.011040 | 0.001817 | 0.001966 | 0.002084 |
| cons.test | RUN | 0.562498 | 1.368763 | 2.010089 | 0.001808 | 0.001822 | 0.001979 |
| convert_boost_tuple.test | RUN | 0.354386 | 1.051926 | 1.263425 | 0.001785 | 0.002046 | 0.001842 |
| convert_deque.test | RUN | 0.363985 | 1.062624 | 1.283399 | 0.001763 | 0.001932 | 0.001898 |
| convert_list.test | RUN | 0.361903 | 1.076086 | 1.293001 | 0.001832 | 0.001765 | 0.001908 |
| convert_std_pair.test | RUN | 0.368713 | 1.067983 | 1.311738 | 0.001749 | 0.001788 | 0.002065 |
| convert_std_tuple.test | RUN | 0.354509 | 1.030913 | 1.279587 | 0.001628 | 0.002018 | 0.001708 |
| convert_vector.test | RUN | 0.354088 | 1.082140 | 1.268168 | 0.001790 | 0.001857 | 0.001597 |
| filter_view.test | RUN | 0.424493 | 1.115429 | 1.536496 | 0.001879 | 0.001760 | 0.002082 |
| hash.test | RUN | 0.431587 | 0.997915 | 1.531712 | 0.001963 | 0.002102 | 0.001713 |
| io.test | RUN | 0.444227 | 1.391888 | 1.751592 | 0.001932 | 0.002283 | 0.002516 |
| iterator_range.test | RUN | 0.403817 | 1.077674 | 1.416259 | 0.001732 | 0.002176 | 0.001972 |
| joint_view.test | RUN | 0.547252 | 1.747116 | 2.099381 | 0.002180 | 0.002023 | 0.002002 |
| list_comparison.test | RUN | 0.320912 | 0.741714 | 1.084186 | 0.001870 | 0.001860 | 0.001978 |
| list_construction.test | RUN | 0.308165 | 0.752981 | 1.045050 | 0.001788 | 0.001890 | 0.001801 |
| list_copy.test | RUN | 0.473323 | 1.307861 | 1.782754 | 0.001960 | 0.002063 | 0.002060 |
| list_iterator.test | RUN | 0.317250 | 0.760104 | 1.024744 | 0.001900 | 0.002135 | 0.001862 |
| list_hash.test | RUN | 0.425081 | 1.334897 | 1.439532 | 0.001943 | 0.002128 | 0.002042 |
| list_make.test | RUN | 0.329334 | 0.796331 | 1.101940 | 0.002023 | 0.001908 | 0.002061 |
| list_misc.test | RUN | 0.411177 | 0.934783 | 1.362798 | 0.001726 | 0.002088 | 0.002110 |
| list_mutate.test | RUN | 0.293323 | 0.625989 | 0.956709 | 0.001859 | 0.001944 | 0.002124 |
| list_nest.test | RUN | 0.572614 | 1.771785 | 2.426651 | 0.001881 | 0.001882 | 0.001647 |
| list_tie.test | RUN | 0.317438 | 0.706967 | 1.076023 | 0.001954 | 0.002170 | 0.002142 |
| list_value_at.test | RUN | 0.298642 | 0.711972 | 1.017668 | 0.001848 | 0.002120 | 0.002099 |
| deque_comparison.test | RUN | 0.313072 | 0.741380 | 1.051548 | 0.001708 | 0.001838 | 0.001807 |
| deque_construction.test | RUN | 0.312512 | 0.730663 | 1.082756 | 0.002058 | 0.002166 | 0.002100 |
| deque_copy.test | RUN | 0.444614 | 1.203778 | 1.614118 | 0.001811 | 0.001887 | 0.002012 |
| deque_iterator.test | RUN | 0.308624 | 0.752699 | 1.053442 | 0.002036 | 0.002032 | 0.002066 |
| deque_hash.test | RUN | 0.420443 | 1.320077 | 1.507631 | 0.001754 | 0.002155 | 0.002062 |
| deque_is_constructible.test | COMPILE | 0.160783 | 0.362444 | 0.487629 | — | — | — |
| deque_make.test | RUN | 0.312455 | 0.755045 | 1.057935 | 0.001778 | 0.001974 | 0.001935 |
| deque_misc.test | RUN | 0.401993 | 0.902541 | 1.329272 | 0.001730 | 0.002146 | 0.001871 |
| deque_move.test | RUN | 0.312553 | 0.802495 | 1.068898 | 0.001869 | 0.001782 | 0.001666 |
| deque_mutate.test | RUN | 0.287805 | 0.625087 | 0.902820 | 0.001806 | 0.002133 | 0.001853 |
| deque_nest.test | RUN | 0.869632 | 2.770281 | 3.858350 | 0.001962 | 0.001944 | 0.002127 |
| deque_tie.test | RUN | 0.306890 | 0.673939 | 0.991903 | 0.001833 | 0.001950 | 0.001908 |
| deque_value_at.test | RUN | 0.289540 | 0.696960 | 0.973706 | 0.001814 | 0.001970 | 0.001423 |
| front_extended_deque.test | RUN | 0.421206 | 0.962744 | 1.501319 | 0.001917 | 0.002142 | 0.001998 |
| back_extended_deque.test | RUN | 0.428523 | 1.034685 | 1.417885 | 0.001860 | 0.002140 | 0.002052 |
| make_list.test | RUN | 0.325988 | 0.808743 | 1.124115 | 0.001812 | 0.001746 | 0.002053 |
| make_vector.test | RUN | 0.325134 | 0.754147 | 1.134071 | 0.001827 | 0.001816 | 0.001942 |
| map.test | RUN | 0.419780 | 1.201398 | 1.534853 | 0.001924 | 0.002120 | 0.002131 |
| map_comparison.test | RUN | 0.327628 | 0.794465 | 1.100097 | 0.001744 | 0.002170 | 0.001615 |
| map_construction.test | RUN | 0.321405 | 0.723918 | 1.072083 | 0.001623 | 0.001920 | 0.002045 |
| map_copy.test | RUN | 0.388576 | 0.921566 | 1.313084 | 0.001839 | 0.002099 | 0.002120 |
| map_misc.test | RUN | 0.403233 | 0.952940 | 1.314901 | 0.001766 | 0.001740 | 0.001686 |
| map_move.test | RUN | 0.317005 | 0.781549 | 1.091459 | 0.002054 | 0.001946 | 0.001753 |
| map_mutate.test | RUN | 0.292880 | 0.658308 | 0.938412 | 0.001682 | 0.001888 | 0.001717 |
| map_tie.test | RUN | 0.308011 | 0.662526 | 0.964743 | 0.001867 | 0.001902 | 0.002108 |
| nil.test | RUN | 0.205706 | 0.436889 | 0.676061 | 0.002087 | 0.002058 | 0.002080 |
| nview.test | RUN | 0.387761 | 0.932397 | 1.370903 | 0.002135 | 0.002230 | 0.002078 |
| reverse_view.test | RUN | 0.526793 | 1.521193 | 1.977191 | 0.002070 | 0.002374 | 0.001929 |
| segmented_iterator_range.test | RUN | 0.617340 | 1.807240 | 2.448751 | 0.002074 | 0.002159 | 0.001862 |
| set.test | RUN | 0.373179 | 1.038346 | 1.419923 | 0.001832 | 0.002032 | 0.002114 |
| single_view.test | RUN | 0.350221 | 0.947843 | 1.241076 | 0.001958 | 0.002217 | 0.002015 |
| std_pair.test | RUN | 0.451948 | 1.182978 | 1.611577 | 0.001784 | 0.002035 | 0.002008 |
| boost_array.test | RUN | 0.392175 | 0.831712 | 1.213202 | 0.002046 | 0.002087 | 0.001808 |
| array.test | RUN | 0.368231 | 0.856110 | 1.197480 | 0.001728 | 0.001894 | 0.001865 |
| std_array.test | RUN | 0.374686 | 0.873269 | 1.228903 | 0.001992 | 0.002131 | 0.001898 |
| tuple_comparison.test | RUN | 0.336172 | 0.793118 | 1.113148 | 0.002024 | 0.002180 | 0.002257 |
| tuple_construction.test | RUN | 0.352769 | 0.787668 | 1.148292 | 0.002156 | 0.001967 | 0.001736 |
| tuple_conversion.test | RUN | 0.748660 | 2.390831 | 3.583275 | 0.001712 | 0.002217 | 0.001643 |
| tuple_copy.test | RUN | 0.526353 | 1.391880 | 1.940488 | 0.002002 | 0.001984 | 0.001708 |
| tuple_element.test | RUN | 0.326252 | 0.731960 | 1.095372 | 0.001744 | 0.001625 | 0.001780 |
| tuple_make.test | RUN | 0.350896 | 0.859160 | 1.196235 | 0.001940 | 0.002108 | 0.001888 |
| tuple_misc.test | RUN | 0.434703 | 1.000794 | 1.427883 | 0.001567 | 0.001972 | 0.002044 |
| tuple_mutate.test | RUN | 0.304695 | 0.660612 | 1.065643 | 0.001839 | 0.001934 | 0.001720 |
| tuple_nest.test | RUN | 1.269295 | 4.679177 | 6.670620 | 0.002162 | 0.001908 | 0.002088 |
| tuple_hash.test | RUN | 0.464965 | 1.414670 | 1.545405 | 0.002070 | 0.001716 | 0.001964 |
| tuple_tie.test | RUN | 0.327435 | 0.729926 | 1.137425 | 0.002104 | 0.002055 | 0.001840 |
| tuple_traits__maybe_variadic.test | RUN | 0.351474 | 0.920582 | 1.213578 | 0.002112 | 0.002058 | 0.001834 |
| tuple_traits__no_variadic.test | RUN | 0.416450 | 0.953698 | 1.261352 | 0.001792 | 0.002177 | 0.002098 |
| transform_view.test | RUN | 0.518980 | 1.500607 | 1.999846 | 0.001757 | 0.002089 | 0.001880 |
| identity_view.test | RUN | 0.497326 | 1.440229 | 1.863790 | 0.001902 | 0.001703 | 0.001970 |
| vector_comparison.test | RUN | 0.318833 | 0.783877 | 1.071566 | 0.001926 | 0.001780 | 0.002102 |
| vector_construction.test | RUN | 0.321606 | 0.705116 | 1.021310 | 0.001726 | 0.001728 | 0.002074 |
| vector_conversion.test | RUN | 0.906270 | 3.122177 | 4.701385 | 0.001990 | 0.002191 | 0.002154 |
| vector_copy.test | RUN | 0.500695 | 1.382231 | 1.891542 | 0.001899 | 0.002175 | 0.002138 |
| vector_iterator.test | RUN | 0.303192 | 0.750290 | 0.996825 | 0.001784 | 0.001910 | 0.001704 |
| vector_make.test | RUN | 0.323330 | 0.781507 | 1.099769 | 0.001874 | 0.002014 | 0.001926 |
| vector_misc.test | RUN | 0.413033 | 1.030071 | 1.333584 | 0.001675 | 0.001744 | 0.001611 |
| vector_move.test | RUN | 0.320171 | 0.781293 | 1.109870 | 0.001650 | 0.001764 | 0.001896 |
| vector_mutate.test | RUN | 0.284477 | 0.645852 | 0.952997 | 0.002021 | 0.001855 | 0.002134 |
| vector_n.test | RUN | 0.359085 | 0.822006 | 1.290429 | 0.002082 | 0.002224 | 0.002120 |
| vector_nest.test | RUN | 1.256655 | 4.918903 | 6.784316 | 0.002163 | 0.001971 | 0.002126 |
| vector_hash.test | RUN | 0.411701 | 1.305659 | 1.471561 | 0.002036 | 0.001832 | 0.002120 |
| vector_tie.test | RUN | 0.306357 | 0.698299 | 1.028409 | 0.001895 | 0.001850 | 0.002104 |
| vector_traits__maybe_variadic.test | RUN | 0.353100 | 0.888964 | 1.117106 | 0.002130 | 0.002116 | 0.002098 |
| vector_traits__no_variadic.test | RUN | 0.353651 | 0.882887 | 1.109677 | 0.001810 | 0.001776 | 0.001748 |
| vector_value_at.test | RUN | 0.293941 | 0.680707 | 0.958575 | 0.001422 | 0.001891 | 0.001982 |
| zip_view.test | RUN | 0.627581 | 1.650371 | 2.502442 | 0.001878 | 0.001984 | 0.002034 |
| zip_view2.test | RUN | 0.487386 | 1.192988 | 1.844429 | 0.001768 | 0.001701 | 0.001639 |
| zip_view_ignore.test | RUN | 0.460297 | 1.091482 | 1.674800 | 0.002112 | 0.001878 | 0.001884 |
| repetitive_view.test | RUN | 0.787967 | 2.087746 | 3.103820 | 0.001725 | 0.001840 | 0.001802 |
| deduce_sequence.test | RUN | 0.371543 | 0.864990 | 1.279149 | 0.001828 | 0.002256 | 0.001897 |
| adapt_adt_named.test | RUN | 0.441306 | 1.210206 | 1.576828 | 0.001741 | 0.001978 | 0.002130 |
| adapt_adt_named_empty.test | RUN | 0.411430 | 1.024924 | 1.339839 | 0.001958 | 0.001956 | 0.002138 |
| adapt_adt.test | RUN | 0.491523 | 1.593536 | 1.851325 | 0.001862 | 0.001799 | 0.002068 |
| adapt_adt_empty.test | RUN | 0.380933 | 1.032420 | 1.293439 | 0.002052 | 0.001820 | 0.001692 |
| adapt_assoc_adt_named.test | RUN | 0.489053 | 1.248470 | 1.731220 | 0.001774 | 0.002078 | 0.002112 |
| adapt_assoc_adt_named_empty.test | RUN | 0.381286 | 0.984672 | 1.305272 | 0.001788 | 0.001988 | 0.002094 |
| adapt_assoc_adt.test | RUN | 0.505300 | 1.303252 | 1.758712 | 0.002062 | 0.001746 | 0.001909 |
| adapt_assoc_adt_empty.test | RUN | 0.387428 | 0.978664 | 1.309809 | 0.001757 | 0.002050 | 0.002118 |
| adapt_assoc_struct_named.test | RUN | 0.481320 | 1.237374 | 1.687637 | 0.001793 | 0.001956 | 0.001940 |
| adapt_assoc_struct_named_empty.test | RUN | 0.384001 | 0.965270 | 1.304431 | 0.001900 | 0.001816 | 0.001468 |
| adapt_assoc_struct.test | RUN | 0.429620 | 1.185498 | 1.584308 | 0.001706 | 0.001880 | 0.002300 |
| adapt_assoc_struct_empty.test | RUN | 0.374896 | 1.017621 | 1.322735 | 0.001918 | 0.001798 | 0.002004 |
| adapt_assoc_tpl_adt.test | RUN | 0.511035 | 1.337317 | 1.881466 | 0.002120 | 0.001928 | 0.001847 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.381303 | 0.987757 | 1.309447 | 0.001772 | 0.001900 | 0.002092 |
| adapt_assoc_tpl_struct.test | RUN | 0.422624 | 1.141780 | 1.523914 | 0.001766 | 0.002121 | 0.001756 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.379158 | 0.994962 | 1.310200 | 0.001958 | 0.001958 | 0.001744 |
| adapt_struct_named.test | RUN | 0.431386 | 1.185006 | 1.563866 | 0.002005 | 0.001647 | 0.002059 |
| adapt_struct_named_empty.test | RUN | 0.390476 | 1.002160 | 1.342384 | 0.002037 | 0.001989 | 0.002010 |
| adapt_struct.test | RUN | 0.468967 | 1.333923 | 1.715909 | 0.001870 | 0.001930 | 0.002064 |
| adapt_struct_empty.test | RUN | 0.374506 | 0.995203 | 1.317266 | 0.002044 | 0.001999 | 0.001888 |
| adapt_tpl_adt.test | RUN | 0.495553 | 1.526504 | 1.812746 | 0.002031 | 0.001877 | 0.001948 |
| adapt_tpl_adt_empty.test | RUN | 0.380041 | 0.972795 | 1.319926 | 0.001866 | 0.002052 | 0.002092 |
| adapt_tpl_struct.test | RUN | 0.397789 | 1.079868 | 1.435036 | 0.001891 | 0.001921 | 0.001890 |
| adapt_tpl_struct_empty.test | RUN | 0.382246 | 1.019575 | 1.318554 | 0.002081 | 0.001956 | 0.001974 |
| adt_attribute_proxy.test | RUN | 0.431634 | 0.968303 | 1.389311 | 0.002076 | 0.002238 | 0.002072 |
| define_struct.test | RUN | 0.529704 | 1.351988 | 1.821997 | 0.001996 | 0.002196 | 0.002000 |
| define_struct_empty.test | RUN | 0.448606 | 1.103766 | 1.512914 | 0.001864 | 0.001880 | 0.002078 |
| define_struct_move.test | RUN | 0.289534 | 0.634894 | 0.933388 | 0.001942 | 0.002126 | 0.001724 |
| define_struct_inline.test | RUN | 0.556609 | 1.617165 | 2.054842 | 0.002058 | 0.001887 | 0.002038 |
| define_struct_inline_empty.test | RUN | 0.457987 | 1.098547 | 1.500323 | 0.001927 | 0.001960 | 0.002026 |
| define_struct_inline_move.test | RUN | 0.307333 | 0.665062 | 0.952878 | 0.002162 | 0.001767 | 0.001802 |
| define_assoc_struct.test | RUN | 0.488710 | 1.271881 | 1.737679 | 0.001956 | 0.002142 | 0.002077 |
| define_assoc_struct_empty.test | RUN | 0.454833 | 1.109149 | 1.510456 | 0.001780 | 0.002012 | 0.002158 |
| define_assoc_struct_move.test | RUN | 0.296632 | 0.628383 | 0.914975 | 0.001915 | 0.002116 | 0.001807 |
| define_tpl_struct.test | RUN | 0.504262 | 1.274634 | 1.750323 | 0.002020 | 0.001953 | 0.002038 |
| define_tpl_struct_empty.test | RUN | 0.467487 | 1.155372 | 1.518150 | 0.002039 | 0.002172 | 0.001914 |
| define_tpl_struct_move.test | RUN | 0.294289 | 0.657115 | 0.930642 | 0.001922 | 0.001998 | 0.001831 |
| define_tpl_struct_inline.test | RUN | 0.518111 | 1.460043 | 1.887788 | 0.002180 | 0.002238 | 0.002014 |
| define_tpl_struct_inline_empty.test | RUN | 0.459732 | 1.111840 | 1.500921 | 0.002033 | 0.001922 | 0.002108 |
| define_tpl_struct_inline_move.test | RUN | 0.295957 | 0.664468 | 0.967864 | 0.001684 | 0.001849 | 0.002056 |
| define_assoc_tpl_struct.test | RUN | 0.519310 | 1.309424 | 1.770392 | 0.002028 | 0.002264 | 0.001961 |
| define_assoc_tpl_struct_empty.test | RUN | 0.458060 | 1.109121 | 1.527694 | 0.001783 | 0.001939 | 0.002108 |
| define_assoc_tpl_struct_move.test | RUN | 0.297442 | 0.640302 | 0.924875 | 0.001837 | 0.001750 | 0.001976 |
| std_tuple.test | RUN | 0.318724 | 0.715876 | 1.018129 | 0.001914 | 0.002004 | 0.001770 |
| std_tuple_iterator.test | RUN | 0.303440 | 0.757803 | 1.025925 | 0.002030 | 0.001941 | 0.002216 |
| ref_vector.test | RUN | 0.341390 | 0.754314 | 1.102960 | 0.002022 | 0.001896 | 0.002128 |
| flatten_view.test | RUN | 0.367627 | 0.948986 | 1.287880 | 0.001944 | 0.002134 | 0.002114 |
| github-159.test | COMPILE | 0.165296 | 0.362951 | 0.455010 | — | — | — |
| github-176.test | RUN | 0.336108 | 0.823056 | 1.130663 | 0.001908 | 0.002118 | 0.001868 |
| size.test | COMPILE | 0.290499 | 0.602222 | 0.917890 | — | — | — |
| fused.test | RUN | 0.400261 | 0.921060 | 1.311473 | 0.001976 | 0.002120 | 0.002147 |
| fused_function_object.test | RUN | 0.303576 | 0.670277 | 1.003099 | 0.001746 | 0.001874 | 0.002060 |
| fused_procedure.test | RUN | 0.390826 | 0.891192 | 1.243074 | 0.001780 | 0.002018 | 0.001924 |
| unfused.test | RUN | 0.310390 | 0.690400 | 1.013778 | 0.002056 | 0.002138 | 0.001892 |
| unfused_typed.test | RUN | 0.314977 | 0.742878 | 1.062998 | 0.001849 | 0.002160 | 0.002000 |
| make_fused.test | RUN | 0.402648 | 0.908164 | 1.287100 | 0.001994 | 0.002032 | 0.001815 |
| make_fused_function_object.test | RUN | 0.306747 | 0.701694 | 0.989503 | 0.001739 | 0.002211 | 0.001906 |
| make_fused_procedure.test | RUN | 0.399304 | 0.872044 | 1.275274 | 0.001976 | 0.001932 | 0.001942 |
| make_unfused.test | RUN | 0.313204 | 0.712772 | 1.019969 | 0.001903 | 0.002178 | 0.001793 |
| invoke.test | RUN | 0.810770 | 2.454719 | 3.420747 | 0.001812 | 0.001951 | 0.002093 |
| invoke_function_object.test | RUN | 0.379297 | 0.880619 | 1.306610 | 0.002154 | 0.002226 | 0.001956 |
| invoke_procedure.test | RUN | 0.621680 | 1.880737 | 2.622369 | 0.001768 | 0.001952 | 0.002028 |
| swap.test | RUN | 0.492237 | 1.159811 | 1.597341 | 0.001951 | 0.002030 | 0.002048 |
| is_sequence.test | COMPILE | 0.082663 | 0.166591 | 0.204110 | — | — | — |
| is_view.test | COMPILE | 0.078520 | 0.169982 | 0.205654 | — | — | — |
| pair_deque.test | COMPILE | 0.172654 | 0.376964 | 0.468849 | — | — | — |
| pair_list.test | COMPILE | 0.165351 | 0.353459 | 0.482855 | — | — | — |
| pair_map.test | COMPILE | 0.174003 | 0.370443 | 0.512700 | — | — | — |
| pair_set.test | COMPILE | 0.180590 | 0.364363 | 0.478719 | — | — | — |
| pair_vector.test | COMPILE | 0.171206 | 0.361191 | 0.497546 | — | — | — |
| pair_nest.test | COMPILE | 0.074655 | 0.151649 | 0.213635 | — | — | — |
| index_sequence.test | COMPILE | 0.058658 | 0.105254 | 0.137772 | — | — | — |
| and.test | COMPILE | 0.045455 | 0.081753 | 0.093767 | — | — | — |
| tag_of.test | COMPILE | 0.075257 | 0.155217 | 0.186269 | — | — | — |
| unused.test | COMPILE | 0.043740 | 0.097686 | 0.110801 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.075252 | 0.147115 | 0.165846 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.046161 | 0.127170 | 0.147608 | — | — | — |
| quick.test | RUN | 0.198850 | 0.450179 | 0.609474 | 0.000592 | 0.001380 | 0.001478 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.009×, 1.000× | 1.015× |
| clang | 0.997× | 0.989×, 1.005× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001244s | 0.001236s | 0.001292s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001234s | 0.001175s | 0.001259s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001262s | 0.001253s | 0.001198s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001249s | 0.001242s | 0.001185s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001247s | 0.001297s | 0.001199s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001261s | 0.001290s | 0.001221s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001238s | 0.001299s | 0.001283s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001238s | 0.001258s | 0.001242s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001248s | 0.001265s | 0.001221s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001238s | 0.001233s | 0.001224s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001232s | 0.001270s | 0.001205s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001281s | 0.001292s | 0.001230s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001273s | 0.001245s | 0.001227s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001265s | 0.001226s | 0.001230s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001256s | 0.001313s | 0.001218s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001236s | 0.001256s | 0.001208s | byte equality observed |
| adapt_struct.test | 10 | 0.001272s | 0.001245s | 0.001218s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001224s | 0.001341s | 0.001288s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001276s | 0.001274s | 0.001264s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001247s | 0.001254s | 0.001252s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001248s | 0.001293s | 0.001255s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001273s | 0.001302s | 0.001233s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001267s | 0.001260s | 0.001210s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001237s | 0.001286s | 0.001218s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001245s | 0.001248s | 0.001264s | byte equality observed |
| all.test | 10 | 0.001199s | 0.001257s | 0.001205s | byte equality observed |
| any.test | 10 | 0.001226s | 0.001207s | 0.001206s | byte equality observed |
| array.test | 10 | 0.001259s | 0.001272s | 0.001278s | byte equality observed |
| as_deque.test | 10 | 0.001217s | 0.001205s | 0.001205s | byte equality observed |
| as_list.test | 10 | 0.001285s | 0.001233s | 0.001243s | byte equality observed |
| as_map.test | 10 | 0.001266s | 0.001292s | 0.001277s | byte equality observed |
| as_map_assoc.test | 10 | 0.001234s | 0.001235s | 0.001236s | byte equality observed |
| as_set.test | 10 | 0.001260s | 0.001311s | 0.001268s | byte equality observed |
| as_vector.test | 10 | 0.001273s | 0.001275s | 0.001243s | byte equality observed |
| back_extended_deque.test | 10 | 0.001199s | 0.001207s | 0.001232s | byte equality observed |
| boost_array.test | 10 | 0.001198s | 0.001232s | 0.001260s | byte equality observed |
| boost_tuple.test | 10 | 0.001249s | 0.001279s | 0.001225s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001234s | 0.001216s | 0.001257s | byte equality observed |
| clear.test | 10 | 0.001245s | 0.001277s | 0.001267s | byte equality observed |
| cons.test | 10 | 0.001255s | 0.001267s | 0.001254s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001192s | 0.001219s | 0.001282s | byte equality observed |
| convert_deque.test | 10 | 0.001196s | 0.001238s | 0.001188s | byte equality observed |
| convert_list.test | 10 | 0.001200s | 0.001266s | 0.001213s | byte equality observed |
| convert_std_pair.test | 10 | 0.001246s | 0.001227s | 0.001247s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001217s | 0.001213s | 0.001211s | byte equality observed |
| convert_vector.test | 10 | 0.001252s | 0.001227s | 0.001241s | byte equality observed |
| copy.test | 10 | 0.001195s | 0.001226s | 0.001222s | byte equality observed |
| count.test | 10 | 0.001213s | 0.001274s | 0.001264s | byte equality observed |
| count_if.test | 10 | 0.001244s | 0.001253s | 0.001245s | byte equality observed |
| deduce_sequence.test | 10 | 0.001261s | 0.001300s | 0.001238s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001255s | 0.001259s | 0.001234s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001275s | 0.001306s | 0.001224s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001249s | 0.001224s | 0.001180s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001232s | 0.001270s | 0.001222s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001234s | 0.001225s | 0.001238s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001250s | 0.001271s | 0.001192s | byte equality observed |
| define_struct.test | 10 | 0.001232s | 0.001199s | 0.001237s | byte equality observed |
| define_struct_empty.test | 10 | 0.001284s | 0.001227s | 0.001247s | byte equality observed |
| define_struct_inline.test | 10 | 0.001251s | 0.001252s | 0.001274s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001215s | 0.001235s | 0.001207s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001227s | 0.001190s | 0.001164s | byte equality observed |
| define_struct_move.test | 10 | 0.001227s | 0.001170s | 0.001173s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001264s | 0.001280s | 0.001256s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001298s | 0.001254s | 0.001291s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001285s | 0.001230s | 0.001241s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001263s | 0.001224s | 0.001283s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001196s | 0.001209s | 0.001168s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001220s | 0.001212s | 0.001202s | byte equality observed |
| deque_comparison.test | 10 | 0.001190s | 0.001212s | 0.001207s | byte equality observed |
| deque_construction.test | 9 | 0.001211s | 0.001229s | 0.001236s | byte equality observed |
| deque_copy.test | 10 | 0.001247s | 0.001255s | 0.001220s | byte equality observed |
| deque_hash.test | 10 | 0.001260s | 0.001239s | 0.001259s | byte equality observed |
| deque_iterator.test | 10 | 0.001246s | 0.001276s | 0.001211s | byte equality observed |
| deque_make.test | 10 | 0.001237s | 0.001216s | 0.001234s | byte equality observed |
| deque_misc.test | 10 | 0.001210s | 0.001294s | 0.001242s | byte equality observed |
| deque_move.test | 10 | 0.001232s | 0.001213s | 0.001255s | byte equality observed |
| deque_mutate.test | 10 | 0.001232s | 0.001225s | 0.001244s | byte equality observed |
| deque_nest.test | 10 | 0.001214s | 0.001238s | 0.001185s | byte equality observed |
| deque_tie.test | 10 | 0.001223s | 0.001231s | 0.001216s | byte equality observed |
| deque_value_at.test | 10 | 0.001190s | 0.001224s | 0.001204s | byte equality observed |
| erase.test | 10 | 0.001254s | 0.001230s | 0.001265s | byte equality observed |
| erase_key.test | 10 | 0.001298s | 0.001219s | 0.001282s | byte equality observed |
| filter.test | 10 | 0.001284s | 0.001228s | 0.001243s | byte equality observed |
| filter_if.test | 10 | 0.001266s | 0.001266s | 0.001291s | byte equality observed |
| filter_view.test | 10 | 0.001261s | 0.001283s | 0.001233s | byte equality observed |
| find.test | 10 | 0.001279s | 0.001343s | 0.001249s | byte equality observed |
| find_if.test | 10 | 0.001249s | 0.001293s | 0.001229s | byte equality observed |
| flatten.test | 9 | 0.001279s | 0.001236s | 0.001212s | byte equality observed |
| flatten_view.test | 10 | 0.001237s | 0.001223s | 0.001244s | byte equality observed |
| fold.test | 10 | 0.001265s | 0.001264s | 0.001268s | byte equality observed |
| for_each.test | 10 | 0.001291s | 0.001239s | 0.001277s | byte equality observed |
| front_extended_deque.test | 10 | 0.001180s | 0.001212s | 0.001210s | byte equality observed |
| fused.test | 9 | 0.001165s | 0.001241s | 0.001267s | byte equality observed |
| fused_function_object.test | 10 | 0.001196s | 0.001211s | 0.001221s | byte equality observed |
| fused_procedure.test | 10 | 0.001206s | 0.001255s | 0.001257s | byte equality observed |
| github-176.test | 10 | 0.001263s | 0.001213s | 0.001242s | byte equality observed |
| hash.test | 9 | 0.001206s | 0.001219s | 0.001244s | byte equality observed |
| identity_view.test | 10 | 0.001292s | 0.001251s | 0.001261s | byte equality observed |
| insert.test | 10 | 0.001292s | 0.001251s | 0.001337s | byte equality observed |
| insert_range.test | 10 | 0.001246s | 0.001259s | 0.001287s | byte equality observed |
| invoke.test | 10 | 0.001217s | 0.001185s | 0.001242s | byte equality observed |
| invoke_function_object.test | 10 | 0.001224s | 0.001210s | 0.001230s | byte equality observed |
| invoke_procedure.test | 10 | 0.001247s | 0.001202s | 0.001221s | byte equality observed |
| io.test | 10 | 0.001374s | 0.001395s | 0.001370s | byte equality observed |
| iter_fold.test | 10 | 0.001246s | 0.001245s | 0.001243s | byte equality observed |
| iterator_range.test | 10 | 0.001237s | 0.001244s | 0.001256s | byte equality observed |
| join.test | 10 | 0.001202s | 0.001281s | 0.001249s | byte equality observed |
| joint_view.test | 10 | 0.001257s | 0.001285s | 0.001281s | byte equality observed |
| list_comparison.test | 10 | 0.001244s | 0.001216s | 0.001207s | byte equality observed |
| list_construction.test | 7 | 0.001205s | 0.001246s | 0.001180s | byte equality observed |
| list_copy.test | 9 | 0.001218s | 0.001246s | 0.001249s | byte equality observed |
| list_hash.test | 10 | 0.001216s | 0.001240s | 0.001186s | byte equality observed |
| list_iterator.test | 10 | 0.001233s | 0.001248s | 0.001301s | byte equality observed |
| list_make.test | 10 | 0.001249s | 0.001197s | 0.001251s | byte equality observed |
| list_misc.test | 10 | 0.001224s | 0.001249s | 0.001246s | byte equality observed |
| list_mutate.test | 10 | 0.001236s | 0.001210s | 0.001252s | byte equality observed |
| list_nest.test | 10 | 0.001240s | 0.001216s | 0.001218s | byte equality observed |
| list_tie.test | 10 | 0.001212s | 0.001272s | 0.001256s | byte equality observed |
| list_value_at.test | 10 | 0.001217s | 0.001211s | 0.001231s | byte equality observed |
| make_fused.test | 10 | 0.001191s | 0.001220s | 0.001252s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001186s | 0.001236s | 0.001223s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001214s | 0.001205s | 0.001232s | byte equality observed |
| make_list.test | 10 | 0.001235s | 0.001313s | 0.001221s | byte equality observed |
| make_unfused.test | 10 | 0.001239s | 0.001205s | 0.001237s | byte equality observed |
| make_vector.test | 10 | 0.001247s | 0.001244s | 0.001209s | byte equality observed |
| map.test | 10 | 0.001261s | 0.001253s | 0.001229s | byte equality observed |
| map_comparison.test | 10 | 0.001213s | 0.001233s | 0.001283s | byte equality observed |
| map_construction.test | 10 | 0.001201s | 0.001217s | 0.001213s | byte equality observed |
| map_copy.test | 10 | 0.001252s | 0.001242s | 0.001248s | byte equality observed |
| map_misc.test | 10 | 0.001217s | 0.001206s | 0.001231s | byte equality observed |
| map_move.test | 10 | 0.001203s | 0.001256s | 0.001242s | byte equality observed |
| map_mutate.test | 10 | 0.001169s | 0.001241s | 0.001285s | byte equality observed |
| map_tie.test | 10 | 0.001215s | 0.001235s | 0.001226s | byte equality observed |
| move.test | 10 | 0.001225s | 0.001200s | 0.001270s | byte equality observed |
| nil.test | 10 | 0.001198s | 0.001154s | 0.001211s | byte equality observed |
| none.test | 10 | 0.001189s | 0.001190s | 0.001191s | byte equality observed |
| nview.test | 10 | 0.001204s | 0.001202s | 0.001209s | byte equality observed |
| pop_back.test | 10 | 0.001280s | 0.001258s | 0.001251s | byte equality observed |
| pop_front.test | 8 | 0.001315s | 0.001288s | 0.001216s | byte equality observed |
| push_back.test | 10 | 0.001305s | 0.001335s | 0.001254s | byte equality observed |
| push_front.test | 10 | 0.001262s | 0.001229s | 0.001278s | byte equality observed |
| quick.test | 10 | 0.000570s | 0.001215s | 0.001193s | byte equality observed |
| ref_vector.test | 10 | 0.001246s | 0.001272s | 0.001206s | byte equality observed |
| remove.test | 10 | 0.001234s | 0.001269s | 0.001292s | byte equality observed |
| remove_if.test | 10 | 0.001273s | 0.001308s | 0.001289s | byte equality observed |
| repetitive_view.test | 10 | 0.001226s | 0.001198s | 0.001234s | byte equality observed |
| replace.test | 9 | 0.001260s | 0.001238s | 0.001226s | byte equality observed |
| replace_if.test | 10 | 0.001288s | 0.001304s | 0.001226s | byte equality observed |
| reverse.test | 10 | 0.001244s | 0.001322s | 0.001269s | byte equality observed |
| reverse_fold.test | 10 | 0.001231s | 0.001289s | 0.001251s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001292s | 0.001263s | 0.001321s | byte equality observed |
| reverse_view.test | 10 | 0.001255s | 0.001245s | 0.001249s | byte equality observed |
| segmented_find.test | 10 | 0.001241s | 0.001161s | 0.001195s | byte equality observed |
| segmented_find_if.test | 10 | 0.001223s | 0.001175s | 0.001223s | byte equality observed |
| segmented_fold.test | 10 | 0.001270s | 0.001235s | 0.001242s | byte equality observed |
| segmented_for_each.test | 10 | 0.001244s | 0.001290s | 0.001233s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001315s | 0.001288s | 0.001227s | byte equality observed |
| set.test | 10 | 0.001305s | 0.001273s | 0.001237s | byte equality observed |
| single_view.test | 10 | 0.001251s | 0.001272s | 0.001216s | byte equality observed |
| std_array.test | 10 | 0.001242s | 0.001223s | 0.001204s | byte equality observed |
| std_pair.test | 10 | 0.001238s | 0.001240s | 0.001234s | byte equality observed |
| std_tuple.test | 10 | 0.001206s | 0.001251s | 0.001166s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001182s | 0.001246s | 0.001212s | byte equality observed |
| swap.test | 10 | 0.001201s | 0.001220s | 0.001275s | byte equality observed |
| transform.test | 10 | 0.001268s | 0.001277s | 0.001220s | byte equality observed |
| transform_view.test | 10 | 0.001304s | 0.001265s | 0.001301s | byte equality observed |
| tuple_comparison.test | 10 | 0.001217s | 0.001253s | 0.001232s | byte equality observed |
| tuple_construction.test | 10 | 0.001191s | 0.001212s | 0.001205s | byte equality observed |
| tuple_conversion.test | 10 | 0.001226s | 0.001254s | 0.001266s | byte equality observed |
| tuple_copy.test | 10 | 0.001196s | 0.001222s | 0.001220s | byte equality observed |
| tuple_element.test | 10 | 0.001200s | 0.001272s | 0.001218s | byte equality observed |
| tuple_hash.test | 10 | 0.001210s | 0.001233s | 0.001193s | byte equality observed |
| tuple_make.test | 9 | 0.001247s | 0.001273s | 0.001207s | byte equality observed |
| tuple_misc.test | 9 | 0.001245s | 0.001193s | 0.001234s | byte equality observed |
| tuple_mutate.test | 10 | 0.001206s | 0.001192s | 0.001222s | byte equality observed |
| tuple_nest.test | 10 | 0.001222s | 0.001212s | 0.001236s | byte equality observed |
| tuple_tie.test | 10 | 0.001237s | 0.001176s | 0.001212s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001251s | 0.001222s | 0.001306s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001239s | 0.001238s | 0.001219s | byte equality observed |
| unfused.test | 10 | 0.001219s | 0.001195s | 0.001231s | byte equality observed |
| unfused_typed.test | 10 | 0.001268s | 0.001220s | 0.001249s | byte equality observed |
| vector_comparison.test | 10 | 0.001243s | 0.001195s | 0.001204s | byte equality observed |
| vector_construction.test | 10 | 0.001228s | 0.001202s | 0.001222s | byte equality observed |
| vector_conversion.test | 10 | 0.001223s | 0.001214s | 0.001202s | byte equality observed |
| vector_copy.test | 10 | 0.001251s | 0.001239s | 0.001288s | byte equality observed |
| vector_hash.test | 10 | 0.001252s | 0.001183s | 0.001207s | byte equality observed |
| vector_iterator.test | 10 | 0.001224s | 0.001206s | 0.001253s | byte equality observed |
| vector_make.test | 10 | 0.001226s | 0.001224s | 0.001200s | byte equality observed |
| vector_misc.test | 10 | 0.001232s | 0.001236s | 0.001258s | byte equality observed |
| vector_move.test | 10 | 0.001219s | 0.001213s | 0.001226s | byte equality observed |
| vector_mutate.test | 10 | 0.001213s | 0.001295s | 0.001231s | byte equality observed |
| vector_n.test | 10 | 0.001269s | 0.001244s | 0.001208s | byte equality observed |
| vector_nest.test | 10 | 0.001267s | 0.001218s | 0.001180s | byte equality observed |
| vector_tie.test | 10 | 0.001210s | 0.001266s | 0.001190s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001231s | 0.001250s | 0.001206s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001223s | 0.001211s | 0.001191s | byte equality observed |
| vector_value_at.test | 10 | 0.001269s | 0.001232s | 0.001202s | byte equality observed |
| zip.test | 10 | 0.001224s | 0.001246s | 0.001201s | byte equality observed |
| zip2.test | 10 | 0.001209s | 0.001214s | 0.001186s | byte equality observed |
| zip_ignore.test | 10 | 0.001233s | 0.001210s | 0.001250s | byte equality observed |
| zip_view.test | 10 | 0.001198s | 0.001176s | 0.001232s | byte equality observed |
| zip_view2.test | 10 | 0.001231s | 0.001214s | 0.001201s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001175s | 0.001281s | 0.001218s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
