# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.051631 | 0.098734 | 0.185698 | — | — | — |
| complex_h.test | COMPILE | 0.209414 | 0.450891 | 0.779840 | — | — | — |
| mp_size.test | RUN | 0.239429 | 1.387074 | 0.861374 | 0.001848 | 0.002039 | 0.002162 |
| mp_size_2.test | RUN | 0.021695 | 0.047130 | 0.077286 | 0.000852 | 0.000979 | 0.001908 |
| mp_empty.test | RUN | 0.242282 | 0.852882 | 0.868330 | 0.001924 | 0.002178 | 0.001842 |
| mp_empty_2.test | RUN | 0.021173 | 0.053234 | 0.081650 | 0.000750 | 0.000904 | 0.001939 |
| mp_assign.test | RUN | 0.274307 | 1.766007 | 1.085687 | 0.002114 | 0.002125 | 0.001818 |
| mp_assign_2.test | RUN | 0.019463 | 0.052669 | 0.082488 | 0.000786 | 0.000884 | 0.001682 |
| mp_clear.test | RUN | 0.236262 | 0.766515 | 0.817833 | 0.002128 | 0.001804 | 0.002072 |
| mp_clear_2.test | RUN | 0.022477 | 0.051073 | 0.081193 | 0.000824 | 0.000766 | 0.001879 |
| mp_front.test | RUN | 0.258397 | 1.201406 | 0.978525 | 0.001869 | 0.002272 | 0.001772 |
| mp_front_2.test | RUN | 0.022003 | 0.047541 | 0.082061 | 0.000692 | 0.000737 | 0.001818 |
| mp_pop_front.test | RUN | 0.243337 | 1.271077 | 0.999218 | 0.001609 | 0.001869 | 0.001925 |
| mp_pop_front_2.test | RUN | 0.021191 | 0.048145 | 0.082649 | 0.000714 | 0.000944 | 0.001824 |
| mp_second.test | RUN | 0.235455 | 0.822008 | 0.958075 | 0.001882 | 0.001891 | 0.001889 |
| mp_second_2.test | RUN | 0.021580 | 0.051043 | 0.069309 | 0.000892 | 0.000903 | 0.001749 |
| mp_third.test | RUN | 0.235123 | 0.761497 | 0.841389 | 0.001437 | 0.002322 | 0.001958 |
| mp_third_2.test | RUN | 0.020587 | 0.052218 | 0.082084 | 0.000727 | 0.000906 | 0.002071 |
| mp_push_front.test | RUN | 0.302514 | 2.672991 | 1.517461 | 0.001812 | 0.002305 | 0.001862 |
| mp_push_front_2.test | RUN | 0.020809 | 0.050894 | 0.080815 | 0.000709 | 0.000831 | 0.001741 |
| mp_push_back.test | RUN | 0.311817 | 2.623301 | 1.530944 | 0.001829 | 0.001998 | 0.002183 |
| mp_push_back_2.test | RUN | 0.020370 | 0.053024 | 0.075680 | 0.000800 | 0.000943 | 0.001905 |
| mp_rename.test | RUN | 0.294718 | 2.420264 | 1.303210 | 0.002006 | 0.002291 | 0.001750 |
| mp_rename_2.test | RUN | 0.020077 | 0.053491 | 0.081628 | 0.000682 | 0.000926 | 0.001942 |
| mp_append.test | RUN | 0.305374 | 2.709790 | 1.437340 | 0.002054 | 0.002338 | 0.001992 |
| mp_append_2.test | RUN | 0.681370 | 6.154593 | 1.822892 | 0.001736 | 0.002036 | 0.001664 |
| mp_append_3.test | RUN | 0.021628 | 0.048867 | 0.079916 | 0.000771 | 0.000798 | 0.001890 |
| mp_append_sf.test | RUN | 0.228942 | 0.731383 | 0.799027 | 0.001870 | 0.002004 | 0.001760 |
| mp_replace_front.test | RUN | 0.275432 | 1.952475 | 1.230545 | 0.001584 | 0.002120 | 0.001653 |
| mp_replace_front_2.test | RUN | 0.020880 | 0.051278 | 0.073395 | 0.000679 | 0.000880 | 0.001555 |
| mp_replace_second.test | RUN | 0.272329 | 1.276821 | 1.072195 | 0.001772 | 0.002042 | 0.001960 |
| mp_replace_second_2.test | RUN | 0.020861 | 0.049565 | 0.079821 | 0.000871 | 0.000928 | 0.001868 |
| mp_replace_third.test | RUN | 0.263147 | 1.054421 | 1.090804 | 0.001945 | 0.001926 | 0.001970 |
| mp_replace_third_2.test | RUN | 0.021274 | 0.049617 | 0.072106 | 0.000871 | 0.000854 | 0.001843 |
| mp_apply_q.test | RUN | 0.296160 | 2.408297 | 1.331868 | 0.001966 | 0.001935 | 0.001993 |
| mp_apply_q_sf.test | RUN | 0.225685 | 0.719191 | 0.818933 | 0.001567 | 0.002108 | 0.001969 |
| mp_is_list.test | RUN | 0.235489 | 0.842389 | 0.855036 | 0.001926 | 0.002032 | 0.002119 |
| mp_list_c.test | RUN | 0.245496 | 1.014305 | 0.985409 | 0.001912 | 0.002068 | 0.001927 |
| mp_transform_front.test | RUN | 0.271655 | 1.964436 | 1.175868 | 0.001736 | 0.002108 | 0.002070 |
| mp_transform_front_2.test | RUN | 0.021750 | 0.050254 | 0.071260 | 0.000731 | 0.000930 | 0.002049 |
| mp_transform_second.test | RUN | 0.252882 | 1.654371 | 1.020397 | 0.001782 | 0.001836 | 0.001912 |
| mp_transform_second_2.test | RUN | 0.021831 | 0.051036 | 0.083314 | 0.000692 | 0.000928 | 0.001839 |
| mp_transform_third.test | RUN | 0.246261 | 1.287197 | 0.942527 | 0.001749 | 0.002051 | 0.001992 |
| mp_transform_third_2.test | RUN | 0.020446 | 0.050812 | 0.076768 | 0.000778 | 0.000922 | 0.001898 |
| mp_list_v.test | RUN | 0.021752 | 0.051124 | 0.072179 | 0.000697 | 0.000858 | 0.001878 |
| mp_rename_v.test | RUN | 0.022446 | 0.052174 | 0.070146 | 0.000728 | 0.001019 | 0.001619 |
| mp_is_value_list.test | RUN | 0.228567 | 0.546715 | 0.838759 | 0.001966 | 0.002003 | 0.002018 |
| mp_transform.test | RUN | 0.556165 | 4.081926 | 2.321784 | 0.002040 | 0.002008 | 0.001928 |
| mp_transform_2.test | RUN | 0.216526 | 0.530166 | 0.828252 | 0.001828 | 0.002092 | 0.001777 |
| mp_transform_q.test | RUN | 0.531158 | 3.832239 | 2.300235 | 0.001518 | 0.001906 | 0.002115 |
| mp_transform_q_2.test | RUN | 0.549881 | 1.310463 | 2.964865 | 0.001744 | 0.001853 | 0.001712 |
| mp_transform_sf.test | RUN | 0.242253 | 0.740916 | 0.885494 | 0.001650 | 0.002032 | 0.001848 |
| mp_transform_if.test | RUN | 0.294568 | 1.981195 | 1.308095 | 0.001908 | 0.001950 | 0.002108 |
| mp_transform_if_q.test | RUN | 0.303654 | 1.979568 | 1.328249 | 0.001612 | 0.001956 | 0.001942 |
| mp_filter.test | RUN | 0.279741 | 1.223363 | 1.039413 | 0.001982 | 0.002174 | 0.002043 |
| mp_fill.test | RUN | 0.254963 | 0.938030 | 0.933606 | 0.002020 | 0.002070 | 0.001504 |
| mp_fill_2.test | RUN | 0.041355 | 0.079968 | 0.125593 | 0.000858 | 0.000992 | 0.001930 |
| mp_count.test | RUN | 0.460357 | 2.134417 | 1.462899 | 0.001936 | 0.001990 | 0.002060 |
| mp_count_if.test | RUN | 0.487413 | 2.175603 | 1.683446 | 0.001700 | 0.002007 | 0.001766 |
| mp_count_if_q.test | RUN | 0.252076 | 1.442679 | 0.979801 | 0.001758 | 0.001926 | 0.002014 |
| mp_contains.test | RUN | 0.241234 | 0.890291 | 0.954857 | 0.001825 | 0.002050 | 0.001716 |
| mp_starts_with.test | RUN | 0.247070 | 0.890717 | 0.954594 | 0.001775 | 0.002071 | 0.002076 |
| mp_starts_with_sf.test | RUN | 0.240883 | 0.767377 | 0.916380 | 0.001684 | 0.002286 | 0.002088 |
| mp_repeat.test | RUN | 0.336901 | 3.482931 | 1.627299 | 0.001842 | 0.002034 | 0.001814 |
| mp_repeat_2.test | RUN | 0.038434 | 0.084289 | 0.144066 | 0.000883 | 0.000941 | 0.001994 |
| mp_repeat_3.test | RUN | 0.285155 | 0.479850 | 0.903446 | 0.002004 | 0.002097 | 0.001824 |
| mp_product.test | RUN | 0.289274 | 2.150587 | 1.205545 | 0.001832 | 0.002084 | 0.001822 |
| mp_drop.test | RUN | 0.308778 | 2.594198 | 1.415689 | 0.001849 | 0.001919 | 0.002040 |
| mp_drop_2.test | RUN | 0.037726 | 0.080841 | 0.116087 | 0.000737 | 0.000910 | 0.002067 |
| mp_iota.test | RUN | 0.292146 | 2.265577 | 1.199043 | 0.001706 | 0.001887 | 0.001956 |
| mp_iota_2.test | RUN | 0.316512 | 2.715647 | 1.419047 | 0.001828 | 0.002170 | 0.002016 |
| mp_at.test | RUN | 0.268121 | 1.187131 | 1.038884 | 0.001497 | 0.002126 | 0.001986 |
| mp_at_2.test | RUN | 0.039598 | 0.078649 | 0.141780 | 0.000738 | 0.000900 | 0.001796 |
| mp_at_sf.test | RUN | 0.238424 | 0.753275 | 0.867811 | 0.001936 | 0.002132 | 0.001898 |
| mp_take.test | RUN | 0.381428 | 3.466354 | 1.608794 | 0.001728 | 0.002076 | 0.001941 |
| mp_take_2.test | RUN | 0.038772 | 0.081445 | 0.143726 | 0.000736 | 0.000949 | 0.002020 |
| mp_slice.test | RUN | 0.493027 | 3.504586 | 2.083778 | 0.001722 | 0.002242 | 0.001834 |
| mp_slice_2.test | RUN | 0.037925 | 0.081539 | 0.140843 | 0.000769 | 0.000958 | 0.001982 |
| mp_replace.test | RUN | 0.294082 | 1.816241 | 1.362556 | 0.001954 | 0.001809 | 0.001779 |
| mp_replace_if.test | RUN | 0.286804 | 1.605426 | 1.279669 | 0.001880 | 0.002220 | 0.002052 |
| mp_replace_if_q.test | RUN | 0.289386 | 1.612613 | 1.242458 | 0.001762 | 0.002191 | 0.001905 |
| mp_copy_if.test | RUN | 0.290098 | 2.266392 | 1.203338 | 0.001840 | 0.002218 | 0.001923 |
| mp_copy_if_q.test | RUN | 0.300231 | 2.276861 | 1.223804 | 0.002000 | 0.002166 | 0.002098 |
| mp_remove.test | RUN | 0.285154 | 1.522862 | 1.226279 | 0.001839 | 0.002366 | 0.001864 |
| mp_remove_if.test | RUN | 0.289246 | 2.469050 | 1.256360 | 0.001869 | 0.002100 | 0.001955 |
| mp_remove_if_q.test | RUN | 0.300916 | 2.473946 | 1.238590 | 0.001924 | 0.001978 | 0.001950 |
| mp_partition.test | RUN | 0.281438 | 2.227561 | 1.373163 | 0.001958 | 0.002280 | 0.001810 |
| mp_partition_q.test | RUN | 0.300291 | 2.251536 | 1.337152 | 0.001748 | 0.002080 | 0.001394 |
| mp_sort.test | RUN | 0.277352 | 1.605261 | 1.187987 | 0.001829 | 0.002216 | 0.001990 |
| mp_sort_q.test | RUN | 0.290554 | 1.597169 | 1.183139 | 0.001749 | 0.001907 | 0.001905 |
| mp_find.test | RUN | 0.286711 | 1.757768 | 1.094702 | 0.001910 | 0.002170 | 0.001648 |
| mp_find_if.test | RUN | 0.268862 | 1.621568 | 1.036994 | 0.001866 | 0.002047 | 0.001790 |
| mp_find_if_q.test | RUN | 0.298219 | 1.777171 | 1.253958 | 0.001912 | 0.002212 | 0.001968 |
| mp_reverse.test | RUN | 0.566704 | 4.665859 | 2.259547 | 0.001853 | 0.002232 | 0.002098 |
| mp_fold.test | RUN | 0.980243 | 3.635067 | 5.420579 | 0.001953 | 0.002108 | 0.001718 |
| mp_fold_q.test | RUN | 0.270875 | 1.547241 | 1.192373 | 0.001808 | 0.002196 | 0.002069 |
| mp_fold_q_sf.test | RUN | 0.246681 | 0.738315 | 0.912127 | 0.001703 | 0.002205 | 0.002012 |
| mp_reverse_fold.test | RUN | 0.479358 | 3.446254 | 1.605649 | 0.001893 | 0.002251 | 0.001994 |
| mp_reverse_fold_q.test | RUN | 0.281730 | 1.955657 | 1.201435 | 0.001447 | 0.002253 | 0.001824 |
| mp_unique.test | RUN | 0.281959 | 1.755686 | 1.175870 | 0.001834 | 0.002322 | 0.002052 |
| mp_unique_if.test | RUN | 0.510346 | 3.470360 | 1.817393 | 0.001966 | 0.002230 | 0.001743 |
| mp_unique_if_q.test | RUN | 0.439914 | 3.565727 | 1.523366 | 0.001772 | 0.002012 | 0.001779 |
| mp_all_of.test | RUN | 0.639383 | 1.936209 | 2.047956 | 0.002006 | 0.002016 | 0.001896 |
| mp_all_of_q.test | RUN | 0.231911 | 0.876440 | 0.829703 | 0.001898 | 0.002256 | 0.001917 |
| mp_any_of.test | RUN | 0.651177 | 1.953702 | 2.028958 | 0.001794 | 0.002016 | 0.001841 |
| mp_any_of_q.test | RUN | 0.251586 | 0.831586 | 0.939170 | 0.001910 | 0.002207 | 0.001801 |
| mp_none_of.test | RUN | 0.660168 | 1.955718 | 1.996132 | 0.002044 | 0.002088 | 0.001818 |
| mp_none_of_q.test | RUN | 0.228299 | 0.870838 | 0.927985 | 0.001922 | 0.002046 | 0.001932 |
| mp_replace_at.test | RUN | 0.285710 | 1.739047 | 1.265829 | 0.001836 | 0.002142 | 0.002060 |
| mp_replace_at_c.test | RUN | 0.299868 | 1.691459 | 1.332784 | 0.001770 | 0.002034 | 0.002148 |
| mp_for_each.test | RUN | 0.288480 | 1.278129 | 1.443899 | 0.001700 | 0.002018 | 0.001440 |
| mp_insert.test | RUN | 0.472497 | 3.470522 | 1.883611 | 0.001846 | 0.002122 | 0.001982 |
| mp_insert_2.test | RUN | 0.038985 | 0.075832 | 0.148055 | 0.000787 | 0.000826 | 0.001914 |
| mp_erase.test | RUN | 0.503899 | 3.704388 | 2.098756 | 0.002110 | 0.002044 | 0.001848 |
| mp_erase_2.test | RUN | 0.037880 | 0.076595 | 0.148644 | 0.000785 | 0.000974 | 0.001946 |
| mp_with_index.test | RUN | 0.709485 | 7.659251 | 4.752707 | 0.002574 | 0.002746 | 0.002479 |
| mp_with_index_cx.test | RUN | 0.003770 | 0.024686 | 0.031739 | 0.000753 | 0.000898 | 0.001888 |
| mp_from_sequence.test | RUN | 0.285990 | 2.005603 | 1.239857 | 0.001876 | 0.002094 | 0.002073 |
| mp_from_sequence_2.test | RUN | 0.307315 | 2.344171 | 1.439774 | 0.001802 | 0.001834 | 0.001886 |
| mp_from_sequence_3.test | RUN | 0.265385 | 1.041712 | 1.019038 | 0.001922 | 0.002146 | 0.001903 |
| mp_min_element.test | RUN | 0.256900 | 0.954446 | 0.962393 | 0.001916 | 0.002178 | 0.001823 |
| mp_min_element_2.test | RUN | 0.034861 | 0.081199 | 0.141002 | 0.000800 | 0.000925 | 0.001720 |
| mp_min_element_q.test | RUN | 0.250071 | 0.951105 | 0.916008 | 0.001919 | 0.002085 | 0.001882 |
| mp_min_element_q_2.test | RUN | 0.037499 | 0.077393 | 0.126978 | 0.000789 | 0.000892 | 0.001950 |
| mp_max_element.test | RUN | 0.255809 | 0.966210 | 0.900794 | 0.001724 | 0.002240 | 0.001856 |
| mp_max_element_2.test | RUN | 0.041394 | 0.081567 | 0.142566 | 0.000796 | 0.000848 | 0.001999 |
| mp_max_element_q.test | RUN | 0.246036 | 0.964991 | 0.945579 | 0.002107 | 0.002160 | 0.002028 |
| mp_max_element_q_2.test | RUN | 0.036731 | 0.078403 | 0.147726 | 0.000723 | 0.000983 | 0.001893 |
| mp_nth_element.test | RUN | 0.279597 | 1.346468 | 1.118817 | 0.001814 | 0.002082 | 0.001913 |
| mp_nth_element_q.test | RUN | 0.280773 | 1.310105 | 1.109121 | 0.001749 | 0.001782 | 0.001788 |
| mp_back.test | RUN | 0.275346 | 1.118050 | 1.054075 | 0.001813 | 0.002080 | 0.001841 |
| mp_back_2.test | RUN | 0.038959 | 0.082286 | 0.146357 | 0.000747 | 0.000821 | 0.001964 |
| mp_pop_back.test | RUN | 0.757882 | 6.962745 | 2.092553 | 0.001960 | 0.002266 | 0.001786 |
| mp_pop_back_2.test | RUN | 0.037762 | 0.084907 | 0.147436 | 0.000881 | 0.000961 | 0.002028 |
| mp_flatten.test | RUN | 0.320914 | 2.530071 | 1.502212 | 0.001868 | 0.002208 | 0.001798 |
| mp_rotate_left.test | RUN | 0.316087 | 2.714366 | 1.473579 | 0.001762 | 0.002327 | 0.001679 |
| mp_rotate_right.test | RUN | 0.311033 | 2.691824 | 1.506584 | 0.002068 | 0.002258 | 0.001607 |
| mp_power_set.test | RUN | 0.297573 | 2.645532 | 1.491831 | 0.001884 | 0.002050 | 0.001811 |
| mp_partial_sum.test | RUN | 0.433443 | 3.390952 | 1.680681 | 0.001953 | 0.001893 | 0.001828 |
| mp_iterate.test | RUN | 0.283998 | 1.077146 | 1.196122 | 0.001672 | 0.002144 | 0.001968 |
| mp_pairwise_fold.test | RUN | 0.316263 | 2.375212 | 1.504977 | 0.002015 | 0.002586 | 0.001900 |
| mp_pairwise_fold_q.test | RUN | 0.242139 | 0.728279 | 0.903455 | 0.002096 | 0.001942 | 0.001964 |
| mp_sliding_fold.test | RUN | 0.622361 | 4.425567 | 2.684540 | 0.001890 | 0.001977 | 0.001876 |
| mp_sliding_fold_q.test | RUN | 0.622884 | 4.425136 | 2.671273 | 0.001759 | 0.002145 | 0.001788 |
| mp_intersperse.test | RUN | 0.296610 | 1.746963 | 1.328547 | 0.001834 | 0.002117 | 0.002014 |
| mp_split.test | RUN | 0.434982 | 3.261351 | 1.794167 | 0.001865 | 0.002146 | 0.001838 |
| mp_join.test | RUN | 0.324896 | 2.737943 | 1.597071 | 0.002020 | 0.002125 | 0.002004 |
| integral.test | RUN | 0.257937 | 1.259778 | 0.944993 | 0.001810 | 0.002326 | 0.001972 |
| mp_value.test | RUN | 0.016069 | 0.040701 | 0.063550 | 0.000787 | 0.000874 | 0.001956 |
| mp_identity.test | RUN | 0.245771 | 1.136324 | 0.943545 | 0.001878 | 0.001959 | 0.002032 |
| mp_inherit.test | RUN | 0.239390 | 0.833218 | 0.879296 | 0.001952 | 0.001956 | 0.001864 |
| mp_if.test | RUN | 0.240393 | 0.931593 | 0.872932 | 0.002161 | 0.002183 | 0.002066 |
| mp_if_sf.test | RUN | 0.237487 | 0.702697 | 0.858778 | 0.001936 | 0.002182 | 0.001982 |
| mp_eval_if.test | RUN | 0.248102 | 0.970409 | 0.945682 | 0.001942 | 0.001948 | 0.002048 |
| mp_eval_if_sf.test | RUN | 0.240583 | 0.697647 | 0.803494 | 0.001862 | 0.001862 | 0.001720 |
| mp_valid.test | RUN | 0.234918 | 0.743385 | 0.886704 | 0.002110 | 0.002050 | 0.001970 |
| mp_defer.test | RUN | 0.254418 | 1.179831 | 1.026875 | 0.001998 | 0.001948 | 0.002046 |
| mp_quote.test | RUN | 0.258196 | 1.172345 | 1.035212 | 0.001862 | 0.002366 | 0.002068 |
| mp_invoke_q.test | RUN | 0.267846 | 1.574114 | 1.124910 | 0.001992 | 0.002012 | 0.002008 |
| mp_invoke_q_sf.test | RUN | 0.233965 | 0.719146 | 0.843052 | 0.001972 | 0.002204 | 0.001992 |
| mp_quote_trait.test | RUN | 0.255904 | 1.302858 | 0.986939 | 0.002065 | 0.002055 | 0.002009 |
| mp_cond.test | RUN | 0.232737 | 0.800044 | 0.867559 | 0.002002 | 0.002202 | 0.002026 |
| mp_cond_sf.test | RUN | 0.204041 | 0.711135 | 0.883707 | 0.002003 | 0.001824 | 0.001592 |
| mp_not_fn.test | RUN | 0.229143 | 0.705559 | 0.849051 | 0.002026 | 0.002070 | 0.001970 |
| mp_eval_if_not.test | RUN | 0.236031 | 0.996300 | 0.908444 | 0.002032 | 0.002124 | 0.002048 |
| mp_eval_or.test | RUN | 0.229957 | 0.542048 | 0.856158 | 0.001728 | 0.002124 | 0.001682 |
| mp_compose.test | RUN | 0.258654 | 1.620184 | 1.121530 | 0.002034 | 0.001759 | 0.001595 |
| mp_valid_and_true.test | RUN | 0.217181 | 0.822617 | 0.924825 | 0.002158 | 0.002158 | 0.001786 |
| mp_compose_sf.test | COMPILE | 0.056817 | 0.103607 | 0.181757 | — | — | — |
| integer_sequence.test | RUN | 0.284344 | 1.579756 | 1.238827 | 0.001847 | 0.001837 | 0.002043 |
| tuple_for_each.test | RUN | 0.247330 | 0.602010 | 0.947938 | 0.001673 | 0.001727 | 0.001933 |
| tuple_for_each_cx.test | COMPILE | 0.044371 | 0.092805 | 0.148366 | — | — | — |
| tuple_apply.test | RUN | 0.244281 | 0.617185 | 0.935085 | 0.002030 | 0.001800 | 0.001738 |
| tuple_apply_cx.test | COMPILE | 0.064285 | 0.120138 | 0.234231 | — | — | — |
| construct_from_tuple.test | RUN | 0.250302 | 0.650749 | 0.947048 | 0.001922 | 0.002122 | 0.002008 |
| construct_from_tuple_cx.test | COMPILE | 0.064514 | 0.130065 | 0.196495 | — | — | — |
| tuple_transform.test | RUN | 0.390563 | 1.306442 | 1.791753 | 0.001940 | 0.002071 | 0.001890 |
| tuple_transform_2.test | RUN | 0.327778 | 0.969480 | 1.650126 | 0.001922 | 0.001916 | 0.001748 |
| tuple_transform_cx.test | COMPILE | 0.060751 | 0.121904 | 0.220523 | — | — | — |
| mp_set_contains.test | RUN | 0.240208 | 0.841726 | 0.878361 | 0.001866 | 0.001747 | 0.001947 |
| mp_set_push_back.test | RUN | 0.310920 | 2.543666 | 1.496885 | 0.001879 | 0.001971 | 0.001934 |
| mp_set_push_front.test | RUN | 0.429877 | 3.046185 | 1.683670 | 0.002144 | 0.002015 | 0.002009 |
| mp_is_set.test | RUN | 0.250173 | 0.857223 | 0.931238 | 0.001940 | 0.002097 | 0.001881 |
| mp_set_union.test | RUN | 0.296191 | 2.130155 | 1.433105 | 0.001811 | 0.002136 | 0.001931 |
| mp_set_union_sf.test | RUN | 0.241069 | 0.696673 | 0.850634 | 0.001823 | 0.002123 | 0.001786 |
| mp_set_difference.test | RUN | 0.283841 | 1.685450 | 1.248684 | 0.002026 | 0.002033 | 0.001909 |
| mp_set_difference_sf.test | RUN | 0.234685 | 0.677074 | 0.857914 | 0.001879 | 0.002140 | 0.001990 |
| mp_set_intersection.test | RUN | 0.278547 | 1.667937 | 1.169989 | 0.001850 | 0.001864 | 0.001966 |
| mp_set_intersection_sf.test | RUN | 0.232090 | 0.701739 | 0.852598 | 0.001762 | 0.002164 | 0.001932 |
| mp_all.test | RUN | 0.237259 | 0.855460 | 0.937822 | 0.002006 | 0.002230 | 0.001876 |
| mp_all_2.test | RUN | 0.647166 | 1.770015 | 2.021148 | 0.001809 | 0.002218 | 0.001996 |
| mp_and.test | RUN | 0.235223 | 0.852346 | 0.922921 | 0.001964 | 0.001919 | 0.002063 |
| mp_any.test | RUN | 0.240256 | 0.783741 | 0.964442 | 0.001753 | 0.002232 | 0.001926 |
| mp_any_2.test | RUN | 0.621770 | 1.780862 | 1.890005 | 0.001882 | 0.001980 | 0.001817 |
| mp_or.test | RUN | 0.247532 | 0.792286 | 0.910335 | 0.001890 | 0.001775 | 0.002110 |
| mp_same.test | RUN | 0.455089 | 1.387106 | 1.329200 | 0.002186 | 0.001696 | 0.001606 |
| mp_plus.test | RUN | 0.246068 | 0.932957 | 1.014317 | 0.001808 | 0.002102 | 0.001640 |
| mp_less.test | RUN | 0.246852 | 0.832639 | 0.934145 | 0.002050 | 0.002002 | 0.002062 |
| mp_min.test | RUN | 0.244704 | 0.774833 | 0.854588 | 0.001682 | 0.002050 | 0.002036 |
| mp_max.test | RUN | 0.233245 | 0.836557 | 0.928439 | 0.001712 | 0.001812 | 0.002053 |
| mp_similar.test | RUN | 0.242400 | 0.831053 | 0.922212 | 0.001929 | 0.001724 | 0.002032 |
| mp_map_find.test | RUN | 0.266669 | 1.526924 | 1.146665 | 0.001960 | 0.001978 | 0.001996 |
| mp_map_find_2.test | RUN | 0.260435 | 0.606029 | 0.976619 | 0.001852 | 0.002078 | 0.002032 |
| mp_map_find_3.test | RUN | 0.260252 | 0.601179 | 1.001039 | 0.001942 | 0.001829 | 0.002054 |
| mp_map_find_4.test | RUN | 0.247040 | 0.564073 | 0.961096 | 0.002036 | 0.002036 | 0.001972 |
| mp_map_contains.test | RUN | 0.261904 | 0.871962 | 0.890817 | 0.002073 | 0.002146 | 0.002062 |
| mp_map_insert.test | RUN | 0.334768 | 2.801209 | 1.605990 | 0.001987 | 0.002182 | 0.001886 |
| mp_map_replace.test | RUN | 0.453340 | 3.160042 | 1.821747 | 0.001788 | 0.002119 | 0.001622 |
| mp_map_erase.test | RUN | 0.321038 | 2.374514 | 1.532932 | 0.001878 | 0.002265 | 0.001775 |
| mp_map_update.test | RUN | 0.287072 | 1.523866 | 1.207503 | 0.001956 | 0.002110 | 0.002080 |
| mp_map_update_q.test | RUN | 0.280043 | 1.589521 | 1.221246 | 0.001980 | 0.001865 | 0.001717 |
| mp_map_keys.test | RUN | 0.280282 | 1.401377 | 1.209610 | 0.001924 | 0.002017 | 0.001954 |
| mp_is_map.test | RUN | 0.263051 | 0.874187 | 0.968630 | 0.001922 | 0.001832 | 0.001967 |
| mp_bind.test | RUN | 0.298039 | 2.487185 | 1.415187 | 0.002048 | 0.001802 | 0.002072 |
| mp_bind_q.test | RUN | 0.284813 | 1.560084 | 1.161759 | 0.001776 | 0.001926 | 0.001780 |
| mp_bind_front.test | RUN | 0.278261 | 1.687850 | 1.142382 | 0.001918 | 0.001898 | 0.001815 |
| mp_bind_back.test | RUN | 0.276152 | 1.743544 | 1.103127 | 0.001872 | 0.002031 | 0.001843 |
| mp_lambda.test | RUN | 0.639035 | 4.976429 | 2.789431 | 0.001934 | 0.001482 | 0.001809 |
| mpl.test | RUN | 0.554455 | 1.364740 | 2.256604 | 0.002086 | 0.001986 | 0.001510 |
| mpl_list.test | RUN | 0.317778 | 1.059387 | 1.131561 | 0.001901 | 0.002148 | 0.001928 |
| mpl_tuple.test | RUN | 0.309201 | 1.053073 | 1.123844 | 0.001650 | 0.001748 | 0.001962 |
| version.test | RUN | 0.162019 | 0.389607 | 0.583570 | 0.001922 | 0.002048 | 0.002078 |
| mp11_version.test | RUN | 0.198094 | 0.439872 | 0.630346 | 0.001871 | 0.001886 | 0.001832 |
| list_version.test | RUN | 0.168959 | 0.395617 | 0.567577 | 0.001736 | 0.001861 | 0.001982 |
| algorithm_version.test | RUN | 0.187260 | 0.423898 | 0.647833 | 0.001979 | 0.002094 | 0.001613 |
| integral_version.test | RUN | 0.160646 | 0.378203 | 0.598139 | 0.001866 | 0.001651 | 0.001890 |
| utility_version.test | RUN | 0.161591 | 0.381354 | 0.559728 | 0.002007 | 0.001710 | 0.001734 |
| function_version.test | RUN | 0.165966 | 0.402382 | 0.600452 | 0.001896 | 0.002017 | 0.001950 |
| map_version.test | RUN | 0.181932 | 0.419662 | 0.632031 | 0.001888 | 0.001722 | 0.001752 |
| set_version.test | RUN | 0.175575 | 0.395373 | 0.606762 | 0.002042 | 0.001705 | 0.001659 |
| bind_version.test | RUN | 0.188811 | 0.417467 | 0.654975 | 0.002111 | 0.001900 | 0.001687 |
| integer_sequence_version.test | RUN | 0.159929 | 0.376692 | 0.572074 | 0.001791 | 0.001926 | 0.001378 |
| tuple_version.test | RUN | 0.184397 | 0.413443 | 0.363305 | 0.001512 | 0.001554 | 0.001470 |
| mpl_version.test | RUN | 0.119592 | 0.361342 | 0.597110 | 0.001706 | 0.001515 | 0.001302 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.000× | 0.996×, 1.004× | 0.984× |
| clang | 1.092× | 1.094×, 1.089× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001122s | 0.001113s | 0.001101s | byte equality observed |
| bind_version.test | 10 | 0.001122s | 0.001093s | 0.001093s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001134s | 0.001111s | 0.001103s | byte equality observed |
| function_version.test | 10 | 0.001120s | 0.001095s | 0.001122s | byte equality observed |
| integer_sequence.test | 10 | 0.001126s | 0.001122s | 0.001162s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001128s | 0.001098s | 0.001207s | byte equality observed |
| integral.test | 10 | 0.001131s | 0.001123s | 0.001221s | byte equality observed |
| integral_version.test | 10 | 0.001135s | 0.001097s | 0.001273s | byte equality observed |
| list_version.test | 10 | 0.001132s | 0.001119s | 0.001245s | byte equality observed |
| map_version.test | 10 | 0.001126s | 0.001112s | 0.001279s | byte equality observed |
| mp11_version.test | 10 | 0.001116s | 0.001113s | 0.001226s | byte equality observed |
| mp_all.test | 10 | 0.001110s | 0.001126s | 0.001242s | byte equality observed |
| mp_all_2.test | 10 | 0.001126s | 0.001135s | 0.001211s | byte equality observed |
| mp_all_of.test | 10 | 0.001120s | 0.001148s | 0.001211s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001121s | 0.001137s | 0.001249s | byte equality observed |
| mp_and.test | 10 | 0.001131s | 0.001129s | 0.001297s | byte equality observed |
| mp_any.test | 10 | 0.001123s | 0.001140s | 0.001245s | byte equality observed |
| mp_any_2.test | 10 | 0.001125s | 0.001141s | 0.001231s | byte equality observed |
| mp_any_of.test | 10 | 0.001171s | 0.001133s | 0.001245s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001211s | 0.001133s | 0.001274s | byte equality observed |
| mp_append.test | 10 | 0.001185s | 0.001143s | 0.001245s | byte equality observed |
| mp_append_2.test | 10 | 0.001227s | 0.001132s | 0.001211s | byte equality observed |
| mp_append_3.test | 10 | 0.000579s | 0.000532s | 0.001233s | byte equality observed |
| mp_append_sf.test | 10 | 0.001220s | 0.001174s | 0.001242s | byte equality observed |
| mp_apply_q.test | 10 | 0.001276s | 0.001165s | 0.001244s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001236s | 0.001179s | 0.001224s | byte equality observed |
| mp_assign.test | 10 | 0.001217s | 0.001193s | 0.001288s | byte equality observed |
| mp_assign_2.test | 10 | 0.000578s | 0.000564s | 0.001183s | byte equality observed |
| mp_at.test | 10 | 0.001226s | 0.001258s | 0.001195s | byte equality observed |
| mp_at_2.test | 10 | 0.000573s | 0.000597s | 0.001159s | byte equality observed |
| mp_at_sf.test | 10 | 0.001229s | 0.001305s | 0.001223s | byte equality observed |
| mp_back.test | 10 | 0.001237s | 0.001237s | 0.001193s | byte equality observed |
| mp_back_2.test | 10 | 0.000573s | 0.000586s | 0.001169s | byte equality observed |
| mp_bind.test | 10 | 0.001244s | 0.001210s | 0.001250s | byte equality observed |
| mp_bind_back.test | 10 | 0.001239s | 0.001199s | 0.001271s | byte equality observed |
| mp_bind_front.test | 10 | 0.001247s | 0.001217s | 0.001249s | byte equality observed |
| mp_bind_q.test | 10 | 0.001215s | 0.001266s | 0.001194s | byte equality observed |
| mp_clear.test | 10 | 0.001246s | 0.001234s | 0.001182s | byte equality observed |
| mp_clear_2.test | 10 | 0.000584s | 0.000573s | 0.001247s | byte equality observed |
| mp_compose.test | 10 | 0.001253s | 0.001206s | 0.001188s | byte equality observed |
| mp_cond.test | 10 | 0.001222s | 0.001180s | 0.001255s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001232s | 0.001250s | 0.001209s | byte equality observed |
| mp_contains.test | 10 | 0.001269s | 0.001243s | 0.001221s | byte equality observed |
| mp_copy_if.test | 10 | 0.001243s | 0.001212s | 0.001225s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001212s | 0.001244s | 0.001196s | byte equality observed |
| mp_count.test | 10 | 0.001212s | 0.001283s | 0.001248s | byte equality observed |
| mp_count_if.test | 10 | 0.001235s | 0.001261s | 0.001271s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001225s | 0.001248s | 0.001273s | byte equality observed |
| mp_defer.test | 10 | 0.001268s | 0.001234s | 0.001235s | byte equality observed |
| mp_drop.test | 10 | 0.001214s | 0.001287s | 0.001203s | byte equality observed |
| mp_drop_2.test | 10 | 0.000571s | 0.000585s | 0.001210s | byte equality observed |
| mp_empty.test | 10 | 0.001250s | 0.001233s | 0.001204s | byte equality observed |
| mp_empty_2.test | 10 | 0.000577s | 0.000595s | 0.001195s | byte equality observed |
| mp_erase.test | 10 | 0.001292s | 0.001255s | 0.001194s | byte equality observed |
| mp_erase_2.test | 10 | 0.000582s | 0.000579s | 0.001215s | byte equality observed |
| mp_eval_if.test | 10 | 0.001194s | 0.001208s | 0.001209s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001247s | 0.001209s | 0.001262s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001216s | 0.001247s | 0.001218s | byte equality observed |
| mp_eval_or.test | 10 | 0.001240s | 0.001228s | 0.001223s | byte equality observed |
| mp_fill.test | 10 | 0.001246s | 0.001271s | 0.001220s | byte equality observed |
| mp_fill_2.test | 10 | 0.000573s | 0.000590s | 0.001196s | byte equality observed |
| mp_filter.test | 10 | 0.001243s | 0.001208s | 0.001205s | byte equality observed |
| mp_find.test | 10 | 0.001250s | 0.001210s | 0.001264s | byte equality observed |
| mp_find_if.test | 10 | 0.001230s | 0.001250s | 0.001219s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001213s | 0.001258s | 0.001229s | byte equality observed |
| mp_flatten.test | 10 | 0.001218s | 0.001244s | 0.001265s | byte equality observed |
| mp_fold.test | 10 | 0.001251s | 0.001238s | 0.001206s | byte equality observed |
| mp_fold_q.test | 10 | 0.001251s | 0.001274s | 0.001266s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001215s | 0.001194s | 0.001196s | byte equality observed |
| mp_for_each.test | 10 | 0.001197s | 0.001284s | 0.001227s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001202s | 0.001276s | 0.001260s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001267s | 0.001227s | 0.001198s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001208s | 0.001227s | 0.001225s | byte equality observed |
| mp_front.test | 10 | 0.001215s | 0.001265s | 0.001211s | byte equality observed |
| mp_front_2.test | 10 | 0.000582s | 0.000581s | 0.001182s | byte equality observed |
| mp_identity.test | 10 | 0.001179s | 0.001274s | 0.001234s | byte equality observed |
| mp_if.test | 10 | 0.001205s | 0.001259s | 0.001242s | byte equality observed |
| mp_if_sf.test | 10 | 0.001217s | 0.001271s | 0.001251s | byte equality observed |
| mp_inherit.test | 10 | 0.001235s | 0.001225s | 0.001243s | byte equality observed |
| mp_insert.test | 10 | 0.001259s | 0.001257s | 0.001210s | byte equality observed |
| mp_insert_2.test | 10 | 0.000567s | 0.000579s | 0.001181s | byte equality observed |
| mp_intersperse.test | 10 | 0.001219s | 0.001247s | 0.001251s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001259s | 0.001262s | 0.001230s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001231s | 0.001286s | 0.001207s | byte equality observed |
| mp_iota.test | 10 | 0.001194s | 0.001213s | 0.001220s | byte equality observed |
| mp_iota_2.test | 10 | 0.001250s | 0.001228s | 0.001223s | byte equality observed |
| mp_is_list.test | 10 | 0.001194s | 0.001214s | 0.001246s | byte equality observed |
| mp_is_map.test | 10 | 0.001261s | 0.001197s | 0.001223s | byte equality observed |
| mp_is_set.test | 10 | 0.001212s | 0.001265s | 0.001190s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001241s | 0.001295s | 0.001245s | byte equality observed |
| mp_iterate.test | 10 | 0.001225s | 0.001279s | 0.001257s | byte equality observed |
| mp_join.test | 10 | 0.001285s | 0.001285s | 0.001218s | byte equality observed |
| mp_lambda.test | 10 | 0.001281s | 0.001286s | 0.001203s | byte equality observed |
| mp_less.test | 10 | 0.001211s | 0.001226s | 0.001270s | byte equality observed |
| mp_list_c.test | 10 | 0.001232s | 0.001240s | 0.001216s | byte equality observed |
| mp_list_v.test | 10 | 0.000574s | 0.000581s | 0.001164s | byte equality observed |
| mp_map_contains.test | 10 | 0.001246s | 0.001234s | 0.001202s | byte equality observed |
| mp_map_erase.test | 10 | 0.001253s | 0.001262s | 0.001218s | byte equality observed |
| mp_map_find.test | 10 | 0.001249s | 0.001212s | 0.001224s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001250s | 0.001260s | 0.001276s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001239s | 0.001245s | 0.001244s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001286s | 0.001203s | 0.001258s | byte equality observed |
| mp_map_insert.test | 10 | 0.001220s | 0.001207s | 0.001262s | byte equality observed |
| mp_map_keys.test | 10 | 0.001247s | 0.001278s | 0.001181s | byte equality observed |
| mp_map_replace.test | 10 | 0.001267s | 0.001264s | 0.001233s | byte equality observed |
| mp_map_update.test | 10 | 0.001250s | 0.001283s | 0.001203s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001213s | 0.001256s | 0.001211s | byte equality observed |
| mp_max.test | 10 | 0.001238s | 0.001202s | 0.001245s | byte equality observed |
| mp_max_element.test | 10 | 0.001230s | 0.001229s | 0.001233s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000572s | 0.000581s | 0.001256s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001248s | 0.001259s | 0.001199s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000579s | 0.000607s | 0.001178s | byte equality observed |
| mp_min.test | 10 | 0.001245s | 0.001224s | 0.001204s | byte equality observed |
| mp_min_element.test | 10 | 0.001245s | 0.001290s | 0.001220s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000588s | 0.000587s | 0.001212s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001251s | 0.001263s | 0.001184s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000582s | 0.000571s | 0.001233s | byte equality observed |
| mp_none_of.test | 10 | 0.001249s | 0.001275s | 0.001200s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001269s | 0.001273s | 0.001225s | byte equality observed |
| mp_not_fn.test | 10 | 0.001228s | 0.001221s | 0.001187s | byte equality observed |
| mp_nth_element.test | 10 | 0.001224s | 0.001304s | 0.001201s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001251s | 0.001226s | 0.001270s | byte equality observed |
| mp_or.test | 10 | 0.001250s | 0.001240s | 0.001239s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001253s | 0.001300s | 0.001237s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001210s | 0.001292s | 0.001243s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001241s | 0.001260s | 0.001230s | byte equality observed |
| mp_partition.test | 10 | 0.001176s | 0.001278s | 0.001229s | byte equality observed |
| mp_partition_q.test | 10 | 0.001241s | 0.001252s | 0.001183s | byte equality observed |
| mp_plus.test | 10 | 0.001240s | 0.001280s | 0.001228s | byte equality observed |
| mp_pop_back.test | 10 | 0.001259s | 0.001267s | 0.001234s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000592s | 0.000577s | 0.001170s | byte equality observed |
| mp_pop_front.test | 10 | 0.001255s | 0.001230s | 0.001203s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000576s | 0.000562s | 0.001201s | byte equality observed |
| mp_power_set.test | 10 | 0.001232s | 0.001257s | 0.001264s | byte equality observed |
| mp_product.test | 10 | 0.001226s | 0.001244s | 0.001242s | byte equality observed |
| mp_push_back.test | 10 | 0.001248s | 0.001234s | 0.001212s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000581s | 0.000579s | 0.001194s | byte equality observed |
| mp_push_front.test | 10 | 0.001252s | 0.001222s | 0.001225s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000588s | 0.000594s | 0.001182s | byte equality observed |
| mp_quote.test | 10 | 0.001222s | 0.001220s | 0.001218s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001260s | 0.001244s | 0.001315s | byte equality observed |
| mp_remove.test | 10 | 0.001267s | 0.001236s | 0.001283s | byte equality observed |
| mp_remove_if.test | 10 | 0.001245s | 0.001255s | 0.001253s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001245s | 0.001234s | 0.001240s | byte equality observed |
| mp_rename.test | 10 | 0.001267s | 0.001299s | 0.001261s | byte equality observed |
| mp_rename_2.test | 10 | 0.000583s | 0.000574s | 0.001177s | byte equality observed |
| mp_rename_v.test | 10 | 0.000592s | 0.000571s | 0.001174s | byte equality observed |
| mp_repeat.test | 10 | 0.001242s | 0.001289s | 0.001191s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000565s | 0.000564s | 0.001211s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001234s | 0.001238s | 0.001226s | byte equality observed |
| mp_replace.test | 10 | 0.001248s | 0.001288s | 0.001269s | byte equality observed |
| mp_replace_at.test | 10 | 0.001252s | 0.001246s | 0.001273s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001277s | 0.001240s | 0.001210s | byte equality observed |
| mp_replace_front.test | 10 | 0.001243s | 0.001223s | 0.001222s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000586s | 0.000582s | 0.001190s | byte equality observed |
| mp_replace_if.test | 10 | 0.001223s | 0.001192s | 0.001257s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001206s | 0.001206s | 0.001229s | byte equality observed |
| mp_replace_second.test | 10 | 0.001214s | 0.001284s | 0.001219s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000596s | 0.000563s | 0.001245s | byte equality observed |
| mp_replace_third.test | 10 | 0.001213s | 0.001261s | 0.001223s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000569s | 0.000578s | 0.001212s | byte equality observed |
| mp_reverse.test | 10 | 0.001221s | 0.001255s | 0.001218s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001240s | 0.001192s | 0.001207s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001195s | 0.001244s | 0.001241s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001204s | 0.001261s | 0.001196s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001242s | 0.001211s | 0.001208s | byte equality observed |
| mp_same.test | 10 | 0.001247s | 0.001214s | 0.001209s | byte equality observed |
| mp_second.test | 10 | 0.001211s | 0.001235s | 0.001207s | byte equality observed |
| mp_second_2.test | 10 | 0.000579s | 0.000586s | 0.001180s | byte equality observed |
| mp_set_contains.test | 10 | 0.001215s | 0.001278s | 0.001179s | byte equality observed |
| mp_set_difference.test | 10 | 0.001222s | 0.001268s | 0.001183s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001218s | 0.001188s | 0.001238s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001245s | 0.001200s | 0.001253s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001214s | 0.001217s | 0.001191s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001235s | 0.001233s | 0.001221s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001247s | 0.001200s | 0.001229s | byte equality observed |
| mp_set_union.test | 10 | 0.001248s | 0.001246s | 0.001221s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001234s | 0.001199s | 0.001272s | byte equality observed |
| mp_similar.test | 10 | 0.001257s | 0.001201s | 0.001253s | byte equality observed |
| mp_size.test | 10 | 0.001227s | 0.001242s | 0.001213s | byte equality observed |
| mp_size_2.test | 10 | 0.000582s | 0.000590s | 0.001222s | byte equality observed |
| mp_slice.test | 10 | 0.001250s | 0.001259s | 0.001167s | byte equality observed |
| mp_slice_2.test | 10 | 0.000574s | 0.000586s | 0.001232s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001242s | 0.001261s | 0.001170s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001257s | 0.001255s | 0.001210s | byte equality observed |
| mp_sort.test | 10 | 0.001214s | 0.001189s | 0.001209s | byte equality observed |
| mp_sort_q.test | 10 | 0.001255s | 0.001233s | 0.001162s | byte equality observed |
| mp_split.test | 10 | 0.001222s | 0.001243s | 0.001235s | byte equality observed |
| mp_starts_with.test | 10 | 0.001227s | 0.001296s | 0.001248s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001242s | 0.001259s | 0.001255s | byte equality observed |
| mp_take.test | 10 | 0.001234s | 0.001248s | 0.001223s | byte equality observed |
| mp_take_2.test | 10 | 0.000578s | 0.000563s | 0.001228s | byte equality observed |
| mp_third.test | 10 | 0.001243s | 0.001238s | 0.001207s | byte equality observed |
| mp_third_2.test | 10 | 0.000578s | 0.000573s | 0.001213s | byte equality observed |
| mp_transform.test | 10 | 0.001240s | 0.001189s | 0.001206s | byte equality observed |
| mp_transform_2.test | 10 | 0.001176s | 0.001206s | 0.001162s | byte equality observed |
| mp_transform_front.test | 10 | 0.001219s | 0.001258s | 0.001192s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000569s | 0.000575s | 0.001197s | byte equality observed |
| mp_transform_if.test | 10 | 0.001234s | 0.001197s | 0.001189s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001234s | 0.001229s | 0.001254s | byte equality observed |
| mp_transform_q.test | 10 | 0.001238s | 0.001204s | 0.001275s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001219s | 0.001211s | 0.001278s | byte equality observed |
| mp_transform_second.test | 10 | 0.001236s | 0.001211s | 0.001197s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000588s | 0.000568s | 0.001245s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001242s | 0.001258s | 0.001189s | byte equality observed |
| mp_transform_third.test | 10 | 0.001235s | 0.001294s | 0.001214s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000595s | 0.000568s | 0.001222s | byte equality observed |
| mp_unique.test | 10 | 0.001229s | 0.001210s | 0.001210s | byte equality observed |
| mp_unique_if.test | 10 | 0.001260s | 0.001229s | 0.001212s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001268s | 0.001239s | 0.001268s | byte equality observed |
| mp_valid.test | 10 | 0.001224s | 0.001202s | 0.001268s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001234s | 0.001276s | 0.001215s | byte equality observed |
| mp_value.test | 10 | 0.000578s | 0.000567s | 0.001222s | byte equality observed |
| mp_with_index.test | 10 | 0.001630s | 0.001632s | 0.001526s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000567s | 0.000574s | 0.001195s | byte equality observed |
| mpl.test | 10 | 0.001233s | 0.001195s | 0.001221s | byte equality observed |
| mpl_list.test | 10 | 0.001188s | 0.001193s | 0.001221s | byte equality observed |
| mpl_tuple.test | 10 | 0.001253s | 0.001234s | 0.001208s | byte equality observed |
| mpl_version.test | 10 | 0.001223s | 0.001229s | 0.001250s | byte equality observed |
| set_version.test | 10 | 0.001200s | 0.001235s | 0.001211s | byte equality observed |
| tuple_apply.test | 10 | 0.001193s | 0.001241s | 0.001229s | byte equality observed |
| tuple_for_each.test | 10 | 0.001239s | 0.001226s | 0.001206s | byte equality observed |
| tuple_transform.test | 10 | 0.001236s | 0.001207s | 0.001245s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001225s | 0.001241s | 0.001244s | byte equality observed |
| tuple_version.test | 10 | 0.001258s | 0.001241s | 0.001253s | byte equality observed |
| utility_version.test | 10 | 0.001202s | 0.001251s | 0.001283s | byte equality observed |
| version.test | 10 | 0.001226s | 0.001242s | 0.001229s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
