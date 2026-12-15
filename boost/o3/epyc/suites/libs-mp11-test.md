# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.051003 | 0.097635 | 0.165066 | — | — | — |
| complex_h.test | COMPILE | 0.209228 | 0.409463 | 0.770049 | — | — | — |
| mp_size.test | RUN | 0.248959 | 1.282140 | 0.879070 | 0.001798 | 0.002032 | 0.001813 |
| mp_size_2.test | RUN | 0.020615 | 0.047338 | 0.073877 | 0.000790 | 0.000800 | 0.002118 |
| mp_empty.test | RUN | 0.243690 | 0.805516 | 0.872758 | 0.001905 | 0.002091 | 0.002136 |
| mp_empty_2.test | RUN | 0.021523 | 0.050687 | 0.080112 | 0.000751 | 0.000792 | 0.002122 |
| mp_assign.test | RUN | 0.268991 | 1.703852 | 1.118509 | 0.001693 | 0.002127 | 0.002107 |
| mp_assign_2.test | RUN | 0.021383 | 0.049145 | 0.081419 | 0.000828 | 0.000945 | 0.001576 |
| mp_clear.test | RUN | 0.230606 | 0.759425 | 0.778694 | 0.001780 | 0.001933 | 0.001864 |
| mp_clear_2.test | RUN | 0.019505 | 0.049771 | 0.080457 | 0.000778 | 0.000687 | 0.002064 |
| mp_front.test | RUN | 0.248043 | 1.179530 | 0.967587 | 0.001764 | 0.002069 | 0.002146 |
| mp_front_2.test | RUN | 0.021809 | 0.050318 | 0.081954 | 0.000813 | 0.000746 | 0.002118 |
| mp_pop_front.test | RUN | 0.248000 | 1.264665 | 0.923472 | 0.001716 | 0.001895 | 0.001788 |
| mp_pop_front_2.test | RUN | 0.019872 | 0.050328 | 0.076753 | 0.000858 | 0.000822 | 0.002044 |
| mp_second.test | RUN | 0.240737 | 0.798252 | 0.905720 | 0.001834 | 0.001772 | 0.001972 |
| mp_second_2.test | RUN | 0.021135 | 0.049516 | 0.081899 | 0.000775 | 0.000934 | 0.001935 |
| mp_third.test | RUN | 0.234749 | 0.730988 | 0.916176 | 0.001762 | 0.002128 | 0.001898 |
| mp_third_2.test | RUN | 0.022802 | 0.048326 | 0.069690 | 0.000819 | 0.000853 | 0.001811 |
| mp_push_front.test | RUN | 0.309348 | 2.583467 | 1.528738 | 0.001915 | 0.001869 | 0.001867 |
| mp_push_front_2.test | RUN | 0.021323 | 0.049469 | 0.072276 | 0.000769 | 0.000836 | 0.002088 |
| mp_push_back.test | RUN | 0.306715 | 2.569915 | 1.441615 | 0.001708 | 0.002095 | 0.002104 |
| mp_push_back_2.test | RUN | 0.019005 | 0.050952 | 0.080224 | 0.000868 | 0.000900 | 0.002025 |
| mp_rename.test | RUN | 0.288932 | 2.346829 | 1.317841 | 0.002046 | 0.002137 | 0.002127 |
| mp_rename_2.test | RUN | 0.019465 | 0.052065 | 0.085078 | 0.000895 | 0.000943 | 0.002064 |
| mp_append.test | RUN | 0.291797 | 2.672022 | 1.452432 | 0.001989 | 0.002050 | 0.002058 |
| mp_append_2.test | RUN | 0.621530 | 5.942115 | 1.824624 | 0.001685 | 0.001881 | 0.001560 |
| mp_append_3.test | RUN | 0.020966 | 0.049606 | 0.086730 | 0.000907 | 0.000887 | 0.001972 |
| mp_append_sf.test | RUN | 0.228030 | 0.692892 | 0.884736 | 0.001786 | 0.001986 | 0.001873 |
| mp_replace_front.test | RUN | 0.273195 | 1.893162 | 1.152574 | 0.001836 | 0.002041 | 0.001872 |
| mp_replace_front_2.test | RUN | 0.021424 | 0.051462 | 0.083142 | 0.000827 | 0.000736 | 0.002014 |
| mp_replace_second.test | RUN | 0.265799 | 1.226903 | 1.060716 | 0.001854 | 0.002095 | 0.002217 |
| mp_replace_second_2.test | RUN | 0.019470 | 0.049744 | 0.069405 | 0.000824 | 0.000862 | 0.001737 |
| mp_replace_third.test | RUN | 0.252462 | 1.027906 | 1.057784 | 0.001976 | 0.002050 | 0.002098 |
| mp_replace_third_2.test | RUN | 0.021248 | 0.048209 | 0.082353 | 0.000685 | 0.000884 | 0.002046 |
| mp_apply_q.test | RUN | 0.288390 | 2.361080 | 1.320231 | 0.002159 | 0.001966 | 0.001977 |
| mp_apply_q_sf.test | RUN | 0.229243 | 0.693951 | 0.827377 | 0.002002 | 0.002186 | 0.002011 |
| mp_is_list.test | RUN | 0.234110 | 0.842620 | 0.878751 | 0.001698 | 0.002418 | 0.002074 |
| mp_list_c.test | RUN | 0.254873 | 0.983497 | 0.905463 | 0.001870 | 0.001966 | 0.002046 |
| mp_transform_front.test | RUN | 0.280893 | 1.919937 | 1.121200 | 0.001620 | 0.001956 | 0.001837 |
| mp_transform_front_2.test | RUN | 0.020622 | 0.050177 | 0.080033 | 0.000796 | 0.000854 | 0.001960 |
| mp_transform_second.test | RUN | 0.262848 | 1.656960 | 1.015003 | 0.001816 | 0.001742 | 0.001734 |
| mp_transform_second_2.test | RUN | 0.019615 | 0.050459 | 0.082481 | 0.000803 | 0.000876 | 0.001813 |
| mp_transform_third.test | RUN | 0.243334 | 1.243104 | 0.931296 | 0.001855 | 0.001990 | 0.002078 |
| mp_transform_third_2.test | RUN | 0.021417 | 0.050454 | 0.077605 | 0.000737 | 0.000884 | 0.001907 |
| mp_list_v.test | RUN | 0.022049 | 0.049654 | 0.083960 | 0.000887 | 0.000789 | 0.001700 |
| mp_rename_v.test | RUN | 0.020350 | 0.049670 | 0.077552 | 0.000709 | 0.000859 | 0.001624 |
| mp_is_value_list.test | RUN | 0.226418 | 0.525821 | 0.853439 | 0.001825 | 0.002144 | 0.002010 |
| mp_transform.test | RUN | 0.523646 | 4.008261 | 2.333593 | 0.001934 | 0.001821 | 0.002310 |
| mp_transform_2.test | RUN | 0.218047 | 0.472404 | 0.808528 | 0.002006 | 0.002090 | 0.001536 |
| mp_transform_q.test | RUN | 0.506478 | 3.782233 | 2.279136 | 0.002084 | 0.002126 | 0.002170 |
| mp_transform_q_2.test | RUN | 0.550330 | 1.260241 | 2.970792 | 0.002034 | 0.002075 | 0.001905 |
| mp_transform_sf.test | RUN | 0.250568 | 0.714097 | 0.909941 | 0.001730 | 0.002022 | 0.002057 |
| mp_transform_if.test | RUN | 0.298715 | 1.909229 | 1.304955 | 0.002040 | 0.001778 | 0.001954 |
| mp_transform_if_q.test | RUN | 0.299988 | 1.908057 | 1.304241 | 0.001990 | 0.001800 | 0.001982 |
| mp_filter.test | RUN | 0.256284 | 1.113269 | 1.016337 | 0.001978 | 0.001964 | 0.001948 |
| mp_fill.test | RUN | 0.242020 | 0.846805 | 0.948858 | 0.002026 | 0.002686 | 0.002139 |
| mp_fill_2.test | RUN | 0.037065 | 0.076124 | 0.126406 | 0.000768 | 0.000828 | 0.002108 |
| mp_count.test | RUN | 0.502277 | 2.066596 | 1.447718 | 0.001663 | 0.001980 | 0.002070 |
| mp_count_if.test | RUN | 0.509247 | 2.100321 | 1.668567 | 0.001912 | 0.001786 | 0.001716 |
| mp_count_if_q.test | RUN | 0.259176 | 1.391129 | 0.950272 | 0.001887 | 0.001758 | 0.001716 |
| mp_contains.test | RUN | 0.247537 | 0.844508 | 0.870563 | 0.001815 | 0.002070 | 0.001781 |
| mp_starts_with.test | RUN | 0.246741 | 0.852418 | 0.946858 | 0.001746 | 0.001698 | 0.002050 |
| mp_starts_with_sf.test | RUN | 0.242847 | 0.735307 | 0.889912 | 0.001771 | 0.001919 | 0.002005 |
| mp_repeat.test | RUN | 0.344032 | 3.418671 | 1.581745 | 0.001954 | 0.002140 | 0.001982 |
| mp_repeat_2.test | RUN | 0.039280 | 0.072200 | 0.136519 | 0.000801 | 0.000964 | 0.002397 |
| mp_repeat_3.test | RUN | 0.306565 | 0.495209 | 0.869246 | 0.001988 | 0.002118 | 0.001864 |
| mp_product.test | RUN | 0.279863 | 2.127492 | 1.269237 | 0.001473 | 0.002061 | 0.002020 |
| mp_drop.test | RUN | 0.295614 | 2.557491 | 1.411649 | 0.001724 | 0.001979 | 0.002192 |
| mp_drop_2.test | RUN | 0.039704 | 0.079234 | 0.119101 | 0.000717 | 0.000872 | 0.002085 |
| mp_iota.test | RUN | 0.295395 | 2.190355 | 1.253894 | 0.001806 | 0.002230 | 0.002152 |
| mp_iota_2.test | RUN | 0.305214 | 2.623053 | 1.390413 | 0.001838 | 0.002058 | 0.001917 |
| mp_at.test | RUN | 0.263299 | 1.154305 | 0.950562 | 0.001885 | 0.002184 | 0.002136 |
| mp_at_2.test | RUN | 0.038111 | 0.081846 | 0.150105 | 0.000793 | 0.000829 | 0.002092 |
| mp_at_sf.test | RUN | 0.236304 | 0.725806 | 0.853341 | 0.001694 | 0.002009 | 0.001756 |
| mp_take.test | RUN | 0.397144 | 3.315480 | 1.627604 | 0.001831 | 0.001907 | 0.002061 |
| mp_take_2.test | RUN | 0.039207 | 0.076727 | 0.143622 | 0.000703 | 0.000849 | 0.002070 |
| mp_slice.test | RUN | 0.451486 | 3.358035 | 2.090578 | 0.001970 | 0.002111 | 0.002116 |
| mp_slice_2.test | RUN | 0.038578 | 0.079342 | 0.119710 | 0.000771 | 0.000894 | 0.002004 |
| mp_replace.test | RUN | 0.283791 | 1.737174 | 1.317927 | 0.002098 | 0.001961 | 0.002096 |
| mp_replace_if.test | RUN | 0.283516 | 1.518859 | 1.268902 | 0.001830 | 0.002160 | 0.002188 |
| mp_replace_if_q.test | RUN | 0.285347 | 1.525067 | 1.235528 | 0.001730 | 0.001563 | 0.002038 |
| mp_copy_if.test | RUN | 0.287725 | 2.166830 | 1.208950 | 0.001851 | 0.002126 | 0.002042 |
| mp_copy_if_q.test | RUN | 0.294094 | 2.159962 | 1.189181 | 0.001911 | 0.002159 | 0.001962 |
| mp_remove.test | RUN | 0.284565 | 1.465650 | 1.238083 | 0.001942 | 0.002116 | 0.001792 |
| mp_remove_if.test | RUN | 0.299031 | 2.289650 | 1.257979 | 0.001735 | 0.002002 | 0.002063 |
| mp_remove_if_q.test | RUN | 0.299943 | 2.286561 | 1.261958 | 0.001935 | 0.002004 | 0.002108 |
| mp_partition.test | RUN | 0.295948 | 2.132328 | 1.356125 | 0.002065 | 0.001813 | 0.001980 |
| mp_partition_q.test | RUN | 0.299233 | 2.137598 | 1.383902 | 0.002072 | 0.001772 | 0.002191 |
| mp_sort.test | RUN | 0.282641 | 1.561011 | 1.174313 | 0.001942 | 0.002003 | 0.002124 |
| mp_sort_q.test | RUN | 0.276476 | 1.532665 | 1.193471 | 0.001851 | 0.002088 | 0.001788 |
| mp_find.test | RUN | 0.276457 | 1.652141 | 1.059632 | 0.001960 | 0.001892 | 0.001654 |
| mp_find_if.test | RUN | 0.258576 | 1.525954 | 1.026035 | 0.001959 | 0.001946 | 0.001537 |
| mp_find_if_q.test | RUN | 0.290344 | 1.718983 | 1.260155 | 0.002069 | 0.002151 | 0.002104 |
| mp_reverse.test | RUN | 0.514907 | 4.440841 | 2.252566 | 0.001796 | 0.002154 | 0.002259 |
| mp_fold.test | RUN | 0.943170 | 3.451429 | 5.512610 | 0.002024 | 0.002024 | 0.001938 |
| mp_fold_q.test | RUN | 0.270315 | 1.524537 | 1.162604 | 0.001911 | 0.002082 | 0.002010 |
| mp_fold_q_sf.test | RUN | 0.245397 | 0.714694 | 0.911191 | 0.001947 | 0.002132 | 0.002038 |
| mp_reverse_fold.test | RUN | 0.448816 | 3.308890 | 1.593844 | 0.002096 | 0.001842 | 0.002080 |
| mp_reverse_fold_q.test | RUN | 0.281138 | 1.866517 | 1.207499 | 0.001863 | 0.002146 | 0.002060 |
| mp_unique.test | RUN | 0.264739 | 1.683885 | 1.195427 | 0.001706 | 0.002174 | 0.002204 |
| mp_unique_if.test | RUN | 0.476559 | 3.448533 | 1.850024 | 0.001706 | 0.001902 | 0.001817 |
| mp_unique_if_q.test | RUN | 0.405846 | 3.366307 | 1.485530 | 0.001530 | 0.001895 | 0.001834 |
| mp_all_of.test | RUN | 0.669530 | 1.852085 | 1.980265 | 0.001974 | 0.002002 | 0.002140 |
| mp_all_of_q.test | RUN | 0.243266 | 0.845368 | 0.949242 | 0.002004 | 0.002078 | 0.001899 |
| mp_any_of.test | RUN | 0.660583 | 1.929546 | 2.056941 | 0.001889 | 0.002196 | 0.001804 |
| mp_any_of_q.test | RUN | 0.233620 | 0.847954 | 0.933342 | 0.001876 | 0.001912 | 0.002230 |
| mp_none_of.test | RUN | 0.662112 | 1.920833 | 2.002653 | 0.001716 | 0.001967 | 0.002138 |
| mp_none_of_q.test | RUN | 0.223017 | 0.835254 | 0.836347 | 0.001872 | 0.001884 | 0.001720 |
| mp_replace_at.test | RUN | 0.279244 | 1.668179 | 1.200490 | 0.001795 | 0.001896 | 0.001928 |
| mp_replace_at_c.test | RUN | 0.294837 | 1.713404 | 1.325640 | 0.001643 | 0.001920 | 0.001828 |
| mp_for_each.test | RUN | 0.289484 | 1.192642 | 1.509491 | 0.002065 | 0.002033 | 0.001621 |
| mp_insert.test | RUN | 0.423843 | 3.359964 | 1.884038 | 0.002118 | 0.002076 | 0.002040 |
| mp_insert_2.test | RUN | 0.037903 | 0.075220 | 0.148141 | 0.000771 | 0.001001 | 0.002062 |
| mp_erase.test | RUN | 0.480289 | 3.551775 | 2.145134 | 0.002070 | 0.002156 | 0.002202 |
| mp_erase_2.test | RUN | 0.040051 | 0.076727 | 0.124833 | 0.000876 | 0.000915 | 0.001670 |
| mp_with_index.test | RUN | 0.645273 | 7.292093 | 4.879773 | 0.002670 | 0.002413 | 0.002420 |
| mp_with_index_cx.test | RUN | 0.003743 | 0.023149 | 0.031855 | 0.000828 | 0.000934 | 0.002096 |
| mp_from_sequence.test | RUN | 0.292106 | 1.932113 | 1.346740 | 0.001940 | 0.001924 | 0.001957 |
| mp_from_sequence_2.test | RUN | 0.305974 | 2.247122 | 1.371935 | 0.001822 | 0.002085 | 0.002046 |
| mp_from_sequence_3.test | RUN | 0.249754 | 1.014854 | 1.025794 | 0.001968 | 0.002120 | 0.002063 |
| mp_min_element.test | RUN | 0.242341 | 0.916221 | 0.965731 | 0.001878 | 0.001862 | 0.001986 |
| mp_min_element_2.test | RUN | 0.035133 | 0.078994 | 0.138224 | 0.000753 | 0.000879 | 0.001741 |
| mp_min_element_q.test | RUN | 0.244914 | 0.902677 | 0.904232 | 0.002070 | 0.001809 | 0.002273 |
| mp_min_element_q_2.test | RUN | 0.036756 | 0.080609 | 0.145358 | 0.000815 | 0.000956 | 0.002042 |
| mp_max_element.test | RUN | 0.245213 | 0.923143 | 0.922811 | 0.001906 | 0.001944 | 0.002060 |
| mp_max_element_2.test | RUN | 0.038877 | 0.077836 | 0.149948 | 0.000777 | 0.000819 | 0.002022 |
| mp_max_element_q.test | RUN | 0.246445 | 0.934772 | 0.904658 | 0.001834 | 0.001998 | 0.001773 |
| mp_max_element_q_2.test | RUN | 0.037802 | 0.073838 | 0.151954 | 0.000818 | 0.000899 | 0.002115 |
| mp_nth_element.test | RUN | 0.275259 | 1.297269 | 1.150438 | 0.001986 | 0.002059 | 0.002048 |
| mp_nth_element_q.test | RUN | 0.266574 | 1.254216 | 1.153949 | 0.001893 | 0.001976 | 0.001942 |
| mp_back.test | RUN | 0.266521 | 1.072825 | 1.074922 | 0.001854 | 0.001910 | 0.002136 |
| mp_back_2.test | RUN | 0.038136 | 0.079106 | 0.149029 | 0.000715 | 0.000895 | 0.002006 |
| mp_pop_back.test | RUN | 0.693065 | 6.821625 | 2.147690 | 0.001914 | 0.001874 | 0.001772 |
| mp_pop_back_2.test | RUN | 0.037156 | 0.079739 | 0.124997 | 0.000761 | 0.000889 | 0.001998 |
| mp_flatten.test | RUN | 0.308084 | 2.427763 | 1.506657 | 0.001926 | 0.001987 | 0.001847 |
| mp_rotate_left.test | RUN | 0.314177 | 2.621878 | 1.479244 | 0.001769 | 0.001766 | 0.001840 |
| mp_rotate_right.test | RUN | 0.313368 | 2.612616 | 1.495173 | 0.001866 | 0.002117 | 0.002220 |
| mp_power_set.test | RUN | 0.311692 | 2.561186 | 1.461260 | 0.001720 | 0.002084 | 0.001963 |
| mp_partial_sum.test | RUN | 0.404648 | 3.361640 | 1.676954 | 0.001818 | 0.002120 | 0.001333 |
| mp_iterate.test | RUN | 0.271080 | 1.040719 | 1.178953 | 0.001832 | 0.002290 | 0.001762 |
| mp_pairwise_fold.test | RUN | 0.314044 | 2.325413 | 1.506074 | 0.001870 | 0.002160 | 0.001792 |
| mp_pairwise_fold_q.test | RUN | 0.247304 | 0.719782 | 0.909180 | 0.002138 | 0.002006 | 0.002132 |
| mp_sliding_fold.test | RUN | 0.575438 | 4.410282 | 2.728738 | 0.001726 | 0.002068 | 0.001733 |
| mp_sliding_fold_q.test | RUN | 0.573768 | 4.406048 | 2.705974 | 0.001742 | 0.002101 | 0.002230 |
| mp_intersperse.test | RUN | 0.303525 | 1.709332 | 1.337301 | 0.001839 | 0.002049 | 0.002044 |
| mp_split.test | RUN | 0.401074 | 3.207734 | 1.748561 | 0.001807 | 0.002091 | 0.001666 |
| mp_join.test | RUN | 0.329789 | 2.668341 | 1.572583 | 0.001750 | 0.002132 | 0.002136 |
| integral.test | RUN | 0.249657 | 1.225442 | 1.000840 | 0.001928 | 0.002184 | 0.001914 |
| mp_value.test | RUN | 0.014722 | 0.043421 | 0.064478 | 0.000852 | 0.001020 | 0.001945 |
| mp_identity.test | RUN | 0.245998 | 1.121481 | 0.955584 | 0.001766 | 0.002058 | 0.002274 |
| mp_inherit.test | RUN | 0.228560 | 0.807607 | 0.881419 | 0.001500 | 0.002208 | 0.002016 |
| mp_if.test | RUN | 0.242300 | 0.916574 | 0.895954 | 0.001836 | 0.001860 | 0.002062 |
| mp_if_sf.test | RUN | 0.231065 | 0.686338 | 0.823719 | 0.001880 | 0.002056 | 0.002018 |
| mp_eval_if.test | RUN | 0.232554 | 0.982449 | 0.864027 | 0.001892 | 0.001563 | 0.002208 |
| mp_eval_if_sf.test | RUN | 0.229424 | 0.707898 | 0.873185 | 0.001720 | 0.001973 | 0.001752 |
| mp_valid.test | RUN | 0.224277 | 0.693961 | 0.885442 | 0.001988 | 0.001924 | 0.002139 |
| mp_defer.test | RUN | 0.247217 | 1.154790 | 0.953310 | 0.002090 | 0.002100 | 0.002176 |
| mp_quote.test | RUN | 0.244936 | 1.195007 | 1.050445 | 0.001871 | 0.002029 | 0.001800 |
| mp_invoke_q.test | RUN | 0.273953 | 1.552049 | 1.143991 | 0.002124 | 0.002232 | 0.001946 |
| mp_invoke_q_sf.test | RUN | 0.221103 | 0.711827 | 0.781396 | 0.001950 | 0.002062 | 0.001543 |
| mp_quote_trait.test | RUN | 0.252329 | 1.299268 | 1.016488 | 0.002084 | 0.002187 | 0.002038 |
| mp_cond.test | RUN | 0.233160 | 0.795501 | 0.882436 | 0.001878 | 0.001856 | 0.001963 |
| mp_cond_sf.test | RUN | 0.220553 | 0.697063 | 0.848794 | 0.001786 | 0.002033 | 0.001605 |
| mp_not_fn.test | RUN | 0.228565 | 0.693178 | 0.838018 | 0.001854 | 0.002088 | 0.001864 |
| mp_eval_if_not.test | RUN | 0.238942 | 0.988032 | 0.930707 | 0.001935 | 0.002032 | 0.001730 |
| mp_eval_or.test | RUN | 0.228664 | 0.535153 | 0.868346 | 0.001901 | 0.001941 | 0.001880 |
| mp_compose.test | RUN | 0.257593 | 1.605859 | 1.099661 | 0.001993 | 0.001840 | 0.002206 |
| mp_valid_and_true.test | RUN | 0.230927 | 0.832160 | 0.899677 | 0.002026 | 0.002177 | 0.001704 |
| mp_compose_sf.test | COMPILE | 0.058175 | 0.107056 | 0.192893 | — | — | — |
| integer_sequence.test | RUN | 0.275015 | 1.554622 | 1.222430 | 0.001676 | 0.001902 | 0.001866 |
| tuple_for_each.test | RUN | 0.229157 | 0.608886 | 0.946533 | 0.001823 | 0.001892 | 0.001910 |
| tuple_for_each_cx.test | COMPILE | 0.043288 | 0.089382 | 0.136984 | — | — | — |
| tuple_apply.test | RUN | 0.236600 | 0.605834 | 0.956537 | 0.001922 | 0.001815 | 0.002048 |
| tuple_apply_cx.test | COMPILE | 0.062637 | 0.128048 | 0.228890 | — | — | — |
| construct_from_tuple.test | RUN | 0.229723 | 0.662807 | 0.962211 | 0.001732 | 0.002112 | 0.002093 |
| construct_from_tuple_cx.test | COMPILE | 0.065864 | 0.125419 | 0.227275 | — | — | — |
| tuple_transform.test | RUN | 0.378826 | 1.295128 | 1.829997 | 0.001944 | 0.001917 | 0.001702 |
| tuple_transform_2.test | RUN | 0.338576 | 0.993128 | 1.671448 | 0.001785 | 0.002142 | 0.001790 |
| tuple_transform_cx.test | COMPILE | 0.051619 | 0.115512 | 0.190251 | — | — | — |
| mp_set_contains.test | RUN | 0.237320 | 0.851244 | 0.938362 | 0.001726 | 0.002173 | 0.002008 |
| mp_set_push_back.test | RUN | 0.309561 | 2.533872 | 1.489343 | 0.002051 | 0.002199 | 0.001959 |
| mp_set_push_front.test | RUN | 0.393415 | 3.023280 | 1.660968 | 0.001784 | 0.002150 | 0.001906 |
| mp_is_set.test | RUN | 0.237171 | 0.838944 | 0.936604 | 0.001892 | 0.002031 | 0.001811 |
| mp_set_union.test | RUN | 0.293284 | 2.153024 | 1.412399 | 0.001727 | 0.002267 | 0.002169 |
| mp_set_union_sf.test | RUN | 0.232862 | 0.676040 | 0.874083 | 0.001674 | 0.002048 | 0.001694 |
| mp_set_difference.test | RUN | 0.279813 | 1.698678 | 1.195001 | 0.001860 | 0.002084 | 0.002018 |
| mp_set_difference_sf.test | RUN | 0.232351 | 0.714214 | 0.849313 | 0.001786 | 0.002138 | 0.002042 |
| mp_set_intersection.test | RUN | 0.272232 | 1.686729 | 1.164801 | 0.001817 | 0.001734 | 0.002025 |
| mp_set_intersection_sf.test | RUN | 0.234242 | 0.689072 | 0.853593 | 0.001817 | 0.002104 | 0.002297 |
| mp_all.test | RUN | 0.241727 | 0.819779 | 0.870991 | 0.001959 | 0.002207 | 0.002108 |
| mp_all_2.test | RUN | 0.706283 | 1.792591 | 1.998516 | 0.001826 | 0.002106 | 0.002099 |
| mp_and.test | RUN | 0.229643 | 0.793714 | 0.903960 | 0.001849 | 0.001970 | 0.002049 |
| mp_any.test | RUN | 0.241673 | 0.832081 | 0.873400 | 0.001740 | 0.002086 | 0.001740 |
| mp_any_2.test | RUN | 0.688813 | 1.759384 | 1.947951 | 0.002048 | 0.001964 | 0.001531 |
| mp_or.test | RUN | 0.244075 | 0.847024 | 0.848102 | 0.001759 | 0.002170 | 0.002066 |
| mp_same.test | RUN | 0.498788 | 1.331985 | 1.306612 | 0.001918 | 0.001898 | 0.001754 |
| mp_plus.test | RUN | 0.253103 | 1.000472 | 1.012732 | 0.001866 | 0.002042 | 0.002359 |
| mp_less.test | RUN | 0.241479 | 0.849132 | 0.900779 | 0.001788 | 0.002222 | 0.002074 |
| mp_min.test | RUN | 0.236650 | 0.758817 | 0.911394 | 0.001926 | 0.002022 | 0.001944 |
| mp_max.test | RUN | 0.241731 | 0.849944 | 0.939414 | 0.001839 | 0.002116 | 0.002009 |
| mp_similar.test | RUN | 0.242381 | 0.835763 | 0.899720 | 0.001826 | 0.001747 | 0.002104 |
| mp_map_find.test | RUN | 0.278104 | 1.507334 | 1.214573 | 0.001944 | 0.001988 | 0.002061 |
| mp_map_find_2.test | RUN | 0.259480 | 0.617977 | 0.992239 | 0.002056 | 0.002220 | 0.001763 |
| mp_map_find_3.test | RUN | 0.255326 | 0.603123 | 1.005371 | 0.001926 | 0.001879 | 0.002157 |
| mp_map_find_4.test | RUN | 0.248254 | 0.576450 | 0.944320 | 0.001723 | 0.001724 | 0.002007 |
| mp_map_contains.test | RUN | 0.244887 | 0.855309 | 0.918527 | 0.001924 | 0.002207 | 0.002261 |
| mp_map_insert.test | RUN | 0.320586 | 2.826146 | 1.611568 | 0.001904 | 0.002158 | 0.001942 |
| mp_map_replace.test | RUN | 0.419662 | 3.168770 | 1.814455 | 0.001954 | 0.002183 | 0.001996 |
| mp_map_erase.test | RUN | 0.314365 | 2.365631 | 1.539333 | 0.001828 | 0.002104 | 0.001851 |
| mp_map_update.test | RUN | 0.283610 | 1.555903 | 1.209252 | 0.001826 | 0.002213 | 0.002084 |
| mp_map_update_q.test | RUN | 0.274443 | 1.556850 | 1.189804 | 0.001754 | 0.001944 | 0.002032 |
| mp_map_keys.test | RUN | 0.276904 | 1.388078 | 1.156177 | 0.001969 | 0.002060 | 0.002070 |
| mp_is_map.test | RUN | 0.256345 | 0.869989 | 0.977788 | 0.001796 | 0.002033 | 0.001990 |
| mp_bind.test | RUN | 0.294804 | 2.512349 | 1.382073 | 0.001821 | 0.001830 | 0.002102 |
| mp_bind_q.test | RUN | 0.272334 | 1.548953 | 1.144631 | 0.001926 | 0.002060 | 0.001789 |
| mp_bind_front.test | RUN | 0.269328 | 1.720402 | 1.088711 | 0.001856 | 0.001741 | 0.002020 |
| mp_bind_back.test | RUN | 0.268304 | 1.723418 | 1.119423 | 0.001722 | 0.002144 | 0.002019 |
| mp_lambda.test | RUN | 0.578177 | 4.982677 | 2.775612 | 0.001944 | 0.001520 | 0.001915 |
| mpl.test | RUN | 0.524791 | 1.333882 | 2.271614 | 0.001984 | 0.002080 | 0.002124 |
| mpl_list.test | RUN | 0.299339 | 1.018544 | 1.105433 | 0.002072 | 0.002058 | 0.002026 |
| mpl_tuple.test | RUN | 0.301579 | 1.045428 | 1.086986 | 0.001768 | 0.002044 | 0.002016 |
| version.test | RUN | 0.159596 | 0.370441 | 0.585511 | 0.001862 | 0.001966 | 0.001734 |
| mp11_version.test | RUN | 0.181059 | 0.438265 | 0.636293 | 0.001738 | 0.002082 | 0.001931 |
| list_version.test | RUN | 0.162562 | 0.389346 | 0.575117 | 0.001665 | 0.001926 | 0.002059 |
| algorithm_version.test | RUN | 0.177512 | 0.405520 | 0.637965 | 0.001808 | 0.002128 | 0.001777 |
| integral_version.test | RUN | 0.160779 | 0.379811 | 0.572290 | 0.001855 | 0.001812 | 0.001926 |
| utility_version.test | RUN | 0.158775 | 0.376283 | 0.561179 | 0.001831 | 0.001737 | 0.002090 |
| function_version.test | RUN | 0.165777 | 0.392001 | 0.591448 | 0.001799 | 0.001978 | 0.001896 |
| map_version.test | RUN | 0.180173 | 0.415311 | 0.623200 | 0.001936 | 0.001795 | 0.001727 |
| set_version.test | RUN | 0.167453 | 0.400147 | 0.584162 | 0.001632 | 0.001896 | 0.001614 |
| bind_version.test | RUN | 0.175022 | 0.407394 | 0.628453 | 0.001754 | 0.001714 | 0.001771 |
| integer_sequence_version.test | RUN | 0.155392 | 0.375995 | 0.583702 | 0.001736 | 0.001966 | 0.001600 |
| tuple_version.test | RUN | 0.170372 | 0.415909 | 0.627826 | 0.001491 | 0.002136 | 0.001504 |
| mpl_version.test | RUN | 0.145767 | 0.299354 | 0.404237 | 0.001656 | 0.001491 | 0.001846 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.006×, 0.993× | 0.990× |
| clang | 1.088× | 1.088×, 1.088× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001142s | 0.001109s | 0.001098s | byte equality observed |
| bind_version.test | 10 | 0.001129s | 0.001138s | 0.001149s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001149s | 0.001134s | 0.001174s | byte equality observed |
| function_version.test | 10 | 0.001135s | 0.001139s | 0.001155s | byte equality observed |
| integer_sequence.test | 10 | 0.001132s | 0.001131s | 0.001175s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001134s | 0.001125s | 0.001189s | byte equality observed |
| integral.test | 10 | 0.001143s | 0.001122s | 0.001220s | byte equality observed |
| integral_version.test | 10 | 0.001127s | 0.001117s | 0.001292s | byte equality observed |
| list_version.test | 10 | 0.001116s | 0.001129s | 0.001232s | byte equality observed |
| map_version.test | 10 | 0.001167s | 0.001125s | 0.001179s | byte equality observed |
| mp11_version.test | 10 | 0.001176s | 0.001087s | 0.001184s | byte equality observed |
| mp_all.test | 10 | 0.001235s | 0.001111s | 0.001212s | byte equality observed |
| mp_all_2.test | 10 | 0.001235s | 0.001125s | 0.001234s | byte equality observed |
| mp_all_of.test | 10 | 0.001204s | 0.001135s | 0.001242s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001219s | 0.001100s | 0.001253s | byte equality observed |
| mp_and.test | 10 | 0.001199s | 0.001098s | 0.001229s | byte equality observed |
| mp_any.test | 10 | 0.001215s | 0.001094s | 0.001262s | byte equality observed |
| mp_any_2.test | 10 | 0.001244s | 0.001135s | 0.001289s | byte equality observed |
| mp_any_of.test | 10 | 0.001218s | 0.001130s | 0.001206s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001248s | 0.001116s | 0.001219s | byte equality observed |
| mp_append.test | 10 | 0.001230s | 0.001124s | 0.001226s | byte equality observed |
| mp_append_2.test | 10 | 0.001253s | 0.001119s | 0.001244s | byte equality observed |
| mp_append_3.test | 10 | 0.000585s | 0.000548s | 0.001181s | byte equality observed |
| mp_append_sf.test | 10 | 0.001171s | 0.001151s | 0.001179s | byte equality observed |
| mp_apply_q.test | 10 | 0.001190s | 0.001171s | 0.001175s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001209s | 0.001218s | 0.001237s | byte equality observed |
| mp_assign.test | 10 | 0.001229s | 0.001257s | 0.001220s | byte equality observed |
| mp_assign_2.test | 10 | 0.000602s | 0.000607s | 0.001243s | byte equality observed |
| mp_at.test | 10 | 0.001266s | 0.001260s | 0.001198s | byte equality observed |
| mp_at_2.test | 10 | 0.000580s | 0.000577s | 0.001224s | byte equality observed |
| mp_at_sf.test | 10 | 0.001211s | 0.001231s | 0.001218s | byte equality observed |
| mp_back.test | 10 | 0.001223s | 0.001273s | 0.001233s | byte equality observed |
| mp_back_2.test | 10 | 0.000587s | 0.000573s | 0.001209s | byte equality observed |
| mp_bind.test | 10 | 0.001198s | 0.001270s | 0.001255s | byte equality observed |
| mp_bind_back.test | 10 | 0.001227s | 0.001220s | 0.001259s | byte equality observed |
| mp_bind_front.test | 10 | 0.001224s | 0.001229s | 0.001227s | byte equality observed |
| mp_bind_q.test | 10 | 0.001190s | 0.001253s | 0.001288s | byte equality observed |
| mp_clear.test | 10 | 0.001239s | 0.001263s | 0.001219s | byte equality observed |
| mp_clear_2.test | 10 | 0.000584s | 0.000596s | 0.001223s | byte equality observed |
| mp_compose.test | 10 | 0.001203s | 0.001241s | 0.001222s | byte equality observed |
| mp_cond.test | 10 | 0.001201s | 0.001214s | 0.001307s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001195s | 0.001257s | 0.001222s | byte equality observed |
| mp_contains.test | 10 | 0.001213s | 0.001233s | 0.001181s | byte equality observed |
| mp_copy_if.test | 10 | 0.001213s | 0.001210s | 0.001239s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001215s | 0.001199s | 0.001230s | byte equality observed |
| mp_count.test | 10 | 0.001221s | 0.001245s | 0.001260s | byte equality observed |
| mp_count_if.test | 10 | 0.001240s | 0.001218s | 0.001219s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001246s | 0.001246s | 0.001222s | byte equality observed |
| mp_defer.test | 10 | 0.001202s | 0.001217s | 0.001265s | byte equality observed |
| mp_drop.test | 10 | 0.001218s | 0.001253s | 0.001230s | byte equality observed |
| mp_drop_2.test | 10 | 0.000587s | 0.000593s | 0.001165s | byte equality observed |
| mp_empty.test | 10 | 0.001233s | 0.001232s | 0.001223s | byte equality observed |
| mp_empty_2.test | 10 | 0.000574s | 0.000575s | 0.001234s | byte equality observed |
| mp_erase.test | 10 | 0.001252s | 0.001262s | 0.001181s | byte equality observed |
| mp_erase_2.test | 10 | 0.000584s | 0.000596s | 0.001228s | byte equality observed |
| mp_eval_if.test | 10 | 0.001276s | 0.001201s | 0.001208s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001229s | 0.001242s | 0.001287s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001238s | 0.001204s | 0.001234s | byte equality observed |
| mp_eval_or.test | 10 | 0.001253s | 0.001228s | 0.001216s | byte equality observed |
| mp_fill.test | 10 | 0.001217s | 0.001230s | 0.001205s | byte equality observed |
| mp_fill_2.test | 10 | 0.000574s | 0.000593s | 0.001160s | byte equality observed |
| mp_filter.test | 10 | 0.001206s | 0.001197s | 0.001194s | byte equality observed |
| mp_find.test | 10 | 0.001185s | 0.001205s | 0.001237s | byte equality observed |
| mp_find_if.test | 10 | 0.001225s | 0.001231s | 0.001187s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001234s | 0.001191s | 0.001221s | byte equality observed |
| mp_flatten.test | 10 | 0.001226s | 0.001199s | 0.001219s | byte equality observed |
| mp_fold.test | 10 | 0.001242s | 0.001306s | 0.001255s | byte equality observed |
| mp_fold_q.test | 10 | 0.001244s | 0.001209s | 0.001254s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001236s | 0.001183s | 0.001194s | byte equality observed |
| mp_for_each.test | 10 | 0.001234s | 0.001218s | 0.001198s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001219s | 0.001238s | 0.001222s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001245s | 0.001276s | 0.001228s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001276s | 0.001230s | 0.001187s | byte equality observed |
| mp_front.test | 10 | 0.001215s | 0.001237s | 0.001184s | byte equality observed |
| mp_front_2.test | 10 | 0.000593s | 0.000579s | 0.001202s | byte equality observed |
| mp_identity.test | 10 | 0.001211s | 0.001210s | 0.001267s | byte equality observed |
| mp_if.test | 10 | 0.001222s | 0.001266s | 0.001207s | byte equality observed |
| mp_if_sf.test | 10 | 0.001218s | 0.001203s | 0.001229s | byte equality observed |
| mp_inherit.test | 10 | 0.001224s | 0.001234s | 0.001241s | byte equality observed |
| mp_insert.test | 10 | 0.001259s | 0.001267s | 0.001186s | byte equality observed |
| mp_insert_2.test | 10 | 0.000564s | 0.000559s | 0.001175s | byte equality observed |
| mp_intersperse.test | 10 | 0.001226s | 0.001200s | 0.001282s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001215s | 0.001247s | 0.001204s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001232s | 0.001257s | 0.001218s | byte equality observed |
| mp_iota.test | 10 | 0.001229s | 0.001222s | 0.001260s | byte equality observed |
| mp_iota_2.test | 10 | 0.001245s | 0.001240s | 0.001233s | byte equality observed |
| mp_is_list.test | 10 | 0.001224s | 0.001179s | 0.001272s | byte equality observed |
| mp_is_map.test | 10 | 0.001190s | 0.001206s | 0.001226s | byte equality observed |
| mp_is_set.test | 10 | 0.001223s | 0.001217s | 0.001204s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001200s | 0.001232s | 0.001252s | byte equality observed |
| mp_iterate.test | 10 | 0.001204s | 0.001230s | 0.001224s | byte equality observed |
| mp_join.test | 10 | 0.001267s | 0.001272s | 0.001207s | byte equality observed |
| mp_lambda.test | 10 | 0.001227s | 0.001306s | 0.001188s | byte equality observed |
| mp_less.test | 10 | 0.001237s | 0.001195s | 0.001179s | byte equality observed |
| mp_list_c.test | 10 | 0.001226s | 0.001213s | 0.001216s | byte equality observed |
| mp_list_v.test | 10 | 0.000574s | 0.000558s | 0.001185s | byte equality observed |
| mp_map_contains.test | 10 | 0.001215s | 0.001195s | 0.001164s | byte equality observed |
| mp_map_erase.test | 10 | 0.001178s | 0.001219s | 0.001189s | byte equality observed |
| mp_map_find.test | 10 | 0.001195s | 0.001240s | 0.001243s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001237s | 0.001220s | 0.001220s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001223s | 0.001179s | 0.001254s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001211s | 0.001241s | 0.001179s | byte equality observed |
| mp_map_insert.test | 10 | 0.001237s | 0.001212s | 0.001185s | byte equality observed |
| mp_map_keys.test | 10 | 0.001192s | 0.001249s | 0.001200s | byte equality observed |
| mp_map_replace.test | 10 | 0.001252s | 0.001243s | 0.001195s | byte equality observed |
| mp_map_update.test | 10 | 0.001234s | 0.001227s | 0.001228s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001219s | 0.001215s | 0.001202s | byte equality observed |
| mp_max.test | 10 | 0.001212s | 0.001282s | 0.001210s | byte equality observed |
| mp_max_element.test | 10 | 0.001232s | 0.001265s | 0.001207s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000574s | 0.000581s | 0.001208s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001214s | 0.001225s | 0.001200s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000569s | 0.000590s | 0.001213s | byte equality observed |
| mp_min.test | 10 | 0.001220s | 0.001211s | 0.001198s | byte equality observed |
| mp_min_element.test | 10 | 0.001240s | 0.001186s | 0.001212s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000574s | 0.000579s | 0.001180s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001225s | 0.001246s | 0.001188s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000584s | 0.000579s | 0.001238s | byte equality observed |
| mp_none_of.test | 10 | 0.001193s | 0.001276s | 0.001189s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001186s | 0.001249s | 0.001241s | byte equality observed |
| mp_not_fn.test | 10 | 0.001204s | 0.001217s | 0.001252s | byte equality observed |
| mp_nth_element.test | 10 | 0.001197s | 0.001269s | 0.001302s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001201s | 0.001205s | 0.001217s | byte equality observed |
| mp_or.test | 10 | 0.001215s | 0.001222s | 0.001219s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001238s | 0.001225s | 0.001283s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001209s | 0.001224s | 0.001256s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001220s | 0.001200s | 0.001227s | byte equality observed |
| mp_partition.test | 10 | 0.001221s | 0.001176s | 0.001225s | byte equality observed |
| mp_partition_q.test | 10 | 0.001225s | 0.001195s | 0.001208s | byte equality observed |
| mp_plus.test | 10 | 0.001210s | 0.001282s | 0.001180s | byte equality observed |
| mp_pop_back.test | 10 | 0.001238s | 0.001229s | 0.001186s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000579s | 0.000572s | 0.001261s | byte equality observed |
| mp_pop_front.test | 10 | 0.001226s | 0.001221s | 0.001195s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000566s | 0.000587s | 0.001202s | byte equality observed |
| mp_power_set.test | 10 | 0.001218s | 0.001195s | 0.001248s | byte equality observed |
| mp_product.test | 10 | 0.001241s | 0.001214s | 0.001274s | byte equality observed |
| mp_push_back.test | 10 | 0.001219s | 0.001231s | 0.001235s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000575s | 0.000588s | 0.001235s | byte equality observed |
| mp_push_front.test | 10 | 0.001238s | 0.001245s | 0.001204s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000587s | 0.000569s | 0.001224s | byte equality observed |
| mp_quote.test | 10 | 0.001177s | 0.001227s | 0.001243s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001197s | 0.001226s | 0.001272s | byte equality observed |
| mp_remove.test | 10 | 0.001200s | 0.001245s | 0.001258s | byte equality observed |
| mp_remove_if.test | 10 | 0.001225s | 0.001235s | 0.001218s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001215s | 0.001235s | 0.001234s | byte equality observed |
| mp_rename.test | 10 | 0.001259s | 0.001254s | 0.001221s | byte equality observed |
| mp_rename_2.test | 10 | 0.000597s | 0.000600s | 0.001181s | byte equality observed |
| mp_rename_v.test | 10 | 0.000591s | 0.000591s | 0.001257s | byte equality observed |
| mp_repeat.test | 10 | 0.001262s | 0.001276s | 0.001217s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000590s | 0.000580s | 0.001225s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001200s | 0.001217s | 0.001207s | byte equality observed |
| mp_replace.test | 10 | 0.001217s | 0.001195s | 0.001222s | byte equality observed |
| mp_replace_at.test | 10 | 0.001217s | 0.001217s | 0.001301s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001196s | 0.001216s | 0.001265s | byte equality observed |
| mp_replace_front.test | 10 | 0.001248s | 0.001251s | 0.001210s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000579s | 0.000578s | 0.001219s | byte equality observed |
| mp_replace_if.test | 10 | 0.001208s | 0.001230s | 0.001214s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001211s | 0.001207s | 0.001199s | byte equality observed |
| mp_replace_second.test | 10 | 0.001246s | 0.001245s | 0.001192s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000574s | 0.000576s | 0.001185s | byte equality observed |
| mp_replace_third.test | 10 | 0.001227s | 0.001221s | 0.001230s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000573s | 0.000575s | 0.001184s | byte equality observed |
| mp_reverse.test | 10 | 0.001269s | 0.001237s | 0.001240s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001263s | 0.001242s | 0.001242s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001228s | 0.001232s | 0.001236s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001196s | 0.001240s | 0.001214s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001246s | 0.001245s | 0.001205s | byte equality observed |
| mp_same.test | 10 | 0.001214s | 0.001239s | 0.001192s | byte equality observed |
| mp_second.test | 10 | 0.001229s | 0.001233s | 0.001212s | byte equality observed |
| mp_second_2.test | 10 | 0.000596s | 0.000589s | 0.001178s | byte equality observed |
| mp_set_contains.test | 10 | 0.001253s | 0.001193s | 0.001253s | byte equality observed |
| mp_set_difference.test | 10 | 0.001194s | 0.001204s | 0.001229s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001222s | 0.001184s | 0.001281s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001212s | 0.001198s | 0.001233s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001193s | 0.001215s | 0.001218s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001215s | 0.001261s | 0.001310s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001222s | 0.001220s | 0.001185s | byte equality observed |
| mp_set_union.test | 10 | 0.001187s | 0.001298s | 0.001221s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001179s | 0.001229s | 0.001269s | byte equality observed |
| mp_similar.test | 10 | 0.001207s | 0.001252s | 0.001218s | byte equality observed |
| mp_size.test | 10 | 0.001218s | 0.001239s | 0.001202s | byte equality observed |
| mp_size_2.test | 10 | 0.000587s | 0.000586s | 0.001216s | byte equality observed |
| mp_slice.test | 10 | 0.001247s | 0.001244s | 0.001172s | byte equality observed |
| mp_slice_2.test | 10 | 0.000573s | 0.000588s | 0.001185s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001227s | 0.001269s | 0.001211s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001251s | 0.001218s | 0.001195s | byte equality observed |
| mp_sort.test | 10 | 0.001220s | 0.001202s | 0.001191s | byte equality observed |
| mp_sort_q.test | 10 | 0.001226s | 0.001238s | 0.001238s | byte equality observed |
| mp_split.test | 10 | 0.001242s | 0.001197s | 0.001226s | byte equality observed |
| mp_starts_with.test | 10 | 0.001227s | 0.001199s | 0.001208s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001229s | 0.001271s | 0.001163s | byte equality observed |
| mp_take.test | 10 | 0.001254s | 0.001191s | 0.001202s | byte equality observed |
| mp_take_2.test | 10 | 0.000593s | 0.000571s | 0.001228s | byte equality observed |
| mp_third.test | 10 | 0.001226s | 0.001240s | 0.001174s | byte equality observed |
| mp_third_2.test | 10 | 0.000573s | 0.000570s | 0.001250s | byte equality observed |
| mp_transform.test | 10 | 0.001229s | 0.001194s | 0.001177s | byte equality observed |
| mp_transform_2.test | 10 | 0.001241s | 0.001210s | 0.001223s | byte equality observed |
| mp_transform_front.test | 10 | 0.001213s | 0.001239s | 0.001171s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000583s | 0.000585s | 0.001220s | byte equality observed |
| mp_transform_if.test | 10 | 0.001208s | 0.001214s | 0.001213s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001238s | 0.001229s | 0.001183s | byte equality observed |
| mp_transform_q.test | 10 | 0.001238s | 0.001191s | 0.001197s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001236s | 0.001174s | 0.001194s | byte equality observed |
| mp_transform_second.test | 10 | 0.001235s | 0.001244s | 0.001184s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000602s | 0.000576s | 0.001223s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001206s | 0.001233s | 0.001207s | byte equality observed |
| mp_transform_third.test | 10 | 0.001219s | 0.001262s | 0.001189s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000579s | 0.000576s | 0.001213s | byte equality observed |
| mp_unique.test | 10 | 0.001203s | 0.001223s | 0.001211s | byte equality observed |
| mp_unique_if.test | 10 | 0.001281s | 0.001230s | 0.001241s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001251s | 0.001190s | 0.001207s | byte equality observed |
| mp_valid.test | 10 | 0.001192s | 0.001190s | 0.001209s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001201s | 0.001217s | 0.001187s | byte equality observed |
| mp_value.test | 10 | 0.000574s | 0.000568s | 0.001194s | byte equality observed |
| mp_with_index.test | 10 | 0.001625s | 0.001605s | 0.001527s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000589s | 0.000557s | 0.001187s | byte equality observed |
| mpl.test | 10 | 0.001224s | 0.001191s | 0.001233s | byte equality observed |
| mpl_list.test | 10 | 0.001246s | 0.001213s | 0.001194s | byte equality observed |
| mpl_tuple.test | 10 | 0.001228s | 0.001253s | 0.001230s | byte equality observed |
| mpl_version.test | 10 | 0.001265s | 0.001256s | 0.001217s | byte equality observed |
| set_version.test | 5 | 0.001204s | 0.001216s | 0.001283s | byte equality observed |
| tuple_apply.test | 10 | 0.001220s | 0.001245s | 0.001218s | byte equality observed |
| tuple_for_each.test | 10 | 0.001256s | 0.001256s | 0.001225s | byte equality observed |
| tuple_transform.test | 10 | 0.001224s | 0.001190s | 0.001223s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001220s | 0.001190s | 0.001238s | byte equality observed |
| tuple_version.test | 10 | 0.001239s | 0.001180s | 0.001280s | byte equality observed |
| utility_version.test | 10 | 0.001232s | 0.001235s | 0.001215s | byte equality observed |
| version.test | 10 | 0.001195s | 0.001250s | 0.001183s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
