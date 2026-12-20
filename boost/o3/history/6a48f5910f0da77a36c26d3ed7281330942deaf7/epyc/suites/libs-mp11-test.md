# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.051023 | 0.100509 | 0.174356 | — | — | — |
| complex_h.test | COMPILE | 0.214939 | 0.428346 | 0.803711 | — | — | — |
| mp_size.test | RUN | 0.249192 | 1.309652 | 0.959083 | 0.001737 | 0.002038 | 0.001688 |
| mp_size_2.test | RUN | 0.019622 | 0.046677 | 0.074358 | 0.000838 | 0.000700 | 0.001546 |
| mp_empty.test | RUN | 0.242733 | 0.840683 | 0.830057 | 0.002003 | 0.001941 | 0.001714 |
| mp_empty_2.test | RUN | 0.020854 | 0.051318 | 0.083164 | 0.000895 | 0.000842 | 0.001994 |
| mp_assign.test | RUN | 0.273024 | 1.705073 | 1.162381 | 0.001816 | 0.002008 | 0.002072 |
| mp_assign_2.test | RUN | 0.022110 | 0.050159 | 0.074504 | 0.000861 | 0.000872 | 0.001822 |
| mp_clear.test | RUN | 0.233132 | 0.761624 | 0.914817 | 0.001926 | 0.001872 | 0.001889 |
| mp_clear_2.test | RUN | 0.019960 | 0.048041 | 0.071142 | 0.000738 | 0.000707 | 0.002096 |
| mp_front.test | RUN | 0.254129 | 1.205871 | 0.906747 | 0.001824 | 0.002050 | 0.001730 |
| mp_front_2.test | RUN | 0.019038 | 0.046759 | 0.081860 | 0.000931 | 0.000930 | 0.002020 |
| mp_pop_front.test | RUN | 0.244157 | 1.235892 | 0.931304 | 0.001936 | 0.001826 | 0.001764 |
| mp_pop_front_2.test | RUN | 0.021492 | 0.050500 | 0.076782 | 0.000857 | 0.000747 | 0.001773 |
| mp_second.test | RUN | 0.245758 | 0.788279 | 0.973846 | 0.001696 | 0.001755 | 0.001762 |
| mp_second_2.test | RUN | 0.023067 | 0.051220 | 0.082075 | 0.000755 | 0.000816 | 0.001915 |
| mp_third.test | RUN | 0.239194 | 0.738389 | 0.930552 | 0.001959 | 0.002059 | 0.001938 |
| mp_third_2.test | RUN | 0.022278 | 0.048283 | 0.072358 | 0.000611 | 0.000778 | 0.001624 |
| mp_push_front.test | RUN | 0.302901 | 2.599432 | 1.454435 | 0.001794 | 0.001960 | 0.002052 |
| mp_push_front_2.test | RUN | 0.022737 | 0.048820 | 0.082780 | 0.000879 | 0.000717 | 0.001634 |
| mp_push_back.test | RUN | 0.313549 | 2.587082 | 1.561463 | 0.001969 | 0.001841 | 0.001620 |
| mp_push_back_2.test | RUN | 0.021848 | 0.051520 | 0.083149 | 0.000773 | 0.001001 | 0.001972 |
| mp_rename.test | RUN | 0.282203 | 2.372390 | 1.401453 | 0.001966 | 0.002184 | 0.001932 |
| mp_rename_2.test | RUN | 0.022667 | 0.051094 | 0.079407 | 0.000731 | 0.000939 | 0.001926 |
| mp_append.test | RUN | 0.310143 | 2.692451 | 1.446442 | 0.001754 | 0.002218 | 0.001971 |
| mp_append_2.test | RUN | 0.680065 | 5.959583 | 1.848657 | 0.001947 | 0.002024 | 0.001864 |
| mp_append_3.test | RUN | 0.017942 | 0.049427 | 0.076620 | 0.000856 | 0.000834 | 0.001923 |
| mp_append_sf.test | RUN | 0.234768 | 0.677932 | 0.833871 | 0.001842 | 0.002002 | 0.001924 |
| mp_replace_front.test | RUN | 0.277717 | 1.944431 | 1.206329 | 0.001821 | 0.001920 | 0.001968 |
| mp_replace_front_2.test | RUN | 0.021199 | 0.051423 | 0.082965 | 0.000682 | 0.000801 | 0.001920 |
| mp_replace_second.test | RUN | 0.272958 | 1.242965 | 1.080263 | 0.001856 | 0.002060 | 0.001747 |
| mp_replace_second_2.test | RUN | 0.021571 | 0.050520 | 0.079922 | 0.000747 | 0.000900 | 0.002008 |
| mp_replace_third.test | RUN | 0.265613 | 1.033592 | 1.017895 | 0.002096 | 0.002110 | 0.002219 |
| mp_replace_third_2.test | RUN | 0.021428 | 0.047205 | 0.082025 | 0.000856 | 0.000970 | 0.001976 |
| mp_apply_q.test | RUN | 0.298409 | 2.366502 | 1.369218 | 0.002120 | 0.001825 | 0.001955 |
| mp_apply_q_sf.test | RUN | 0.226760 | 0.723540 | 0.800112 | 0.001991 | 0.001950 | 0.002008 |
| mp_is_list.test | RUN | 0.234323 | 0.826449 | 0.873299 | 0.001790 | 0.001953 | 0.002070 |
| mp_list_c.test | RUN | 0.251720 | 0.989157 | 0.939782 | 0.001735 | 0.002062 | 0.002040 |
| mp_transform_front.test | RUN | 0.274985 | 1.895163 | 1.182214 | 0.001997 | 0.001877 | 0.002049 |
| mp_transform_front_2.test | RUN | 0.023546 | 0.048064 | 0.080367 | 0.000773 | 0.000771 | 0.001678 |
| mp_transform_second.test | RUN | 0.254182 | 1.673811 | 1.077589 | 0.001692 | 0.001716 | 0.001506 |
| mp_transform_second_2.test | RUN | 0.021822 | 0.050306 | 0.072293 | 0.000787 | 0.000876 | 0.001415 |
| mp_transform_third.test | RUN | 0.248165 | 1.292170 | 0.905750 | 0.001816 | 0.002008 | 0.002025 |
| mp_transform_third_2.test | RUN | 0.021446 | 0.047895 | 0.081455 | 0.000867 | 0.000795 | 0.001760 |
| mp_list_v.test | RUN | 0.021682 | 0.046212 | 0.083410 | 0.000831 | 0.000769 | 0.001925 |
| mp_rename_v.test | RUN | 0.022107 | 0.046351 | 0.080536 | 0.000673 | 0.000919 | 0.001492 |
| mp_is_value_list.test | RUN | 0.233415 | 0.527153 | 0.831017 | 0.001924 | 0.001919 | 0.002130 |
| mp_transform.test | RUN | 0.535828 | 4.000909 | 2.403726 | 0.001966 | 0.002084 | 0.001785 |
| mp_transform_2.test | RUN | 0.225328 | 0.481782 | 0.807570 | 0.001924 | 0.002032 | 0.001894 |
| mp_transform_q.test | RUN | 0.529386 | 3.786337 | 2.300206 | 0.001906 | 0.002057 | 0.001837 |
| mp_transform_q_2.test | RUN | 0.565473 | 1.241247 | 2.936679 | 0.001902 | 0.002043 | 0.001802 |
| mp_transform_sf.test | RUN | 0.237008 | 0.729022 | 0.917200 | 0.001980 | 0.002128 | 0.001910 |
| mp_transform_if.test | RUN | 0.288672 | 1.966100 | 1.317836 | 0.001788 | 0.001902 | 0.002048 |
| mp_transform_if_q.test | RUN | 0.311710 | 1.983178 | 1.315423 | 0.001712 | 0.001958 | 0.001445 |
| mp_filter.test | RUN | 0.273938 | 1.170943 | 1.021776 | 0.001835 | 0.001917 | 0.001640 |
| mp_fill.test | RUN | 0.243898 | 0.881815 | 0.976280 | 0.002022 | 0.001787 | 0.001902 |
| mp_fill_2.test | RUN | 0.038152 | 0.081116 | 0.115781 | 0.000778 | 0.000928 | 0.001984 |
| mp_count.test | RUN | 0.478591 | 2.088084 | 1.470200 | 0.001568 | 0.001919 | 0.002038 |
| mp_count_if.test | RUN | 0.480341 | 2.115216 | 1.696640 | 0.001886 | 0.002081 | 0.001622 |
| mp_count_if_q.test | RUN | 0.260856 | 1.355624 | 0.969788 | 0.001860 | 0.002114 | 0.001980 |
| mp_contains.test | RUN | 0.249315 | 0.844306 | 0.865867 | 0.001673 | 0.001780 | 0.001825 |
| mp_starts_with.test | RUN | 0.251277 | 0.846163 | 0.916708 | 0.001760 | 0.002098 | 0.001865 |
| mp_starts_with_sf.test | RUN | 0.246364 | 0.714639 | 0.898317 | 0.002005 | 0.002058 | 0.002093 |
| mp_repeat.test | RUN | 0.331439 | 3.400329 | 1.652563 | 0.002012 | 0.001947 | 0.001940 |
| mp_repeat_2.test | RUN | 0.040758 | 0.081898 | 0.147557 | 0.000830 | 0.000960 | 0.002073 |
| mp_repeat_3.test | RUN | 0.311864 | 0.464418 | 0.837739 | 0.001720 | 0.002037 | 0.002114 |
| mp_product.test | RUN | 0.284481 | 2.095555 | 1.258193 | 0.001886 | 0.002018 | 0.001886 |
| mp_drop.test | RUN | 0.301868 | 2.536127 | 1.329514 | 0.001835 | 0.001766 | 0.001938 |
| mp_drop_2.test | RUN | 0.039556 | 0.081652 | 0.144675 | 0.000822 | 0.000921 | 0.001867 |
| mp_iota.test | RUN | 0.290138 | 2.187931 | 1.265706 | 0.001954 | 0.002000 | 0.002025 |
| mp_iota_2.test | RUN | 0.316910 | 2.630754 | 1.348890 | 0.001834 | 0.002165 | 0.001870 |
| mp_at.test | RUN | 0.266842 | 1.156465 | 1.056225 | 0.001796 | 0.001936 | 0.001883 |
| mp_at_2.test | RUN | 0.038532 | 0.073786 | 0.142170 | 0.000940 | 0.000834 | 0.002018 |
| mp_at_sf.test | RUN | 0.249089 | 0.736038 | 0.927690 | 0.001927 | 0.001903 | 0.002102 |
| mp_take.test | RUN | 0.381887 | 3.356511 | 1.678884 | 0.001981 | 0.001940 | 0.001949 |
| mp_take_2.test | RUN | 0.038656 | 0.078716 | 0.120488 | 0.000929 | 0.000880 | 0.002036 |
| mp_slice.test | RUN | 0.476558 | 3.373466 | 2.085501 | 0.001955 | 0.002001 | 0.001986 |
| mp_slice_2.test | RUN | 0.038555 | 0.079363 | 0.144898 | 0.000809 | 0.000878 | 0.001990 |
| mp_replace.test | RUN | 0.302873 | 1.758251 | 1.360446 | 0.001953 | 0.001920 | 0.001718 |
| mp_replace_if.test | RUN | 0.281645 | 1.556581 | 1.226682 | 0.001958 | 0.002076 | 0.001651 |
| mp_replace_if_q.test | RUN | 0.286928 | 1.556103 | 1.274774 | 0.001986 | 0.002259 | 0.002062 |
| mp_copy_if.test | RUN | 0.300510 | 2.196111 | 1.186586 | 0.001930 | 0.002012 | 0.001789 |
| mp_copy_if_q.test | RUN | 0.304933 | 2.205396 | 1.238681 | 0.001894 | 0.002090 | 0.001678 |
| mp_remove.test | RUN | 0.279797 | 1.444350 | 1.295198 | 0.001770 | 0.002058 | 0.002050 |
| mp_remove_if.test | RUN | 0.308212 | 2.290763 | 1.243808 | 0.002038 | 0.001954 | 0.002039 |
| mp_remove_if_q.test | RUN | 0.310905 | 2.280086 | 1.310641 | 0.001937 | 0.002013 | 0.002005 |
| mp_partition.test | RUN | 0.306038 | 2.124441 | 1.387602 | 0.001706 | 0.001892 | 0.002055 |
| mp_partition_q.test | RUN | 0.301515 | 2.129879 | 1.373580 | 0.001823 | 0.002022 | 0.002003 |
| mp_sort.test | RUN | 0.286787 | 1.555974 | 1.223098 | 0.001917 | 0.002010 | 0.002024 |
| mp_sort_q.test | RUN | 0.285586 | 1.546742 | 1.221156 | 0.001888 | 0.001956 | 0.001661 |
| mp_find.test | RUN | 0.279288 | 1.661807 | 1.105691 | 0.002045 | 0.001785 | 0.001656 |
| mp_find_if.test | RUN | 0.267260 | 1.530789 | 1.012988 | 0.002070 | 0.001836 | 0.001906 |
| mp_find_if_q.test | RUN | 0.297057 | 1.748476 | 1.263540 | 0.002030 | 0.002044 | 0.002136 |
| mp_reverse.test | RUN | 0.533035 | 4.422961 | 2.335914 | 0.001744 | 0.002174 | 0.002090 |
| mp_fold.test | RUN | 0.969798 | 3.489468 | 5.634143 | 0.001766 | 0.002017 | 0.001580 |
| mp_fold_q.test | RUN | 0.288994 | 1.571121 | 1.158469 | 0.001954 | 0.002198 | 0.001958 |
| mp_fold_q_sf.test | RUN | 0.241469 | 0.732677 | 0.920338 | 0.001742 | 0.001956 | 0.002050 |
| mp_reverse_fold.test | RUN | 0.483344 | 3.342657 | 1.668485 | 0.002050 | 0.001977 | 0.001912 |
| mp_reverse_fold_q.test | RUN | 0.278559 | 1.860657 | 1.210136 | 0.001817 | 0.001917 | 0.001692 |
| mp_unique.test | RUN | 0.291200 | 1.671262 | 1.193730 | 0.001761 | 0.001955 | 0.002134 |
| mp_unique_if.test | RUN | 0.499918 | 3.463695 | 1.822696 | 0.001646 | 0.001887 | 0.001936 |
| mp_unique_if_q.test | RUN | 0.439408 | 3.491157 | 1.511253 | 0.001804 | 0.002152 | 0.001412 |
| mp_all_of.test | RUN | 0.697684 | 1.874032 | 1.987281 | 0.001831 | 0.001936 | 0.002014 |
| mp_all_of_q.test | RUN | 0.254074 | 0.827069 | 0.960977 | 0.001704 | 0.001911 | 0.002082 |
| mp_any_of.test | RUN | 0.674217 | 1.879756 | 2.063617 | 0.002058 | 0.001964 | 0.001989 |
| mp_any_of_q.test | RUN | 0.247303 | 0.840176 | 0.926822 | 0.001933 | 0.002274 | 0.002054 |
| mp_none_of.test | RUN | 0.711189 | 1.899572 | 2.045498 | 0.001827 | 0.001992 | 0.001804 |
| mp_none_of_q.test | RUN | 0.238064 | 0.856343 | 0.840721 | 0.001792 | 0.001904 | 0.001835 |
| mp_replace_at.test | RUN | 0.284596 | 1.683515 | 1.267562 | 0.001744 | 0.001842 | 0.001623 |
| mp_replace_at_c.test | RUN | 0.306889 | 1.622896 | 1.361753 | 0.001882 | 0.001893 | 0.001858 |
| mp_for_each.test | RUN | 0.302410 | 1.244805 | 1.511396 | 0.002078 | 0.001984 | 0.002024 |
| mp_insert.test | RUN | 0.453468 | 3.389591 | 1.854446 | 0.001830 | 0.002027 | 0.001941 |
| mp_insert_2.test | RUN | 0.038380 | 0.073707 | 0.141242 | 0.000932 | 0.000786 | 0.002138 |
| mp_erase.test | RUN | 0.484342 | 3.590186 | 2.190139 | 0.001958 | 0.001997 | 0.002058 |
| mp_erase_2.test | RUN | 0.038614 | 0.079631 | 0.144433 | 0.000833 | 0.000905 | 0.001739 |
| mp_with_index.test | RUN | 0.716542 | 7.372964 | 4.896691 | 0.002454 | 0.002530 | 0.002346 |
| mp_with_index_cx.test | RUN | 0.003441 | 0.023436 | 0.030797 | 0.000741 | 0.000975 | 0.002022 |
| mp_from_sequence.test | RUN | 0.294876 | 1.957032 | 1.371582 | 0.002049 | 0.001926 | 0.002032 |
| mp_from_sequence_2.test | RUN | 0.295743 | 2.281605 | 1.347454 | 0.002030 | 0.001904 | 0.001959 |
| mp_from_sequence_3.test | RUN | 0.248429 | 0.997399 | 1.012370 | 0.002138 | 0.002142 | 0.001650 |
| mp_min_element.test | RUN | 0.251226 | 0.908264 | 0.985701 | 0.001690 | 0.002115 | 0.001816 |
| mp_min_element_2.test | RUN | 0.038873 | 0.079464 | 0.145779 | 0.000828 | 0.000864 | 0.001826 |
| mp_min_element_q.test | RUN | 0.252849 | 0.919213 | 0.913906 | 0.001792 | 0.001757 | 0.001992 |
| mp_min_element_q_2.test | RUN | 0.039732 | 0.081819 | 0.143368 | 0.000742 | 0.000798 | 0.001790 |
| mp_max_element.test | RUN | 0.255470 | 0.897507 | 0.932132 | 0.002004 | 0.002078 | 0.001723 |
| mp_max_element_2.test | RUN | 0.036137 | 0.072207 | 0.146450 | 0.000814 | 0.000815 | 0.001591 |
| mp_max_element_q.test | RUN | 0.256978 | 0.929045 | 0.906038 | 0.001978 | 0.002102 | 0.001998 |
| mp_max_element_q_2.test | RUN | 0.037438 | 0.077947 | 0.148622 | 0.000761 | 0.000896 | 0.001954 |
| mp_nth_element.test | RUN | 0.284648 | 1.288457 | 1.103000 | 0.002008 | 0.001864 | 0.002044 |
| mp_nth_element_q.test | RUN | 0.285929 | 1.284226 | 1.172399 | 0.001728 | 0.001727 | 0.002054 |
| mp_back.test | RUN | 0.267345 | 1.045659 | 1.075688 | 0.001998 | 0.002036 | 0.001898 |
| mp_back_2.test | RUN | 0.040245 | 0.077364 | 0.144916 | 0.000727 | 0.000812 | 0.002034 |
| mp_pop_back.test | RUN | 0.745068 | 6.762789 | 2.134068 | 0.002012 | 0.001792 | 0.001872 |
| mp_pop_back_2.test | RUN | 0.038616 | 0.079506 | 0.147621 | 0.000881 | 0.000795 | 0.001954 |
| mp_flatten.test | RUN | 0.314775 | 2.435764 | 1.522324 | 0.001808 | 0.002032 | 0.001897 |
| mp_rotate_left.test | RUN | 0.317313 | 2.631400 | 1.509147 | 0.001688 | 0.001987 | 0.001998 |
| mp_rotate_right.test | RUN | 0.320428 | 2.635368 | 1.501198 | 0.001896 | 0.002082 | 0.001864 |
| mp_power_set.test | RUN | 0.316861 | 2.550583 | 1.496101 | 0.001922 | 0.001914 | 0.002030 |
| mp_partial_sum.test | RUN | 0.422427 | 3.367008 | 1.679722 | 0.001732 | 0.001915 | 0.002062 |
| mp_iterate.test | RUN | 0.283394 | 1.032155 | 1.223933 | 0.001857 | 0.002068 | 0.001841 |
| mp_pairwise_fold.test | RUN | 0.325317 | 2.334967 | 1.498194 | 0.002303 | 0.002186 | 0.001924 |
| mp_pairwise_fold_q.test | RUN | 0.241118 | 0.710030 | 0.900699 | 0.002032 | 0.001984 | 0.002002 |
| mp_sliding_fold.test | RUN | 0.601522 | 4.403476 | 2.718025 | 0.001843 | 0.001931 | 0.002091 |
| mp_sliding_fold_q.test | RUN | 0.606184 | 4.407874 | 2.739359 | 0.001823 | 0.001823 | 0.001632 |
| mp_intersperse.test | RUN | 0.289092 | 1.698908 | 1.343623 | 0.001944 | 0.001975 | 0.001974 |
| mp_split.test | RUN | 0.419712 | 3.211193 | 1.815392 | 0.002047 | 0.001941 | 0.001806 |
| mp_join.test | RUN | 0.322643 | 2.703760 | 1.636784 | 0.001984 | 0.002207 | 0.002092 |
| integral.test | RUN | 0.258404 | 1.218576 | 1.020720 | 0.002000 | 0.002128 | 0.002090 |
| mp_value.test | RUN | 0.015865 | 0.040999 | 0.060998 | 0.000792 | 0.000818 | 0.001862 |
| mp_identity.test | RUN | 0.248605 | 1.128363 | 0.984551 | 0.001984 | 0.001683 | 0.002004 |
| mp_inherit.test | RUN | 0.239035 | 0.791415 | 0.921389 | 0.001838 | 0.002122 | 0.002043 |
| mp_if.test | RUN | 0.236993 | 0.918964 | 0.903313 | 0.001908 | 0.001979 | 0.002056 |
| mp_if_sf.test | RUN | 0.222790 | 0.684866 | 0.827847 | 0.002060 | 0.002065 | 0.002054 |
| mp_eval_if.test | RUN | 0.238687 | 0.977346 | 0.942645 | 0.001832 | 0.002092 | 0.001798 |
| mp_eval_if_sf.test | RUN | 0.233417 | 0.698952 | 0.871643 | 0.001848 | 0.001835 | 0.002076 |
| mp_valid.test | RUN | 0.238229 | 0.716425 | 0.847890 | 0.001729 | 0.001931 | 0.001966 |
| mp_defer.test | RUN | 0.251361 | 1.163531 | 1.017503 | 0.002002 | 0.002040 | 0.001935 |
| mp_quote.test | RUN | 0.257131 | 1.186666 | 1.063016 | 0.001823 | 0.001976 | 0.002020 |
| mp_invoke_q.test | RUN | 0.268748 | 1.546875 | 1.158255 | 0.001669 | 0.002174 | 0.001833 |
| mp_invoke_q_sf.test | RUN | 0.226953 | 0.716296 | 0.831265 | 0.001900 | 0.001954 | 0.001947 |
| mp_quote_trait.test | RUN | 0.252429 | 1.303273 | 1.019308 | 0.001994 | 0.001646 | 0.002104 |
| mp_cond.test | RUN | 0.234873 | 0.800226 | 0.902159 | 0.001749 | 0.001558 | 0.001856 |
| mp_cond_sf.test | RUN | 0.230197 | 0.699378 | 0.871945 | 0.001756 | 0.002044 | 0.001616 |
| mp_not_fn.test | RUN | 0.231454 | 0.693919 | 0.829958 | 0.001936 | 0.002096 | 0.002030 |
| mp_eval_if_not.test | RUN | 0.239327 | 0.967712 | 0.911746 | 0.001957 | 0.001890 | 0.002032 |
| mp_eval_or.test | RUN | 0.238782 | 0.550722 | 0.872712 | 0.002058 | 0.002066 | 0.002000 |
| mp_compose.test | RUN | 0.266924 | 1.581618 | 1.078017 | 0.001826 | 0.001752 | 0.001957 |
| mp_valid_and_true.test | RUN | 0.243335 | 0.829539 | 0.879967 | 0.001982 | 0.001952 | 0.001800 |
| mp_compose_sf.test | COMPILE | 0.053252 | 0.098501 | 0.218723 | — | — | — |
| integer_sequence.test | RUN | 0.281681 | 1.572642 | 1.251093 | 0.001912 | 0.001957 | 0.001762 |
| tuple_for_each.test | RUN | 0.239982 | 0.631335 | 0.960280 | 0.001788 | 0.001901 | 0.001976 |
| tuple_for_each_cx.test | COMPILE | 0.042433 | 0.084679 | 0.141074 | — | — | — |
| tuple_apply.test | RUN | 0.235503 | 0.609113 | 0.925133 | 0.001811 | 0.001887 | 0.002087 |
| tuple_apply_cx.test | COMPILE | 0.064521 | 0.123394 | 0.231924 | — | — | — |
| construct_from_tuple.test | RUN | 0.235425 | 0.658244 | 0.899029 | 0.001905 | 0.002163 | 0.002072 |
| construct_from_tuple_cx.test | COMPILE | 0.065823 | 0.126311 | 0.212777 | — | — | — |
| tuple_transform.test | RUN | 0.369353 | 1.309486 | 1.795920 | 0.001764 | 0.001916 | 0.001851 |
| tuple_transform_2.test | RUN | 0.330386 | 0.970574 | 1.691992 | 0.002089 | 0.001628 | 0.001932 |
| tuple_transform_cx.test | COMPILE | 0.058802 | 0.119557 | 0.231359 | — | — | — |
| mp_set_contains.test | RUN | 0.242160 | 0.846404 | 0.945806 | 0.001976 | 0.001989 | 0.002112 |
| mp_set_push_back.test | RUN | 0.318040 | 2.554660 | 1.499950 | 0.002032 | 0.001858 | 0.002045 |
| mp_set_push_front.test | RUN | 0.407792 | 3.045920 | 1.663379 | 0.001698 | 0.002006 | 0.001989 |
| mp_is_set.test | RUN | 0.243324 | 0.844915 | 0.941859 | 0.001785 | 0.002010 | 0.001976 |
| mp_set_union.test | RUN | 0.306296 | 2.138919 | 1.405460 | 0.001940 | 0.002028 | 0.002097 |
| mp_set_union_sf.test | RUN | 0.230737 | 0.696063 | 0.863792 | 0.001773 | 0.002062 | 0.001660 |
| mp_set_difference.test | RUN | 0.279717 | 1.692816 | 1.233758 | 0.001652 | 0.001736 | 0.001822 |
| mp_set_difference_sf.test | RUN | 0.232467 | 0.682180 | 0.851289 | 0.001924 | 0.001969 | 0.002018 |
| mp_set_intersection.test | RUN | 0.274252 | 1.670278 | 1.226698 | 0.001716 | 0.002110 | 0.001974 |
| mp_set_intersection_sf.test | RUN | 0.235898 | 0.688383 | 0.862255 | 0.001852 | 0.001874 | 0.001945 |
| mp_all.test | RUN | 0.241233 | 0.831383 | 0.908024 | 0.001818 | 0.002096 | 0.002019 |
| mp_all_2.test | RUN | 0.677726 | 1.753278 | 2.048394 | 0.001822 | 0.002007 | 0.001774 |
| mp_and.test | RUN | 0.242246 | 0.842683 | 0.913008 | 0.001905 | 0.001904 | 0.001972 |
| mp_any.test | RUN | 0.248568 | 0.776135 | 0.904913 | 0.001721 | 0.002148 | 0.001969 |
| mp_any_2.test | RUN | 0.668278 | 1.739235 | 1.924168 | 0.001758 | 0.002037 | 0.002058 |
| mp_or.test | RUN | 0.245481 | 0.792640 | 0.857419 | 0.001855 | 0.002099 | 0.001891 |
| mp_same.test | RUN | 0.471221 | 1.336328 | 1.293251 | 0.001862 | 0.001984 | 0.001786 |
| mp_plus.test | RUN | 0.234683 | 0.972601 | 1.054565 | 0.001661 | 0.001972 | 0.001618 |
| mp_less.test | RUN | 0.232802 | 0.827640 | 0.940125 | 0.001987 | 0.002050 | 0.001686 |
| mp_min.test | RUN | 0.230671 | 0.764797 | 0.900608 | 0.002046 | 0.001894 | 0.001974 |
| mp_max.test | RUN | 0.239464 | 0.848402 | 0.923625 | 0.001931 | 0.002098 | 0.001973 |
| mp_similar.test | RUN | 0.236271 | 0.831442 | 0.942915 | 0.001740 | 0.001980 | 0.001969 |
| mp_map_find.test | RUN | 0.272538 | 1.486456 | 1.187722 | 0.002024 | 0.001911 | 0.002140 |
| mp_map_find_2.test | RUN | 0.255453 | 0.632586 | 1.028811 | 0.001784 | 0.001945 | 0.002028 |
| mp_map_find_3.test | RUN | 0.256683 | 0.605239 | 1.023315 | 0.001496 | 0.001871 | 0.002076 |
| mp_map_find_4.test | RUN | 0.244823 | 0.580533 | 0.938526 | 0.001709 | 0.001919 | 0.001879 |
| mp_map_contains.test | RUN | 0.246346 | 0.845143 | 0.938227 | 0.002001 | 0.002094 | 0.001989 |
| mp_map_insert.test | RUN | 0.329197 | 2.792799 | 1.604111 | 0.001754 | 0.002199 | 0.001938 |
| mp_map_replace.test | RUN | 0.436056 | 3.184479 | 1.833263 | 0.001918 | 0.002003 | 0.002038 |
| mp_map_erase.test | RUN | 0.316800 | 2.372504 | 1.523184 | 0.001634 | 0.002154 | 0.001658 |
| mp_map_update.test | RUN | 0.283052 | 1.551023 | 1.239688 | 0.001810 | 0.001956 | 0.001558 |
| mp_map_update_q.test | RUN | 0.287805 | 1.576294 | 1.225219 | 0.001879 | 0.001898 | 0.001666 |
| mp_map_keys.test | RUN | 0.277050 | 1.399328 | 1.199971 | 0.001826 | 0.001920 | 0.001977 |
| mp_is_map.test | RUN | 0.254302 | 0.885597 | 0.998206 | 0.001816 | 0.001919 | 0.001641 |
| mp_bind.test | RUN | 0.309858 | 2.459441 | 1.426537 | 0.002082 | 0.002082 | 0.002036 |
| mp_bind_q.test | RUN | 0.280273 | 1.540534 | 1.165680 | 0.001958 | 0.001824 | 0.001910 |
| mp_bind_front.test | RUN | 0.278319 | 1.703928 | 1.164748 | 0.002003 | 0.001698 | 0.001754 |
| mp_bind_back.test | RUN | 0.276341 | 1.714873 | 1.106024 | 0.001888 | 0.002089 | 0.001929 |
| mp_lambda.test | RUN | 0.622563 | 4.975298 | 2.870671 | 0.001873 | 0.001557 | 0.001692 |
| mpl.test | RUN | 0.536396 | 1.325161 | 2.304264 | 0.002034 | 0.001835 | 0.002056 |
| mpl_list.test | RUN | 0.311430 | 1.043419 | 1.125579 | 0.001724 | 0.002029 | 0.001786 |
| mpl_tuple.test | RUN | 0.314401 | 1.032235 | 1.129612 | 0.001895 | 0.001788 | 0.001869 |
| version.test | RUN | 0.154151 | 0.384544 | 0.591511 | 0.001902 | 0.001826 | 0.001870 |
| mp11_version.test | RUN | 0.198347 | 0.436836 | 0.696162 | 0.001712 | 0.002033 | 0.001936 |
| list_version.test | RUN | 0.167240 | 0.398346 | 0.582977 | 0.001701 | 0.001929 | 0.001844 |
| algorithm_version.test | RUN | 0.175351 | 0.424451 | 0.646848 | 0.001770 | 0.001922 | 0.001624 |
| integral_version.test | RUN | 0.161250 | 0.377930 | 0.584204 | 0.001907 | 0.001776 | 0.001695 |
| utility_version.test | RUN | 0.161600 | 0.391115 | 0.573218 | 0.001803 | 0.001879 | 0.001957 |
| function_version.test | RUN | 0.161995 | 0.396410 | 0.596150 | 0.001675 | 0.001992 | 0.001828 |
| map_version.test | RUN | 0.176248 | 0.416472 | 0.661522 | 0.001972 | 0.001910 | 0.001581 |
| set_version.test | RUN | 0.166914 | 0.401814 | 0.620275 | 0.001832 | 0.002127 | 0.001899 |
| bind_version.test | RUN | 0.188367 | 0.412984 | 0.623758 | 0.001893 | 0.001884 | 0.002072 |
| integer_sequence_version.test | RUN | 0.159464 | 0.390325 | 0.561988 | 0.001884 | 0.001746 | 0.001667 |
| tuple_version.test | RUN | 0.179786 | 0.421814 | 0.398285 | 0.001529 | 0.002083 | 0.002128 |
| mpl_version.test | RUN | 0.117801 | 0.304138 | 0.583173 | 0.001376 | 0.001579 | 0.001420 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.001×, 1.000× | 1.007× |
| clang | 1.085× | 1.084×, 1.086× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001121s | 0.001118s | 0.001136s | byte equality observed |
| bind_version.test | 10 | 0.001131s | 0.001110s | 0.001126s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001141s | 0.001147s | 0.001122s | byte equality observed |
| function_version.test | 10 | 0.001123s | 0.001132s | 0.001182s | byte equality observed |
| integer_sequence.test | 10 | 0.001127s | 0.001142s | 0.001162s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001119s | 0.001137s | 0.001154s | byte equality observed |
| integral.test | 10 | 0.001118s | 0.001141s | 0.001224s | byte equality observed |
| integral_version.test | 10 | 0.001144s | 0.001122s | 0.001195s | byte equality observed |
| list_version.test | 10 | 0.001121s | 0.001112s | 0.001271s | byte equality observed |
| map_version.test | 6 | 0.001103s | 0.001117s | 0.001240s | byte equality observed |
| mp11_version.test | 10 | 0.001126s | 0.001137s | 0.001269s | byte equality observed |
| mp_all.test | 10 | 0.001128s | 0.001126s | 0.001218s | byte equality observed |
| mp_all_2.test | 10 | 0.001129s | 0.001140s | 0.001222s | byte equality observed |
| mp_all_of.test | 10 | 0.001122s | 0.001143s | 0.001280s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001123s | 0.001136s | 0.001178s | byte equality observed |
| mp_and.test | 10 | 0.001117s | 0.001130s | 0.001206s | byte equality observed |
| mp_any.test | 10 | 0.001121s | 0.001136s | 0.001294s | byte equality observed |
| mp_any_2.test | 10 | 0.001132s | 0.001122s | 0.001252s | byte equality observed |
| mp_any_of.test | 10 | 0.001171s | 0.001134s | 0.001186s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001201s | 0.001114s | 0.001168s | byte equality observed |
| mp_append.test | 10 | 0.001209s | 0.001129s | 0.001203s | byte equality observed |
| mp_append_2.test | 10 | 0.001260s | 0.001124s | 0.001256s | byte equality observed |
| mp_append_3.test | 10 | 0.000590s | 0.000543s | 0.001157s | byte equality observed |
| mp_append_sf.test | 10 | 0.001206s | 0.001129s | 0.001172s | byte equality observed |
| mp_apply_q.test | 10 | 0.001210s | 0.001218s | 0.001184s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001280s | 0.001213s | 0.001204s | byte equality observed |
| mp_assign.test | 10 | 0.001244s | 0.001251s | 0.001189s | byte equality observed |
| mp_assign_2.test | 10 | 0.000583s | 0.000573s | 0.001223s | byte equality observed |
| mp_at.test | 10 | 0.001253s | 0.001216s | 0.001178s | byte equality observed |
| mp_at_2.test | 10 | 0.000560s | 0.000575s | 0.001215s | byte equality observed |
| mp_at_sf.test | 10 | 0.001226s | 0.001199s | 0.001203s | byte equality observed |
| mp_back.test | 10 | 0.001217s | 0.001249s | 0.001246s | byte equality observed |
| mp_back_2.test | 10 | 0.000575s | 0.000567s | 0.001193s | byte equality observed |
| mp_bind.test | 10 | 0.001209s | 0.001245s | 0.001179s | byte equality observed |
| mp_bind_back.test | 10 | 0.001227s | 0.001202s | 0.001263s | byte equality observed |
| mp_bind_front.test | 10 | 0.001248s | 0.001268s | 0.001225s | byte equality observed |
| mp_bind_q.test | 10 | 0.001205s | 0.001231s | 0.001191s | byte equality observed |
| mp_clear.test | 10 | 0.001218s | 0.001238s | 0.001182s | byte equality observed |
| mp_clear_2.test | 10 | 0.000582s | 0.000580s | 0.001217s | byte equality observed |
| mp_compose.test | 10 | 0.001195s | 0.001230s | 0.001200s | byte equality observed |
| mp_cond.test | 10 | 0.001207s | 0.001179s | 0.001231s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001251s | 0.001198s | 0.001232s | byte equality observed |
| mp_contains.test | 10 | 0.001209s | 0.001220s | 0.001193s | byte equality observed |
| mp_copy_if.test | 10 | 0.001201s | 0.001233s | 0.001214s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001204s | 0.001221s | 0.001262s | byte equality observed |
| mp_count.test | 10 | 0.001209s | 0.001228s | 0.001208s | byte equality observed |
| mp_count_if.test | 10 | 0.001245s | 0.001245s | 0.001253s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001229s | 0.001202s | 0.001253s | byte equality observed |
| mp_defer.test | 10 | 0.001217s | 0.001234s | 0.001187s | byte equality observed |
| mp_drop.test | 10 | 0.001216s | 0.001256s | 0.001184s | byte equality observed |
| mp_drop_2.test | 10 | 0.000573s | 0.000572s | 0.001204s | byte equality observed |
| mp_empty.test | 10 | 0.001222s | 0.001247s | 0.001192s | byte equality observed |
| mp_empty_2.test | 10 | 0.000587s | 0.000564s | 0.001221s | byte equality observed |
| mp_erase.test | 10 | 0.001281s | 0.001216s | 0.001189s | byte equality observed |
| mp_erase_2.test | 10 | 0.000576s | 0.000595s | 0.001201s | byte equality observed |
| mp_eval_if.test | 10 | 0.001218s | 0.001219s | 0.001204s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001238s | 0.001245s | 0.001270s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001253s | 0.001257s | 0.001212s | byte equality observed |
| mp_eval_or.test | 10 | 0.001250s | 0.001255s | 0.001233s | byte equality observed |
| mp_fill.test | 10 | 0.001261s | 0.001257s | 0.001212s | byte equality observed |
| mp_fill_2.test | 10 | 0.000590s | 0.000590s | 0.001225s | byte equality observed |
| mp_filter.test | 10 | 0.001226s | 0.001257s | 0.001199s | byte equality observed |
| mp_find.test | 10 | 0.001252s | 0.001252s | 0.001246s | byte equality observed |
| mp_find_if.test | 10 | 0.001214s | 0.001225s | 0.001224s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001214s | 0.001260s | 0.001227s | byte equality observed |
| mp_flatten.test | 10 | 0.001214s | 0.001195s | 0.001240s | byte equality observed |
| mp_fold.test | 10 | 0.001291s | 0.001288s | 0.001293s | byte equality observed |
| mp_fold_q.test | 10 | 0.001214s | 0.001235s | 0.001250s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001219s | 0.001198s | 0.001218s | byte equality observed |
| mp_for_each.test | 10 | 0.001207s | 0.001192s | 0.001219s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001206s | 0.001230s | 0.001195s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001241s | 0.001207s | 0.001209s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001205s | 0.001313s | 0.001254s | byte equality observed |
| mp_front.test | 10 | 0.001223s | 0.001237s | 0.001182s | byte equality observed |
| mp_front_2.test | 10 | 0.000587s | 0.000569s | 0.001250s | byte equality observed |
| mp_identity.test | 10 | 0.001197s | 0.001254s | 0.001272s | byte equality observed |
| mp_if.test | 10 | 0.001262s | 0.001241s | 0.001247s | byte equality observed |
| mp_if_sf.test | 10 | 0.001209s | 0.001234s | 0.001242s | byte equality observed |
| mp_inherit.test | 10 | 0.001215s | 0.001265s | 0.001221s | byte equality observed |
| mp_insert.test | 10 | 0.001256s | 0.001239s | 0.001195s | byte equality observed |
| mp_insert_2.test | 10 | 0.000575s | 0.000569s | 0.001188s | byte equality observed |
| mp_intersperse.test | 10 | 0.001203s | 0.001207s | 0.001196s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001217s | 0.001211s | 0.001223s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001213s | 0.001212s | 0.001196s | byte equality observed |
| mp_iota.test | 10 | 0.001217s | 0.001235s | 0.001188s | byte equality observed |
| mp_iota_2.test | 10 | 0.001210s | 0.001211s | 0.001199s | byte equality observed |
| mp_is_list.test | 10 | 0.001219s | 0.001249s | 0.001202s | byte equality observed |
| mp_is_map.test | 10 | 0.001236s | 0.001251s | 0.001225s | byte equality observed |
| mp_is_set.test | 10 | 0.001237s | 0.001256s | 0.001193s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001273s | 0.001258s | 0.001239s | byte equality observed |
| mp_iterate.test | 10 | 0.001230s | 0.001189s | 0.001267s | byte equality observed |
| mp_join.test | 10 | 0.001243s | 0.001177s | 0.001231s | byte equality observed |
| mp_lambda.test | 10 | 0.001253s | 0.001223s | 0.001235s | byte equality observed |
| mp_less.test | 10 | 0.001234s | 0.001219s | 0.001238s | byte equality observed |
| mp_list_c.test | 10 | 0.001234s | 0.001276s | 0.001226s | byte equality observed |
| mp_list_v.test | 10 | 0.000592s | 0.000581s | 0.001155s | byte equality observed |
| mp_map_contains.test | 10 | 0.001211s | 0.001212s | 0.001209s | byte equality observed |
| mp_map_erase.test | 10 | 0.001203s | 0.001195s | 0.001206s | byte equality observed |
| mp_map_find.test | 10 | 0.001222s | 0.001273s | 0.001225s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001266s | 0.001208s | 0.001222s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001225s | 0.001209s | 0.001209s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001221s | 0.001250s | 0.001203s | byte equality observed |
| mp_map_insert.test | 10 | 0.001226s | 0.001241s | 0.001254s | byte equality observed |
| mp_map_keys.test | 10 | 0.001266s | 0.001254s | 0.001244s | byte equality observed |
| mp_map_replace.test | 10 | 0.001223s | 0.001252s | 0.001245s | byte equality observed |
| mp_map_update.test | 10 | 0.001241s | 0.001274s | 0.001208s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001260s | 0.001232s | 0.001271s | byte equality observed |
| mp_max.test | 10 | 0.001266s | 0.001235s | 0.001224s | byte equality observed |
| mp_max_element.test | 10 | 0.001218s | 0.001256s | 0.001222s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000571s | 0.000582s | 0.001187s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001237s | 0.001291s | 0.001186s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000582s | 0.000586s | 0.001233s | byte equality observed |
| mp_min.test | 10 | 0.001208s | 0.001255s | 0.001175s | byte equality observed |
| mp_min_element.test | 10 | 0.001219s | 0.001251s | 0.001247s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000572s | 0.000588s | 0.001170s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001234s | 0.001257s | 0.001201s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000584s | 0.000584s | 0.001187s | byte equality observed |
| mp_none_of.test | 10 | 0.001215s | 0.001253s | 0.001190s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001197s | 0.001230s | 0.001195s | byte equality observed |
| mp_not_fn.test | 10 | 0.001208s | 0.001232s | 0.001207s | byte equality observed |
| mp_nth_element.test | 10 | 0.001233s | 0.001252s | 0.001242s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001234s | 0.001229s | 0.001223s | byte equality observed |
| mp_or.test | 10 | 0.001254s | 0.001229s | 0.001183s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001211s | 0.001255s | 0.001180s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001211s | 0.001262s | 0.001246s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001219s | 0.001240s | 0.001187s | byte equality observed |
| mp_partition.test | 10 | 0.001222s | 0.001239s | 0.001236s | byte equality observed |
| mp_partition_q.test | 10 | 0.001208s | 0.001215s | 0.001223s | byte equality observed |
| mp_plus.test | 10 | 0.001196s | 0.001224s | 0.001223s | byte equality observed |
| mp_pop_back.test | 10 | 0.001254s | 0.001266s | 0.001201s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000576s | 0.000575s | 0.001178s | byte equality observed |
| mp_pop_front.test | 10 | 0.001236s | 0.001244s | 0.001213s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000571s | 0.000575s | 0.001217s | byte equality observed |
| mp_power_set.test | 10 | 0.001205s | 0.001209s | 0.001188s | byte equality observed |
| mp_product.test | 10 | 0.001241s | 0.001225s | 0.001272s | byte equality observed |
| mp_push_back.test | 10 | 0.001242s | 0.001262s | 0.001167s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000575s | 0.000576s | 0.001149s | byte equality observed |
| mp_push_front.test | 10 | 0.001237s | 0.001242s | 0.001202s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000590s | 0.000592s | 0.001183s | byte equality observed |
| mp_quote.test | 10 | 0.001188s | 0.001263s | 0.001203s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001202s | 0.001254s | 0.001210s | byte equality observed |
| mp_remove.test | 10 | 0.001259s | 0.001236s | 0.001233s | byte equality observed |
| mp_remove_if.test | 10 | 0.001257s | 0.001233s | 0.001241s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001214s | 0.001244s | 0.001240s | byte equality observed |
| mp_rename.test | 10 | 0.001220s | 0.001247s | 0.001254s | byte equality observed |
| mp_rename_2.test | 10 | 0.000598s | 0.000576s | 0.001168s | byte equality observed |
| mp_rename_v.test | 10 | 0.000596s | 0.000564s | 0.001212s | byte equality observed |
| mp_repeat.test | 10 | 0.001251s | 0.001240s | 0.001234s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000563s | 0.000579s | 0.001260s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001244s | 0.001215s | 0.001207s | byte equality observed |
| mp_replace.test | 10 | 0.001223s | 0.001259s | 0.001278s | byte equality observed |
| mp_replace_at.test | 10 | 0.001232s | 0.001229s | 0.001237s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001229s | 0.001293s | 0.001231s | byte equality observed |
| mp_replace_front.test | 10 | 0.001227s | 0.001218s | 0.001207s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000571s | 0.000563s | 0.001184s | byte equality observed |
| mp_replace_if.test | 10 | 0.001196s | 0.001172s | 0.001199s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001234s | 0.001201s | 0.001266s | byte equality observed |
| mp_replace_second.test | 10 | 0.001250s | 0.001236s | 0.001190s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000582s | 0.000565s | 0.001219s | byte equality observed |
| mp_replace_third.test | 10 | 0.001243s | 0.001208s | 0.001204s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000586s | 0.000564s | 0.001207s | byte equality observed |
| mp_reverse.test | 10 | 0.001206s | 0.001215s | 0.001229s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001174s | 0.001230s | 0.001252s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001211s | 0.001284s | 0.001264s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001212s | 0.001238s | 0.001254s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001252s | 0.001220s | 0.001267s | byte equality observed |
| mp_same.test | 10 | 0.001241s | 0.001284s | 0.001210s | byte equality observed |
| mp_second.test | 10 | 0.001244s | 0.001235s | 0.001184s | byte equality observed |
| mp_second_2.test | 10 | 0.000578s | 0.000573s | 0.001157s | byte equality observed |
| mp_set_contains.test | 10 | 0.001176s | 0.001246s | 0.001233s | byte equality observed |
| mp_set_difference.test | 10 | 0.001217s | 0.001246s | 0.001237s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001207s | 0.001275s | 0.001199s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001237s | 0.001214s | 0.001246s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001236s | 0.001205s | 0.001171s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001236s | 0.001225s | 0.001229s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001236s | 0.001229s | 0.001214s | byte equality observed |
| mp_set_union.test | 10 | 0.001181s | 0.001227s | 0.001204s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001257s | 0.001266s | 0.001220s | byte equality observed |
| mp_similar.test | 10 | 0.001237s | 0.001250s | 0.001250s | byte equality observed |
| mp_size.test | 10 | 0.001246s | 0.001206s | 0.001179s | byte equality observed |
| mp_size_2.test | 10 | 0.000576s | 0.000591s | 0.001215s | byte equality observed |
| mp_slice.test | 10 | 0.001293s | 0.001238s | 0.001223s | byte equality observed |
| mp_slice_2.test | 10 | 0.000578s | 0.000580s | 0.001142s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001227s | 0.001241s | 0.001219s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001253s | 0.001225s | 0.001217s | byte equality observed |
| mp_sort.test | 10 | 0.001249s | 0.001186s | 0.001256s | byte equality observed |
| mp_sort_q.test | 10 | 0.001232s | 0.001197s | 0.001212s | byte equality observed |
| mp_split.test | 10 | 0.001222s | 0.001263s | 0.001213s | byte equality observed |
| mp_starts_with.test | 10 | 0.001237s | 0.001259s | 0.001257s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001210s | 0.001244s | 0.001200s | byte equality observed |
| mp_take.test | 10 | 0.001237s | 0.001276s | 0.001242s | byte equality observed |
| mp_take_2.test | 10 | 0.000579s | 0.000581s | 0.001180s | byte equality observed |
| mp_third.test | 10 | 0.001228s | 0.001251s | 0.001181s | byte equality observed |
| mp_third_2.test | 10 | 0.000581s | 0.000590s | 0.001195s | byte equality observed |
| mp_transform.test | 10 | 0.001208s | 0.001222s | 0.001182s | byte equality observed |
| mp_transform_2.test | 10 | 0.001177s | 0.001170s | 0.001181s | byte equality observed |
| mp_transform_front.test | 10 | 0.001239s | 0.001239s | 0.001177s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000584s | 0.000571s | 0.001223s | byte equality observed |
| mp_transform_if.test | 10 | 0.001253s | 0.001210s | 0.001184s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001216s | 0.001225s | 0.001281s | byte equality observed |
| mp_transform_q.test | 10 | 0.001230s | 0.001213s | 0.001191s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001236s | 0.001252s | 0.001216s | byte equality observed |
| mp_transform_second.test | 10 | 0.001209s | 0.001265s | 0.001186s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000567s | 0.000592s | 0.001213s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001224s | 0.001214s | 0.001207s | byte equality observed |
| mp_transform_third.test | 10 | 0.001256s | 0.001210s | 0.001182s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000579s | 0.000563s | 0.001213s | byte equality observed |
| mp_unique.test | 10 | 0.001217s | 0.001203s | 0.001225s | byte equality observed |
| mp_unique_if.test | 10 | 0.001232s | 0.001203s | 0.001244s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001223s | 0.001207s | 0.001210s | byte equality observed |
| mp_valid.test | 10 | 0.001241s | 0.001189s | 0.001233s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001248s | 0.001201s | 0.001208s | byte equality observed |
| mp_value.test | 10 | 0.000578s | 0.000567s | 0.001168s | byte equality observed |
| mp_with_index.test | 10 | 0.001637s | 0.001566s | 0.001519s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000573s | 0.000562s | 0.001159s | byte equality observed |
| mpl.test | 10 | 0.001224s | 0.001210s | 0.001234s | byte equality observed |
| mpl_list.test | 10 | 0.001213s | 0.001220s | 0.001223s | byte equality observed |
| mpl_tuple.test | 10 | 0.001200s | 0.001236s | 0.001245s | byte equality observed |
| mpl_version.test | 10 | 0.001207s | 0.001246s | 0.001208s | byte equality observed |
| set_version.test | 10 | 0.001234s | 0.001189s | 0.001208s | byte equality observed |
| tuple_apply.test | 10 | 0.001251s | 0.001215s | 0.001253s | byte equality observed |
| tuple_for_each.test | 10 | 0.001252s | 0.001222s | 0.001251s | byte equality observed |
| tuple_transform.test | 10 | 0.001236s | 0.001243s | 0.001216s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001220s | 0.001222s | 0.001248s | byte equality observed |
| tuple_version.test | 10 | 0.001281s | 0.001184s | 0.001214s | byte equality observed |
| utility_version.test | 10 | 0.001224s | 0.001192s | 0.001216s | byte equality observed |
| version.test | 10 | 0.001243s | 0.001189s | 0.001233s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
