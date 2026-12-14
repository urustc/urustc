# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.051281 | 0.095528 | 0.174599 | — | — | — |
| complex_h.test | COMPILE | 0.209863 | 0.426082 | 0.806693 | — | — | — |
| mp_size.test | RUN | 0.249941 | 1.317837 | 0.933967 | 0.001449 | 0.001858 | 0.001613 |
| mp_size_2.test | RUN | 0.020447 | 0.047235 | 0.073463 | 0.000898 | 0.000962 | 0.001576 |
| mp_empty.test | RUN | 0.239794 | 0.849184 | 0.826724 | 0.001902 | 0.002142 | 0.001769 |
| mp_empty_2.test | RUN | 0.021399 | 0.051399 | 0.082549 | 0.000887 | 0.000748 | 0.002007 |
| mp_assign.test | RUN | 0.267453 | 1.710090 | 1.081955 | 0.001730 | 0.002144 | 0.001860 |
| mp_assign_2.test | RUN | 0.022276 | 0.049591 | 0.080269 | 0.000797 | 0.000941 | 0.001727 |
| mp_clear.test | RUN | 0.229044 | 0.748013 | 0.920976 | 0.001794 | 0.002015 | 0.001923 |
| mp_clear_2.test | RUN | 0.021715 | 0.048872 | 0.082682 | 0.000719 | 0.000703 | 0.001954 |
| mp_front.test | RUN | 0.234526 | 1.181736 | 1.028337 | 0.001873 | 0.002183 | 0.002029 |
| mp_front_2.test | RUN | 0.020300 | 0.049199 | 0.079629 | 0.000853 | 0.000747 | 0.001760 |
| mp_pop_front.test | RUN | 0.245906 | 1.222348 | 0.992058 | 0.001818 | 0.001767 | 0.001700 |
| mp_pop_front_2.test | RUN | 0.021316 | 0.051044 | 0.084806 | 0.000751 | 0.000903 | 0.001852 |
| mp_second.test | RUN | 0.234063 | 0.790343 | 0.976962 | 0.001684 | 0.002070 | 0.001757 |
| mp_second_2.test | RUN | 0.021486 | 0.047858 | 0.073438 | 0.000785 | 0.000868 | 0.002044 |
| mp_third.test | RUN | 0.228688 | 0.731243 | 0.885023 | 0.001835 | 0.002064 | 0.001725 |
| mp_third_2.test | RUN | 0.018941 | 0.048187 | 0.083847 | 0.000827 | 0.000621 | 0.001708 |
| mp_push_front.test | RUN | 0.296252 | 2.567166 | 1.549148 | 0.001742 | 0.002003 | 0.002046 |
| mp_push_front_2.test | RUN | 0.019906 | 0.046742 | 0.082963 | 0.000751 | 0.000860 | 0.001918 |
| mp_push_back.test | RUN | 0.300859 | 2.574582 | 1.544254 | 0.001830 | 0.001992 | 0.001884 |
| mp_push_back_2.test | RUN | 0.021067 | 0.049835 | 0.073185 | 0.000823 | 0.000830 | 0.002062 |
| mp_rename.test | RUN | 0.287961 | 2.357667 | 1.293633 | 0.001945 | 0.002310 | 0.002159 |
| mp_rename_2.test | RUN | 0.021540 | 0.051262 | 0.082124 | 0.000731 | 0.000940 | 0.002081 |
| mp_append.test | RUN | 0.294217 | 2.671209 | 1.413550 | 0.002050 | 0.001966 | 0.001980 |
| mp_append_2.test | RUN | 0.620621 | 5.930744 | 1.886929 | 0.001832 | 0.002182 | 0.001914 |
| mp_append_3.test | RUN | 0.021523 | 0.053339 | 0.079391 | 0.000832 | 0.000930 | 0.001878 |
| mp_append_sf.test | RUN | 0.235482 | 0.671780 | 0.885180 | 0.001923 | 0.001658 | 0.001953 |
| mp_replace_front.test | RUN | 0.277656 | 1.921609 | 1.107350 | 0.001807 | 0.001860 | 0.001961 |
| mp_replace_front_2.test | RUN | 0.020885 | 0.046740 | 0.082353 | 0.000758 | 0.000825 | 0.002133 |
| mp_replace_second.test | RUN | 0.262105 | 1.257257 | 1.081358 | 0.001683 | 0.001963 | 0.002073 |
| mp_replace_second_2.test | RUN | 0.020254 | 0.050985 | 0.078753 | 0.000674 | 0.000936 | 0.001919 |
| mp_replace_third.test | RUN | 0.255690 | 1.031035 | 1.034800 | 0.001934 | 0.001976 | 0.002015 |
| mp_replace_third_2.test | RUN | 0.021196 | 0.050182 | 0.082023 | 0.000841 | 0.000711 | 0.001862 |
| mp_apply_q.test | RUN | 0.278319 | 2.314045 | 1.338686 | 0.001871 | 0.001948 | 0.002034 |
| mp_apply_q_sf.test | RUN | 0.220876 | 0.719019 | 0.837180 | 0.001984 | 0.002036 | 0.002012 |
| mp_is_list.test | RUN | 0.236183 | 0.820371 | 0.862915 | 0.001938 | 0.001937 | 0.001781 |
| mp_list_c.test | RUN | 0.246477 | 1.002401 | 1.002318 | 0.001878 | 0.002114 | 0.001745 |
| mp_transform_front.test | RUN | 0.268128 | 1.920791 | 1.184379 | 0.002042 | 0.002050 | 0.001938 |
| mp_transform_front_2.test | RUN | 0.020697 | 0.050304 | 0.073628 | 0.000731 | 0.000813 | 0.001668 |
| mp_transform_second.test | RUN | 0.253670 | 1.631650 | 1.033487 | 0.001820 | 0.002207 | 0.001960 |
| mp_transform_second_2.test | RUN | 0.022492 | 0.048396 | 0.082346 | 0.000856 | 0.000902 | 0.001910 |
| mp_transform_third.test | RUN | 0.235785 | 1.266753 | 0.952833 | 0.002000 | 0.001936 | 0.002102 |
| mp_transform_third_2.test | RUN | 0.021385 | 0.049801 | 0.079189 | 0.000694 | 0.000758 | 0.001938 |
| mp_list_v.test | RUN | 0.021531 | 0.048877 | 0.072149 | 0.000753 | 0.000854 | 0.001644 |
| mp_rename_v.test | RUN | 0.019430 | 0.048943 | 0.084332 | 0.000887 | 0.000739 | 0.001895 |
| mp_is_value_list.test | RUN | 0.228415 | 0.526550 | 0.877607 | 0.001816 | 0.002022 | 0.002004 |
| mp_transform.test | RUN | 0.530315 | 3.970616 | 2.412672 | 0.001920 | 0.002178 | 0.001814 |
| mp_transform_2.test | RUN | 0.224181 | 0.512325 | 0.755914 | 0.001832 | 0.001931 | 0.001773 |
| mp_transform_q.test | RUN | 0.510067 | 3.787562 | 2.315886 | 0.001818 | 0.002068 | 0.002107 |
| mp_transform_q_2.test | RUN | 0.557092 | 1.280175 | 2.901168 | 0.002066 | 0.001864 | 0.001778 |
| mp_transform_sf.test | RUN | 0.249183 | 0.716395 | 0.928396 | 0.001912 | 0.001677 | 0.002059 |
| mp_transform_if.test | RUN | 0.291485 | 1.922587 | 1.327385 | 0.001936 | 0.001886 | 0.001958 |
| mp_transform_if_q.test | RUN | 0.301740 | 1.931018 | 1.323628 | 0.002070 | 0.001770 | 0.001661 |
| mp_filter.test | RUN | 0.274635 | 1.160894 | 1.066643 | 0.001866 | 0.001801 | 0.001707 |
| mp_fill.test | RUN | 0.245851 | 0.896557 | 0.964169 | 0.001722 | 0.001976 | 0.001896 |
| mp_fill_2.test | RUN | 0.034730 | 0.073703 | 0.134143 | 0.000767 | 0.000899 | 0.002065 |
| mp_count.test | RUN | 0.471617 | 2.041492 | 1.476078 | 0.001846 | 0.001988 | 0.001686 |
| mp_count_if.test | RUN | 0.479907 | 2.101824 | 1.614255 | 0.001822 | 0.001865 | 0.002020 |
| mp_count_if_q.test | RUN | 0.260910 | 1.388289 | 0.980122 | 0.001797 | 0.001816 | 0.002138 |
| mp_contains.test | RUN | 0.248461 | 0.859170 | 0.920983 | 0.001610 | 0.001984 | 0.002019 |
| mp_starts_with.test | RUN | 0.247674 | 0.869134 | 0.986412 | 0.001467 | 0.002000 | 0.001934 |
| mp_starts_with_sf.test | RUN | 0.244161 | 0.742367 | 0.944450 | 0.001778 | 0.002028 | 0.001638 |
| mp_repeat.test | RUN | 0.344218 | 3.355907 | 1.573625 | 0.002044 | 0.002018 | 0.001585 |
| mp_repeat_2.test | RUN | 0.038297 | 0.074234 | 0.148628 | 0.000788 | 0.000901 | 0.002032 |
| mp_repeat_3.test | RUN | 0.288291 | 0.491450 | 0.865117 | 0.001799 | 0.002014 | 0.001734 |
| mp_product.test | RUN | 0.287563 | 2.061216 | 1.263928 | 0.002028 | 0.002100 | 0.001639 |
| mp_drop.test | RUN | 0.307528 | 2.577210 | 1.398153 | 0.001899 | 0.002124 | 0.002006 |
| mp_drop_2.test | RUN | 0.035416 | 0.082795 | 0.135813 | 0.000776 | 0.000906 | 0.002084 |
| mp_iota.test | RUN | 0.284328 | 2.182513 | 1.258619 | 0.001778 | 0.002076 | 0.001914 |
| mp_iota_2.test | RUN | 0.313323 | 2.617386 | 1.413983 | 0.001749 | 0.002091 | 0.001824 |
| mp_at.test | RUN | 0.264998 | 1.147312 | 1.007833 | 0.001883 | 0.001957 | 0.002026 |
| mp_at_2.test | RUN | 0.039514 | 0.081744 | 0.148627 | 0.000678 | 0.000941 | 0.002004 |
| mp_at_sf.test | RUN | 0.244512 | 0.733941 | 0.908189 | 0.002039 | 0.001984 | 0.001906 |
| mp_take.test | RUN | 0.390422 | 3.332825 | 1.602898 | 0.001783 | 0.001814 | 0.002082 |
| mp_take_2.test | RUN | 0.035032 | 0.077452 | 0.129424 | 0.000873 | 0.000953 | 0.001880 |
| mp_slice.test | RUN | 0.447612 | 3.416823 | 2.091032 | 0.002088 | 0.002086 | 0.001779 |
| mp_slice_2.test | RUN | 0.038703 | 0.082264 | 0.140770 | 0.000774 | 0.000945 | 0.001975 |
| mp_replace.test | RUN | 0.301662 | 1.754602 | 1.351611 | 0.001805 | 0.001936 | 0.002072 |
| mp_replace_if.test | RUN | 0.273191 | 1.528226 | 1.236720 | 0.001988 | 0.001914 | 0.002050 |
| mp_replace_if_q.test | RUN | 0.286036 | 1.566874 | 1.202689 | 0.001884 | 0.002123 | 0.001498 |
| mp_copy_if.test | RUN | 0.283154 | 2.150193 | 1.215908 | 0.001885 | 0.001895 | 0.001962 |
| mp_copy_if_q.test | RUN | 0.291697 | 2.165784 | 1.205201 | 0.001903 | 0.001922 | 0.002044 |
| mp_remove.test | RUN | 0.276482 | 1.482158 | 1.242770 | 0.001929 | 0.002218 | 0.001902 |
| mp_remove_if.test | RUN | 0.289966 | 2.286815 | 1.269738 | 0.001865 | 0.002002 | 0.002060 |
| mp_remove_if_q.test | RUN | 0.288063 | 2.270074 | 1.290727 | 0.001944 | 0.001929 | 0.002024 |
| mp_partition.test | RUN | 0.295605 | 2.114192 | 1.363459 | 0.001710 | 0.002138 | 0.002032 |
| mp_partition_q.test | RUN | 0.296952 | 2.131661 | 1.365740 | 0.001870 | 0.002214 | 0.001769 |
| mp_sort.test | RUN | 0.269611 | 1.558113 | 1.207085 | 0.001802 | 0.001965 | 0.002080 |
| mp_sort_q.test | RUN | 0.277984 | 1.529504 | 1.204514 | 0.001943 | 0.002052 | 0.001926 |
| mp_find.test | RUN | 0.273640 | 1.671887 | 1.074561 | 0.001748 | 0.001980 | 0.001894 |
| mp_find_if.test | RUN | 0.270746 | 1.534401 | 0.997664 | 0.001878 | 0.001929 | 0.001832 |
| mp_find_if_q.test | RUN | 0.286007 | 1.748165 | 1.245903 | 0.001889 | 0.002086 | 0.001451 |
| mp_reverse.test | RUN | 0.517795 | 4.427289 | 2.250983 | 0.001910 | 0.002090 | 0.002148 |
| mp_fold.test | RUN | 0.929199 | 3.440701 | 5.521732 | 0.001533 | 0.002090 | 0.001699 |
| mp_fold_q.test | RUN | 0.280659 | 1.559750 | 1.181420 | 0.001613 | 0.002150 | 0.002070 |
| mp_fold_q_sf.test | RUN | 0.243524 | 0.718470 | 0.944277 | 0.001826 | 0.001994 | 0.002073 |
| mp_reverse_fold.test | RUN | 0.443384 | 3.268204 | 1.636640 | 0.001920 | 0.001718 | 0.001732 |
| mp_reverse_fold_q.test | RUN | 0.277702 | 1.838001 | 1.207971 | 0.002039 | 0.001878 | 0.001589 |
| mp_unique.test | RUN | 0.275530 | 1.656107 | 1.208926 | 0.001636 | 0.001882 | 0.002076 |
| mp_unique_if.test | RUN | 0.452161 | 3.427728 | 1.828888 | 0.001715 | 0.002042 | 0.002153 |
| mp_unique_if_q.test | RUN | 0.423786 | 3.428148 | 1.532191 | 0.001728 | 0.002140 | 0.002062 |
| mp_all_of.test | RUN | 0.683122 | 1.844337 | 1.981311 | 0.001968 | 0.001922 | 0.002018 |
| mp_all_of_q.test | RUN | 0.252478 | 0.813567 | 0.883634 | 0.001912 | 0.001962 | 0.002093 |
| mp_any_of.test | RUN | 0.684512 | 1.914775 | 1.967563 | 0.001969 | 0.001940 | 0.002010 |
| mp_any_of_q.test | RUN | 0.239871 | 0.801199 | 0.926567 | 0.001918 | 0.001822 | 0.002129 |
| mp_none_of.test | RUN | 0.677068 | 1.899561 | 1.991142 | 0.001957 | 0.002032 | 0.002064 |
| mp_none_of_q.test | RUN | 0.228224 | 0.823292 | 0.954212 | 0.002052 | 0.001933 | 0.002029 |
| mp_replace_at.test | RUN | 0.272418 | 1.699941 | 1.281620 | 0.001824 | 0.001869 | 0.002181 |
| mp_replace_at_c.test | RUN | 0.298816 | 1.712223 | 1.331681 | 0.001714 | 0.001830 | 0.002086 |
| mp_for_each.test | RUN | 0.287514 | 1.202503 | 1.522977 | 0.001811 | 0.001797 | 0.001810 |
| mp_insert.test | RUN | 0.430245 | 3.366143 | 1.889249 | 0.002098 | 0.002016 | 0.001943 |
| mp_insert_2.test | RUN | 0.039409 | 0.072140 | 0.145255 | 0.000784 | 0.000824 | 0.002144 |
| mp_erase.test | RUN | 0.473498 | 3.560738 | 2.195147 | 0.002060 | 0.001984 | 0.002072 |
| mp_erase_2.test | RUN | 0.036957 | 0.078501 | 0.127511 | 0.000880 | 0.000931 | 0.001600 |
| mp_with_index.test | RUN | 0.635297 | 7.280102 | 4.831052 | 0.002706 | 0.002299 | 0.002424 |
| mp_with_index_cx.test | RUN | 0.003567 | 0.022781 | 0.030644 | 0.000856 | 0.000981 | 0.002148 |
| mp_from_sequence.test | RUN | 0.290858 | 1.926930 | 1.378417 | 0.001625 | 0.002003 | 0.001865 |
| mp_from_sequence_2.test | RUN | 0.305035 | 2.251247 | 1.361845 | 0.001950 | 0.002072 | 0.001958 |
| mp_from_sequence_3.test | RUN | 0.246806 | 1.016472 | 1.050844 | 0.001775 | 0.002040 | 0.001659 |
| mp_min_element.test | RUN | 0.255737 | 0.907635 | 0.914230 | 0.001896 | 0.001887 | 0.002016 |
| mp_min_element_2.test | RUN | 0.036450 | 0.079706 | 0.147900 | 0.000691 | 0.000989 | 0.001953 |
| mp_min_element_q.test | RUN | 0.257950 | 0.928397 | 0.923735 | 0.001858 | 0.002068 | 0.001740 |
| mp_min_element_q_2.test | RUN | 0.039085 | 0.081056 | 0.134904 | 0.000724 | 0.000855 | 0.002072 |
| mp_max_element.test | RUN | 0.255484 | 0.933856 | 0.908124 | 0.001843 | 0.002106 | 0.002088 |
| mp_max_element_2.test | RUN | 0.041784 | 0.078752 | 0.145458 | 0.000809 | 0.000881 | 0.001930 |
| mp_max_element_q.test | RUN | 0.248010 | 0.931898 | 0.939484 | 0.002038 | 0.001929 | 0.002090 |
| mp_max_element_q_2.test | RUN | 0.034925 | 0.078705 | 0.131688 | 0.000792 | 0.000891 | 0.001852 |
| mp_nth_element.test | RUN | 0.276985 | 1.261389 | 1.161120 | 0.001784 | 0.001704 | 0.001857 |
| mp_nth_element_q.test | RUN | 0.274449 | 1.274688 | 1.143272 | 0.001741 | 0.002018 | 0.001788 |
| mp_back.test | RUN | 0.266247 | 1.075664 | 1.095230 | 0.001860 | 0.001908 | 0.001899 |
| mp_back_2.test | RUN | 0.039615 | 0.077290 | 0.142937 | 0.000669 | 0.000787 | 0.001771 |
| mp_pop_back.test | RUN | 0.691618 | 6.793598 | 2.104090 | 0.002077 | 0.001872 | 0.001651 |
| mp_pop_back_2.test | RUN | 0.037662 | 0.075904 | 0.148955 | 0.000890 | 0.000829 | 0.002028 |
| mp_flatten.test | RUN | 0.320824 | 2.441539 | 1.508461 | 0.001972 | 0.002066 | 0.002008 |
| mp_rotate_left.test | RUN | 0.312669 | 2.612364 | 1.473177 | 0.001763 | 0.001993 | 0.002007 |
| mp_rotate_right.test | RUN | 0.310732 | 2.627444 | 1.492880 | 0.001956 | 0.001999 | 0.001503 |
| mp_power_set.test | RUN | 0.296430 | 2.501304 | 1.493788 | 0.002062 | 0.001954 | 0.002032 |
| mp_partial_sum.test | RUN | 0.411853 | 3.364744 | 1.708634 | 0.002008 | 0.002008 | 0.002108 |
| mp_iterate.test | RUN | 0.278353 | 1.047396 | 1.215501 | 0.001637 | 0.002040 | 0.001885 |
| mp_pairwise_fold.test | RUN | 0.303032 | 2.291532 | 1.480139 | 0.001943 | 0.002255 | 0.001973 |
| mp_pairwise_fold_q.test | RUN | 0.241408 | 0.695428 | 0.907916 | 0.002132 | 0.001990 | 0.002113 |
| mp_sliding_fold.test | RUN | 0.578699 | 4.377105 | 2.651570 | 0.001615 | 0.002019 | 0.001928 |
| mp_sliding_fold_q.test | RUN | 0.571213 | 4.390564 | 2.698113 | 0.002041 | 0.001766 | 0.001822 |
| mp_intersperse.test | RUN | 0.299469 | 1.676042 | 1.346446 | 0.001972 | 0.002040 | 0.002052 |
| mp_split.test | RUN | 0.412967 | 3.207931 | 1.860597 | 0.002060 | 0.002368 | 0.001829 |
| mp_join.test | RUN | 0.320027 | 2.687018 | 1.580752 | 0.001908 | 0.002180 | 0.002098 |
| integral.test | RUN | 0.253245 | 1.214660 | 0.999071 | 0.001931 | 0.002216 | 0.002036 |
| mp_value.test | RUN | 0.015889 | 0.041694 | 0.062741 | 0.000841 | 0.000871 | 0.001883 |
| mp_identity.test | RUN | 0.233381 | 1.122288 | 0.984556 | 0.002000 | 0.002046 | 0.002053 |
| mp_inherit.test | RUN | 0.237509 | 0.814003 | 0.869594 | 0.001924 | 0.001992 | 0.002068 |
| mp_if.test | RUN | 0.234246 | 0.894376 | 0.912535 | 0.002024 | 0.001924 | 0.001907 |
| mp_if_sf.test | RUN | 0.228220 | 0.678853 | 0.829703 | 0.001959 | 0.001976 | 0.001909 |
| mp_eval_if.test | RUN | 0.238111 | 0.977313 | 0.933691 | 0.001862 | 0.001737 | 0.001734 |
| mp_eval_if_sf.test | RUN | 0.228602 | 0.700746 | 0.818790 | 0.001949 | 0.002008 | 0.001662 |
| mp_valid.test | RUN | 0.240900 | 0.716373 | 0.899605 | 0.002054 | 0.001922 | 0.002101 |
| mp_defer.test | RUN | 0.245316 | 1.170843 | 1.032082 | 0.001874 | 0.002006 | 0.002159 |
| mp_quote.test | RUN | 0.253490 | 1.184018 | 1.079841 | 0.001802 | 0.002188 | 0.001798 |
| mp_invoke_q.test | RUN | 0.267307 | 1.532605 | 1.136574 | 0.001816 | 0.002216 | 0.001874 |
| mp_invoke_q_sf.test | RUN | 0.228497 | 0.694167 | 0.879556 | 0.001972 | 0.002074 | 0.002040 |
| mp_quote_trait.test | RUN | 0.246292 | 1.276311 | 1.013636 | 0.001778 | 0.001999 | 0.001981 |
| mp_cond.test | RUN | 0.234664 | 0.803186 | 0.927830 | 0.001896 | 0.001957 | 0.001759 |
| mp_cond_sf.test | RUN | 0.232259 | 0.701316 | 0.883631 | 0.001812 | 0.002099 | 0.001712 |
| mp_not_fn.test | RUN | 0.230782 | 0.695620 | 0.815502 | 0.001845 | 0.002154 | 0.002006 |
| mp_eval_if_not.test | RUN | 0.233233 | 0.972626 | 0.940265 | 0.001756 | 0.001792 | 0.001990 |
| mp_eval_or.test | RUN | 0.225118 | 0.556659 | 0.890140 | 0.001779 | 0.001954 | 0.002045 |
| mp_compose.test | RUN | 0.261349 | 1.568573 | 1.127207 | 0.002002 | 0.001957 | 0.002085 |
| mp_valid_and_true.test | RUN | 0.238211 | 0.833350 | 0.844656 | 0.002096 | 0.002028 | 0.001791 |
| mp_compose_sf.test | COMPILE | 0.053777 | 0.098150 | 0.220459 | — | — | — |
| integer_sequence.test | RUN | 0.270621 | 1.559668 | 1.210017 | 0.001950 | 0.002196 | 0.001915 |
| tuple_for_each.test | RUN | 0.242030 | 0.615684 | 0.922647 | 0.001828 | 0.001736 | 0.002108 |
| tuple_for_each_cx.test | COMPILE | 0.046923 | 0.088044 | 0.162170 | — | — | — |
| tuple_apply.test | RUN | 0.238609 | 0.608422 | 0.946265 | 0.002041 | 0.002112 | 0.001650 |
| tuple_apply_cx.test | COMPILE | 0.059648 | 0.117346 | 0.227578 | — | — | — |
| construct_from_tuple.test | RUN | 0.234832 | 0.644711 | 0.889249 | 0.001914 | 0.002006 | 0.001879 |
| construct_from_tuple_cx.test | COMPILE | 0.065939 | 0.127044 | 0.190624 | — | — | — |
| tuple_transform.test | RUN | 0.379313 | 1.274677 | 1.804488 | 0.001894 | 0.002058 | 0.001590 |
| tuple_transform_2.test | RUN | 0.335123 | 0.958630 | 1.682451 | 0.001784 | 0.001762 | 0.001805 |
| tuple_transform_cx.test | COMPILE | 0.060107 | 0.122777 | 0.217639 | — | — | — |
| mp_set_contains.test | RUN | 0.242815 | 0.847698 | 0.952822 | 0.001927 | 0.001884 | 0.002074 |
| mp_set_push_back.test | RUN | 0.306734 | 2.546287 | 1.521694 | 0.001973 | 0.001770 | 0.002160 |
| mp_set_push_front.test | RUN | 0.387335 | 3.004281 | 1.699364 | 0.001834 | 0.002020 | 0.001718 |
| mp_is_set.test | RUN | 0.243284 | 0.833045 | 0.888098 | 0.001827 | 0.002048 | 0.002112 |
| mp_set_union.test | RUN | 0.303073 | 2.146637 | 1.431525 | 0.001865 | 0.002172 | 0.002072 |
| mp_set_union_sf.test | RUN | 0.230439 | 0.668343 | 0.846575 | 0.001918 | 0.001868 | 0.002118 |
| mp_set_difference.test | RUN | 0.274581 | 1.681313 | 1.190871 | 0.002090 | 0.001906 | 0.001795 |
| mp_set_difference_sf.test | RUN | 0.228919 | 0.681403 | 0.888794 | 0.001840 | 0.002140 | 0.001926 |
| mp_set_intersection.test | RUN | 0.271045 | 1.679139 | 1.238039 | 0.001605 | 0.002194 | 0.002090 |
| mp_set_intersection_sf.test | RUN | 0.226176 | 0.696499 | 0.849701 | 0.002023 | 0.002086 | 0.001933 |
| mp_all.test | RUN | 0.237426 | 0.821435 | 0.871571 | 0.001956 | 0.001968 | 0.002078 |
| mp_all_2.test | RUN | 0.671517 | 1.729500 | 2.011852 | 0.001972 | 0.001927 | 0.001798 |
| mp_and.test | RUN | 0.229203 | 0.808848 | 0.874531 | 0.001758 | 0.001918 | 0.001762 |
| mp_any.test | RUN | 0.227184 | 0.843790 | 0.905988 | 0.001802 | 0.002132 | 0.001932 |
| mp_any_2.test | RUN | 0.672643 | 1.731740 | 1.914079 | 0.001684 | 0.002062 | 0.001837 |
| mp_or.test | RUN | 0.227371 | 0.783532 | 0.942912 | 0.001905 | 0.001883 | 0.001859 |
| mp_same.test | RUN | 0.463288 | 1.368583 | 1.443140 | 0.001868 | 0.001837 | 0.001747 |
| mp_plus.test | RUN | 0.229598 | 0.967770 | 0.943703 | 0.001595 | 0.001828 | 0.002228 |
| mp_less.test | RUN | 0.234774 | 0.828055 | 0.860203 | 0.001914 | 0.001806 | 0.002086 |
| mp_min.test | RUN | 0.231822 | 0.763798 | 0.854350 | 0.001853 | 0.002189 | 0.001841 |
| mp_max.test | RUN | 0.236830 | 0.854851 | 0.933728 | 0.001752 | 0.002086 | 0.001795 |
| mp_similar.test | RUN | 0.246072 | 0.824267 | 0.913511 | 0.001721 | 0.002154 | 0.001789 |
| mp_map_find.test | RUN | 0.264344 | 1.515814 | 1.170151 | 0.002014 | 0.001868 | 0.002081 |
| mp_map_find_2.test | RUN | 0.255793 | 0.597977 | 1.019669 | 0.001795 | 0.002166 | 0.002208 |
| mp_map_find_3.test | RUN | 0.259518 | 0.594647 | 1.025447 | 0.001718 | 0.001764 | 0.002132 |
| mp_map_find_4.test | RUN | 0.246510 | 0.569043 | 0.948616 | 0.001734 | 0.001954 | 0.002048 |
| mp_map_contains.test | RUN | 0.247203 | 0.860179 | 0.906967 | 0.002086 | 0.002045 | 0.002076 |
| mp_map_insert.test | RUN | 0.323377 | 2.816082 | 1.596822 | 0.001704 | 0.002004 | 0.002072 |
| mp_map_replace.test | RUN | 0.414114 | 3.159207 | 1.845006 | 0.001790 | 0.002101 | 0.001880 |
| mp_map_erase.test | RUN | 0.323260 | 2.366810 | 1.552060 | 0.001734 | 0.002007 | 0.001673 |
| mp_map_update.test | RUN | 0.275822 | 1.537946 | 1.241412 | 0.001925 | 0.002108 | 0.001919 |
| mp_map_update_q.test | RUN | 0.280573 | 1.570407 | 1.211153 | 0.001789 | 0.001854 | 0.001904 |
| mp_map_keys.test | RUN | 0.269130 | 1.392377 | 1.198289 | 0.001879 | 0.001812 | 0.001575 |
| mp_is_map.test | RUN | 0.259450 | 0.861565 | 1.009153 | 0.001807 | 0.001860 | 0.001777 |
| mp_bind.test | RUN | 0.299750 | 2.457880 | 1.407645 | 0.002046 | 0.001739 | 0.002039 |
| mp_bind_q.test | RUN | 0.269836 | 1.538204 | 1.154653 | 0.001875 | 0.002013 | 0.002048 |
| mp_bind_front.test | RUN | 0.273878 | 1.682693 | 1.152571 | 0.001866 | 0.001843 | 0.001591 |
| mp_bind_back.test | RUN | 0.275294 | 1.701183 | 1.156582 | 0.001804 | 0.001798 | 0.002005 |
| mp_lambda.test | RUN | 0.582315 | 4.930066 | 2.782279 | 0.001937 | 0.001499 | 0.001998 |
| mpl.test | RUN | 0.529322 | 1.382798 | 2.276627 | 0.002110 | 0.001958 | 0.001992 |
| mpl_list.test | RUN | 0.304357 | 1.017906 | 1.139884 | 0.001878 | 0.001595 | 0.001848 |
| mpl_tuple.test | RUN | 0.307426 | 1.020350 | 1.121377 | 0.001756 | 0.001756 | 0.001911 |
| version.test | RUN | 0.149788 | 0.383620 | 0.590095 | 0.002120 | 0.001884 | 0.001712 |
| mp11_version.test | RUN | 0.195252 | 0.442883 | 0.644080 | 0.001839 | 0.001972 | 0.002170 |
| list_version.test | RUN | 0.166196 | 0.397671 | 0.555672 | 0.001724 | 0.001931 | 0.002064 |
| algorithm_version.test | RUN | 0.176028 | 0.413414 | 0.640015 | 0.002058 | 0.001436 | 0.001863 |
| integral_version.test | RUN | 0.154852 | 0.379956 | 0.596528 | 0.001848 | 0.001812 | 0.001743 |
| utility_version.test | RUN | 0.162356 | 0.392235 | 0.547076 | 0.001848 | 0.001889 | 0.001680 |
| function_version.test | RUN | 0.161128 | 0.390905 | 0.587376 | 0.001734 | 0.001948 | 0.002014 |
| map_version.test | RUN | 0.177329 | 0.411760 | 0.637423 | 0.002181 | 0.001936 | 0.002052 |
| set_version.test | RUN | 0.163746 | 0.402525 | 0.625612 | 0.001853 | 0.002162 | 0.001884 |
| bind_version.test | RUN | 0.176319 | 0.413344 | 0.667063 | 0.001997 | 0.002024 | 0.001727 |
| integer_sequence_version.test | RUN | 0.158792 | 0.381181 | 0.517179 | 0.001394 | 0.001760 | 0.002209 |
| tuple_version.test | RUN | 0.171669 | 0.414703 | 0.419738 | 0.001650 | 0.001544 | 0.001419 |
| mpl_version.test | RUN | 0.129463 | 0.320479 | 0.513739 | 0.001496 | 0.001394 | 0.001470 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.991× | 0.997×, 0.986× | 0.993× |
| clang | 1.082× | 1.080×, 1.083× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001117s | 0.001106s | 0.001110s | byte equality observed |
| bind_version.test | 10 | 0.001125s | 0.001099s | 0.001130s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001133s | 0.001106s | 0.001172s | byte equality observed |
| function_version.test | 10 | 0.001125s | 0.001105s | 0.001217s | byte equality observed |
| integer_sequence.test | 10 | 0.001124s | 0.001105s | 0.001240s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001118s | 0.001097s | 0.001216s | byte equality observed |
| integral.test | 10 | 0.001117s | 0.001102s | 0.001193s | byte equality observed |
| integral_version.test | 10 | 0.001115s | 0.001096s | 0.001253s | byte equality observed |
| list_version.test | 10 | 0.001120s | 0.001119s | 0.001268s | byte equality observed |
| map_version.test | 10 | 0.001121s | 0.001133s | 0.001237s | byte equality observed |
| mp11_version.test | 10 | 0.001138s | 0.001108s | 0.001230s | byte equality observed |
| mp_all.test | 10 | 0.001175s | 0.001136s | 0.001168s | byte equality observed |
| mp_all_2.test | 10 | 0.001179s | 0.001112s | 0.001196s | byte equality observed |
| mp_all_of.test | 10 | 0.001222s | 0.001129s | 0.001180s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001231s | 0.001135s | 0.001274s | byte equality observed |
| mp_and.test | 10 | 0.001214s | 0.001128s | 0.001206s | byte equality observed |
| mp_any.test | 10 | 0.001240s | 0.001120s | 0.001211s | byte equality observed |
| mp_any_2.test | 10 | 0.001230s | 0.001132s | 0.001200s | byte equality observed |
| mp_any_of.test | 10 | 0.001242s | 0.001136s | 0.001192s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001258s | 0.001131s | 0.001232s | byte equality observed |
| mp_append.test | 10 | 0.001232s | 0.001139s | 0.001252s | byte equality observed |
| mp_append_2.test | 10 | 0.001250s | 0.001142s | 0.001177s | byte equality observed |
| mp_append_3.test | 10 | 0.000580s | 0.000553s | 0.001270s | byte equality observed |
| mp_append_sf.test | 10 | 0.001258s | 0.001144s | 0.001187s | byte equality observed |
| mp_apply_q.test | 10 | 0.001213s | 0.001151s | 0.001259s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001234s | 0.001194s | 0.001201s | byte equality observed |
| mp_assign.test | 10 | 0.001229s | 0.001222s | 0.001184s | byte equality observed |
| mp_assign_2.test | 10 | 0.000580s | 0.000565s | 0.001166s | byte equality observed |
| mp_at.test | 10 | 0.001239s | 0.001270s | 0.001210s | byte equality observed |
| mp_at_2.test | 10 | 0.000574s | 0.000577s | 0.001250s | byte equality observed |
| mp_at_sf.test | 10 | 0.001217s | 0.001193s | 0.001210s | byte equality observed |
| mp_back.test | 10 | 0.001269s | 0.001244s | 0.001184s | byte equality observed |
| mp_back_2.test | 10 | 0.000585s | 0.000598s | 0.001229s | byte equality observed |
| mp_bind.test | 10 | 0.001220s | 0.001217s | 0.001226s | byte equality observed |
| mp_bind_back.test | 10 | 0.001181s | 0.001228s | 0.001227s | byte equality observed |
| mp_bind_front.test | 10 | 0.001216s | 0.001245s | 0.001193s | byte equality observed |
| mp_bind_q.test | 10 | 0.001226s | 0.001255s | 0.001220s | byte equality observed |
| mp_clear.test | 10 | 0.001258s | 0.001235s | 0.001238s | byte equality observed |
| mp_clear_2.test | 10 | 0.000580s | 0.000587s | 0.001206s | byte equality observed |
| mp_compose.test | 10 | 0.001204s | 0.001283s | 0.001170s | byte equality observed |
| mp_cond.test | 10 | 0.001214s | 0.001241s | 0.001183s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001243s | 0.001241s | 0.001221s | byte equality observed |
| mp_contains.test | 10 | 0.001218s | 0.001223s | 0.001256s | byte equality observed |
| mp_copy_if.test | 10 | 0.001214s | 0.001257s | 0.001277s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001245s | 0.001240s | 0.001222s | byte equality observed |
| mp_count.test | 10 | 0.001210s | 0.001212s | 0.001195s | byte equality observed |
| mp_count_if.test | 10 | 0.001223s | 0.001243s | 0.001294s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001236s | 0.001238s | 0.001198s | byte equality observed |
| mp_defer.test | 10 | 0.001225s | 0.001222s | 0.001244s | byte equality observed |
| mp_drop.test | 10 | 0.001218s | 0.001278s | 0.001250s | byte equality observed |
| mp_drop_2.test | 10 | 0.000571s | 0.000570s | 0.001164s | byte equality observed |
| mp_empty.test | 10 | 0.001221s | 0.001239s | 0.001169s | byte equality observed |
| mp_empty_2.test | 10 | 0.000566s | 0.000571s | 0.001243s | byte equality observed |
| mp_erase.test | 10 | 0.001246s | 0.001245s | 0.001223s | byte equality observed |
| mp_erase_2.test | 10 | 0.000580s | 0.000589s | 0.001188s | byte equality observed |
| mp_eval_if.test | 10 | 0.001186s | 0.001232s | 0.001185s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001225s | 0.001221s | 0.001254s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001237s | 0.001209s | 0.001187s | byte equality observed |
| mp_eval_or.test | 10 | 0.001241s | 0.001231s | 0.001203s | byte equality observed |
| mp_fill.test | 10 | 0.001238s | 0.001254s | 0.001216s | byte equality observed |
| mp_fill_2.test | 10 | 0.000580s | 0.000569s | 0.001200s | byte equality observed |
| mp_filter.test | 10 | 0.001216s | 0.001210s | 0.001215s | byte equality observed |
| mp_find.test | 10 | 0.001206s | 0.001205s | 0.001185s | byte equality observed |
| mp_find_if.test | 10 | 0.001205s | 0.001236s | 0.001219s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001250s | 0.001287s | 0.001267s | byte equality observed |
| mp_flatten.test | 10 | 0.001197s | 0.001216s | 0.001233s | byte equality observed |
| mp_fold.test | 10 | 0.001265s | 0.001259s | 0.001178s | byte equality observed |
| mp_fold_q.test | 10 | 0.001242s | 0.001238s | 0.001222s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001239s | 0.001228s | 0.001255s | byte equality observed |
| mp_for_each.test | 10 | 0.001195s | 0.001218s | 0.001250s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001228s | 0.001206s | 0.001226s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001213s | 0.001201s | 0.001197s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001247s | 0.001193s | 0.001213s | byte equality observed |
| mp_front.test | 10 | 0.001227s | 0.001216s | 0.001194s | byte equality observed |
| mp_front_2.test | 10 | 0.000588s | 0.000578s | 0.001182s | byte equality observed |
| mp_identity.test | 10 | 0.001188s | 0.001185s | 0.001202s | byte equality observed |
| mp_if.test | 10 | 0.001194s | 0.001201s | 0.001221s | byte equality observed |
| mp_if_sf.test | 10 | 0.001197s | 0.001223s | 0.001196s | byte equality observed |
| mp_inherit.test | 10 | 0.001268s | 0.001201s | 0.001273s | byte equality observed |
| mp_insert.test | 10 | 0.001268s | 0.001254s | 0.001163s | byte equality observed |
| mp_insert_2.test | 10 | 0.000566s | 0.000580s | 0.001265s | byte equality observed |
| mp_intersperse.test | 10 | 0.001232s | 0.001233s | 0.001214s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001224s | 0.001211s | 0.001219s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001241s | 0.001218s | 0.001223s | byte equality observed |
| mp_iota.test | 10 | 0.001238s | 0.001255s | 0.001235s | byte equality observed |
| mp_iota_2.test | 10 | 0.001215s | 0.001276s | 0.001277s | byte equality observed |
| mp_is_list.test | 10 | 0.001258s | 0.001258s | 0.001197s | byte equality observed |
| mp_is_map.test | 10 | 0.001225s | 0.001229s | 0.001214s | byte equality observed |
| mp_is_set.test | 10 | 0.001210s | 0.001224s | 0.001249s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001186s | 0.001215s | 0.001217s | byte equality observed |
| mp_iterate.test | 10 | 0.001221s | 0.001242s | 0.001206s | byte equality observed |
| mp_join.test | 10 | 0.001281s | 0.001259s | 0.001264s | byte equality observed |
| mp_lambda.test | 10 | 0.001250s | 0.001237s | 0.001205s | byte equality observed |
| mp_less.test | 10 | 0.001225s | 0.001209s | 0.001209s | byte equality observed |
| mp_list_c.test | 10 | 0.001238s | 0.001240s | 0.001253s | byte equality observed |
| mp_list_v.test | 10 | 0.000572s | 0.000570s | 0.001140s | byte equality observed |
| mp_map_contains.test | 10 | 0.001213s | 0.001191s | 0.001217s | byte equality observed |
| mp_map_erase.test | 10 | 0.001234s | 0.001230s | 0.001234s | byte equality observed |
| mp_map_find.test | 10 | 0.001216s | 0.001190s | 0.001207s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001254s | 0.001193s | 0.001180s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001230s | 0.001196s | 0.001185s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001213s | 0.001178s | 0.001190s | byte equality observed |
| mp_map_insert.test | 10 | 0.001211s | 0.001240s | 0.001211s | byte equality observed |
| mp_map_keys.test | 10 | 0.001251s | 0.001213s | 0.001211s | byte equality observed |
| mp_map_replace.test | 10 | 0.001241s | 0.001253s | 0.001202s | byte equality observed |
| mp_map_update.test | 10 | 0.001201s | 0.001211s | 0.001198s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001224s | 0.001213s | 0.001180s | byte equality observed |
| mp_max.test | 10 | 0.001226s | 0.001252s | 0.001197s | byte equality observed |
| mp_max_element.test | 10 | 0.001217s | 0.001249s | 0.001195s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000590s | 0.000592s | 0.001174s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001224s | 0.001251s | 0.001214s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000580s | 0.000566s | 0.001171s | byte equality observed |
| mp_min.test | 10 | 0.001200s | 0.001205s | 0.001251s | byte equality observed |
| mp_min_element.test | 10 | 0.001231s | 0.001221s | 0.001240s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000581s | 0.000579s | 0.001189s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001235s | 0.001230s | 0.001204s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000568s | 0.000572s | 0.001181s | byte equality observed |
| mp_none_of.test | 10 | 0.001203s | 0.001236s | 0.001188s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001210s | 0.001217s | 0.001189s | byte equality observed |
| mp_not_fn.test | 10 | 0.001237s | 0.001243s | 0.001195s | byte equality observed |
| mp_nth_element.test | 10 | 0.001248s | 0.001274s | 0.001194s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001205s | 0.001214s | 0.001239s | byte equality observed |
| mp_or.test | 10 | 0.001233s | 0.001188s | 0.001213s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001240s | 0.001182s | 0.001196s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001243s | 0.001172s | 0.001227s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001251s | 0.001197s | 0.001211s | byte equality observed |
| mp_partition.test | 10 | 0.001242s | 0.001154s | 0.001225s | byte equality observed |
| mp_partition_q.test | 10 | 0.001213s | 0.001199s | 0.001183s | byte equality observed |
| mp_plus.test | 10 | 0.001200s | 0.001248s | 0.001289s | byte equality observed |
| mp_pop_back.test | 10 | 0.001244s | 0.001241s | 0.001203s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000565s | 0.000571s | 0.001201s | byte equality observed |
| mp_pop_front.test | 10 | 0.001251s | 0.001224s | 0.001172s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000581s | 0.000554s | 0.001173s | byte equality observed |
| mp_power_set.test | 10 | 0.001219s | 0.001245s | 0.001194s | byte equality observed |
| mp_product.test | 10 | 0.001208s | 0.001206s | 0.001180s | byte equality observed |
| mp_push_back.test | 10 | 0.001221s | 0.001241s | 0.001237s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000579s | 0.000585s | 0.001197s | byte equality observed |
| mp_push_front.test | 10 | 0.001233s | 0.001230s | 0.001223s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000566s | 0.000572s | 0.001208s | byte equality observed |
| mp_quote.test | 10 | 0.001219s | 0.001214s | 0.001269s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001233s | 0.001200s | 0.001211s | byte equality observed |
| mp_remove.test | 10 | 0.001248s | 0.001225s | 0.001217s | byte equality observed |
| mp_remove_if.test | 10 | 0.001224s | 0.001222s | 0.001241s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001233s | 0.001242s | 0.001200s | byte equality observed |
| mp_rename.test | 10 | 0.001214s | 0.001270s | 0.001289s | byte equality observed |
| mp_rename_2.test | 10 | 0.000585s | 0.000584s | 0.001147s | byte equality observed |
| mp_rename_v.test | 10 | 0.000590s | 0.000601s | 0.001186s | byte equality observed |
| mp_repeat.test | 10 | 0.001258s | 0.001254s | 0.001209s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000582s | 0.000574s | 0.001196s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001223s | 0.001212s | 0.001191s | byte equality observed |
| mp_replace.test | 10 | 0.001246s | 0.001205s | 0.001253s | byte equality observed |
| mp_replace_at.test | 10 | 0.001265s | 0.001231s | 0.001256s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001214s | 0.001244s | 0.001243s | byte equality observed |
| mp_replace_front.test | 10 | 0.001246s | 0.001246s | 0.001195s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000576s | 0.000568s | 0.001236s | byte equality observed |
| mp_replace_if.test | 10 | 0.001248s | 0.001193s | 0.001226s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001221s | 0.001194s | 0.001224s | byte equality observed |
| mp_replace_second.test | 10 | 0.001236s | 0.001252s | 0.001195s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000580s | 0.000592s | 0.001186s | byte equality observed |
| mp_replace_third.test | 10 | 0.001214s | 0.001206s | 0.001154s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000592s | 0.000562s | 0.001196s | byte equality observed |
| mp_reverse.test | 10 | 0.001313s | 0.001198s | 0.001214s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001237s | 0.001207s | 0.001208s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001236s | 0.001224s | 0.001230s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001233s | 0.001228s | 0.001278s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001221s | 0.001248s | 0.001205s | byte equality observed |
| mp_same.test | 10 | 0.001206s | 0.001203s | 0.001245s | byte equality observed |
| mp_second.test | 10 | 0.001215s | 0.001213s | 0.001189s | byte equality observed |
| mp_second_2.test | 10 | 0.000596s | 0.000568s | 0.001230s | byte equality observed |
| mp_set_contains.test | 10 | 0.001218s | 0.001257s | 0.001209s | byte equality observed |
| mp_set_difference.test | 10 | 0.001201s | 0.001234s | 0.001205s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001176s | 0.001278s | 0.001202s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001202s | 0.001233s | 0.001206s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001228s | 0.001204s | 0.001252s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001209s | 0.001241s | 0.001215s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001218s | 0.001245s | 0.001236s | byte equality observed |
| mp_set_union.test | 10 | 0.001203s | 0.001228s | 0.001185s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001231s | 0.001229s | 0.001205s | byte equality observed |
| mp_similar.test | 10 | 0.001209s | 0.001190s | 0.001200s | byte equality observed |
| mp_size.test | 10 | 0.001228s | 0.001222s | 0.001208s | byte equality observed |
| mp_size_2.test | 10 | 0.000588s | 0.000585s | 0.001146s | byte equality observed |
| mp_slice.test | 10 | 0.001268s | 0.001233s | 0.001197s | byte equality observed |
| mp_slice_2.test | 10 | 0.000572s | 0.000589s | 0.001169s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001252s | 0.001223s | 0.001239s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001251s | 0.001223s | 0.001246s | byte equality observed |
| mp_sort.test | 10 | 0.001236s | 0.001226s | 0.001218s | byte equality observed |
| mp_sort_q.test | 10 | 0.001237s | 0.001262s | 0.001222s | byte equality observed |
| mp_split.test | 10 | 0.001248s | 0.001233s | 0.001222s | byte equality observed |
| mp_starts_with.test | 10 | 0.001269s | 0.001220s | 0.001194s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001222s | 0.001230s | 0.001185s | byte equality observed |
| mp_take.test | 10 | 0.001240s | 0.001249s | 0.001178s | byte equality observed |
| mp_take_2.test | 10 | 0.000574s | 0.000557s | 0.001179s | byte equality observed |
| mp_third.test | 10 | 0.001242s | 0.001247s | 0.001187s | byte equality observed |
| mp_third_2.test | 10 | 0.000571s | 0.000590s | 0.001167s | byte equality observed |
| mp_transform.test | 10 | 0.001233s | 0.001218s | 0.001153s | byte equality observed |
| mp_transform_2.test | 10 | 0.001159s | 0.001165s | 0.001132s | byte equality observed |
| mp_transform_front.test | 10 | 0.001211s | 0.001219s | 0.001177s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000571s | 0.000554s | 0.001207s | byte equality observed |
| mp_transform_if.test | 10 | 0.001216s | 0.001216s | 0.001168s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001197s | 0.001235s | 0.001228s | byte equality observed |
| mp_transform_q.test | 10 | 0.001230s | 0.001214s | 0.001192s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001276s | 0.001246s | 0.001236s | byte equality observed |
| mp_transform_second.test | 10 | 0.001240s | 0.001249s | 0.001203s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000570s | 0.000594s | 0.001208s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001206s | 0.001212s | 0.001178s | byte equality observed |
| mp_transform_third.test | 10 | 0.001202s | 0.001226s | 0.001200s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000591s | 0.000592s | 0.001208s | byte equality observed |
| mp_unique.test | 10 | 0.001227s | 0.001243s | 0.001183s | byte equality observed |
| mp_unique_if.test | 10 | 0.001221s | 0.001192s | 0.001254s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001238s | 0.001249s | 0.001217s | byte equality observed |
| mp_valid.test | 10 | 0.001214s | 0.001187s | 0.001182s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001244s | 0.001216s | 0.001182s | byte equality observed |
| mp_value.test | 10 | 0.000584s | 0.000587s | 0.001183s | byte equality observed |
| mp_with_index.test | 10 | 0.001635s | 0.001588s | 0.001494s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000566s | 0.000577s | 0.001170s | byte equality observed |
| mpl.test | 10 | 0.001225s | 0.001236s | 0.001194s | byte equality observed |
| mpl_list.test | 10 | 0.001207s | 0.001190s | 0.001216s | byte equality observed |
| mpl_tuple.test | 10 | 0.001170s | 0.001213s | 0.001194s | byte equality observed |
| mpl_version.test | 10 | 0.001193s | 0.001247s | 0.001278s | byte equality observed |
| set_version.test | 10 | 0.001219s | 0.001228s | 0.001281s | byte equality observed |
| tuple_apply.test | 10 | 0.001234s | 0.001244s | 0.001191s | byte equality observed |
| tuple_for_each.test | 10 | 0.001261s | 0.001189s | 0.001245s | byte equality observed |
| tuple_transform.test | 10 | 0.001229s | 0.001191s | 0.001164s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001208s | 0.001179s | 0.001224s | byte equality observed |
| tuple_version.test | 10 | 0.001247s | 0.001195s | 0.001257s | byte equality observed |
| utility_version.test | 10 | 0.001231s | 0.001165s | 0.001192s | byte equality observed |
| version.test | 10 | 0.001200s | 0.001181s | 0.001246s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
