# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.053476 | 0.102829 | 0.178201 | — | — | — |
| complex_h.test | COMPILE | 0.214941 | 0.443478 | 0.817000 | — | — | — |
| mp_size.test | RUN | 0.255081 | 1.368351 | 0.974400 | 0.001774 | 0.002129 | 0.001750 |
| mp_size_2.test | RUN | 0.020742 | 0.049714 | 0.078926 | 0.000766 | 0.000944 | 0.001960 |
| mp_empty.test | RUN | 0.250513 | 0.842998 | 0.863925 | 0.002168 | 0.002428 | 0.001892 |
| mp_empty_2.test | RUN | 0.021082 | 0.052571 | 0.082903 | 0.000791 | 0.001019 | 0.002086 |
| mp_assign.test | RUN | 0.283535 | 1.756151 | 1.193707 | 0.001784 | 0.002310 | 0.001957 |
| mp_assign_2.test | RUN | 0.020244 | 0.053879 | 0.075553 | 0.000915 | 0.000985 | 0.001866 |
| mp_clear.test | RUN | 0.237171 | 0.780241 | 0.900203 | 0.002113 | 0.001950 | 0.001688 |
| mp_clear_2.test | RUN | 0.021074 | 0.054218 | 0.076309 | 0.000898 | 0.000805 | 0.001994 |
| mp_front.test | RUN | 0.253723 | 1.223911 | 0.957911 | 0.001830 | 0.002073 | 0.001866 |
| mp_front_2.test | RUN | 0.019482 | 0.050007 | 0.083599 | 0.000817 | 0.000888 | 0.002157 |
| mp_pop_front.test | RUN | 0.247574 | 1.240215 | 0.969671 | 0.001998 | 0.001829 | 0.002169 |
| mp_pop_front_2.test | RUN | 0.021723 | 0.047519 | 0.070285 | 0.000750 | 0.000941 | 0.002058 |
| mp_second.test | RUN | 0.241527 | 0.813826 | 0.919856 | 0.001948 | 0.002035 | 0.002214 |
| mp_second_2.test | RUN | 0.021559 | 0.052361 | 0.085154 | 0.000906 | 0.001045 | 0.002123 |
| mp_third.test | RUN | 0.245614 | 0.746102 | 0.885994 | 0.002059 | 0.002174 | 0.002081 |
| mp_third_2.test | RUN | 0.023281 | 0.048973 | 0.082112 | 0.000815 | 0.000732 | 0.001642 |
| mp_push_front.test | RUN | 0.313510 | 2.589094 | 1.536592 | 0.001816 | 0.001935 | 0.002203 |
| mp_push_front_2.test | RUN | 0.022399 | 0.051494 | 0.084031 | 0.000907 | 0.000941 | 0.001843 |
| mp_push_back.test | RUN | 0.318559 | 2.590851 | 1.516633 | 0.001828 | 0.002281 | 0.002102 |
| mp_push_back_2.test | RUN | 0.022512 | 0.051816 | 0.084199 | 0.000840 | 0.001016 | 0.002050 |
| mp_rename.test | RUN | 0.300354 | 2.396280 | 1.332005 | 0.001932 | 0.002233 | 0.002124 |
| mp_rename_2.test | RUN | 0.020362 | 0.052844 | 0.083382 | 0.000797 | 0.000903 | 0.002046 |
| mp_append.test | RUN | 0.298570 | 2.731995 | 1.442613 | 0.002197 | 0.002221 | 0.002223 |
| mp_append_2.test | RUN | 0.660535 | 6.098626 | 1.872164 | 0.002010 | 0.002071 | 0.002172 |
| mp_append_3.test | RUN | 0.021374 | 0.047995 | 0.082595 | 0.000860 | 0.000759 | 0.002144 |
| mp_append_sf.test | RUN | 0.241120 | 0.684687 | 0.815236 | 0.001848 | 0.001944 | 0.001836 |
| mp_replace_front.test | RUN | 0.291739 | 1.957661 | 1.247450 | 0.001866 | 0.002166 | 0.002013 |
| mp_replace_front_2.test | RUN | 0.022154 | 0.049822 | 0.075879 | 0.000801 | 0.000864 | 0.001926 |
| mp_replace_second.test | RUN | 0.262219 | 1.280751 | 1.103648 | 0.002106 | 0.001903 | 0.002090 |
| mp_replace_second_2.test | RUN | 0.020858 | 0.053423 | 0.082109 | 0.000742 | 0.000968 | 0.002254 |
| mp_replace_third.test | RUN | 0.266957 | 1.057965 | 0.981079 | 0.001830 | 0.002085 | 0.002144 |
| mp_replace_third_2.test | RUN | 0.022817 | 0.046242 | 0.084208 | 0.000746 | 0.000730 | 0.002002 |
| mp_apply_q.test | RUN | 0.297275 | 2.381778 | 1.342977 | 0.002140 | 0.002185 | 0.002084 |
| mp_apply_q_sf.test | RUN | 0.237041 | 0.720445 | 0.854865 | 0.002092 | 0.002180 | 0.002157 |
| mp_is_list.test | RUN | 0.240817 | 0.835837 | 0.900911 | 0.001858 | 0.002256 | 0.002102 |
| mp_list_c.test | RUN | 0.259233 | 1.012883 | 0.978940 | 0.001957 | 0.002079 | 0.001649 |
| mp_transform_front.test | RUN | 0.277462 | 1.932382 | 1.183101 | 0.002078 | 0.002032 | 0.001849 |
| mp_transform_front_2.test | RUN | 0.021625 | 0.050920 | 0.069496 | 0.000873 | 0.000738 | 0.002006 |
| mp_transform_second.test | RUN | 0.262912 | 1.664959 | 1.033710 | 0.001955 | 0.001775 | 0.002202 |
| mp_transform_second_2.test | RUN | 0.021305 | 0.050477 | 0.083365 | 0.000763 | 0.000931 | 0.002051 |
| mp_transform_third.test | RUN | 0.255345 | 1.291412 | 0.980671 | 0.001928 | 0.002004 | 0.002271 |
| mp_transform_third_2.test | RUN | 0.021613 | 0.050511 | 0.082312 | 0.000779 | 0.000824 | 0.002152 |
| mp_list_v.test | RUN | 0.020278 | 0.051804 | 0.085131 | 0.000769 | 0.000733 | 0.001776 |
| mp_rename_v.test | RUN | 0.021414 | 0.052030 | 0.076672 | 0.000720 | 0.000909 | 0.002216 |
| mp_is_value_list.test | RUN | 0.239848 | 0.534705 | 0.813081 | 0.002138 | 0.001959 | 0.002242 |
| mp_transform.test | RUN | 0.541193 | 4.064096 | 2.394328 | 0.002174 | 0.001796 | 0.001947 |
| mp_transform_2.test | RUN | 0.231103 | 0.525136 | 0.835060 | 0.001990 | 0.002103 | 0.002090 |
| mp_transform_q.test | RUN | 0.538556 | 3.861653 | 2.343874 | 0.001760 | 0.001939 | 0.001998 |
| mp_transform_q_2.test | RUN | 0.551626 | 1.293898 | 3.081596 | 0.002020 | 0.001838 | 0.001664 |
| mp_transform_sf.test | RUN | 0.244340 | 0.740512 | 0.911263 | 0.002031 | 0.002158 | 0.001929 |
| mp_transform_if.test | RUN | 0.302532 | 1.942937 | 1.340955 | 0.001996 | 0.002083 | 0.001967 |
| mp_transform_if_q.test | RUN | 0.304105 | 1.962845 | 1.348728 | 0.001934 | 0.002052 | 0.001828 |
| mp_filter.test | RUN | 0.259314 | 1.206693 | 1.056059 | 0.001812 | 0.002250 | 0.002040 |
| mp_fill.test | RUN | 0.257631 | 0.878318 | 0.967758 | 0.001958 | 0.001968 | 0.002110 |
| mp_fill_2.test | RUN | 0.040222 | 0.083466 | 0.151210 | 0.000872 | 0.000992 | 0.002044 |
| mp_count.test | RUN | 0.491566 | 2.125118 | 1.496213 | 0.001759 | 0.001873 | 0.001799 |
| mp_count_if.test | RUN | 0.509285 | 2.187625 | 1.678314 | 0.001896 | 0.002062 | 0.002076 |
| mp_count_if_q.test | RUN | 0.259818 | 1.409622 | 0.999618 | 0.001872 | 0.002284 | 0.002108 |
| mp_contains.test | RUN | 0.250738 | 0.869029 | 0.944608 | 0.001761 | 0.002091 | 0.002118 |
| mp_starts_with.test | RUN | 0.261884 | 0.854966 | 0.901909 | 0.002106 | 0.001914 | 0.002014 |
| mp_starts_with_sf.test | RUN | 0.251706 | 0.736313 | 0.924420 | 0.001989 | 0.002186 | 0.002180 |
| mp_repeat.test | RUN | 0.339249 | 3.433246 | 1.719764 | 0.001984 | 0.002047 | 0.001701 |
| mp_repeat_2.test | RUN | 0.039703 | 0.082488 | 0.148406 | 0.000712 | 0.000957 | 0.001968 |
| mp_repeat_3.test | RUN | 0.313654 | 0.478343 | 0.877911 | 0.001818 | 0.002260 | 0.002014 |
| mp_product.test | RUN | 0.288122 | 2.097378 | 1.202531 | 0.001912 | 0.002037 | 0.001703 |
| mp_drop.test | RUN | 0.313084 | 2.593978 | 1.414215 | 0.001968 | 0.001867 | 0.002192 |
| mp_drop_2.test | RUN | 0.040725 | 0.083430 | 0.144653 | 0.000788 | 0.000963 | 0.001870 |
| mp_iota.test | RUN | 0.298386 | 2.206326 | 1.210206 | 0.001792 | 0.001898 | 0.002138 |
| mp_iota_2.test | RUN | 0.332289 | 2.626027 | 1.429877 | 0.001844 | 0.002276 | 0.001657 |
| mp_at.test | RUN | 0.280683 | 1.147834 | 1.078355 | 0.001839 | 0.001961 | 0.002144 |
| mp_at_2.test | RUN | 0.041032 | 0.077900 | 0.149473 | 0.000828 | 0.000718 | 0.002140 |
| mp_at_sf.test | RUN | 0.259930 | 0.734098 | 0.888503 | 0.001784 | 0.001982 | 0.002093 |
| mp_take.test | RUN | 0.376340 | 3.397539 | 1.664713 | 0.002008 | 0.001840 | 0.002126 |
| mp_take_2.test | RUN | 0.040769 | 0.080207 | 0.125127 | 0.000842 | 0.000892 | 0.002229 |
| mp_slice.test | RUN | 0.476568 | 3.432822 | 2.103081 | 0.002152 | 0.002098 | 0.002120 |
| mp_slice_2.test | RUN | 0.040482 | 0.081363 | 0.149303 | 0.000910 | 0.000792 | 0.001981 |
| mp_replace.test | RUN | 0.308339 | 1.764213 | 1.399422 | 0.002020 | 0.002060 | 0.001651 |
| mp_replace_if.test | RUN | 0.292677 | 1.561952 | 1.262975 | 0.001980 | 0.002018 | 0.001901 |
| mp_replace_if_q.test | RUN | 0.312247 | 1.572330 | 1.290087 | 0.001830 | 0.002245 | 0.002090 |
| mp_copy_if.test | RUN | 0.300262 | 2.215528 | 1.171970 | 0.002274 | 0.002022 | 0.002156 |
| mp_copy_if_q.test | RUN | 0.295299 | 2.210846 | 1.232094 | 0.002100 | 0.002102 | 0.002057 |
| mp_remove.test | RUN | 0.294242 | 1.461792 | 1.287444 | 0.001971 | 0.002198 | 0.002190 |
| mp_remove_if.test | RUN | 0.309092 | 2.329274 | 1.215349 | 0.001909 | 0.002293 | 0.002135 |
| mp_remove_if_q.test | RUN | 0.305975 | 2.305790 | 1.325139 | 0.001996 | 0.001953 | 0.002160 |
| mp_partition.test | RUN | 0.317093 | 2.143660 | 1.392917 | 0.001936 | 0.001787 | 0.002124 |
| mp_partition_q.test | RUN | 0.315988 | 2.160826 | 1.385491 | 0.001944 | 0.002100 | 0.002115 |
| mp_sort.test | RUN | 0.284399 | 1.573230 | 1.224246 | 0.002064 | 0.002119 | 0.002130 |
| mp_sort_q.test | RUN | 0.278542 | 1.545057 | 1.245397 | 0.002019 | 0.002086 | 0.002178 |
| mp_find.test | RUN | 0.275035 | 1.661992 | 1.106953 | 0.002102 | 0.001912 | 0.002050 |
| mp_find_if.test | RUN | 0.273329 | 1.536511 | 0.997678 | 0.002148 | 0.002129 | 0.002070 |
| mp_find_if_q.test | RUN | 0.306392 | 1.748949 | 1.278463 | 0.001866 | 0.002142 | 0.002206 |
| mp_reverse.test | RUN | 0.541550 | 4.505395 | 2.342022 | 0.002192 | 0.002226 | 0.001827 |
| mp_fold.test | RUN | 0.982293 | 3.523974 | 5.697524 | 0.001760 | 0.002106 | 0.002107 |
| mp_fold_q.test | RUN | 0.290206 | 1.553375 | 1.154509 | 0.001503 | 0.002133 | 0.001942 |
| mp_fold_q_sf.test | RUN | 0.247971 | 0.736469 | 0.916047 | 0.001967 | 0.002128 | 0.002081 |
| mp_reverse_fold.test | RUN | 0.491360 | 3.322192 | 1.662055 | 0.002170 | 0.002023 | 0.001888 |
| mp_reverse_fold_q.test | RUN | 0.303436 | 1.865321 | 1.271170 | 0.001842 | 0.002175 | 0.002126 |
| mp_unique.test | RUN | 0.291807 | 1.685632 | 1.200507 | 0.001694 | 0.002026 | 0.002067 |
| mp_unique_if.test | RUN | 0.517899 | 3.410151 | 1.829158 | 0.002119 | 0.002228 | 0.001826 |
| mp_unique_if_q.test | RUN | 0.427800 | 3.450112 | 1.587419 | 0.001839 | 0.002031 | 0.001819 |
| mp_all_of.test | RUN | 0.647296 | 1.908517 | 2.057685 | 0.002012 | 0.001954 | 0.002152 |
| mp_all_of_q.test | RUN | 0.267787 | 0.854842 | 0.943060 | 0.001893 | 0.002096 | 0.002112 |
| mp_any_of.test | RUN | 0.695407 | 1.970682 | 1.957519 | 0.002070 | 0.002132 | 0.002004 |
| mp_any_of_q.test | RUN | 0.247572 | 0.854164 | 0.955472 | 0.001988 | 0.001952 | 0.002150 |
| mp_none_of.test | RUN | 0.665718 | 1.981129 | 1.887618 | 0.002053 | 0.002011 | 0.001976 |
| mp_none_of_q.test | RUN | 0.251892 | 0.859723 | 0.959750 | 0.002120 | 0.002250 | 0.002043 |
| mp_replace_at.test | RUN | 0.296964 | 1.679972 | 1.396242 | 0.002392 | 0.001999 | 0.002188 |
| mp_replace_at_c.test | RUN | 0.319797 | 1.738790 | 1.302128 | 0.002029 | 0.002183 | 0.001984 |
| mp_for_each.test | RUN | 0.317070 | 1.227867 | 1.554194 | 0.002155 | 0.001895 | 0.002178 |
| mp_insert.test | RUN | 0.441589 | 3.451294 | 1.884059 | 0.001996 | 0.002176 | 0.002263 |
| mp_insert_2.test | RUN | 0.040201 | 0.074026 | 0.143679 | 0.000915 | 0.000912 | 0.002342 |
| mp_erase.test | RUN | 0.493440 | 3.599358 | 2.294280 | 0.002038 | 0.002100 | 0.001896 |
| mp_erase_2.test | RUN | 0.038862 | 0.076852 | 0.156055 | 0.000858 | 0.000961 | 0.001840 |
| mp_with_index.test | RUN | 0.720126 | 7.535728 | 4.964918 | 0.002386 | 0.002608 | 0.002572 |
| mp_with_index_cx.test | RUN | 0.003759 | 0.023765 | 0.030796 | 0.000871 | 0.000961 | 0.002027 |
| mp_from_sequence.test | RUN | 0.298818 | 1.958378 | 1.262869 | 0.001775 | 0.001958 | 0.002178 |
| mp_from_sequence_2.test | RUN | 0.321756 | 2.320902 | 1.417650 | 0.001647 | 0.002019 | 0.002016 |
| mp_from_sequence_3.test | RUN | 0.273838 | 1.013664 | 0.983466 | 0.001824 | 0.002016 | 0.002107 |
| mp_min_element.test | RUN | 0.271347 | 0.927831 | 0.992545 | 0.001884 | 0.002196 | 0.001791 |
| mp_min_element_2.test | RUN | 0.037818 | 0.081515 | 0.152301 | 0.000827 | 0.000890 | 0.002074 |
| mp_min_element_q.test | RUN | 0.260033 | 0.945270 | 0.937463 | 0.001921 | 0.001591 | 0.001704 |
| mp_min_element_q_2.test | RUN | 0.039048 | 0.080373 | 0.150005 | 0.000854 | 0.000858 | 0.001973 |
| mp_max_element.test | RUN | 0.265195 | 0.960175 | 0.911095 | 0.002069 | 0.002203 | 0.002086 |
| mp_max_element_2.test | RUN | 0.036284 | 0.082942 | 0.150445 | 0.000882 | 0.000949 | 0.001959 |
| mp_max_element_q.test | RUN | 0.263525 | 0.942853 | 0.969432 | 0.002038 | 0.002238 | 0.002159 |
| mp_max_element_q_2.test | RUN | 0.039972 | 0.080315 | 0.137242 | 0.000827 | 0.000972 | 0.002016 |
| mp_nth_element.test | RUN | 0.291248 | 1.278545 | 1.167747 | 0.001898 | 0.001948 | 0.001748 |
| mp_nth_element_q.test | RUN | 0.286108 | 1.315087 | 1.144643 | 0.002140 | 0.002210 | 0.002002 |
| mp_back.test | RUN | 0.278490 | 1.085316 | 1.103676 | 0.001894 | 0.002111 | 0.002154 |
| mp_back_2.test | RUN | 0.038375 | 0.075248 | 0.146800 | 0.000912 | 0.000799 | 0.001845 |
| mp_pop_back.test | RUN | 0.752975 | 6.931518 | 2.165162 | 0.002136 | 0.001897 | 0.001612 |
| mp_pop_back_2.test | RUN | 0.038544 | 0.081374 | 0.149809 | 0.000919 | 0.000784 | 0.002116 |
| mp_flatten.test | RUN | 0.334181 | 2.469211 | 1.504379 | 0.002052 | 0.002152 | 0.002148 |
| mp_rotate_left.test | RUN | 0.322818 | 2.657847 | 1.511707 | 0.001907 | 0.002080 | 0.001826 |
| mp_rotate_right.test | RUN | 0.326712 | 2.685989 | 1.524177 | 0.002119 | 0.002100 | 0.002162 |
| mp_power_set.test | RUN | 0.313819 | 2.622813 | 1.500914 | 0.002030 | 0.002196 | 0.002176 |
| mp_partial_sum.test | RUN | 0.431365 | 3.479131 | 1.689264 | 0.001736 | 0.002092 | 0.002086 |
| mp_iterate.test | RUN | 0.294527 | 1.055863 | 1.230828 | 0.001778 | 0.002210 | 0.002058 |
| mp_pairwise_fold.test | RUN | 0.319884 | 2.357008 | 1.537786 | 0.002186 | 0.002282 | 0.002124 |
| mp_pairwise_fold_q.test | RUN | 0.248835 | 0.742967 | 0.914748 | 0.002130 | 0.002048 | 0.002207 |
| mp_sliding_fold.test | RUN | 0.624324 | 4.491991 | 2.762911 | 0.002112 | 0.002026 | 0.001792 |
| mp_sliding_fold_q.test | RUN | 0.622009 | 4.481900 | 2.711551 | 0.001858 | 0.002113 | 0.002173 |
| mp_intersperse.test | RUN | 0.300714 | 1.738946 | 1.357874 | 0.001850 | 0.002124 | 0.002206 |
| mp_split.test | RUN | 0.433951 | 3.285275 | 1.847501 | 0.002132 | 0.002194 | 0.002276 |
| mp_join.test | RUN | 0.345407 | 2.747802 | 1.611188 | 0.002627 | 0.002152 | 0.002213 |
| integral.test | RUN | 0.257037 | 1.243653 | 1.013903 | 0.001898 | 0.002099 | 0.002057 |
| mp_value.test | RUN | 0.018173 | 0.041090 | 0.065845 | 0.000762 | 0.000904 | 0.002090 |
| mp_identity.test | RUN | 0.252222 | 1.138552 | 0.989431 | 0.002210 | 0.001780 | 0.002029 |
| mp_inherit.test | RUN | 0.250780 | 0.841559 | 0.892964 | 0.001940 | 0.001928 | 0.002191 |
| mp_if.test | RUN | 0.244625 | 0.933859 | 0.931097 | 0.001786 | 0.001924 | 0.001736 |
| mp_if_sf.test | RUN | 0.231514 | 0.709542 | 0.824767 | 0.001816 | 0.002098 | 0.001852 |
| mp_eval_if.test | RUN | 0.254769 | 0.992464 | 0.968177 | 0.001912 | 0.002085 | 0.002207 |
| mp_eval_if_sf.test | RUN | 0.248163 | 0.727238 | 0.899646 | 0.001856 | 0.001974 | 0.002139 |
| mp_valid.test | RUN | 0.246758 | 0.724234 | 0.845168 | 0.001761 | 0.001952 | 0.002181 |
| mp_defer.test | RUN | 0.262577 | 1.190548 | 1.025249 | 0.001848 | 0.002305 | 0.002118 |
| mp_quote.test | RUN | 0.265382 | 1.225332 | 1.057970 | 0.001948 | 0.002058 | 0.002072 |
| mp_invoke_q.test | RUN | 0.281990 | 1.601259 | 1.146233 | 0.002170 | 0.002116 | 0.001952 |
| mp_invoke_q_sf.test | RUN | 0.239132 | 0.696236 | 0.841751 | 0.002044 | 0.002222 | 0.001872 |
| mp_quote_trait.test | RUN | 0.259872 | 1.321483 | 1.046103 | 0.001967 | 0.001781 | 0.002102 |
| mp_cond.test | RUN | 0.241534 | 0.830315 | 0.899825 | 0.001882 | 0.001856 | 0.001857 |
| mp_cond_sf.test | RUN | 0.238030 | 0.707694 | 0.887428 | 0.002054 | 0.002244 | 0.002184 |
| mp_not_fn.test | RUN | 0.240412 | 0.709105 | 0.860662 | 0.002069 | 0.002116 | 0.002173 |
| mp_eval_if_not.test | RUN | 0.258528 | 0.986047 | 0.903943 | 0.002026 | 0.001933 | 0.002110 |
| mp_eval_or.test | RUN | 0.232821 | 0.552681 | 0.882516 | 0.002035 | 0.002108 | 0.001873 |
| mp_compose.test | RUN | 0.266520 | 1.626154 | 1.080885 | 0.001942 | 0.001858 | 0.002138 |
| mp_valid_and_true.test | RUN | 0.239059 | 0.854695 | 0.895190 | 0.002079 | 0.002164 | 0.001907 |
| mp_compose_sf.test | COMPILE | 0.058402 | 0.102109 | 0.197399 | — | — | — |
| integer_sequence.test | RUN | 0.288667 | 1.593007 | 1.238737 | 0.002124 | 0.002150 | 0.002076 |
| tuple_for_each.test | RUN | 0.246791 | 0.650908 | 0.902104 | 0.001854 | 0.002122 | 0.002135 |
| tuple_for_each_cx.test | COMPILE | 0.044151 | 0.089355 | 0.164127 | — | — | — |
| tuple_apply.test | RUN | 0.247793 | 0.619024 | 0.957800 | 0.001994 | 0.001906 | 0.002056 |
| tuple_apply_cx.test | COMPILE | 0.067173 | 0.121514 | 0.237875 | — | — | — |
| construct_from_tuple.test | RUN | 0.251868 | 0.667059 | 0.924142 | 0.001850 | 0.002232 | 0.002094 |
| construct_from_tuple_cx.test | COMPILE | 0.069145 | 0.131143 | 0.228424 | — | — | — |
| tuple_transform.test | RUN | 0.392259 | 1.340972 | 1.816315 | 0.002052 | 0.001871 | 0.001812 |
| tuple_transform_2.test | RUN | 0.354053 | 0.996859 | 1.685171 | 0.001976 | 0.001984 | 0.002102 |
| tuple_transform_cx.test | COMPILE | 0.053991 | 0.119043 | 0.233880 | — | — | — |
| mp_set_contains.test | RUN | 0.251319 | 0.857331 | 0.962954 | 0.002060 | 0.001892 | 0.002134 |
| mp_set_push_back.test | RUN | 0.323095 | 2.570047 | 1.533014 | 0.002062 | 0.002197 | 0.002033 |
| mp_set_push_front.test | RUN | 0.439798 | 3.052404 | 1.684962 | 0.001988 | 0.002084 | 0.001780 |
| mp_is_set.test | RUN | 0.269563 | 0.861833 | 0.961770 | 0.002036 | 0.002082 | 0.002074 |
| mp_set_union.test | RUN | 0.307607 | 2.193067 | 1.414831 | 0.001783 | 0.002092 | 0.002066 |
| mp_set_union_sf.test | RUN | 0.252099 | 0.697465 | 0.909537 | 0.001855 | 0.002083 | 0.001853 |
| mp_set_difference.test | RUN | 0.289801 | 1.738684 | 1.200795 | 0.002026 | 0.002114 | 0.002062 |
| mp_set_difference_sf.test | RUN | 0.244742 | 0.699987 | 0.893180 | 0.001966 | 0.002074 | 0.002178 |
| mp_set_intersection.test | RUN | 0.288274 | 1.721656 | 1.230503 | 0.002086 | 0.002200 | 0.002186 |
| mp_set_intersection_sf.test | RUN | 0.250403 | 0.706247 | 0.871877 | 0.001809 | 0.002128 | 0.002042 |
| mp_all.test | RUN | 0.248782 | 0.860248 | 0.940549 | 0.002366 | 0.002405 | 0.002026 |
| mp_all_2.test | RUN | 0.693905 | 1.818269 | 2.020337 | 0.001964 | 0.002266 | 0.002084 |
| mp_and.test | RUN | 0.250160 | 0.850132 | 0.921371 | 0.002048 | 0.001962 | 0.001980 |
| mp_any.test | RUN | 0.255559 | 0.794143 | 0.916510 | 0.001807 | 0.002152 | 0.001945 |
| mp_any_2.test | RUN | 0.692084 | 1.800434 | 2.040722 | 0.001738 | 0.002156 | 0.002071 |
| mp_or.test | RUN | 0.259728 | 0.802645 | 0.933968 | 0.001927 | 0.002225 | 0.002076 |
| mp_same.test | RUN | 0.469916 | 1.387844 | 1.400763 | 0.001886 | 0.002305 | 0.002180 |
| mp_plus.test | RUN | 0.256128 | 1.005738 | 0.951901 | 0.001774 | 0.002012 | 0.002145 |
| mp_less.test | RUN | 0.236901 | 0.854389 | 0.835393 | 0.002113 | 0.002228 | 0.002106 |
| mp_min.test | RUN | 0.244896 | 0.786204 | 0.887563 | 0.002100 | 0.002272 | 0.002194 |
| mp_max.test | RUN | 0.257104 | 0.863382 | 0.953779 | 0.001849 | 0.002288 | 0.001959 |
| mp_similar.test | RUN | 0.244194 | 0.857544 | 0.940409 | 0.001780 | 0.001994 | 0.001977 |
| mp_map_find.test | RUN | 0.284759 | 1.528287 | 1.185030 | 0.002163 | 0.001808 | 0.002237 |
| mp_map_find_2.test | RUN | 0.263379 | 0.638817 | 1.019161 | 0.001896 | 0.002234 | 0.002112 |
| mp_map_find_3.test | RUN | 0.264806 | 0.607775 | 1.060705 | 0.001818 | 0.001996 | 0.002108 |
| mp_map_find_4.test | RUN | 0.252562 | 0.585407 | 0.981484 | 0.001788 | 0.001699 | 0.001748 |
| mp_map_contains.test | RUN | 0.254817 | 0.871017 | 0.945191 | 0.002096 | 0.002238 | 0.002072 |
| mp_map_insert.test | RUN | 0.344762 | 2.860335 | 1.641575 | 0.001808 | 0.002218 | 0.002139 |
| mp_map_replace.test | RUN | 0.441232 | 3.232756 | 1.876363 | 0.002108 | 0.002212 | 0.002027 |
| mp_map_erase.test | RUN | 0.335100 | 2.417864 | 1.598673 | 0.001742 | 0.002070 | 0.001832 |
| mp_map_update.test | RUN | 0.289278 | 1.585388 | 1.224518 | 0.002136 | 0.002139 | 0.002256 |
| mp_map_update_q.test | RUN | 0.299160 | 1.594816 | 1.183476 | 0.001803 | 0.001898 | 0.001908 |
| mp_map_keys.test | RUN | 0.295909 | 1.410713 | 1.233208 | 0.001767 | 0.001970 | 0.002068 |
| mp_is_map.test | RUN | 0.265876 | 0.877301 | 1.011565 | 0.002032 | 0.002038 | 0.001858 |
| mp_bind.test | RUN | 0.321626 | 2.535920 | 1.423385 | 0.002086 | 0.002050 | 0.002127 |
| mp_bind_q.test | RUN | 0.279848 | 1.576763 | 1.206969 | 0.002143 | 0.001970 | 0.001976 |
| mp_bind_front.test | RUN | 0.284006 | 1.759256 | 1.179501 | 0.001673 | 0.001966 | 0.001776 |
| mp_bind_back.test | RUN | 0.288423 | 1.766447 | 1.126224 | 0.002030 | 0.002136 | 0.002102 |
| mp_lambda.test | RUN | 0.614223 | 5.072364 | 2.831574 | 0.001900 | 0.001686 | 0.002142 |
| mpl.test | RUN | 0.552162 | 1.430683 | 2.323936 | 0.002070 | 0.002201 | 0.001758 |
| mpl_list.test | RUN | 0.314879 | 1.039431 | 1.138738 | 0.001971 | 0.002067 | 0.002142 |
| mpl_tuple.test | RUN | 0.315492 | 1.045842 | 1.146869 | 0.002068 | 0.002060 | 0.002105 |
| version.test | RUN | 0.166472 | 0.381554 | 0.589712 | 0.001856 | 0.002149 | 0.001926 |
| mp11_version.test | RUN | 0.199360 | 0.456180 | 0.656015 | 0.001694 | 0.001936 | 0.002064 |
| list_version.test | RUN | 0.174150 | 0.387082 | 0.628969 | 0.001796 | 0.002067 | 0.001782 |
| algorithm_version.test | RUN | 0.184544 | 0.427176 | 0.658681 | 0.002127 | 0.002208 | 0.001720 |
| integral_version.test | RUN | 0.168465 | 0.384871 | 0.601200 | 0.002132 | 0.002016 | 0.002053 |
| utility_version.test | RUN | 0.166893 | 0.392285 | 0.617395 | 0.001728 | 0.002023 | 0.001942 |
| function_version.test | RUN | 0.180390 | 0.390544 | 0.582208 | 0.001956 | 0.002046 | 0.001568 |
| map_version.test | RUN | 0.178376 | 0.428343 | 0.655134 | 0.002104 | 0.002168 | 0.001857 |
| set_version.test | RUN | 0.168548 | 0.399940 | 0.613529 | 0.001805 | 0.002146 | 0.001987 |
| bind_version.test | RUN | 0.187816 | 0.417778 | 0.633621 | 0.001914 | 0.001982 | 0.001948 |
| integer_sequence_version.test | RUN | 0.161867 | 0.387632 | 0.525856 | 0.002015 | 0.002063 | 0.002106 |
| tuple_version.test | RUN | 0.179554 | 0.420004 | 0.445668 | 0.001616 | 0.002194 | 0.001878 |
| mpl_version.test | RUN | 0.124319 | 0.293467 | 0.564757 | 0.001610 | 0.001556 | 0.001463 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.013×, 1.004× | 0.987× |
| clang | 1.093× | 1.092×, 1.094× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001139s | 0.001136s | 0.001148s | byte equality observed |
| bind_version.test | 10 | 0.001155s | 0.001127s | 0.001143s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001146s | 0.001129s | 0.001146s | byte equality observed |
| function_version.test | 10 | 0.001156s | 0.001159s | 0.001178s | byte equality observed |
| integer_sequence.test | 10 | 0.001149s | 0.001183s | 0.001259s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001128s | 0.001146s | 0.001267s | byte equality observed |
| integral.test | 10 | 0.001130s | 0.001209s | 0.001276s | byte equality observed |
| integral_version.test | 10 | 0.001136s | 0.001161s | 0.001243s | byte equality observed |
| list_version.test | 10 | 0.001132s | 0.001159s | 0.001238s | byte equality observed |
| map_version.test | 10 | 0.001124s | 0.001144s | 0.001255s | byte equality observed |
| mp11_version.test | 10 | 0.001132s | 0.001126s | 0.001283s | byte equality observed |
| mp_all.test | 10 | 0.001119s | 0.001144s | 0.001211s | byte equality observed |
| mp_all_2.test | 10 | 0.001114s | 0.001134s | 0.001254s | byte equality observed |
| mp_all_of.test | 10 | 0.001121s | 0.001149s | 0.001243s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001119s | 0.001154s | 0.001237s | byte equality observed |
| mp_and.test | 10 | 0.001116s | 0.001162s | 0.001269s | byte equality observed |
| mp_any.test | 10 | 0.001132s | 0.001175s | 0.001245s | byte equality observed |
| mp_any_2.test | 10 | 0.001187s | 0.001168s | 0.001314s | byte equality observed |
| mp_any_of.test | 10 | 0.001165s | 0.001156s | 0.001315s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001250s | 0.001146s | 0.001270s | byte equality observed |
| mp_append.test | 10 | 0.001228s | 0.001166s | 0.001296s | byte equality observed |
| mp_append_2.test | 10 | 0.001265s | 0.001153s | 0.001272s | byte equality observed |
| mp_append_3.test | 10 | 0.000591s | 0.000555s | 0.001291s | byte equality observed |
| mp_append_sf.test | 10 | 0.001221s | 0.001201s | 0.001182s | byte equality observed |
| mp_apply_q.test | 10 | 0.001268s | 0.001207s | 0.001267s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001266s | 0.001188s | 0.001259s | byte equality observed |
| mp_assign.test | 10 | 0.001276s | 0.001230s | 0.001215s | byte equality observed |
| mp_assign_2.test | 10 | 0.000580s | 0.000602s | 0.001183s | byte equality observed |
| mp_at.test | 10 | 0.001260s | 0.001262s | 0.001204s | byte equality observed |
| mp_at_2.test | 10 | 0.000588s | 0.000578s | 0.001246s | byte equality observed |
| mp_at_sf.test | 10 | 0.001203s | 0.001240s | 0.001216s | byte equality observed |
| mp_back.test | 10 | 0.001298s | 0.001237s | 0.001236s | byte equality observed |
| mp_back_2.test | 10 | 0.000585s | 0.000591s | 0.001249s | byte equality observed |
| mp_bind.test | 10 | 0.001240s | 0.001306s | 0.001243s | byte equality observed |
| mp_bind_back.test | 10 | 0.001234s | 0.001247s | 0.001296s | byte equality observed |
| mp_bind_front.test | 10 | 0.001259s | 0.001245s | 0.001242s | byte equality observed |
| mp_bind_q.test | 10 | 0.001242s | 0.001245s | 0.001279s | byte equality observed |
| mp_clear.test | 10 | 0.001255s | 0.001268s | 0.001245s | byte equality observed |
| mp_clear_2.test | 10 | 0.000590s | 0.000588s | 0.001194s | byte equality observed |
| mp_compose.test | 10 | 0.001217s | 0.001275s | 0.001240s | byte equality observed |
| mp_cond.test | 10 | 0.001234s | 0.001324s | 0.001192s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001232s | 0.001247s | 0.001218s | byte equality observed |
| mp_contains.test | 10 | 0.001268s | 0.001274s | 0.001321s | byte equality observed |
| mp_copy_if.test | 10 | 0.001262s | 0.001285s | 0.001243s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001217s | 0.001309s | 0.001229s | byte equality observed |
| mp_count.test | 10 | 0.001212s | 0.001249s | 0.001255s | byte equality observed |
| mp_count_if.test | 10 | 0.001218s | 0.001262s | 0.001237s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001229s | 0.001309s | 0.001260s | byte equality observed |
| mp_defer.test | 10 | 0.001264s | 0.001264s | 0.001239s | byte equality observed |
| mp_drop.test | 10 | 0.001245s | 0.001264s | 0.001239s | byte equality observed |
| mp_drop_2.test | 10 | 0.000588s | 0.000601s | 0.001222s | byte equality observed |
| mp_empty.test | 10 | 0.001249s | 0.001252s | 0.001228s | byte equality observed |
| mp_empty_2.test | 10 | 0.000591s | 0.000608s | 0.001182s | byte equality observed |
| mp_erase.test | 10 | 0.001305s | 0.001259s | 0.001212s | byte equality observed |
| mp_erase_2.test | 10 | 0.000594s | 0.000606s | 0.001198s | byte equality observed |
| mp_eval_if.test | 10 | 0.001269s | 0.001223s | 0.001182s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001256s | 0.001225s | 0.001227s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001247s | 0.001250s | 0.001319s | byte equality observed |
| mp_eval_or.test | 10 | 0.001266s | 0.001231s | 0.001254s | byte equality observed |
| mp_fill.test | 10 | 0.001267s | 0.001270s | 0.001230s | byte equality observed |
| mp_fill_2.test | 10 | 0.000591s | 0.000586s | 0.001263s | byte equality observed |
| mp_filter.test | 10 | 0.001243s | 0.001240s | 0.001230s | byte equality observed |
| mp_find.test | 10 | 0.001240s | 0.001272s | 0.001224s | byte equality observed |
| mp_find_if.test | 10 | 0.001272s | 0.001294s | 0.001310s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001282s | 0.001324s | 0.001256s | byte equality observed |
| mp_flatten.test | 10 | 0.001248s | 0.001276s | 0.001234s | byte equality observed |
| mp_fold.test | 10 | 0.001288s | 0.001245s | 0.001246s | byte equality observed |
| mp_fold_q.test | 10 | 0.001251s | 0.001273s | 0.001255s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001248s | 0.001228s | 0.001222s | byte equality observed |
| mp_for_each.test | 10 | 0.001273s | 0.001225s | 0.001276s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001236s | 0.001220s | 0.001263s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001267s | 0.001224s | 0.001249s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001247s | 0.001259s | 0.001248s | byte equality observed |
| mp_front.test | 10 | 0.001232s | 0.001279s | 0.001222s | byte equality observed |
| mp_front_2.test | 10 | 0.000585s | 0.000593s | 0.001266s | byte equality observed |
| mp_identity.test | 10 | 0.001213s | 0.001223s | 0.001265s | byte equality observed |
| mp_if.test | 10 | 0.001214s | 0.001317s | 0.001248s | byte equality observed |
| mp_if_sf.test | 10 | 0.001230s | 0.001305s | 0.001228s | byte equality observed |
| mp_inherit.test | 10 | 0.001244s | 0.001195s | 0.001249s | byte equality observed |
| mp_insert.test | 10 | 0.001281s | 0.001274s | 0.001235s | byte equality observed |
| mp_insert_2.test | 10 | 0.000594s | 0.000589s | 0.001212s | byte equality observed |
| mp_intersperse.test | 10 | 0.001228s | 0.001292s | 0.001275s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001225s | 0.001268s | 0.001267s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001258s | 0.001235s | 0.001293s | byte equality observed |
| mp_iota.test | 10 | 0.001258s | 0.001340s | 0.001231s | byte equality observed |
| mp_iota_2.test | 10 | 0.001217s | 0.001304s | 0.001238s | byte equality observed |
| mp_is_list.test | 10 | 0.001272s | 0.001264s | 0.001241s | byte equality observed |
| mp_is_map.test | 10 | 0.001233s | 0.001333s | 0.001274s | byte equality observed |
| mp_is_set.test | 10 | 0.001223s | 0.001319s | 0.001221s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001259s | 0.001263s | 0.001250s | byte equality observed |
| mp_iterate.test | 10 | 0.001246s | 0.001259s | 0.001239s | byte equality observed |
| mp_join.test | 10 | 0.001251s | 0.001247s | 0.001261s | byte equality observed |
| mp_lambda.test | 10 | 0.001289s | 0.001249s | 0.001259s | byte equality observed |
| mp_less.test | 10 | 0.001238s | 0.001244s | 0.001237s | byte equality observed |
| mp_list_c.test | 10 | 0.001212s | 0.001330s | 0.001293s | byte equality observed |
| mp_list_v.test | 10 | 0.000583s | 0.000594s | 0.001195s | byte equality observed |
| mp_map_contains.test | 10 | 0.001237s | 0.001288s | 0.001230s | byte equality observed |
| mp_map_erase.test | 10 | 0.001299s | 0.001258s | 0.001185s | byte equality observed |
| mp_map_find.test | 10 | 0.001253s | 0.001262s | 0.001204s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001265s | 0.001262s | 0.001240s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001209s | 0.001257s | 0.001251s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001213s | 0.001263s | 0.001291s | byte equality observed |
| mp_map_insert.test | 10 | 0.001218s | 0.001304s | 0.001211s | byte equality observed |
| mp_map_keys.test | 10 | 0.001241s | 0.001282s | 0.001251s | byte equality observed |
| mp_map_replace.test | 10 | 0.001252s | 0.001278s | 0.001261s | byte equality observed |
| mp_map_update.test | 10 | 0.001260s | 0.001289s | 0.001209s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001236s | 0.001273s | 0.001245s | byte equality observed |
| mp_max.test | 10 | 0.001255s | 0.001202s | 0.001268s | byte equality observed |
| mp_max_element.test | 10 | 0.001273s | 0.001280s | 0.001249s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000598s | 0.000601s | 0.001195s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001234s | 0.001278s | 0.001181s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000585s | 0.000600s | 0.001226s | byte equality observed |
| mp_min.test | 10 | 0.001259s | 0.001275s | 0.001207s | byte equality observed |
| mp_min_element.test | 10 | 0.001239s | 0.001253s | 0.001259s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000589s | 0.000594s | 0.001201s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001261s | 0.001274s | 0.001208s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000592s | 0.000597s | 0.001201s | byte equality observed |
| mp_none_of.test | 10 | 0.001227s | 0.001220s | 0.001217s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001258s | 0.001305s | 0.001242s | byte equality observed |
| mp_not_fn.test | 10 | 0.001243s | 0.001258s | 0.001235s | byte equality observed |
| mp_nth_element.test | 10 | 0.001245s | 0.001222s | 0.001215s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001233s | 0.001270s | 0.001216s | byte equality observed |
| mp_or.test | 10 | 0.001261s | 0.001250s | 0.001267s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001231s | 0.001280s | 0.001268s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001214s | 0.001273s | 0.001235s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001257s | 0.001273s | 0.001194s | byte equality observed |
| mp_partition.test | 10 | 0.001213s | 0.001228s | 0.001223s | byte equality observed |
| mp_partition_q.test | 10 | 0.001210s | 0.001234s | 0.001252s | byte equality observed |
| mp_plus.test | 10 | 0.001240s | 0.001250s | 0.001262s | byte equality observed |
| mp_pop_back.test | 10 | 0.001305s | 0.001276s | 0.001210s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000595s | 0.000587s | 0.001167s | byte equality observed |
| mp_pop_front.test | 10 | 0.001251s | 0.001258s | 0.001208s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000597s | 0.000577s | 0.001204s | byte equality observed |
| mp_power_set.test | 10 | 0.001226s | 0.001214s | 0.001254s | byte equality observed |
| mp_product.test | 10 | 0.001249s | 0.001234s | 0.001216s | byte equality observed |
| mp_push_back.test | 10 | 0.001251s | 0.001299s | 0.001215s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000587s | 0.000590s | 0.001233s | byte equality observed |
| mp_push_front.test | 10 | 0.001263s | 0.001287s | 0.001206s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000599s | 0.000597s | 0.001180s | byte equality observed |
| mp_quote.test | 10 | 0.001219s | 0.001234s | 0.001225s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001219s | 0.001285s | 0.001264s | byte equality observed |
| mp_remove.test | 10 | 0.001234s | 0.001296s | 0.001238s | byte equality observed |
| mp_remove_if.test | 10 | 0.001241s | 0.001259s | 0.001238s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001255s | 0.001241s | 0.001213s | byte equality observed |
| mp_rename.test | 10 | 0.001251s | 0.001317s | 0.001236s | byte equality observed |
| mp_rename_2.test | 10 | 0.000613s | 0.000597s | 0.001198s | byte equality observed |
| mp_rename_v.test | 10 | 0.000594s | 0.000597s | 0.001198s | byte equality observed |
| mp_repeat.test | 10 | 0.001298s | 0.001329s | 0.001204s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000582s | 0.000595s | 0.001230s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001236s | 0.001279s | 0.001222s | byte equality observed |
| mp_replace.test | 10 | 0.001271s | 0.001278s | 0.001249s | byte equality observed |
| mp_replace_at.test | 10 | 0.001242s | 0.001255s | 0.001280s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001256s | 0.001274s | 0.001261s | byte equality observed |
| mp_replace_front.test | 10 | 0.001245s | 0.001286s | 0.001221s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000596s | 0.000595s | 0.001250s | byte equality observed |
| mp_replace_if.test | 10 | 0.001238s | 0.001236s | 0.001202s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001223s | 0.001239s | 0.001200s | byte equality observed |
| mp_replace_second.test | 10 | 0.001239s | 0.001279s | 0.001209s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000579s | 0.000599s | 0.001194s | byte equality observed |
| mp_replace_third.test | 10 | 0.001285s | 0.001248s | 0.001213s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000579s | 0.000583s | 0.001208s | byte equality observed |
| mp_reverse.test | 10 | 0.001247s | 0.001210s | 0.001231s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001237s | 0.001219s | 0.001289s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001290s | 0.001241s | 0.001232s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001235s | 0.001245s | 0.001290s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001227s | 0.001260s | 0.001277s | byte equality observed |
| mp_same.test | 10 | 0.001230s | 0.001220s | 0.001317s | byte equality observed |
| mp_second.test | 10 | 0.001257s | 0.001270s | 0.001288s | byte equality observed |
| mp_second_2.test | 10 | 0.000600s | 0.000599s | 0.001211s | byte equality observed |
| mp_set_contains.test | 10 | 0.001251s | 0.001262s | 0.001295s | byte equality observed |
| mp_set_difference.test | 10 | 0.001266s | 0.001237s | 0.001262s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001239s | 0.001255s | 0.001268s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001246s | 0.001234s | 0.001299s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001233s | 0.001291s | 0.001263s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001262s | 0.001241s | 0.001292s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001243s | 0.001283s | 0.001266s | byte equality observed |
| mp_set_union.test | 10 | 0.001262s | 0.001283s | 0.001307s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001221s | 0.001246s | 0.001297s | byte equality observed |
| mp_similar.test | 10 | 0.001232s | 0.001239s | 0.001267s | byte equality observed |
| mp_size.test | 10 | 0.001248s | 0.001256s | 0.001258s | byte equality observed |
| mp_size_2.test | 10 | 0.000595s | 0.000582s | 0.001251s | byte equality observed |
| mp_slice.test | 10 | 0.001285s | 0.001285s | 0.001203s | byte equality observed |
| mp_slice_2.test | 10 | 0.000584s | 0.000581s | 0.001204s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001232s | 0.001270s | 0.001251s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001215s | 0.001268s | 0.001243s | byte equality observed |
| mp_sort.test | 10 | 0.001221s | 0.001277s | 0.001247s | byte equality observed |
| mp_sort_q.test | 10 | 0.001208s | 0.001220s | 0.001320s | byte equality observed |
| mp_split.test | 10 | 0.001222s | 0.001252s | 0.001257s | byte equality observed |
| mp_starts_with.test | 10 | 0.001227s | 0.001272s | 0.001253s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001260s | 0.001209s | 0.001276s | byte equality observed |
| mp_take.test | 10 | 0.001296s | 0.001260s | 0.001321s | byte equality observed |
| mp_take_2.test | 10 | 0.000591s | 0.000584s | 0.001243s | byte equality observed |
| mp_third.test | 10 | 0.001275s | 0.001269s | 0.001219s | byte equality observed |
| mp_third_2.test | 10 | 0.000582s | 0.000564s | 0.001195s | byte equality observed |
| mp_transform.test | 10 | 0.001252s | 0.001223s | 0.001206s | byte equality observed |
| mp_transform_2.test | 10 | 0.001205s | 0.001174s | 0.001216s | byte equality observed |
| mp_transform_front.test | 10 | 0.001263s | 0.001248s | 0.001212s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000586s | 0.000592s | 0.001208s | byte equality observed |
| mp_transform_if.test | 10 | 0.001262s | 0.001298s | 0.001275s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001205s | 0.001231s | 0.001270s | byte equality observed |
| mp_transform_q.test | 10 | 0.001236s | 0.001250s | 0.001259s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001239s | 0.001276s | 0.001226s | byte equality observed |
| mp_transform_second.test | 10 | 0.001259s | 0.001266s | 0.001264s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000603s | 0.000600s | 0.001200s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001226s | 0.001256s | 0.001234s | byte equality observed |
| mp_transform_third.test | 10 | 0.001243s | 0.001249s | 0.001243s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000597s | 0.000582s | 0.001198s | byte equality observed |
| mp_unique.test | 10 | 0.001246s | 0.001214s | 0.001211s | byte equality observed |
| mp_unique_if.test | 10 | 0.001245s | 0.001251s | 0.001257s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001287s | 0.001212s | 0.001276s | byte equality observed |
| mp_valid.test | 10 | 0.001247s | 0.001260s | 0.001230s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001263s | 0.001245s | 0.001241s | byte equality observed |
| mp_value.test | 10 | 0.000597s | 0.000596s | 0.001193s | byte equality observed |
| mp_with_index.test | 10 | 0.001654s | 0.001641s | 0.001596s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000590s | 0.000576s | 0.001187s | byte equality observed |
| mpl.test | 10 | 0.001258s | 0.001236s | 0.001229s | byte equality observed |
| mpl_list.test | 10 | 0.001207s | 0.001276s | 0.001214s | byte equality observed |
| mpl_tuple.test | 10 | 0.001214s | 0.001222s | 0.001266s | byte equality observed |
| mpl_version.test | 10 | 0.001252s | 0.001205s | 0.001248s | byte equality observed |
| set_version.test | 10 | 0.001214s | 0.001201s | 0.001256s | byte equality observed |
| tuple_apply.test | 10 | 0.001237s | 0.001271s | 0.001280s | byte equality observed |
| tuple_for_each.test | 10 | 0.001231s | 0.001263s | 0.001274s | byte equality observed |
| tuple_transform.test | 10 | 0.001251s | 0.001253s | 0.001305s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001227s | 0.001261s | 0.001264s | byte equality observed |
| tuple_version.test | 10 | 0.001253s | 0.001247s | 0.001278s | byte equality observed |
| utility_version.test | 10 | 0.001254s | 0.001237s | 0.001249s | byte equality observed |
| version.test | 10 | 0.001244s | 0.001227s | 0.001258s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
