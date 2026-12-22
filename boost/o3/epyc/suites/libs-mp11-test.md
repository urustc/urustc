# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.049902 | 0.096845 | 0.187480 | — | — | — |
| complex_h.test | COMPILE | 0.211233 | 0.422665 | 0.702894 | — | — | — |
| mp_size.test | RUN | 0.245220 | 1.331648 | 0.880886 | 0.001898 | 0.001884 | 0.001690 |
| mp_size_2.test | RUN | 0.020778 | 0.045142 | 0.076012 | 0.000849 | 0.000910 | 0.001862 |
| mp_empty.test | RUN | 0.218792 | 0.818043 | 0.851526 | 0.002021 | 0.002131 | 0.002020 |
| mp_empty_2.test | RUN | 0.021974 | 0.051343 | 0.078599 | 0.000838 | 0.000871 | 0.001896 |
| mp_assign.test | RUN | 0.263812 | 1.707368 | 1.101225 | 0.001902 | 0.002021 | 0.001956 |
| mp_assign_2.test | RUN | 0.022200 | 0.051519 | 0.076026 | 0.000713 | 0.000854 | 0.001890 |
| mp_clear.test | RUN | 0.232928 | 0.741940 | 0.864996 | 0.001448 | 0.001798 | 0.001966 |
| mp_clear_2.test | RUN | 0.022355 | 0.050197 | 0.067443 | 0.000697 | 0.000854 | 0.001776 |
| mp_front.test | RUN | 0.234879 | 1.158558 | 0.873979 | 0.002014 | 0.002156 | 0.001850 |
| mp_front_2.test | RUN | 0.020489 | 0.046925 | 0.079975 | 0.000780 | 0.000900 | 0.001896 |
| mp_pop_front.test | RUN | 0.238724 | 1.234364 | 0.885125 | 0.001934 | 0.001788 | 0.001756 |
| mp_pop_front_2.test | RUN | 0.021865 | 0.045903 | 0.077852 | 0.000654 | 0.000923 | 0.002015 |
| mp_second.test | RUN | 0.231648 | 0.809081 | 0.920551 | 0.001750 | 0.001666 | 0.001624 |
| mp_second_2.test | RUN | 0.022311 | 0.049078 | 0.077811 | 0.000762 | 0.000924 | 0.001613 |
| mp_third.test | RUN | 0.229779 | 0.729978 | 0.857467 | 0.001860 | 0.001864 | 0.001866 |
| mp_third_2.test | RUN | 0.019948 | 0.049081 | 0.069012 | 0.000698 | 0.000798 | 0.001864 |
| mp_push_front.test | RUN | 0.299566 | 2.583253 | 1.473390 | 0.001828 | 0.002064 | 0.001900 |
| mp_push_front_2.test | RUN | 0.020112 | 0.047241 | 0.079587 | 0.000877 | 0.000881 | 0.001534 |
| mp_push_back.test | RUN | 0.312147 | 2.589247 | 1.503254 | 0.001974 | 0.001835 | 0.001559 |
| mp_push_back_2.test | RUN | 0.021633 | 0.049503 | 0.078264 | 0.000810 | 0.000845 | 0.001864 |
| mp_rename.test | RUN | 0.293085 | 2.365038 | 1.224806 | 0.001992 | 0.002156 | 0.001624 |
| mp_rename_2.test | RUN | 0.020322 | 0.051933 | 0.078452 | 0.000748 | 0.000971 | 0.001864 |
| mp_append.test | RUN | 0.305626 | 2.680073 | 1.444560 | 0.002040 | 0.001784 | 0.001918 |
| mp_append_2.test | RUN | 0.673538 | 5.912164 | 1.828588 | 0.001561 | 0.002004 | 0.001761 |
| mp_append_3.test | RUN | 0.022341 | 0.050039 | 0.070067 | 0.000819 | 0.001003 | 0.001902 |
| mp_append_sf.test | RUN | 0.234229 | 0.675663 | 0.783671 | 0.002068 | 0.002142 | 0.001589 |
| mp_replace_front.test | RUN | 0.276353 | 1.916294 | 1.188190 | 0.002055 | 0.002052 | 0.001904 |
| mp_replace_front_2.test | RUN | 0.021064 | 0.046274 | 0.070063 | 0.000802 | 0.000882 | 0.001559 |
| mp_replace_second.test | RUN | 0.265438 | 1.256630 | 1.030708 | 0.001706 | 0.001942 | 0.001896 |
| mp_replace_second_2.test | RUN | 0.020473 | 0.047862 | 0.078751 | 0.000779 | 0.000913 | 0.001938 |
| mp_replace_third.test | RUN | 0.261891 | 1.036493 | 0.963395 | 0.002102 | 0.001850 | 0.001915 |
| mp_replace_third_2.test | RUN | 0.020274 | 0.049078 | 0.079913 | 0.000867 | 0.000845 | 0.001822 |
| mp_apply_q.test | RUN | 0.291186 | 2.364683 | 1.280904 | 0.002059 | 0.001934 | 0.001878 |
| mp_apply_q_sf.test | RUN | 0.239170 | 0.702568 | 0.816725 | 0.001774 | 0.001949 | 0.001972 |
| mp_is_list.test | RUN | 0.220656 | 0.844711 | 0.888793 | 0.001968 | 0.002037 | 0.001648 |
| mp_list_c.test | RUN | 0.243094 | 0.982708 | 0.934438 | 0.002118 | 0.002042 | 0.001926 |
| mp_transform_front.test | RUN | 0.265918 | 1.914342 | 1.120234 | 0.002004 | 0.001984 | 0.001814 |
| mp_transform_front_2.test | RUN | 0.021956 | 0.049445 | 0.067057 | 0.000785 | 0.000772 | 0.001789 |
| mp_transform_second.test | RUN | 0.254319 | 1.663677 | 1.015934 | 0.001742 | 0.001827 | 0.001737 |
| mp_transform_second_2.test | RUN | 0.020341 | 0.047801 | 0.080726 | 0.000869 | 0.000874 | 0.001751 |
| mp_transform_third.test | RUN | 0.248118 | 1.247832 | 0.941905 | 0.001951 | 0.002177 | 0.001874 |
| mp_transform_third_2.test | RUN | 0.021516 | 0.051114 | 0.078255 | 0.000867 | 0.000864 | 0.002010 |
| mp_list_v.test | RUN | 0.021658 | 0.050576 | 0.070432 | 0.000843 | 0.000949 | 0.001660 |
| mp_rename_v.test | RUN | 0.020778 | 0.049484 | 0.068523 | 0.000749 | 0.000834 | 0.001688 |
| mp_is_value_list.test | RUN | 0.232070 | 0.529096 | 0.804542 | 0.001960 | 0.001754 | 0.001555 |
| mp_transform.test | RUN | 0.551830 | 3.989281 | 2.275524 | 0.002038 | 0.002094 | 0.001814 |
| mp_transform_2.test | RUN | 0.220517 | 0.486081 | 0.781264 | 0.001960 | 0.002057 | 0.001768 |
| mp_transform_q.test | RUN | 0.536373 | 3.793347 | 2.214646 | 0.001863 | 0.001946 | 0.001893 |
| mp_transform_q_2.test | RUN | 0.538487 | 1.259112 | 2.854692 | 0.002045 | 0.002092 | 0.001768 |
| mp_transform_sf.test | RUN | 0.240077 | 0.727079 | 0.890823 | 0.001962 | 0.001983 | 0.001880 |
| mp_transform_if.test | RUN | 0.294702 | 1.934650 | 1.265302 | 0.002000 | 0.002142 | 0.001839 |
| mp_transform_if_q.test | RUN | 0.305336 | 1.957224 | 1.239905 | 0.001762 | 0.002114 | 0.001992 |
| mp_filter.test | RUN | 0.271135 | 1.165254 | 1.011032 | 0.001962 | 0.001890 | 0.001581 |
| mp_fill.test | RUN | 0.245990 | 0.874583 | 0.885661 | 0.001842 | 0.001729 | 0.002010 |
| mp_fill_2.test | RUN | 0.037527 | 0.080854 | 0.134413 | 0.000785 | 0.000896 | 0.001832 |
| mp_count.test | RUN | 0.480206 | 2.066392 | 1.427524 | 0.001980 | 0.001913 | 0.001756 |
| mp_count_if.test | RUN | 0.487068 | 2.109117 | 1.595264 | 0.001766 | 0.002164 | 0.001847 |
| mp_count_if_q.test | RUN | 0.252410 | 1.349746 | 0.938939 | 0.001736 | 0.002080 | 0.001943 |
| mp_contains.test | RUN | 0.243370 | 0.846999 | 0.909234 | 0.001798 | 0.002082 | 0.001960 |
| mp_starts_with.test | RUN | 0.248607 | 0.867189 | 0.931807 | 0.002029 | 0.002224 | 0.002004 |
| mp_starts_with_sf.test | RUN | 0.242553 | 0.712053 | 0.807670 | 0.002092 | 0.001949 | 0.001850 |
| mp_repeat.test | RUN | 0.327923 | 3.426063 | 1.623284 | 0.002110 | 0.002235 | 0.001897 |
| mp_repeat_2.test | RUN | 0.038933 | 0.081297 | 0.139351 | 0.000887 | 0.000926 | 0.001898 |
| mp_repeat_3.test | RUN | 0.302429 | 0.483268 | 0.796276 | 0.001671 | 0.002210 | 0.001968 |
| mp_product.test | RUN | 0.279191 | 2.170558 | 1.137610 | 0.002024 | 0.002141 | 0.001923 |
| mp_drop.test | RUN | 0.288216 | 2.626799 | 1.337297 | 0.001792 | 0.002081 | 0.001946 |
| mp_drop_2.test | RUN | 0.038266 | 0.083793 | 0.139299 | 0.000699 | 0.000937 | 0.001597 |
| mp_iota.test | RUN | 0.297611 | 2.243626 | 1.211962 | 0.001935 | 0.001832 | 0.001945 |
| mp_iota_2.test | RUN | 0.314865 | 2.691929 | 1.332499 | 0.001799 | 0.002014 | 0.001960 |
| mp_at.test | RUN | 0.260325 | 1.182932 | 0.936789 | 0.001914 | 0.001938 | 0.001962 |
| mp_at_2.test | RUN | 0.038231 | 0.076308 | 0.135296 | 0.000843 | 0.000821 | 0.001884 |
| mp_at_sf.test | RUN | 0.239222 | 0.736567 | 0.795741 | 0.002005 | 0.001865 | 0.001959 |
| mp_take.test | RUN | 0.383179 | 3.397701 | 1.590171 | 0.001760 | 0.001724 | 0.001886 |
| mp_take_2.test | RUN | 0.039395 | 0.079381 | 0.141926 | 0.000760 | 0.000965 | 0.001737 |
| mp_slice.test | RUN | 0.497482 | 3.418474 | 1.976609 | 0.001858 | 0.002131 | 0.001648 |
| mp_slice_2.test | RUN | 0.037916 | 0.078955 | 0.140065 | 0.000706 | 0.000953 | 0.001794 |
| mp_replace.test | RUN | 0.300663 | 1.771123 | 1.295713 | 0.001730 | 0.001760 | 0.001851 |
| mp_replace_if.test | RUN | 0.287479 | 1.555516 | 1.252462 | 0.002025 | 0.002047 | 0.001826 |
| mp_replace_if_q.test | RUN | 0.289495 | 1.561592 | 1.223003 | 0.001797 | 0.002229 | 0.001940 |
| mp_copy_if.test | RUN | 0.274238 | 2.181316 | 1.176528 | 0.002026 | 0.001982 | 0.001839 |
| mp_copy_if_q.test | RUN | 0.285917 | 2.174647 | 1.163262 | 0.002087 | 0.001856 | 0.001972 |
| mp_remove.test | RUN | 0.276518 | 1.483551 | 1.195781 | 0.001529 | 0.002048 | 0.001882 |
| mp_remove_if.test | RUN | 0.292962 | 2.331196 | 1.222035 | 0.001981 | 0.002015 | 0.002018 |
| mp_remove_if_q.test | RUN | 0.301502 | 2.269544 | 1.240149 | 0.002080 | 0.001840 | 0.001873 |
| mp_partition.test | RUN | 0.289816 | 2.135527 | 1.303995 | 0.001838 | 0.001957 | 0.002060 |
| mp_partition_q.test | RUN | 0.294708 | 2.174572 | 1.376559 | 0.002127 | 0.001903 | 0.001996 |
| mp_sort.test | RUN | 0.280761 | 1.577065 | 1.197335 | 0.001892 | 0.002118 | 0.001812 |
| mp_sort_q.test | RUN | 0.281807 | 1.551681 | 1.135410 | 0.001972 | 0.001792 | 0.001940 |
| mp_find.test | RUN | 0.271917 | 1.661701 | 1.031455 | 0.001986 | 0.001955 | 0.001757 |
| mp_find_if.test | RUN | 0.265241 | 1.547694 | 0.999009 | 0.002034 | 0.001758 | 0.001838 |
| mp_find_if_q.test | RUN | 0.292945 | 1.740266 | 1.200284 | 0.002208 | 0.001990 | 0.001901 |
| mp_reverse.test | RUN | 0.559618 | 4.440699 | 2.174874 | 0.001848 | 0.001991 | 0.001763 |
| mp_fold.test | RUN | 0.978458 | 3.457056 | 5.286723 | 0.001816 | 0.002144 | 0.001478 |
| mp_fold_q.test | RUN | 0.280924 | 1.541314 | 1.133342 | 0.002068 | 0.002130 | 0.001910 |
| mp_fold_q_sf.test | RUN | 0.254431 | 0.741005 | 0.907575 | 0.001746 | 0.002072 | 0.001770 |
| mp_reverse_fold.test | RUN | 0.496104 | 3.322462 | 1.574912 | 0.002062 | 0.002099 | 0.001774 |
| mp_reverse_fold_q.test | RUN | 0.272580 | 1.868781 | 1.208997 | 0.001863 | 0.001914 | 0.001867 |
| mp_unique.test | RUN | 0.285995 | 1.688498 | 1.146339 | 0.002100 | 0.002136 | 0.001711 |
| mp_unique_if.test | RUN | 0.520093 | 3.475251 | 1.806743 | 0.001934 | 0.002064 | 0.001759 |
| mp_unique_if_q.test | RUN | 0.448918 | 3.475387 | 1.519416 | 0.001766 | 0.001900 | 0.001749 |
| mp_all_of.test | RUN | 0.649507 | 1.897870 | 1.922146 | 0.002017 | 0.001964 | 0.001900 |
| mp_all_of_q.test | RUN | 0.244697 | 0.796619 | 0.935404 | 0.001803 | 0.001951 | 0.001958 |
| mp_any_of.test | RUN | 0.660914 | 1.936335 | 1.932514 | 0.001581 | 0.001887 | 0.001838 |
| mp_any_of_q.test | RUN | 0.249296 | 0.786638 | 0.931358 | 0.001971 | 0.002107 | 0.001712 |
| mp_none_of.test | RUN | 0.687986 | 1.928498 | 1.909198 | 0.001842 | 0.002010 | 0.001872 |
| mp_none_of_q.test | RUN | 0.238081 | 0.809400 | 0.805538 | 0.002110 | 0.001930 | 0.001660 |
| mp_replace_at.test | RUN | 0.294786 | 1.689897 | 1.190344 | 0.002096 | 0.002063 | 0.001930 |
| mp_replace_at_c.test | RUN | 0.299680 | 1.709014 | 1.298391 | 0.001520 | 0.001887 | 0.001909 |
| mp_for_each.test | RUN | 0.295253 | 1.194800 | 1.398892 | 0.002018 | 0.001911 | 0.001753 |
| mp_insert.test | RUN | 0.465282 | 3.330951 | 1.914298 | 0.001936 | 0.001972 | 0.001861 |
| mp_insert_2.test | RUN | 0.038754 | 0.076948 | 0.132833 | 0.000760 | 0.000706 | 0.001749 |
| mp_erase.test | RUN | 0.518370 | 3.546218 | 2.154000 | 0.001950 | 0.002138 | 0.001902 |
| mp_erase_2.test | RUN | 0.038220 | 0.080674 | 0.125686 | 0.000935 | 0.000957 | 0.001869 |
| mp_with_index.test | RUN | 0.697313 | 7.277234 | 4.617822 | 0.002696 | 0.002434 | 0.002116 |
| mp_with_index_cx.test | RUN | 0.003594 | 0.023529 | 0.029597 | 0.000903 | 0.000933 | 0.001936 |
| mp_from_sequence.test | RUN | 0.298716 | 1.934093 | 1.294641 | 0.002335 | 0.002042 | 0.001929 |
| mp_from_sequence_2.test | RUN | 0.302858 | 2.232810 | 1.309936 | 0.002026 | 0.001757 | 0.001793 |
| mp_from_sequence_3.test | RUN | 0.243065 | 1.013240 | 0.965829 | 0.001806 | 0.002028 | 0.001749 |
| mp_min_element.test | RUN | 0.254448 | 0.910689 | 0.914728 | 0.001974 | 0.002149 | 0.001950 |
| mp_min_element_2.test | RUN | 0.036190 | 0.077933 | 0.137251 | 0.000732 | 0.000832 | 0.001706 |
| mp_min_element_q.test | RUN | 0.256843 | 0.920630 | 0.891060 | 0.001837 | 0.002098 | 0.001937 |
| mp_min_element_q_2.test | RUN | 0.035418 | 0.073730 | 0.137171 | 0.000894 | 0.000668 | 0.001928 |
| mp_max_element.test | RUN | 0.249009 | 0.908598 | 0.893729 | 0.001858 | 0.001980 | 0.001824 |
| mp_max_element_2.test | RUN | 0.038104 | 0.072665 | 0.140929 | 0.000779 | 0.000934 | 0.001833 |
| mp_max_element_q.test | RUN | 0.255135 | 0.921802 | 0.879194 | 0.002028 | 0.002096 | 0.001758 |
| mp_max_element_q_2.test | RUN | 0.034987 | 0.080959 | 0.137842 | 0.000928 | 0.000931 | 0.001696 |
| mp_nth_element.test | RUN | 0.273785 | 1.288084 | 1.173273 | 0.001878 | 0.001926 | 0.001718 |
| mp_nth_element_q.test | RUN | 0.281365 | 1.245030 | 1.104539 | 0.002110 | 0.001934 | 0.001634 |
| mp_back.test | RUN | 0.275466 | 1.074558 | 1.087535 | 0.002022 | 0.001862 | 0.001547 |
| mp_back_2.test | RUN | 0.036374 | 0.079572 | 0.139485 | 0.000772 | 0.000827 | 0.001855 |
| mp_pop_back.test | RUN | 0.742034 | 6.825088 | 2.075792 | 0.002096 | 0.001830 | 0.001550 |
| mp_pop_back_2.test | RUN | 0.038486 | 0.074169 | 0.128210 | 0.000925 | 0.000958 | 0.001912 |
| mp_flatten.test | RUN | 0.327361 | 2.443193 | 1.456059 | 0.002042 | 0.001956 | 0.001818 |
| mp_rotate_left.test | RUN | 0.320958 | 2.611976 | 1.425771 | 0.001824 | 0.001964 | 0.001690 |
| mp_rotate_right.test | RUN | 0.319568 | 2.624187 | 1.455641 | 0.001892 | 0.002066 | 0.001801 |
| mp_power_set.test | RUN | 0.310018 | 2.564299 | 1.405901 | 0.002023 | 0.002084 | 0.001698 |
| mp_partial_sum.test | RUN | 0.438281 | 3.387278 | 1.601211 | 0.001758 | 0.001876 | 0.001600 |
| mp_iterate.test | RUN | 0.286375 | 1.040307 | 1.174868 | 0.001888 | 0.002082 | 0.001684 |
| mp_pairwise_fold.test | RUN | 0.308952 | 2.307351 | 1.444345 | 0.001948 | 0.002208 | 0.001943 |
| mp_pairwise_fold_q.test | RUN | 0.246502 | 0.705787 | 0.871631 | 0.002130 | 0.002000 | 0.001949 |
| mp_sliding_fold.test | RUN | 0.617639 | 4.391895 | 2.621024 | 0.001894 | 0.002136 | 0.001909 |
| mp_sliding_fold_q.test | RUN | 0.614332 | 4.393195 | 2.619340 | 0.001894 | 0.001788 | 0.001934 |
| mp_intersperse.test | RUN | 0.297714 | 1.677321 | 1.322623 | 0.002048 | 0.001976 | 0.001834 |
| mp_split.test | RUN | 0.429074 | 3.200125 | 1.721622 | 0.002033 | 0.002166 | 0.001576 |
| mp_join.test | RUN | 0.313423 | 2.670736 | 1.537609 | 0.001760 | 0.002202 | 0.001981 |
| integral.test | RUN | 0.250441 | 1.229392 | 0.938924 | 0.002134 | 0.002036 | 0.001944 |
| mp_value.test | RUN | 0.016714 | 0.038835 | 0.062682 | 0.000783 | 0.000941 | 0.001964 |
| mp_identity.test | RUN | 0.247086 | 1.118452 | 0.964582 | 0.001810 | 0.002044 | 0.001883 |
| mp_inherit.test | RUN | 0.226046 | 0.795175 | 0.900016 | 0.001874 | 0.002212 | 0.001971 |
| mp_if.test | RUN | 0.237967 | 0.924874 | 0.839443 | 0.001922 | 0.001905 | 0.001948 |
| mp_if_sf.test | RUN | 0.231846 | 0.678950 | 0.837324 | 0.001909 | 0.002146 | 0.001857 |
| mp_eval_if.test | RUN | 0.244791 | 0.986069 | 0.896127 | 0.002070 | 0.001854 | 0.001974 |
| mp_eval_if_sf.test | RUN | 0.239171 | 0.705952 | 0.802537 | 0.001954 | 0.002051 | 0.001908 |
| mp_valid.test | RUN | 0.225996 | 0.721225 | 0.836482 | 0.001915 | 0.002019 | 0.001955 |
| mp_defer.test | RUN | 0.240410 | 1.183517 | 0.973428 | 0.002171 | 0.002034 | 0.001984 |
| mp_quote.test | RUN | 0.261137 | 1.175540 | 1.025742 | 0.001927 | 0.002082 | 0.001632 |
| mp_invoke_q.test | RUN | 0.266511 | 1.537957 | 1.068939 | 0.001938 | 0.002138 | 0.001692 |
| mp_invoke_q_sf.test | RUN | 0.237997 | 0.701256 | 0.806023 | 0.001799 | 0.002018 | 0.001611 |
| mp_quote_trait.test | RUN | 0.245262 | 1.288341 | 0.957120 | 0.002004 | 0.001975 | 0.001925 |
| mp_cond.test | RUN | 0.244924 | 0.786799 | 0.872277 | 0.001755 | 0.002054 | 0.001561 |
| mp_cond_sf.test | RUN | 0.242941 | 0.704706 | 0.864768 | 0.001796 | 0.002022 | 0.001637 |
| mp_not_fn.test | RUN | 0.228183 | 0.662793 | 0.804764 | 0.001954 | 0.002092 | 0.001513 |
| mp_eval_if_not.test | RUN | 0.238317 | 0.986028 | 0.877169 | 0.001980 | 0.002097 | 0.001989 |
| mp_eval_or.test | RUN | 0.241614 | 0.528175 | 0.853494 | 0.001862 | 0.002176 | 0.001887 |
| mp_compose.test | RUN | 0.260051 | 1.612213 | 1.065329 | 0.001989 | 0.001839 | 0.001979 |
| mp_valid_and_true.test | RUN | 0.235535 | 0.821636 | 0.862842 | 0.002130 | 0.002052 | 0.001708 |
| mp_compose_sf.test | COMPILE | 0.054081 | 0.106364 | 0.208214 | — | — | — |
| integer_sequence.test | RUN | 0.283692 | 1.546415 | 1.223865 | 0.001809 | 0.002005 | 0.001952 |
| tuple_for_each.test | RUN | 0.246456 | 0.614043 | 0.936024 | 0.002070 | 0.002016 | 0.001964 |
| tuple_for_each_cx.test | COMPILE | 0.047051 | 0.090888 | 0.140381 | — | — | — |
| tuple_apply.test | RUN | 0.239167 | 0.616604 | 0.913638 | 0.002060 | 0.002168 | 0.001708 |
| tuple_apply_cx.test | COMPILE | 0.058891 | 0.127853 | 0.230296 | — | — | — |
| construct_from_tuple.test | RUN | 0.245497 | 0.662000 | 0.887826 | 0.002084 | 0.002103 | 0.001742 |
| construct_from_tuple_cx.test | COMPILE | 0.065193 | 0.125502 | 0.188521 | — | — | — |
| tuple_transform.test | RUN | 0.393063 | 1.305728 | 1.725407 | 0.001927 | 0.001828 | 0.001894 |
| tuple_transform_2.test | RUN | 0.349698 | 0.968259 | 1.590876 | 0.002058 | 0.001995 | 0.001797 |
| tuple_transform_cx.test | COMPILE | 0.056101 | 0.120727 | 0.215475 | — | — | — |
| mp_set_contains.test | RUN | 0.245788 | 0.839847 | 0.916942 | 0.001864 | 0.001802 | 0.001945 |
| mp_set_push_back.test | RUN | 0.309065 | 2.524544 | 1.464665 | 0.002060 | 0.001948 | 0.001961 |
| mp_set_push_front.test | RUN | 0.430621 | 3.010225 | 1.615691 | 0.001912 | 0.002040 | 0.001920 |
| mp_is_set.test | RUN | 0.252772 | 0.846605 | 0.881124 | 0.001951 | 0.002042 | 0.001910 |
| mp_set_union.test | RUN | 0.294254 | 2.149694 | 1.442681 | 0.001923 | 0.002160 | 0.001838 |
| mp_set_union_sf.test | RUN | 0.228598 | 0.683104 | 0.851528 | 0.002070 | 0.002060 | 0.001824 |
| mp_set_difference.test | RUN | 0.280132 | 1.659248 | 1.203997 | 0.001729 | 0.002084 | 0.001927 |
| mp_set_difference_sf.test | RUN | 0.239860 | 0.678276 | 0.817338 | 0.001807 | 0.001963 | 0.001685 |
| mp_set_intersection.test | RUN | 0.274343 | 1.644093 | 1.168866 | 0.001900 | 0.001930 | 0.001690 |
| mp_set_intersection_sf.test | RUN | 0.234908 | 0.687428 | 0.848855 | 0.001838 | 0.002011 | 0.001749 |
| mp_all.test | RUN | 0.240657 | 0.836034 | 0.877047 | 0.001767 | 0.002203 | 0.002012 |
| mp_all_2.test | RUN | 0.654257 | 1.715299 | 1.948983 | 0.002042 | 0.002175 | 0.001823 |
| mp_and.test | RUN | 0.236450 | 0.839664 | 0.843307 | 0.002066 | 0.001901 | 0.001618 |
| mp_any.test | RUN | 0.237433 | 0.843577 | 0.912799 | 0.001696 | 0.002078 | 0.001906 |
| mp_any_2.test | RUN | 0.652192 | 1.692448 | 1.850586 | 0.001914 | 0.002052 | 0.001779 |
| mp_or.test | RUN | 0.235671 | 0.808808 | 0.912165 | 0.002520 | 0.001968 | 0.001816 |
| mp_same.test | RUN | 0.452966 | 1.339191 | 1.397533 | 0.002106 | 0.001976 | 0.001798 |
| mp_plus.test | RUN | 0.241104 | 0.930621 | 0.892655 | 0.001800 | 0.001580 | 0.002085 |
| mp_less.test | RUN | 0.242761 | 0.817105 | 0.843987 | 0.002028 | 0.002088 | 0.001836 |
| mp_min.test | RUN | 0.236998 | 0.770596 | 0.833597 | 0.002049 | 0.001990 | 0.001951 |
| mp_max.test | RUN | 0.241250 | 0.839360 | 0.880651 | 0.001788 | 0.001672 | 0.002042 |
| mp_similar.test | RUN | 0.241236 | 0.824745 | 0.874188 | 0.001854 | 0.001871 | 0.001977 |
| mp_map_find.test | RUN | 0.274473 | 1.495096 | 1.121066 | 0.002145 | 0.001931 | 0.001899 |
| mp_map_find_2.test | RUN | 0.267335 | 0.593505 | 0.997416 | 0.001905 | 0.001768 | 0.001914 |
| mp_map_find_3.test | RUN | 0.257893 | 0.593710 | 1.002188 | 0.001836 | 0.001844 | 0.001939 |
| mp_map_find_4.test | RUN | 0.243479 | 0.559536 | 0.896240 | 0.001841 | 0.002033 | 0.001878 |
| mp_map_contains.test | RUN | 0.248722 | 0.852966 | 0.900088 | 0.002198 | 0.002133 | 0.001794 |
| mp_map_insert.test | RUN | 0.327686 | 2.748985 | 1.559023 | 0.001967 | 0.002094 | 0.001870 |
| mp_map_replace.test | RUN | 0.440931 | 3.086203 | 1.783028 | 0.001891 | 0.001991 | 0.001852 |
| mp_map_erase.test | RUN | 0.321034 | 2.331468 | 1.513512 | 0.002100 | 0.002122 | 0.001749 |
| mp_map_update.test | RUN | 0.281761 | 1.538222 | 1.178932 | 0.002028 | 0.001490 | 0.001829 |
| mp_map_update_q.test | RUN | 0.283305 | 1.544904 | 1.163397 | 0.001948 | 0.002039 | 0.001734 |
| mp_map_keys.test | RUN | 0.275244 | 1.388280 | 1.167916 | 0.001854 | 0.002015 | 0.001654 |
| mp_is_map.test | RUN | 0.257616 | 0.855815 | 0.940998 | 0.001783 | 0.001864 | 0.001612 |
| mp_bind.test | RUN | 0.302681 | 2.397765 | 1.386780 | 0.002062 | 0.001846 | 0.001890 |
| mp_bind_q.test | RUN | 0.280504 | 1.510515 | 1.111315 | 0.001844 | 0.001980 | 0.001977 |
| mp_bind_front.test | RUN | 0.274832 | 1.649235 | 1.104570 | 0.001872 | 0.001918 | 0.001840 |
| mp_bind_back.test | RUN | 0.269973 | 1.645621 | 1.099691 | 0.001912 | 0.001847 | 0.001735 |
| mp_lambda.test | RUN | 0.636783 | 4.969924 | 2.663540 | 0.001788 | 0.001517 | 0.001844 |
| mpl.test | RUN | 0.529017 | 1.357090 | 2.175020 | 0.002020 | 0.001989 | 0.001626 |
| mpl_list.test | RUN | 0.298011 | 1.005069 | 1.076268 | 0.001742 | 0.001872 | 0.001820 |
| mpl_tuple.test | RUN | 0.304552 | 1.020951 | 1.071454 | 0.001912 | 0.001954 | 0.001520 |
| version.test | RUN | 0.162449 | 0.371682 | 0.564185 | 0.001770 | 0.001981 | 0.001780 |
| mp11_version.test | RUN | 0.188119 | 0.439938 | 0.624786 | 0.001921 | 0.001681 | 0.001384 |
| list_version.test | RUN | 0.164082 | 0.376412 | 0.549755 | 0.001781 | 0.001788 | 0.001816 |
| algorithm_version.test | RUN | 0.183226 | 0.419887 | 0.631076 | 0.001944 | 0.001958 | 0.001599 |
| integral_version.test | RUN | 0.161964 | 0.380861 | 0.560714 | 0.001914 | 0.001672 | 0.001717 |
| utility_version.test | RUN | 0.163116 | 0.373322 | 0.541459 | 0.002020 | 0.001704 | 0.001820 |
| function_version.test | RUN | 0.166757 | 0.394665 | 0.547888 | 0.001822 | 0.001988 | 0.001842 |
| map_version.test | RUN | 0.176463 | 0.409770 | 0.624525 | 0.002140 | 0.001939 | 0.001576 |
| set_version.test | RUN | 0.170974 | 0.389757 | 0.604534 | 0.001874 | 0.001776 | 0.001797 |
| bind_version.test | RUN | 0.177396 | 0.420064 | 0.602665 | 0.001898 | 0.001972 | 0.001616 |
| integer_sequence_version.test | RUN | 0.160754 | 0.379003 | 0.518150 | 0.001972 | 0.001835 | 0.001940 |
| tuple_version.test | RUN | 0.170005 | 0.413475 | 0.412240 | 0.001549 | 0.001516 | 0.001237 |
| mpl_version.test | RUN | 0.119176 | 0.361514 | 0.484623 | 0.001700 | 0.001462 | 0.001339 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.018×, 0.993× | 1.005× |
| clang | 1.092× | 1.087×, 1.096× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001112s | 0.001108s | 0.001118s | byte equality observed |
| bind_version.test | 10 | 0.001103s | 0.001123s | 0.001136s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001112s | 0.001123s | 0.001153s | byte equality observed |
| function_version.test | 10 | 0.001118s | 0.001095s | 0.001180s | byte equality observed |
| integer_sequence.test | 10 | 0.001110s | 0.001138s | 0.001155s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001108s | 0.001097s | 0.001170s | byte equality observed |
| integral.test | 10 | 0.001125s | 0.001130s | 0.001220s | byte equality observed |
| integral_version.test | 10 | 0.001121s | 0.001100s | 0.001201s | byte equality observed |
| list_version.test | 10 | 0.001122s | 0.001105s | 0.001264s | byte equality observed |
| map_version.test | 10 | 0.001115s | 0.001102s | 0.001231s | byte equality observed |
| mp11_version.test | 10 | 0.001099s | 0.001132s | 0.001213s | byte equality observed |
| mp_all.test | 10 | 0.001117s | 0.001124s | 0.001296s | byte equality observed |
| mp_all_2.test | 10 | 0.001117s | 0.001144s | 0.001217s | byte equality observed |
| mp_all_of.test | 10 | 0.001113s | 0.001125s | 0.001212s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001117s | 0.001124s | 0.001267s | byte equality observed |
| mp_and.test | 10 | 0.001113s | 0.001122s | 0.001214s | byte equality observed |
| mp_any.test | 10 | 0.001133s | 0.001118s | 0.001234s | byte equality observed |
| mp_any_2.test | 10 | 0.001155s | 0.001124s | 0.001229s | byte equality observed |
| mp_any_of.test | 10 | 0.001139s | 0.001115s | 0.001206s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001176s | 0.001127s | 0.001234s | byte equality observed |
| mp_append.test | 10 | 0.001231s | 0.001118s | 0.001198s | byte equality observed |
| mp_append_2.test | 10 | 0.001251s | 0.001169s | 0.001205s | byte equality observed |
| mp_append_3.test | 10 | 0.000575s | 0.000563s | 0.001270s | byte equality observed |
| mp_append_sf.test | 10 | 0.001217s | 0.001188s | 0.001182s | byte equality observed |
| mp_apply_q.test | 10 | 0.001190s | 0.001201s | 0.001197s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001213s | 0.001167s | 0.001224s | byte equality observed |
| mp_assign.test | 10 | 0.001247s | 0.001219s | 0.001180s | byte equality observed |
| mp_assign_2.test | 10 | 0.000582s | 0.000574s | 0.001181s | byte equality observed |
| mp_at.test | 10 | 0.001231s | 0.001267s | 0.001216s | byte equality observed |
| mp_at_2.test | 10 | 0.000576s | 0.000569s | 0.001197s | byte equality observed |
| mp_at_sf.test | 10 | 0.001203s | 0.001247s | 0.001183s | byte equality observed |
| mp_back.test | 10 | 0.001234s | 0.001314s | 0.001239s | byte equality observed |
| mp_back_2.test | 10 | 0.000584s | 0.000578s | 0.001196s | byte equality observed |
| mp_bind.test | 10 | 0.001239s | 0.001231s | 0.001183s | byte equality observed |
| mp_bind_back.test | 10 | 0.001186s | 0.001234s | 0.001201s | byte equality observed |
| mp_bind_front.test | 10 | 0.001211s | 0.001200s | 0.001219s | byte equality observed |
| mp_bind_q.test | 10 | 0.001211s | 0.001229s | 0.001228s | byte equality observed |
| mp_clear.test | 10 | 0.001230s | 0.001247s | 0.001181s | byte equality observed |
| mp_clear_2.test | 10 | 0.000580s | 0.000575s | 0.001210s | byte equality observed |
| mp_compose.test | 10 | 0.001244s | 0.001227s | 0.001184s | byte equality observed |
| mp_cond.test | 10 | 0.001245s | 0.001245s | 0.001262s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001246s | 0.001208s | 0.001181s | byte equality observed |
| mp_contains.test | 10 | 0.001203s | 0.001214s | 0.001213s | byte equality observed |
| mp_copy_if.test | 10 | 0.001230s | 0.001253s | 0.001245s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001187s | 0.001281s | 0.001213s | byte equality observed |
| mp_count.test | 10 | 0.001198s | 0.001266s | 0.001203s | byte equality observed |
| mp_count_if.test | 10 | 0.001224s | 0.001249s | 0.001258s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001177s | 0.001210s | 0.001209s | byte equality observed |
| mp_defer.test | 10 | 0.001182s | 0.001198s | 0.001208s | byte equality observed |
| mp_drop.test | 10 | 0.001206s | 0.001270s | 0.001237s | byte equality observed |
| mp_drop_2.test | 10 | 0.000583s | 0.000580s | 0.001193s | byte equality observed |
| mp_empty.test | 10 | 0.001251s | 0.001227s | 0.001168s | byte equality observed |
| mp_empty_2.test | 10 | 0.000583s | 0.000573s | 0.001285s | byte equality observed |
| mp_erase.test | 10 | 0.001250s | 0.001242s | 0.001153s | byte equality observed |
| mp_erase_2.test | 10 | 0.000571s | 0.000587s | 0.001241s | byte equality observed |
| mp_eval_if.test | 10 | 0.001217s | 0.001212s | 0.001176s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001241s | 0.001217s | 0.001276s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001231s | 0.001192s | 0.001186s | byte equality observed |
| mp_eval_or.test | 10 | 0.001240s | 0.001214s | 0.001208s | byte equality observed |
| mp_fill.test | 10 | 0.001216s | 0.001209s | 0.001203s | byte equality observed |
| mp_fill_2.test | 10 | 0.000591s | 0.000588s | 0.001201s | byte equality observed |
| mp_filter.test | 10 | 0.001174s | 0.001186s | 0.001211s | byte equality observed |
| mp_find.test | 10 | 0.001181s | 0.001219s | 0.001252s | byte equality observed |
| mp_find_if.test | 10 | 0.001206s | 0.001250s | 0.001230s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001241s | 0.001280s | 0.001215s | byte equality observed |
| mp_flatten.test | 10 | 0.001233s | 0.001262s | 0.001222s | byte equality observed |
| mp_fold.test | 10 | 0.001232s | 0.001247s | 0.001258s | byte equality observed |
| mp_fold_q.test | 10 | 0.001194s | 0.001268s | 0.001212s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001212s | 0.001212s | 0.001213s | byte equality observed |
| mp_for_each.test | 10 | 0.001190s | 0.001245s | 0.001227s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001236s | 0.001220s | 0.001224s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001246s | 0.001202s | 0.001227s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001244s | 0.001223s | 0.001246s | byte equality observed |
| mp_front.test | 10 | 0.001237s | 0.001243s | 0.001257s | byte equality observed |
| mp_front_2.test | 10 | 0.000566s | 0.000587s | 0.001168s | byte equality observed |
| mp_identity.test | 10 | 0.001220s | 0.001210s | 0.001246s | byte equality observed |
| mp_if.test | 10 | 0.001230s | 0.001228s | 0.001241s | byte equality observed |
| mp_if_sf.test | 10 | 0.001223s | 0.001210s | 0.001183s | byte equality observed |
| mp_inherit.test | 10 | 0.001214s | 0.001215s | 0.001167s | byte equality observed |
| mp_insert.test | 10 | 0.001247s | 0.001259s | 0.001163s | byte equality observed |
| mp_insert_2.test | 10 | 0.000581s | 0.000578s | 0.001202s | byte equality observed |
| mp_intersperse.test | 10 | 0.001228s | 0.001248s | 0.001212s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001234s | 0.001225s | 0.001195s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001186s | 0.001254s | 0.001230s | byte equality observed |
| mp_iota.test | 10 | 0.001210s | 0.001244s | 0.001232s | byte equality observed |
| mp_iota_2.test | 10 | 0.001229s | 0.001207s | 0.001237s | byte equality observed |
| mp_is_list.test | 10 | 0.001237s | 0.001237s | 0.001277s | byte equality observed |
| mp_is_map.test | 10 | 0.001243s | 0.001209s | 0.001262s | byte equality observed |
| mp_is_set.test | 10 | 0.001225s | 0.001237s | 0.001207s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001243s | 0.001271s | 0.001205s | byte equality observed |
| mp_iterate.test | 10 | 0.001215s | 0.001251s | 0.001240s | byte equality observed |
| mp_join.test | 10 | 0.001287s | 0.001221s | 0.001261s | byte equality observed |
| mp_lambda.test | 10 | 0.001282s | 0.001220s | 0.001211s | byte equality observed |
| mp_less.test | 10 | 0.001194s | 0.001219s | 0.001177s | byte equality observed |
| mp_list_c.test | 10 | 0.001195s | 0.001246s | 0.001199s | byte equality observed |
| mp_list_v.test | 10 | 0.000565s | 0.000566s | 0.001179s | byte equality observed |
| mp_map_contains.test | 10 | 0.001228s | 0.001231s | 0.001163s | byte equality observed |
| mp_map_erase.test | 10 | 0.001250s | 0.001241s | 0.001264s | byte equality observed |
| mp_map_find.test | 10 | 0.001236s | 0.001266s | 0.001247s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001208s | 0.001232s | 0.001212s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001245s | 0.001227s | 0.001195s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001218s | 0.001265s | 0.001246s | byte equality observed |
| mp_map_insert.test | 10 | 0.001237s | 0.001240s | 0.001249s | byte equality observed |
| mp_map_keys.test | 10 | 0.001219s | 0.001233s | 0.001258s | byte equality observed |
| mp_map_replace.test | 10 | 0.001246s | 0.001225s | 0.001227s | byte equality observed |
| mp_map_update.test | 10 | 0.001241s | 0.001227s | 0.001223s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001210s | 0.001203s | 0.001191s | byte equality observed |
| mp_max.test | 10 | 0.001236s | 0.001245s | 0.001205s | byte equality observed |
| mp_max_element.test | 10 | 0.001245s | 0.001244s | 0.001204s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000569s | 0.000569s | 0.001200s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001243s | 0.001261s | 0.001175s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000584s | 0.000582s | 0.001202s | byte equality observed |
| mp_min.test | 10 | 0.001205s | 0.001240s | 0.001204s | byte equality observed |
| mp_min_element.test | 10 | 0.001234s | 0.001246s | 0.001229s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000574s | 0.000592s | 0.001191s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001260s | 0.001284s | 0.001204s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000585s | 0.000575s | 0.001189s | byte equality observed |
| mp_none_of.test | 10 | 0.001253s | 0.001263s | 0.001233s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001227s | 0.001215s | 0.001206s | byte equality observed |
| mp_not_fn.test | 10 | 0.001216s | 0.001235s | 0.001220s | byte equality observed |
| mp_nth_element.test | 10 | 0.001210s | 0.001239s | 0.001227s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001196s | 0.001215s | 0.001198s | byte equality observed |
| mp_or.test | 10 | 0.001200s | 0.001202s | 0.001209s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001210s | 0.001254s | 0.001255s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001210s | 0.001187s | 0.001221s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001237s | 0.001237s | 0.001240s | byte equality observed |
| mp_partition.test | 10 | 0.001249s | 0.001200s | 0.001240s | byte equality observed |
| mp_partition_q.test | 10 | 0.001208s | 0.001230s | 0.001196s | byte equality observed |
| mp_plus.test | 10 | 0.001211s | 0.001217s | 0.001222s | byte equality observed |
| mp_pop_back.test | 10 | 0.001268s | 0.001284s | 0.001202s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000580s | 0.000567s | 0.001178s | byte equality observed |
| mp_pop_front.test | 10 | 0.001248s | 0.001220s | 0.001195s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000574s | 0.000582s | 0.001178s | byte equality observed |
| mp_power_set.test | 10 | 0.001200s | 0.001241s | 0.001246s | byte equality observed |
| mp_product.test | 10 | 0.001194s | 0.001232s | 0.001224s | byte equality observed |
| mp_push_back.test | 10 | 0.001236s | 0.001258s | 0.001184s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000565s | 0.000587s | 0.001218s | byte equality observed |
| mp_push_front.test | 10 | 0.001235s | 0.001245s | 0.001202s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000576s | 0.000569s | 0.001170s | byte equality observed |
| mp_quote.test | 10 | 0.001235s | 0.001251s | 0.001222s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001194s | 0.001225s | 0.001234s | byte equality observed |
| mp_remove.test | 10 | 0.001224s | 0.001262s | 0.001251s | byte equality observed |
| mp_remove_if.test | 10 | 0.001262s | 0.001211s | 0.001222s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001232s | 0.001268s | 0.001189s | byte equality observed |
| mp_rename.test | 10 | 0.001257s | 0.001216s | 0.001160s | byte equality observed |
| mp_rename_2.test | 10 | 0.000594s | 0.000603s | 0.001200s | byte equality observed |
| mp_rename_v.test | 10 | 0.000582s | 0.000598s | 0.001151s | byte equality observed |
| mp_repeat.test | 10 | 0.001218s | 0.001249s | 0.001188s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000578s | 0.000573s | 0.001208s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001171s | 0.001189s | 0.001204s | byte equality observed |
| mp_replace.test | 10 | 0.001204s | 0.001294s | 0.001242s | byte equality observed |
| mp_replace_at.test | 10 | 0.001217s | 0.001223s | 0.001240s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001195s | 0.001268s | 0.001243s | byte equality observed |
| mp_replace_front.test | 10 | 0.001220s | 0.001243s | 0.001168s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000575s | 0.000600s | 0.001322s | byte equality observed |
| mp_replace_if.test | 10 | 0.001212s | 0.001226s | 0.001216s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001232s | 0.001227s | 0.001263s | byte equality observed |
| mp_replace_second.test | 10 | 0.001247s | 0.001253s | 0.001216s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000567s | 0.000586s | 0.001220s | byte equality observed |
| mp_replace_third.test | 10 | 0.001213s | 0.001223s | 0.001172s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000582s | 0.000585s | 0.001213s | byte equality observed |
| mp_reverse.test | 10 | 0.001250s | 0.001252s | 0.001256s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001257s | 0.001231s | 0.001293s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001229s | 0.001255s | 0.001238s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001233s | 0.001234s | 0.001233s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001225s | 0.001237s | 0.001220s | byte equality observed |
| mp_same.test | 10 | 0.001245s | 0.001280s | 0.001219s | byte equality observed |
| mp_second.test | 10 | 0.001234s | 0.001237s | 0.001180s | byte equality observed |
| mp_second_2.test | 10 | 0.000583s | 0.000589s | 0.001200s | byte equality observed |
| mp_set_contains.test | 10 | 0.001231s | 0.001198s | 0.001218s | byte equality observed |
| mp_set_difference.test | 10 | 0.001238s | 0.001229s | 0.001246s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001235s | 0.001273s | 0.001246s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001220s | 0.001280s | 0.001259s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001206s | 0.001233s | 0.001197s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001224s | 0.001248s | 0.001220s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001267s | 0.001225s | 0.001240s | byte equality observed |
| mp_set_union.test | 10 | 0.001234s | 0.001258s | 0.001222s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001189s | 0.001237s | 0.001218s | byte equality observed |
| mp_similar.test | 10 | 0.001202s | 0.001201s | 0.001242s | byte equality observed |
| mp_size.test | 10 | 0.001233s | 0.001229s | 0.001180s | byte equality observed |
| mp_size_2.test | 10 | 0.000590s | 0.000572s | 0.001207s | byte equality observed |
| mp_slice.test | 10 | 0.001279s | 0.001246s | 0.001169s | byte equality observed |
| mp_slice_2.test | 10 | 0.000572s | 0.000583s | 0.001213s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001234s | 0.001206s | 0.001236s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001203s | 0.001228s | 0.001243s | byte equality observed |
| mp_sort.test | 10 | 0.001228s | 0.001282s | 0.001246s | byte equality observed |
| mp_sort_q.test | 10 | 0.001219s | 0.001238s | 0.001202s | byte equality observed |
| mp_split.test | 10 | 0.001228s | 0.001248s | 0.001186s | byte equality observed |
| mp_starts_with.test | 10 | 0.001235s | 0.001210s | 0.001177s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001234s | 0.001227s | 0.001231s | byte equality observed |
| mp_take.test | 10 | 0.001260s | 0.001261s | 0.001207s | byte equality observed |
| mp_take_2.test | 10 | 0.000572s | 0.000563s | 0.001235s | byte equality observed |
| mp_third.test | 10 | 0.001234s | 0.001240s | 0.001174s | byte equality observed |
| mp_third_2.test | 10 | 0.000591s | 0.000590s | 0.001179s | byte equality observed |
| mp_transform.test | 10 | 0.001269s | 0.001204s | 0.001195s | byte equality observed |
| mp_transform_2.test | 10 | 0.001169s | 0.001242s | 0.001207s | byte equality observed |
| mp_transform_front.test | 10 | 0.001226s | 0.001235s | 0.001187s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000570s | 0.000595s | 0.001213s | byte equality observed |
| mp_transform_if.test | 10 | 0.001185s | 0.001208s | 0.001194s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001199s | 0.001249s | 0.001274s | byte equality observed |
| mp_transform_q.test | 10 | 0.001215s | 0.001245s | 0.001223s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001216s | 0.001208s | 0.001228s | byte equality observed |
| mp_transform_second.test | 10 | 0.001246s | 0.001240s | 0.001237s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000567s | 0.000585s | 0.001195s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001200s | 0.001214s | 0.001195s | byte equality observed |
| mp_transform_third.test | 10 | 0.001192s | 0.001251s | 0.001218s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000567s | 0.000568s | 0.001159s | byte equality observed |
| mp_unique.test | 10 | 0.001186s | 0.001222s | 0.001247s | byte equality observed |
| mp_unique_if.test | 10 | 0.001226s | 0.001225s | 0.001240s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001228s | 0.001238s | 0.001192s | byte equality observed |
| mp_valid.test | 10 | 0.001204s | 0.001269s | 0.001228s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001246s | 0.001254s | 0.001217s | byte equality observed |
| mp_value.test | 10 | 0.000582s | 0.000577s | 0.001169s | byte equality observed |
| mp_with_index.test | 10 | 0.001667s | 0.001578s | 0.001502s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000571s | 0.000569s | 0.001192s | byte equality observed |
| mpl.test | 10 | 0.001218s | 0.001218s | 0.001250s | byte equality observed |
| mpl_list.test | 10 | 0.001209s | 0.001228s | 0.001225s | byte equality observed |
| mpl_tuple.test | 10 | 0.001211s | 0.001229s | 0.001264s | byte equality observed |
| mpl_version.test | 10 | 0.001253s | 0.001190s | 0.001246s | byte equality observed |
| set_version.test | 10 | 0.001182s | 0.001252s | 0.001254s | byte equality observed |
| tuple_apply.test | 10 | 0.001209s | 0.001248s | 0.001231s | byte equality observed |
| tuple_for_each.test | 10 | 0.001224s | 0.001224s | 0.001220s | byte equality observed |
| tuple_transform.test | 10 | 0.001216s | 0.001208s | 0.001225s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001249s | 0.001239s | 0.001221s | byte equality observed |
| tuple_version.test | 10 | 0.001230s | 0.001237s | 0.001194s | byte equality observed |
| utility_version.test | 10 | 0.001199s | 0.001196s | 0.001217s | byte equality observed |
| version.test | 10 | 0.001207s | 0.001234s | 0.001252s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
