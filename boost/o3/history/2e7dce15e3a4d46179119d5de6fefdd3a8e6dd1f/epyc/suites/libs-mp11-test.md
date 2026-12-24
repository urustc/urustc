# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.047691 | 0.092193 | 0.145899 | — | — | — |
| complex_h.test | COMPILE | 0.199660 | 0.390116 | 0.631258 | — | — | — |
| mp_size.test | RUN | 0.229585 | 1.214969 | 0.743954 | 0.002033 | 0.002040 | 0.002062 |
| mp_size_2.test | RUN | 0.020028 | 0.045272 | 0.066220 | 0.000815 | 0.000947 | 0.002137 |
| mp_empty.test | RUN | 0.217113 | 0.769455 | 0.733431 | 0.001986 | 0.002174 | 0.002019 |
| mp_empty_2.test | RUN | 0.019886 | 0.048434 | 0.075204 | 0.000716 | 0.000935 | 0.001868 |
| mp_assign.test | RUN | 0.241239 | 1.575003 | 0.961166 | 0.001836 | 0.002052 | 0.001951 |
| mp_assign_2.test | RUN | 0.020448 | 0.047600 | 0.072462 | 0.000748 | 0.000934 | 0.002061 |
| mp_clear.test | RUN | 0.216854 | 0.698203 | 0.755244 | 0.002071 | 0.001870 | 0.002041 |
| mp_clear_2.test | RUN | 0.020346 | 0.046912 | 0.067930 | 0.000786 | 0.000784 | 0.002046 |
| mp_front.test | RUN | 0.229533 | 1.076650 | 0.773989 | 0.002075 | 0.002112 | 0.002017 |
| mp_front_2.test | RUN | 0.020589 | 0.047279 | 0.074418 | 0.000781 | 0.000821 | 0.002083 |
| mp_pop_front.test | RUN | 0.223057 | 1.150997 | 0.855421 | 0.002048 | 0.001867 | 0.002076 |
| mp_pop_front_2.test | RUN | 0.020311 | 0.046787 | 0.074778 | 0.000794 | 0.000836 | 0.001682 |
| mp_second.test | RUN | 0.218149 | 0.749543 | 0.804613 | 0.001938 | 0.001940 | 0.001804 |
| mp_second_2.test | RUN | 0.020008 | 0.047073 | 0.068440 | 0.000787 | 0.000913 | 0.002046 |
| mp_third.test | RUN | 0.210943 | 0.679409 | 0.693117 | 0.001979 | 0.002166 | 0.001964 |
| mp_third_2.test | RUN | 0.020001 | 0.047330 | 0.073931 | 0.000762 | 0.000638 | 0.001736 |
| mp_push_front.test | RUN | 0.289173 | 2.402742 | 1.251975 | 0.001835 | 0.002083 | 0.002223 |
| mp_push_front_2.test | RUN | 0.019801 | 0.044311 | 0.064972 | 0.000729 | 0.000925 | 0.002073 |
| mp_push_back.test | RUN | 0.286815 | 2.420758 | 1.340696 | 0.001904 | 0.002040 | 0.002066 |
| mp_push_back_2.test | RUN | 0.019133 | 0.048823 | 0.073102 | 0.000890 | 0.000962 | 0.002098 |
| mp_rename.test | RUN | 0.263350 | 2.228742 | 1.173468 | 0.001962 | 0.002210 | 0.001822 |
| mp_rename_2.test | RUN | 0.020114 | 0.045940 | 0.072736 | 0.000773 | 0.000929 | 0.002132 |
| mp_append.test | RUN | 0.269256 | 2.512942 | 1.168858 | 0.002010 | 0.002178 | 0.002076 |
| mp_append_2.test | RUN | 0.617168 | 5.569621 | 1.595901 | 0.001844 | 0.001970 | 0.001660 |
| mp_append_3.test | RUN | 0.018375 | 0.045494 | 0.071909 | 0.000904 | 0.000856 | 0.002094 |
| mp_append_sf.test | RUN | 0.211046 | 0.630823 | 0.733588 | 0.002090 | 0.002066 | 0.001746 |
| mp_replace_front.test | RUN | 0.251406 | 1.795365 | 0.959489 | 0.001841 | 0.002106 | 0.001794 |
| mp_replace_front_2.test | RUN | 0.020498 | 0.047577 | 0.072817 | 0.000684 | 0.000901 | 0.002022 |
| mp_replace_second.test | RUN | 0.244166 | 1.170998 | 0.974756 | 0.001940 | 0.001906 | 0.002124 |
| mp_replace_second_2.test | RUN | 0.020095 | 0.047237 | 0.069433 | 0.000794 | 0.000920 | 0.002044 |
| mp_replace_third.test | RUN | 0.237735 | 0.960997 | 0.871997 | 0.002036 | 0.002103 | 0.002119 |
| mp_replace_third_2.test | RUN | 0.020189 | 0.045181 | 0.064515 | 0.000889 | 0.000884 | 0.002038 |
| mp_apply_q.test | RUN | 0.260637 | 2.200142 | 1.125211 | 0.001928 | 0.002030 | 0.001851 |
| mp_apply_q_sf.test | RUN | 0.215466 | 0.661901 | 0.744855 | 0.002072 | 0.002140 | 0.001810 |
| mp_is_list.test | RUN | 0.215754 | 0.771896 | 0.738817 | 0.001852 | 0.002209 | 0.001934 |
| mp_list_c.test | RUN | 0.220220 | 0.918784 | 0.820575 | 0.001867 | 0.002023 | 0.001964 |
| mp_transform_front.test | RUN | 0.244489 | 1.783350 | 0.926713 | 0.001951 | 0.001666 | 0.001777 |
| mp_transform_front_2.test | RUN | 0.021715 | 0.046906 | 0.071752 | 0.000784 | 0.000840 | 0.001821 |
| mp_transform_second.test | RUN | 0.238908 | 1.553474 | 0.923700 | 0.001966 | 0.001966 | 0.001518 |
| mp_transform_second_2.test | RUN | 0.018853 | 0.048001 | 0.073500 | 0.000832 | 0.000924 | 0.001869 |
| mp_transform_third.test | RUN | 0.229728 | 1.205365 | 0.843525 | 0.001714 | 0.002034 | 0.002222 |
| mp_transform_third_2.test | RUN | 0.019864 | 0.044407 | 0.070364 | 0.000878 | 0.000888 | 0.001895 |
| mp_list_v.test | RUN | 0.020807 | 0.044921 | 0.067534 | 0.000811 | 0.000808 | 0.001960 |
| mp_rename_v.test | RUN | 0.020808 | 0.044254 | 0.066604 | 0.000739 | 0.000930 | 0.001714 |
| mp_is_value_list.test | RUN | 0.213251 | 0.493125 | 0.704645 | 0.002017 | 0.001871 | 0.002032 |
| mp_transform.test | RUN | 0.499876 | 3.765827 | 2.034410 | 0.002189 | 0.001857 | 0.002046 |
| mp_transform_2.test | RUN | 0.204416 | 0.447250 | 0.671919 | 0.002064 | 0.002004 | 0.001865 |
| mp_transform_q.test | RUN | 0.477000 | 3.579275 | 1.976648 | 0.002002 | 0.002118 | 0.002059 |
| mp_transform_q_2.test | RUN | 0.488802 | 1.188118 | 2.561086 | 0.002006 | 0.001970 | 0.001718 |
| mp_transform_sf.test | RUN | 0.220452 | 0.669845 | 0.781991 | 0.002008 | 0.001914 | 0.002122 |
| mp_transform_if.test | RUN | 0.268132 | 1.778099 | 1.110268 | 0.002038 | 0.002041 | 0.002064 |
| mp_transform_if_q.test | RUN | 0.269118 | 1.790553 | 1.114122 | 0.001822 | 0.001960 | 0.001672 |
| mp_filter.test | RUN | 0.237275 | 1.070879 | 0.886766 | 0.001918 | 0.002004 | 0.001802 |
| mp_fill.test | RUN | 0.227727 | 0.818009 | 0.810962 | 0.001900 | 0.002110 | 0.002002 |
| mp_fill_2.test | RUN | 0.034387 | 0.071860 | 0.112822 | 0.000883 | 0.000792 | 0.002298 |
| mp_count.test | RUN | 0.446676 | 1.911107 | 1.257685 | 0.001957 | 0.001896 | 0.001855 |
| mp_count_if.test | RUN | 0.454420 | 1.974918 | 1.449523 | 0.002036 | 0.001932 | 0.001991 |
| mp_count_if_q.test | RUN | 0.228502 | 1.268069 | 0.793905 | 0.001701 | 0.001963 | 0.001909 |
| mp_contains.test | RUN | 0.221964 | 0.782755 | 0.741971 | 0.001816 | 0.001992 | 0.001622 |
| mp_starts_with.test | RUN | 0.225455 | 0.782832 | 0.834620 | 0.001891 | 0.002197 | 0.001952 |
| mp_starts_with_sf.test | RUN | 0.218748 | 0.644622 | 0.796678 | 0.001682 | 0.001950 | 0.001738 |
| mp_repeat.test | RUN | 0.294122 | 3.156654 | 1.378275 | 0.002010 | 0.001941 | 0.002118 |
| mp_repeat_2.test | RUN | 0.035719 | 0.074082 | 0.118393 | 0.000928 | 0.000937 | 0.002288 |
| mp_repeat_3.test | RUN | 0.277837 | 0.420152 | 0.761323 | 0.002141 | 0.002232 | 0.001778 |
| mp_product.test | RUN | 0.254318 | 1.908148 | 1.093221 | 0.001786 | 0.002042 | 0.002136 |
| mp_drop.test | RUN | 0.263728 | 2.383876 | 1.225340 | 0.001926 | 0.002170 | 0.002037 |
| mp_drop_2.test | RUN | 0.035813 | 0.074212 | 0.111183 | 0.000807 | 0.000933 | 0.002028 |
| mp_iota.test | RUN | 0.266769 | 2.030180 | 0.986541 | 0.001970 | 0.002114 | 0.002027 |
| mp_iota_2.test | RUN | 0.276487 | 2.431409 | 1.223636 | 0.001894 | 0.002089 | 0.001978 |
| mp_at.test | RUN | 0.236400 | 1.061280 | 0.912378 | 0.001828 | 0.001950 | 0.002044 |
| mp_at_2.test | RUN | 0.035308 | 0.068647 | 0.123237 | 0.000860 | 0.000763 | 0.001984 |
| mp_at_sf.test | RUN | 0.219412 | 0.676765 | 0.710770 | 0.001799 | 0.001845 | 0.002109 |
| mp_take.test | RUN | 0.350568 | 3.138764 | 1.366807 | 0.002024 | 0.001855 | 0.002137 |
| mp_take_2.test | RUN | 0.035028 | 0.071090 | 0.126649 | 0.000847 | 0.000857 | 0.002033 |
| mp_slice.test | RUN | 0.445871 | 3.198105 | 1.757778 | 0.002154 | 0.002140 | 0.001784 |
| mp_slice_2.test | RUN | 0.035313 | 0.073864 | 0.122083 | 0.000847 | 0.000946 | 0.002117 |
| mp_replace.test | RUN | 0.261568 | 1.636010 | 1.133274 | 0.001971 | 0.001936 | 0.002186 |
| mp_replace_if.test | RUN | 0.251755 | 1.428999 | 1.080418 | 0.002096 | 0.001859 | 0.001752 |
| mp_replace_if_q.test | RUN | 0.254084 | 1.452071 | 1.066479 | 0.001804 | 0.002158 | 0.002151 |
| mp_copy_if.test | RUN | 0.259615 | 2.005098 | 1.013375 | 0.002058 | 0.002102 | 0.002266 |
| mp_copy_if_q.test | RUN | 0.259272 | 2.025450 | 1.065248 | 0.001895 | 0.001864 | 0.001785 |
| mp_remove.test | RUN | 0.252301 | 1.373477 | 1.090023 | 0.002110 | 0.002211 | 0.001666 |
| mp_remove_if.test | RUN | 0.266387 | 2.131163 | 1.058205 | 0.001824 | 0.002092 | 0.002118 |
| mp_remove_if_q.test | RUN | 0.263123 | 2.119365 | 1.071571 | 0.001860 | 0.001820 | 0.002066 |
| mp_partition.test | RUN | 0.262889 | 2.004597 | 1.202644 | 0.001775 | 0.002056 | 0.001810 |
| mp_partition_q.test | RUN | 0.268229 | 1.987862 | 1.208108 | 0.001938 | 0.002202 | 0.001770 |
| mp_sort.test | RUN | 0.255084 | 1.443243 | 1.080273 | 0.001910 | 0.002132 | 0.002092 |
| mp_sort_q.test | RUN | 0.260517 | 1.405826 | 1.019413 | 0.001906 | 0.002146 | 0.002061 |
| mp_find.test | RUN | 0.252133 | 1.545495 | 0.935904 | 0.001834 | 0.002136 | 0.001954 |
| mp_find_if.test | RUN | 0.238641 | 1.420004 | 0.896246 | 0.001995 | 0.002070 | 0.001562 |
| mp_find_if_q.test | RUN | 0.259871 | 1.594116 | 1.048976 | 0.001795 | 0.002189 | 0.002104 |
| mp_reverse.test | RUN | 0.511859 | 4.154242 | 1.980656 | 0.001900 | 0.001925 | 0.001988 |
| mp_fold.test | RUN | 0.863069 | 3.254634 | 4.822380 | 0.002038 | 0.002084 | 0.002104 |
| mp_fold_q.test | RUN | 0.245060 | 1.448368 | 0.992863 | 0.002027 | 0.002110 | 0.002074 |
| mp_fold_q_sf.test | RUN | 0.223323 | 0.674905 | 0.795729 | 0.001954 | 0.002194 | 0.002076 |
| mp_reverse_fold.test | RUN | 0.435506 | 3.116147 | 1.403184 | 0.002174 | 0.002196 | 0.002049 |
| mp_reverse_fold_q.test | RUN | 0.255507 | 1.742702 | 1.025911 | 0.001855 | 0.002145 | 0.001884 |
| mp_unique.test | RUN | 0.252293 | 1.554149 | 1.012584 | 0.001477 | 0.002027 | 0.002037 |
| mp_unique_if.test | RUN | 0.475380 | 3.238037 | 1.547929 | 0.002062 | 0.002238 | 0.002090 |
| mp_unique_if_q.test | RUN | 0.395355 | 3.146331 | 1.322598 | 0.001898 | 0.002002 | 0.001754 |
| mp_all_of.test | RUN | 0.641445 | 1.761146 | 1.722121 | 0.002079 | 0.002074 | 0.002160 |
| mp_all_of_q.test | RUN | 0.232377 | 0.777208 | 0.760514 | 0.001756 | 0.002130 | 0.002104 |
| mp_any_of.test | RUN | 0.625109 | 1.814443 | 1.672176 | 0.002136 | 0.002049 | 0.001582 |
| mp_any_of_q.test | RUN | 0.225523 | 0.786754 | 0.787176 | 0.002056 | 0.001930 | 0.002098 |
| mp_none_of.test | RUN | 0.649781 | 1.822268 | 1.638529 | 0.002127 | 0.002166 | 0.002050 |
| mp_none_of_q.test | RUN | 0.224154 | 0.782268 | 0.786324 | 0.001940 | 0.002033 | 0.001997 |
| mp_replace_at.test | RUN | 0.265811 | 1.514260 | 1.104619 | 0.001942 | 0.002035 | 0.002115 |
| mp_replace_at_c.test | RUN | 0.275393 | 1.554478 | 1.200194 | 0.002046 | 0.001847 | 0.001946 |
| mp_for_each.test | RUN | 0.276665 | 1.152128 | 1.268681 | 0.002096 | 0.001843 | 0.001930 |
| mp_insert.test | RUN | 0.428587 | 3.138829 | 1.673498 | 0.002179 | 0.002116 | 0.002138 |
| mp_insert_2.test | RUN | 0.036684 | 0.074388 | 0.118786 | 0.000707 | 0.000891 | 0.001952 |
| mp_erase.test | RUN | 0.464995 | 3.357355 | 1.924404 | 0.001936 | 0.002218 | 0.002058 |
| mp_erase_2.test | RUN | 0.036176 | 0.075783 | 0.108288 | 0.000948 | 0.000910 | 0.002076 |
| mp_with_index.test | RUN | 0.623333 | 6.897798 | 4.233124 | 0.002947 | 0.002517 | 0.002694 |
| mp_with_index_cx.test | RUN | 0.003785 | 0.023058 | 0.032747 | 0.000971 | 0.000884 | 0.002198 |
| mp_from_sequence.test | RUN | 0.276814 | 1.790855 | 1.143283 | 0.002240 | 0.002074 | 0.002100 |
| mp_from_sequence_2.test | RUN | 0.284508 | 2.096186 | 1.167838 | 0.002052 | 0.002033 | 0.002124 |
| mp_from_sequence_3.test | RUN | 0.234866 | 0.929173 | 0.823757 | 0.001897 | 0.002233 | 0.002036 |
| mp_min_element.test | RUN | 0.228056 | 0.847178 | 0.804488 | 0.002030 | 0.002172 | 0.001804 |
| mp_min_element_2.test | RUN | 0.034775 | 0.072319 | 0.126855 | 0.000764 | 0.000875 | 0.002046 |
| mp_min_element_q.test | RUN | 0.238903 | 0.846782 | 0.789031 | 0.002130 | 0.002012 | 0.001834 |
| mp_min_element_q_2.test | RUN | 0.034404 | 0.072968 | 0.107406 | 0.000838 | 0.000837 | 0.002029 |
| mp_max_element.test | RUN | 0.231175 | 0.866601 | 0.761077 | 0.001812 | 0.002220 | 0.001876 |
| mp_max_element_2.test | RUN | 0.036262 | 0.074886 | 0.124756 | 0.000782 | 0.000721 | 0.001903 |
| mp_max_element_q.test | RUN | 0.240850 | 0.851443 | 0.790079 | 0.002100 | 0.002137 | 0.002164 |
| mp_max_element_q_2.test | RUN | 0.036335 | 0.073779 | 0.115586 | 0.000846 | 0.000956 | 0.001656 |
| mp_nth_element.test | RUN | 0.256296 | 1.203219 | 1.025421 | 0.001912 | 0.002098 | 0.001700 |
| mp_nth_element_q.test | RUN | 0.254084 | 1.179838 | 0.988231 | 0.001753 | 0.001952 | 0.001943 |
| mp_back.test | RUN | 0.247166 | 0.991796 | 0.858319 | 0.001876 | 0.001971 | 0.002039 |
| mp_back_2.test | RUN | 0.033977 | 0.070744 | 0.126390 | 0.000824 | 0.000793 | 0.001954 |
| mp_pop_back.test | RUN | 0.686036 | 6.423134 | 1.866172 | 0.002019 | 0.002087 | 0.001978 |
| mp_pop_back_2.test | RUN | 0.035986 | 0.071720 | 0.114075 | 0.000907 | 0.000853 | 0.002050 |
| mp_flatten.test | RUN | 0.287243 | 2.304881 | 1.289103 | 0.001995 | 0.002119 | 0.001918 |
| mp_rotate_left.test | RUN | 0.291609 | 2.463917 | 1.305786 | 0.001888 | 0.002106 | 0.001799 |
| mp_rotate_right.test | RUN | 0.295193 | 2.464815 | 1.284638 | 0.001966 | 0.002054 | 0.001911 |
| mp_power_set.test | RUN | 0.271880 | 2.357609 | 1.285173 | 0.002116 | 0.002136 | 0.002073 |
| mp_partial_sum.test | RUN | 0.396586 | 3.151995 | 1.448159 | 0.002084 | 0.001894 | 0.002049 |
| mp_iterate.test | RUN | 0.258315 | 0.968203 | 1.038555 | 0.001818 | 0.002181 | 0.002056 |
| mp_pairwise_fold.test | RUN | 0.278278 | 2.169277 | 1.299579 | 0.001948 | 0.002212 | 0.001943 |
| mp_pairwise_fold_q.test | RUN | 0.220901 | 0.647651 | 0.746321 | 0.002058 | 0.001974 | 0.002064 |
| mp_sliding_fold.test | RUN | 0.558568 | 4.154360 | 2.332144 | 0.001999 | 0.002092 | 0.001708 |
| mp_sliding_fold_q.test | RUN | 0.555553 | 4.151179 | 2.334038 | 0.001846 | 0.001856 | 0.002085 |
| mp_intersperse.test | RUN | 0.270923 | 1.582859 | 1.148719 | 0.002116 | 0.002160 | 0.002268 |
| mp_split.test | RUN | 0.400596 | 3.002063 | 1.573161 | 0.002017 | 0.002170 | 0.002086 |
| mp_join.test | RUN | 0.288905 | 2.521607 | 1.379220 | 0.001900 | 0.002136 | 0.002044 |
| integral.test | RUN | 0.232670 | 1.120604 | 0.814542 | 0.002054 | 0.002210 | 0.002206 |
| mp_value.test | RUN | 0.015845 | 0.039011 | 0.059476 | 0.000851 | 0.000773 | 0.002048 |
| mp_identity.test | RUN | 0.224042 | 1.035636 | 0.817588 | 0.001795 | 0.001802 | 0.002138 |
| mp_inherit.test | RUN | 0.216087 | 0.755573 | 0.752720 | 0.002164 | 0.002108 | 0.002109 |
| mp_if.test | RUN | 0.217674 | 0.841718 | 0.736411 | 0.001858 | 0.002078 | 0.002140 |
| mp_if_sf.test | RUN | 0.209701 | 0.639911 | 0.713188 | 0.002012 | 0.002178 | 0.002161 |
| mp_eval_if.test | RUN | 0.215780 | 0.906004 | 0.782959 | 0.002072 | 0.001828 | 0.002004 |
| mp_eval_if_sf.test | RUN | 0.207323 | 0.656492 | 0.703034 | 0.002088 | 0.001875 | 0.002006 |
| mp_valid.test | RUN | 0.208438 | 0.657951 | 0.746179 | 0.001928 | 0.002140 | 0.002018 |
| mp_defer.test | RUN | 0.224793 | 1.108454 | 0.811604 | 0.001970 | 0.002090 | 0.002064 |
| mp_quote.test | RUN | 0.228364 | 1.103992 | 0.902455 | 0.001868 | 0.002210 | 0.001840 |
| mp_invoke_q.test | RUN | 0.242728 | 1.446881 | 0.986371 | 0.001976 | 0.002136 | 0.001963 |
| mp_invoke_q_sf.test | RUN | 0.210666 | 0.657250 | 0.682224 | 0.001794 | 0.002219 | 0.001904 |
| mp_quote_trait.test | RUN | 0.229670 | 1.212986 | 0.854863 | 0.002022 | 0.001613 | 0.002100 |
| mp_cond.test | RUN | 0.221000 | 0.732707 | 0.758056 | 0.001789 | 0.001986 | 0.002116 |
| mp_cond_sf.test | RUN | 0.203177 | 0.648590 | 0.690781 | 0.001979 | 0.001971 | 0.001796 |
| mp_not_fn.test | RUN | 0.205603 | 0.643425 | 0.717976 | 0.001817 | 0.002096 | 0.001698 |
| mp_eval_if_not.test | RUN | 0.212961 | 0.913009 | 0.795121 | 0.001965 | 0.002216 | 0.001940 |
| mp_eval_or.test | RUN | 0.207642 | 0.490004 | 0.732783 | 0.001892 | 0.002104 | 0.002136 |
| mp_compose.test | RUN | 0.231324 | 1.482467 | 0.954999 | 0.002040 | 0.002094 | 0.002016 |
| mp_valid_and_true.test | RUN | 0.211810 | 0.787238 | 0.772489 | 0.001604 | 0.001956 | 0.001764 |
| mp_compose_sf.test | COMPILE | 0.051450 | 0.094500 | 0.166503 | — | — | — |
| integer_sequence.test | RUN | 0.247467 | 1.468758 | 1.043259 | 0.002046 | 0.002080 | 0.002138 |
| tuple_for_each.test | RUN | 0.217751 | 0.559498 | 0.738698 | 0.001807 | 0.001974 | 0.002126 |
| tuple_for_each_cx.test | COMPILE | 0.041209 | 0.084755 | 0.141442 | — | — | — |
| tuple_apply.test | RUN | 0.223751 | 0.561680 | 0.802850 | 0.001870 | 0.001846 | 0.001784 |
| tuple_apply_cx.test | COMPILE | 0.056175 | 0.112490 | 0.195863 | — | — | — |
| construct_from_tuple.test | RUN | 0.227572 | 0.592640 | 0.732698 | 0.002034 | 0.002053 | 0.001950 |
| construct_from_tuple_cx.test | COMPILE | 0.060291 | 0.114596 | 0.176658 | — | — | — |
| tuple_transform.test | RUN | 0.342930 | 1.205302 | 1.525438 | 0.001972 | 0.002027 | 0.001868 |
| tuple_transform_2.test | RUN | 0.305615 | 0.889474 | 1.398342 | 0.002023 | 0.002070 | 0.002184 |
| tuple_transform_cx.test | COMPILE | 0.050478 | 0.110138 | 0.157129 | — | — | — |
| mp_set_contains.test | RUN | 0.214705 | 0.782430 | 0.774595 | 0.002000 | 0.001921 | 0.002112 |
| mp_set_push_back.test | RUN | 0.279472 | 2.359745 | 1.259696 | 0.002006 | 0.002144 | 0.002176 |
| mp_set_push_front.test | RUN | 0.380205 | 2.820295 | 1.455847 | 0.001912 | 0.001975 | 0.001938 |
| mp_is_set.test | RUN | 0.227135 | 0.780515 | 0.783839 | 0.001892 | 0.002082 | 0.002148 |
| mp_set_union.test | RUN | 0.266689 | 2.022974 | 1.235787 | 0.001669 | 0.002026 | 0.002064 |
| mp_set_union_sf.test | RUN | 0.217870 | 0.627765 | 0.703883 | 0.002096 | 0.002122 | 0.002108 |
| mp_set_difference.test | RUN | 0.245688 | 1.561815 | 1.037265 | 0.002086 | 0.002098 | 0.001928 |
| mp_set_difference_sf.test | RUN | 0.216431 | 0.637508 | 0.692981 | 0.001998 | 0.002064 | 0.002118 |
| mp_set_intersection.test | RUN | 0.249540 | 1.552063 | 1.022547 | 0.001850 | 0.002024 | 0.002132 |
| mp_set_intersection_sf.test | RUN | 0.214639 | 0.633995 | 0.703872 | 0.001969 | 0.002172 | 0.002066 |
| mp_all.test | RUN | 0.219486 | 0.784826 | 0.749975 | 0.001864 | 0.001988 | 0.002175 |
| mp_all_2.test | RUN | 0.665876 | 1.624726 | 1.703171 | 0.002100 | 0.002106 | 0.002002 |
| mp_and.test | RUN | 0.223829 | 0.785006 | 0.754372 | 0.002082 | 0.002179 | 0.002084 |
| mp_any.test | RUN | 0.227201 | 0.793280 | 0.731713 | 0.002748 | 0.002134 | 0.001780 |
| mp_any_2.test | RUN | 0.666876 | 1.610146 | 1.711690 | 0.002212 | 0.002020 | 0.001707 |
| mp_or.test | RUN | 0.225373 | 0.769019 | 0.761225 | 0.001940 | 0.001930 | 0.001966 |
| mp_same.test | RUN | 0.430267 | 1.267459 | 1.179840 | 0.001799 | 0.002003 | 0.002118 |
| mp_plus.test | RUN | 0.223555 | 0.918138 | 0.797174 | 0.001810 | 0.002102 | 0.002092 |
| mp_less.test | RUN | 0.224961 | 0.772828 | 0.736623 | 0.002062 | 0.002131 | 0.002058 |
| mp_min.test | RUN | 0.216719 | 0.694621 | 0.745523 | 0.002045 | 0.001964 | 0.002053 |
| mp_max.test | RUN | 0.221998 | 0.783012 | 0.750846 | 0.001568 | 0.001786 | 0.001861 |
| mp_similar.test | RUN | 0.227914 | 0.764279 | 0.777005 | 0.001750 | 0.001956 | 0.002125 |
| mp_map_find.test | RUN | 0.251229 | 1.400511 | 1.008311 | 0.002032 | 0.002009 | 0.002252 |
| mp_map_find_2.test | RUN | 0.234647 | 0.552364 | 0.837971 | 0.001914 | 0.002017 | 0.002241 |
| mp_map_find_3.test | RUN | 0.239248 | 0.549075 | 0.868680 | 0.001980 | 0.002082 | 0.001756 |
| mp_map_find_4.test | RUN | 0.229103 | 0.530001 | 0.790583 | 0.001795 | 0.001822 | 0.002102 |
| mp_map_contains.test | RUN | 0.232857 | 0.793574 | 0.781470 | 0.002041 | 0.002254 | 0.002225 |
| mp_map_insert.test | RUN | 0.296808 | 2.623818 | 1.399345 | 0.001815 | 0.002176 | 0.001681 |
| mp_map_replace.test | RUN | 0.405798 | 2.987015 | 1.607240 | 0.001868 | 0.002189 | 0.001951 |
| mp_map_erase.test | RUN | 0.294676 | 2.236055 | 1.347533 | 0.001894 | 0.002127 | 0.001988 |
| mp_map_update.test | RUN | 0.260526 | 1.468323 | 1.056739 | 0.001819 | 0.002142 | 0.001820 |
| mp_map_update_q.test | RUN | 0.251282 | 1.453829 | 1.061045 | 0.002009 | 0.002124 | 0.002047 |
| mp_map_keys.test | RUN | 0.251450 | 1.273420 | 1.031219 | 0.001718 | 0.002188 | 0.001948 |
| mp_is_map.test | RUN | 0.236667 | 0.801225 | 0.829742 | 0.002004 | 0.002104 | 0.002124 |
| mp_bind.test | RUN | 0.278379 | 2.322962 | 1.218123 | 0.001891 | 0.001854 | 0.002240 |
| mp_bind_q.test | RUN | 0.255631 | 1.449561 | 1.001034 | 0.001913 | 0.002138 | 0.001816 |
| mp_bind_front.test | RUN | 0.247452 | 1.591100 | 0.946641 | 0.001908 | 0.001978 | 0.001694 |
| mp_bind_back.test | RUN | 0.247296 | 1.599744 | 0.984312 | 0.002087 | 0.001971 | 0.001997 |
| mp_lambda.test | RUN | 0.564646 | 4.744380 | 2.433309 | 0.002184 | 0.001570 | 0.001966 |
| mpl.test | RUN | 0.503345 | 1.270985 | 1.978036 | 0.001938 | 0.002026 | 0.001966 |
| mpl_list.test | RUN | 0.280291 | 0.937835 | 0.963930 | 0.001801 | 0.002090 | 0.002044 |
| mpl_tuple.test | RUN | 0.277606 | 0.956745 | 0.954530 | 0.002043 | 0.002253 | 0.002060 |
| version.test | RUN | 0.142606 | 0.343131 | 0.477108 | 0.001956 | 0.002188 | 0.001747 |
| mp11_version.test | RUN | 0.177431 | 0.412290 | 0.586665 | 0.002061 | 0.002066 | 0.001758 |
| list_version.test | RUN | 0.152517 | 0.348888 | 0.514492 | 0.001865 | 0.001794 | 0.001955 |
| algorithm_version.test | RUN | 0.162182 | 0.373230 | 0.552489 | 0.001938 | 0.002138 | 0.001645 |
| integral_version.test | RUN | 0.146004 | 0.340110 | 0.502053 | 0.001966 | 0.001970 | 0.001834 |
| utility_version.test | RUN | 0.148803 | 0.357099 | 0.515688 | 0.001984 | 0.001945 | 0.001734 |
| function_version.test | RUN | 0.149943 | 0.353768 | 0.508079 | 0.001810 | 0.002138 | 0.002068 |
| map_version.test | RUN | 0.164619 | 0.372806 | 0.540996 | 0.001909 | 0.002062 | 0.002015 |
| set_version.test | RUN | 0.153547 | 0.364830 | 0.518197 | 0.001821 | 0.001827 | 0.001857 |
| bind_version.test | RUN | 0.165666 | 0.373384 | 0.554791 | 0.001960 | 0.002196 | 0.001785 |
| integer_sequence_version.test | RUN | 0.142820 | 0.347522 | 0.383932 | 0.002105 | 0.002016 | 0.001510 |
| tuple_version.test | RUN | 0.158607 | 0.382414 | 0.482112 | 0.001678 | 0.002144 | 0.001496 |
| mpl_version.test | RUN | 0.122925 | 0.339160 | 0.472109 | 0.001579 | 0.001620 | 0.001419 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.002×, 1.009× | 1.004× |
| clang | 1.082× | 1.070×, 1.094× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001210s | 0.001202s | 0.001211s | byte equality observed |
| bind_version.test | 10 | 0.001197s | 0.001208s | 0.001197s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001240s | 0.001220s | 0.001185s | byte equality observed |
| function_version.test | 10 | 0.001186s | 0.001227s | 0.001183s | byte equality observed |
| integer_sequence.test | 10 | 0.001195s | 0.001229s | 0.001180s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001199s | 0.001235s | 0.001230s | byte equality observed |
| integral.test | 10 | 0.001202s | 0.001251s | 0.001260s | byte equality observed |
| integral_version.test | 10 | 0.001203s | 0.001197s | 0.001285s | byte equality observed |
| list_version.test | 10 | 0.001203s | 0.001197s | 0.001270s | byte equality observed |
| map_version.test | 10 | 0.001208s | 0.001193s | 0.001281s | byte equality observed |
| mp11_version.test | 10 | 0.001201s | 0.001199s | 0.001286s | byte equality observed |
| mp_all.test | 10 | 0.001220s | 0.001221s | 0.001300s | byte equality observed |
| mp_all_2.test | 10 | 0.001206s | 0.001209s | 0.001279s | byte equality observed |
| mp_all_of.test | 10 | 0.001203s | 0.001231s | 0.001256s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001203s | 0.001221s | 0.001283s | byte equality observed |
| mp_and.test | 10 | 0.001214s | 0.001208s | 0.001300s | byte equality observed |
| mp_any.test | 10 | 0.001197s | 0.001197s | 0.001310s | byte equality observed |
| mp_any_2.test | 10 | 0.001206s | 0.001204s | 0.001319s | byte equality observed |
| mp_any_of.test | 10 | 0.001261s | 0.001213s | 0.001280s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001263s | 0.001314s | 0.001257s | byte equality observed |
| mp_append.test | 10 | 0.001283s | 0.001282s | 0.001292s | byte equality observed |
| mp_append_2.test | 10 | 0.001321s | 0.001316s | 0.001265s | byte equality observed |
| mp_append_3.test | 10 | 0.000623s | 0.000617s | 0.001285s | byte equality observed |
| mp_append_sf.test | 10 | 0.001292s | 0.001295s | 0.001251s | byte equality observed |
| mp_apply_q.test | 10 | 0.001285s | 0.001287s | 0.001252s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001277s | 0.001279s | 0.001234s | byte equality observed |
| mp_assign.test | 10 | 0.001282s | 0.001265s | 0.001263s | byte equality observed |
| mp_assign_2.test | 10 | 0.000622s | 0.000617s | 0.001245s | byte equality observed |
| mp_at.test | 10 | 0.001305s | 0.001288s | 0.001246s | byte equality observed |
| mp_at_2.test | 10 | 0.000608s | 0.000623s | 0.001265s | byte equality observed |
| mp_at_sf.test | 10 | 0.001252s | 0.001275s | 0.001275s | byte equality observed |
| mp_back.test | 10 | 0.001285s | 0.001288s | 0.001273s | byte equality observed |
| mp_back_2.test | 10 | 0.000618s | 0.000611s | 0.001253s | byte equality observed |
| mp_bind.test | 10 | 0.001285s | 0.001295s | 0.001260s | byte equality observed |
| mp_bind_back.test | 10 | 0.001305s | 0.001279s | 0.001288s | byte equality observed |
| mp_bind_front.test | 10 | 0.001283s | 0.001300s | 0.001268s | byte equality observed |
| mp_bind_q.test | 10 | 0.001282s | 0.001288s | 0.001250s | byte equality observed |
| mp_clear.test | 10 | 0.001308s | 0.001317s | 0.001284s | byte equality observed |
| mp_clear_2.test | 10 | 0.000593s | 0.000613s | 0.001259s | byte equality observed |
| mp_compose.test | 10 | 0.001270s | 0.001250s | 0.001278s | byte equality observed |
| mp_cond.test | 10 | 0.001265s | 0.001248s | 0.001304s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001264s | 0.001314s | 0.001242s | byte equality observed |
| mp_contains.test | 10 | 0.001280s | 0.001274s | 0.001283s | byte equality observed |
| mp_copy_if.test | 10 | 0.001266s | 0.001309s | 0.001257s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001267s | 0.001293s | 0.001273s | byte equality observed |
| mp_count.test | 10 | 0.001270s | 0.001279s | 0.001296s | byte equality observed |
| mp_count_if.test | 10 | 0.001265s | 0.001297s | 0.001299s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001278s | 0.001308s | 0.001294s | byte equality observed |
| mp_defer.test | 10 | 0.001294s | 0.001302s | 0.001281s | byte equality observed |
| mp_drop.test | 10 | 0.001301s | 0.001317s | 0.001241s | byte equality observed |
| mp_drop_2.test | 10 | 0.000617s | 0.000604s | 0.001246s | byte equality observed |
| mp_empty.test | 10 | 0.001278s | 0.001306s | 0.001256s | byte equality observed |
| mp_empty_2.test | 10 | 0.000606s | 0.000618s | 0.001238s | byte equality observed |
| mp_erase.test | 10 | 0.001328s | 0.001317s | 0.001266s | byte equality observed |
| mp_erase_2.test | 10 | 0.000610s | 0.000590s | 0.001276s | byte equality observed |
| mp_eval_if.test | 10 | 0.001238s | 0.001290s | 0.001284s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001272s | 0.001273s | 0.001253s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001292s | 0.001253s | 0.001284s | byte equality observed |
| mp_eval_or.test | 10 | 0.001248s | 0.001222s | 0.001319s | byte equality observed |
| mp_fill.test | 10 | 0.001282s | 0.001319s | 0.001274s | byte equality observed |
| mp_fill_2.test | 10 | 0.000607s | 0.000618s | 0.001270s | byte equality observed |
| mp_filter.test | 10 | 0.001248s | 0.001311s | 0.001270s | byte equality observed |
| mp_find.test | 10 | 0.001254s | 0.001272s | 0.001274s | byte equality observed |
| mp_find_if.test | 10 | 0.001268s | 0.001292s | 0.001276s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001253s | 0.001286s | 0.001255s | byte equality observed |
| mp_flatten.test | 10 | 0.001251s | 0.001291s | 0.001301s | byte equality observed |
| mp_fold.test | 10 | 0.001272s | 0.001282s | 0.001277s | byte equality observed |
| mp_fold_q.test | 10 | 0.001294s | 0.001281s | 0.001267s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001249s | 0.001302s | 0.001276s | byte equality observed |
| mp_for_each.test | 10 | 0.001254s | 0.001264s | 0.001312s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001296s | 0.001295s | 0.001257s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001264s | 0.001310s | 0.001287s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001280s | 0.001269s | 0.001270s | byte equality observed |
| mp_front.test | 10 | 0.001302s | 0.001306s | 0.001261s | byte equality observed |
| mp_front_2.test | 10 | 0.000612s | 0.000615s | 0.001266s | byte equality observed |
| mp_identity.test | 10 | 0.001284s | 0.001307s | 0.001248s | byte equality observed |
| mp_if.test | 10 | 0.001263s | 0.001298s | 0.001259s | byte equality observed |
| mp_if_sf.test | 10 | 0.001270s | 0.001265s | 0.001296s | byte equality observed |
| mp_inherit.test | 10 | 0.001296s | 0.001283s | 0.001271s | byte equality observed |
| mp_insert.test | 10 | 0.001321s | 0.001324s | 0.001265s | byte equality observed |
| mp_insert_2.test | 10 | 0.000618s | 0.000613s | 0.001292s | byte equality observed |
| mp_intersperse.test | 10 | 0.001248s | 0.001274s | 0.001266s | byte equality observed |
| mp_invoke_q.test | 5 | 0.001265s | 0.001292s | 0.001329s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001282s | 0.001295s | 0.001256s | byte equality observed |
| mp_iota.test | 10 | 0.001287s | 0.001261s | 0.001264s | byte equality observed |
| mp_iota_2.test | 10 | 0.001271s | 0.001250s | 0.001265s | byte equality observed |
| mp_is_list.test | 10 | 0.001267s | 0.001271s | 0.001262s | byte equality observed |
| mp_is_map.test | 10 | 0.001235s | 0.001304s | 0.001289s | byte equality observed |
| mp_is_set.test | 10 | 0.001293s | 0.001282s | 0.001253s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001244s | 0.001295s | 0.001300s | byte equality observed |
| mp_iterate.test | 10 | 0.001265s | 0.001309s | 0.001280s | byte equality observed |
| mp_join.test | 10 | 0.001259s | 0.001331s | 0.001258s | byte equality observed |
| mp_lambda.test | 10 | 0.001298s | 0.001315s | 0.001245s | byte equality observed |
| mp_less.test | 10 | 0.001266s | 0.001286s | 0.001255s | byte equality observed |
| mp_list_c.test | 10 | 0.001262s | 0.001309s | 0.001242s | byte equality observed |
| mp_list_v.test | 10 | 0.000599s | 0.000621s | 0.001247s | byte equality observed |
| mp_map_contains.test | 10 | 0.001271s | 0.001286s | 0.001251s | byte equality observed |
| mp_map_erase.test | 10 | 0.001254s | 0.001315s | 0.001265s | byte equality observed |
| mp_map_find.test | 10 | 0.001242s | 0.001308s | 0.001259s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001231s | 0.001273s | 0.001248s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001257s | 0.001267s | 0.001270s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001270s | 0.001249s | 0.001266s | byte equality observed |
| mp_map_insert.test | 10 | 0.001263s | 0.001287s | 0.001247s | byte equality observed |
| mp_map_keys.test | 10 | 0.001273s | 0.001306s | 0.001286s | byte equality observed |
| mp_map_replace.test | 10 | 0.001288s | 0.001331s | 0.001244s | byte equality observed |
| mp_map_update.test | 10 | 0.001291s | 0.001286s | 0.001252s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001264s | 0.001294s | 0.001262s | byte equality observed |
| mp_max.test | 10 | 0.001280s | 0.001293s | 0.001261s | byte equality observed |
| mp_max_element.test | 10 | 0.001303s | 0.001305s | 0.001266s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000608s | 0.000606s | 0.001279s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001281s | 0.001300s | 0.001238s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000611s | 0.000614s | 0.001247s | byte equality observed |
| mp_min.test | 10 | 0.001265s | 0.001274s | 0.001262s | byte equality observed |
| mp_min_element.test | 10 | 0.001267s | 0.001266s | 0.001256s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000608s | 0.000619s | 0.001289s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001295s | 0.001338s | 0.001249s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000610s | 0.000606s | 0.001238s | byte equality observed |
| mp_none_of.test | 10 | 0.001248s | 0.001278s | 0.001297s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001247s | 0.001282s | 0.001269s | byte equality observed |
| mp_not_fn.test | 10 | 0.001260s | 0.001295s | 0.001282s | byte equality observed |
| mp_nth_element.test | 10 | 0.001270s | 0.001315s | 0.001278s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001285s | 0.001268s | 0.001246s | byte equality observed |
| mp_or.test | 10 | 0.001278s | 0.001311s | 0.001348s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001258s | 0.001308s | 0.001311s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001286s | 0.001259s | 0.001270s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001304s | 0.001321s | 0.001254s | byte equality observed |
| mp_partition.test | 10 | 0.001279s | 0.001325s | 0.001311s | byte equality observed |
| mp_partition_q.test | 10 | 0.001270s | 0.001281s | 0.001245s | byte equality observed |
| mp_plus.test | 10 | 0.001283s | 0.001294s | 0.001261s | byte equality observed |
| mp_pop_back.test | 10 | 0.001313s | 0.001296s | 0.001277s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000625s | 0.000612s | 0.001201s | byte equality observed |
| mp_pop_front.test | 10 | 0.001320s | 0.001293s | 0.001230s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000609s | 0.000624s | 0.001220s | byte equality observed |
| mp_power_set.test | 10 | 0.001255s | 0.001271s | 0.001256s | byte equality observed |
| mp_product.test | 10 | 0.001256s | 0.001304s | 0.001276s | byte equality observed |
| mp_push_back.test | 10 | 0.001287s | 0.001323s | 0.001249s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000609s | 0.000607s | 0.001267s | byte equality observed |
| mp_push_front.test | 10 | 0.001302s | 0.001307s | 0.001233s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000601s | 0.000611s | 0.001224s | byte equality observed |
| mp_quote.test | 10 | 0.001270s | 0.001282s | 0.001252s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001250s | 0.001288s | 0.001286s | byte equality observed |
| mp_remove.test | 10 | 0.001261s | 0.001272s | 0.001282s | byte equality observed |
| mp_remove_if.test | 10 | 0.001298s | 0.001271s | 0.001291s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001283s | 0.001272s | 0.001252s | byte equality observed |
| mp_rename.test | 10 | 0.001291s | 0.001264s | 0.001287s | byte equality observed |
| mp_rename_2.test | 10 | 0.000616s | 0.000620s | 0.001229s | byte equality observed |
| mp_rename_v.test | 10 | 0.000619s | 0.000608s | 0.001232s | byte equality observed |
| mp_repeat.test | 10 | 0.001293s | 0.001310s | 0.001248s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000612s | 0.000617s | 0.001283s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001255s | 0.001250s | 0.001227s | byte equality observed |
| mp_replace.test | 10 | 0.001286s | 0.001258s | 0.001237s | byte equality observed |
| mp_replace_at.test | 10 | 0.001281s | 0.001297s | 0.001232s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001253s | 0.001286s | 0.001266s | byte equality observed |
| mp_replace_front.test | 10 | 0.001290s | 0.001298s | 0.001249s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000604s | 0.000620s | 0.001230s | byte equality observed |
| mp_replace_if.test | 10 | 0.001291s | 0.001254s | 0.001259s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001284s | 0.001245s | 0.001256s | byte equality observed |
| mp_replace_second.test | 10 | 0.001282s | 0.001306s | 0.001267s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000612s | 0.000607s | 0.001261s | byte equality observed |
| mp_replace_third.test | 10 | 0.001300s | 0.001308s | 0.001253s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000617s | 0.000601s | 0.001255s | byte equality observed |
| mp_reverse.test | 10 | 0.001292s | 0.001271s | 0.001244s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001330s | 0.001261s | 0.001241s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001277s | 0.001276s | 0.001271s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001295s | 0.001279s | 0.001274s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001277s | 0.001279s | 0.001277s | byte equality observed |
| mp_same.test | 10 | 0.001281s | 0.001266s | 0.001250s | byte equality observed |
| mp_second.test | 10 | 0.001298s | 0.001321s | 0.001247s | byte equality observed |
| mp_second_2.test | 10 | 0.000614s | 0.000588s | 0.001276s | byte equality observed |
| mp_set_contains.test | 10 | 0.001266s | 0.001312s | 0.001268s | byte equality observed |
| mp_set_difference.test | 10 | 0.001280s | 0.001306s | 0.001304s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001310s | 0.001265s | 0.001314s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001293s | 0.001296s | 0.001286s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001317s | 0.001298s | 0.001242s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001261s | 0.001263s | 0.001315s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001306s | 0.001289s | 0.001269s | byte equality observed |
| mp_set_union.test | 10 | 0.001286s | 0.001294s | 0.001249s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001294s | 0.001281s | 0.001269s | byte equality observed |
| mp_similar.test | 10 | 0.001264s | 0.001286s | 0.001266s | byte equality observed |
| mp_size.test | 10 | 0.001282s | 0.001293s | 0.001222s | byte equality observed |
| mp_size_2.test | 10 | 0.000612s | 0.000620s | 0.001240s | byte equality observed |
| mp_slice.test | 10 | 0.001314s | 0.001324s | 0.001261s | byte equality observed |
| mp_slice_2.test | 10 | 0.000608s | 0.000604s | 0.001231s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001308s | 0.001305s | 0.001305s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001335s | 0.001324s | 0.001294s | byte equality observed |
| mp_sort.test | 10 | 0.001261s | 0.001291s | 0.001296s | byte equality observed |
| mp_sort_q.test | 10 | 0.001298s | 0.001293s | 0.001278s | byte equality observed |
| mp_split.test | 10 | 0.001293s | 0.001274s | 0.001300s | byte equality observed |
| mp_starts_with.test | 10 | 0.001267s | 0.001276s | 0.001263s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001291s | 0.001313s | 0.001274s | byte equality observed |
| mp_take.test | 10 | 0.001307s | 0.001298s | 0.001297s | byte equality observed |
| mp_take_2.test | 10 | 0.000602s | 0.000608s | 0.001235s | byte equality observed |
| mp_third.test | 10 | 0.001301s | 0.001309s | 0.001270s | byte equality observed |
| mp_third_2.test | 10 | 0.000611s | 0.000608s | 0.001248s | byte equality observed |
| mp_transform.test | 10 | 0.001281s | 0.001313s | 0.001227s | byte equality observed |
| mp_transform_2.test | 10 | 0.001229s | 0.001240s | 0.001256s | byte equality observed |
| mp_transform_front.test | 10 | 0.001304s | 0.001284s | 0.001239s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000603s | 0.000603s | 0.001248s | byte equality observed |
| mp_transform_if.test | 10 | 0.001279s | 0.001263s | 0.001253s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001276s | 0.001265s | 0.001252s | byte equality observed |
| mp_transform_q.test | 10 | 0.001274s | 0.001316s | 0.001253s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001254s | 0.001245s | 0.001291s | byte equality observed |
| mp_transform_second.test | 10 | 0.001308s | 0.001299s | 0.001271s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000602s | 0.000608s | 0.001273s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001290s | 0.001278s | 0.001256s | byte equality observed |
| mp_transform_third.test | 10 | 0.001259s | 0.001279s | 0.001306s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000611s | 0.000615s | 0.001226s | byte equality observed |
| mp_unique.test | 10 | 0.001286s | 0.001292s | 0.001319s | byte equality observed |
| mp_unique_if.test | 10 | 0.001299s | 0.001321s | 0.001293s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001272s | 0.001255s | 0.001271s | byte equality observed |
| mp_valid.test | 10 | 0.001265s | 0.001271s | 0.001246s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001323s | 0.001271s | 0.001258s | byte equality observed |
| mp_value.test | 10 | 0.000609s | 0.000615s | 0.001238s | byte equality observed |
| mp_with_index.test | 10 | 0.001756s | 0.001692s | 0.001622s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000602s | 0.000596s | 0.001233s | byte equality observed |
| mpl.test | 10 | 0.001286s | 0.001285s | 0.001242s | byte equality observed |
| mpl_list.test | 10 | 0.001263s | 0.001262s | 0.001246s | byte equality observed |
| mpl_tuple.test | 10 | 0.001273s | 0.001267s | 0.001233s | byte equality observed |
| mpl_version.test | 10 | 0.001309s | 0.001285s | 0.001269s | byte equality observed |
| set_version.test | 10 | 0.001276s | 0.001240s | 0.001258s | byte equality observed |
| tuple_apply.test | 10 | 0.001271s | 0.001272s | 0.001262s | byte equality observed |
| tuple_for_each.test | 10 | 0.001272s | 0.001236s | 0.001273s | byte equality observed |
| tuple_transform.test | 10 | 0.001266s | 0.001264s | 0.001258s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001280s | 0.001301s | 0.001233s | byte equality observed |
| tuple_version.test | 10 | 0.001297s | 0.001256s | 0.001256s | byte equality observed |
| utility_version.test | 10 | 0.001258s | 0.001239s | 0.001247s | byte equality observed |
| version.test | 10 | 0.001259s | 0.001247s | 0.001260s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
