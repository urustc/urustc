# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.052076 | 0.097137 | 0.170758 | — | — | — |
| complex_h.test | COMPILE | 0.217058 | 0.426141 | 0.776915 | — | — | — |
| mp_size.test | RUN | 0.248600 | 1.310359 | 0.957007 | 0.001846 | 0.001949 | 0.001439 |
| mp_size_2.test | RUN | 0.020427 | 0.046754 | 0.072480 | 0.001028 | 0.000866 | 0.001866 |
| mp_empty.test | RUN | 0.242680 | 0.830922 | 0.856397 | 0.002035 | 0.001921 | 0.001974 |
| mp_empty_2.test | RUN | 0.022322 | 0.051490 | 0.082924 | 0.000686 | 0.000765 | 0.001850 |
| mp_assign.test | RUN | 0.269902 | 1.677457 | 1.137434 | 0.001841 | 0.002073 | 0.001810 |
| mp_assign_2.test | RUN | 0.014686 | 0.046452 | 0.076441 | 0.000755 | 0.000881 | 0.001666 |
| mp_clear.test | RUN | 0.235408 | 0.757081 | 0.801970 | 0.001772 | 0.001848 | 0.001984 |
| mp_clear_2.test | RUN | 0.019507 | 0.048736 | 0.072962 | 0.000733 | 0.000702 | 0.002002 |
| mp_front.test | RUN | 0.247948 | 1.167312 | 0.946879 | 0.001920 | 0.002084 | 0.001838 |
| mp_front_2.test | RUN | 0.021815 | 0.045816 | 0.078870 | 0.000830 | 0.000818 | 0.001976 |
| mp_pop_front.test | RUN | 0.247031 | 1.215883 | 0.980297 | 0.001888 | 0.001918 | 0.001854 |
| mp_pop_front_2.test | RUN | 0.021710 | 0.048805 | 0.080473 | 0.000732 | 0.000846 | 0.001754 |
| mp_second.test | RUN | 0.237804 | 0.775628 | 0.932267 | 0.001857 | 0.001956 | 0.002022 |
| mp_second_2.test | RUN | 0.022230 | 0.050521 | 0.071189 | 0.000883 | 0.000908 | 0.001936 |
| mp_third.test | RUN | 0.228218 | 0.726716 | 0.827470 | 0.001704 | 0.002016 | 0.001836 |
| mp_third_2.test | RUN | 0.021803 | 0.049349 | 0.078421 | 0.000723 | 0.000737 | 0.001724 |
| mp_push_front.test | RUN | 0.305911 | 2.529387 | 1.456492 | 0.001936 | 0.001892 | 0.001957 |
| mp_push_front_2.test | RUN | 0.022077 | 0.047177 | 0.069168 | 0.000682 | 0.000822 | 0.001894 |
| mp_push_back.test | RUN | 0.315813 | 2.541391 | 1.522141 | 0.002094 | 0.001985 | 0.001731 |
| mp_push_back_2.test | RUN | 0.022486 | 0.051312 | 0.079954 | 0.000865 | 0.000786 | 0.002026 |
| mp_rename.test | RUN | 0.300292 | 2.300709 | 1.323323 | 0.002006 | 0.001885 | 0.001560 |
| mp_rename_2.test | RUN | 0.021645 | 0.052740 | 0.079670 | 0.000757 | 0.000861 | 0.001874 |
| mp_append.test | RUN | 0.301310 | 2.623907 | 1.440601 | 0.001926 | 0.001894 | 0.001796 |
| mp_append_2.test | RUN | 0.667948 | 5.803568 | 1.774214 | 0.001938 | 0.001789 | 0.001946 |
| mp_append_3.test | RUN | 0.022671 | 0.050852 | 0.071573 | 0.000770 | 0.000826 | 0.001427 |
| mp_append_sf.test | RUN | 0.236268 | 0.659508 | 0.820160 | 0.001932 | 0.001879 | 0.002052 |
| mp_replace_front.test | RUN | 0.280973 | 1.893645 | 1.201341 | 0.001891 | 0.001884 | 0.001934 |
| mp_replace_front_2.test | RUN | 0.022475 | 0.049031 | 0.079942 | 0.000781 | 0.000822 | 0.001772 |
| mp_replace_second.test | RUN | 0.269090 | 1.242234 | 1.119295 | 0.001767 | 0.001807 | 0.002031 |
| mp_replace_second_2.test | RUN | 0.022569 | 0.051159 | 0.077312 | 0.000798 | 0.000890 | 0.001743 |
| mp_replace_third.test | RUN | 0.262543 | 1.017668 | 0.984469 | 0.002051 | 0.002013 | 0.002029 |
| mp_replace_third_2.test | RUN | 0.021855 | 0.048480 | 0.081384 | 0.000798 | 0.000712 | 0.001992 |
| mp_apply_q.test | RUN | 0.282906 | 2.315946 | 1.300487 | 0.001850 | 0.001964 | 0.002030 |
| mp_apply_q_sf.test | RUN | 0.238144 | 0.683588 | 0.825225 | 0.001764 | 0.001802 | 0.001980 |
| mp_is_list.test | RUN | 0.236148 | 0.825269 | 0.870794 | 0.002030 | 0.001827 | 0.001919 |
| mp_list_c.test | RUN | 0.251676 | 0.980841 | 0.948225 | 0.002032 | 0.001848 | 0.001710 |
| mp_transform_front.test | RUN | 0.268903 | 1.890207 | 1.214909 | 0.002011 | 0.001998 | 0.001818 |
| mp_transform_front_2.test | RUN | 0.022114 | 0.048416 | 0.068568 | 0.000926 | 0.000856 | 0.001901 |
| mp_transform_second.test | RUN | 0.261124 | 1.600831 | 1.088882 | 0.001679 | 0.001953 | 0.001926 |
| mp_transform_second_2.test | RUN | 0.020238 | 0.049421 | 0.065737 | 0.000701 | 0.000859 | 0.001954 |
| mp_transform_third.test | RUN | 0.252668 | 1.246536 | 0.906754 | 0.001888 | 0.002020 | 0.001614 |
| mp_transform_third_2.test | RUN | 0.022074 | 0.048975 | 0.081482 | 0.000806 | 0.000842 | 0.001953 |
| mp_list_v.test | RUN | 0.021866 | 0.049114 | 0.079565 | 0.000709 | 0.000744 | 0.001727 |
| mp_rename_v.test | RUN | 0.023062 | 0.048333 | 0.078913 | 0.000681 | 0.000824 | 0.001638 |
| mp_is_value_list.test | RUN | 0.230115 | 0.515402 | 0.838986 | 0.001892 | 0.001713 | 0.001874 |
| mp_transform.test | RUN | 0.545645 | 3.905454 | 2.346673 | 0.001996 | 0.001888 | 0.001838 |
| mp_transform_2.test | RUN | 0.222151 | 0.466837 | 0.784408 | 0.002025 | 0.002192 | 0.001932 |
| mp_transform_q.test | RUN | 0.526363 | 3.699089 | 2.246577 | 0.002035 | 0.002071 | 0.001815 |
| mp_transform_q_2.test | RUN | 0.546327 | 1.224271 | 2.867068 | 0.002018 | 0.001946 | 0.001751 |
| mp_transform_sf.test | RUN | 0.251816 | 0.716293 | 0.898130 | 0.001904 | 0.001801 | 0.001973 |
| mp_transform_if.test | RUN | 0.299760 | 1.891914 | 1.289551 | 0.001853 | 0.001803 | 0.001772 |
| mp_transform_if_q.test | RUN | 0.299171 | 1.912615 | 1.295101 | 0.001954 | 0.001969 | 0.001868 |
| mp_filter.test | RUN | 0.276018 | 1.148966 | 1.033640 | 0.001905 | 0.002096 | 0.001865 |
| mp_fill.test | RUN | 0.254310 | 0.867845 | 0.947052 | 0.001930 | 0.001871 | 0.002012 |
| mp_fill_2.test | RUN | 0.038528 | 0.076971 | 0.145435 | 0.000805 | 0.000819 | 0.001795 |
| mp_count.test | RUN | 0.498902 | 1.987525 | 1.440829 | 0.001713 | 0.001815 | 0.001944 |
| mp_count_if.test | RUN | 0.487118 | 2.039187 | 1.610789 | 0.001847 | 0.001930 | 0.001879 |
| mp_count_if_q.test | RUN | 0.266881 | 1.364192 | 0.980092 | 0.001938 | 0.002076 | 0.002030 |
| mp_contains.test | RUN | 0.251935 | 0.836531 | 0.866436 | 0.002007 | 0.001982 | 0.002028 |
| mp_starts_with.test | RUN | 0.251210 | 0.847657 | 0.943621 | 0.001683 | 0.002032 | 0.001802 |
| mp_starts_with_sf.test | RUN | 0.247319 | 0.699355 | 0.892221 | 0.001703 | 0.002222 | 0.001732 |
| mp_repeat.test | RUN | 0.337217 | 3.331352 | 1.582912 | 0.001876 | 0.001666 | 0.001848 |
| mp_repeat_2.test | RUN | 0.038501 | 0.079796 | 0.144390 | 0.000752 | 0.000911 | 0.002020 |
| mp_repeat_3.test | RUN | 0.289922 | 0.462536 | 0.837778 | 0.001683 | 0.001538 | 0.001814 |
| mp_product.test | RUN | 0.287803 | 2.033677 | 1.270234 | 0.001782 | 0.001945 | 0.001952 |
| mp_drop.test | RUN | 0.308331 | 2.489895 | 1.411438 | 0.001718 | 0.001876 | 0.002038 |
| mp_drop_2.test | RUN | 0.035625 | 0.080513 | 0.125915 | 0.000708 | 0.000812 | 0.001729 |
| mp_iota.test | RUN | 0.289282 | 2.116886 | 1.194752 | 0.001664 | 0.001718 | 0.001954 |
| mp_iota_2.test | RUN | 0.307369 | 2.591731 | 1.407192 | 0.001673 | 0.002086 | 0.001949 |
| mp_at.test | RUN | 0.254889 | 1.128279 | 0.927352 | 0.001854 | 0.001798 | 0.002010 |
| mp_at_2.test | RUN | 0.038658 | 0.073051 | 0.143231 | 0.000846 | 0.000838 | 0.001984 |
| mp_at_sf.test | RUN | 0.245597 | 0.709882 | 0.871455 | 0.001743 | 0.001883 | 0.001927 |
| mp_take.test | RUN | 0.395495 | 3.293731 | 1.587594 | 0.001934 | 0.001759 | 0.001988 |
| mp_take_2.test | RUN | 0.040011 | 0.074077 | 0.146236 | 0.000768 | 0.000793 | 0.001908 |
| mp_slice.test | RUN | 0.467062 | 3.299163 | 2.013609 | 0.001983 | 0.001966 | 0.001838 |
| mp_slice_2.test | RUN | 0.039766 | 0.075172 | 0.145111 | 0.000896 | 0.000883 | 0.001932 |
| mp_replace.test | RUN | 0.287911 | 1.745268 | 1.327529 | 0.002159 | 0.001877 | 0.002116 |
| mp_replace_if.test | RUN | 0.286146 | 1.523912 | 1.260241 | 0.001848 | 0.002005 | 0.001852 |
| mp_replace_if_q.test | RUN | 0.281949 | 1.534072 | 1.216475 | 0.001748 | 0.001975 | 0.001988 |
| mp_copy_if.test | RUN | 0.297738 | 2.163351 | 1.192034 | 0.001938 | 0.001900 | 0.001916 |
| mp_copy_if_q.test | RUN | 0.297024 | 2.136175 | 1.190483 | 0.001741 | 0.001725 | 0.001666 |
| mp_remove.test | RUN | 0.274211 | 1.418872 | 1.203837 | 0.002049 | 0.001944 | 0.001629 |
| mp_remove_if.test | RUN | 0.298205 | 2.241140 | 1.301925 | 0.001760 | 0.001948 | 0.001878 |
| mp_remove_if_q.test | RUN | 0.297578 | 2.226308 | 1.245829 | 0.002009 | 0.001867 | 0.002027 |
| mp_partition.test | RUN | 0.296638 | 2.075243 | 1.358971 | 0.001822 | 0.001870 | 0.001807 |
| mp_partition_q.test | RUN | 0.300622 | 2.076698 | 1.358473 | 0.002051 | 0.001903 | 0.001873 |
| mp_sort.test | RUN | 0.291470 | 1.533609 | 1.199224 | 0.001946 | 0.001994 | 0.001934 |
| mp_sort_q.test | RUN | 0.289669 | 1.507746 | 1.175593 | 0.001952 | 0.001780 | 0.001882 |
| mp_find.test | RUN | 0.270247 | 1.662828 | 1.066952 | 0.001894 | 0.002053 | 0.001761 |
| mp_find_if.test | RUN | 0.252895 | 1.504526 | 1.043790 | 0.001932 | 0.001826 | 0.001676 |
| mp_find_if_q.test | RUN | 0.300612 | 1.702351 | 1.234758 | 0.002010 | 0.001964 | 0.001990 |
| mp_reverse.test | RUN | 0.553397 | 4.354800 | 2.228910 | 0.002078 | 0.001968 | 0.002049 |
| mp_fold.test | RUN | 0.953309 | 3.374321 | 5.517236 | 0.001982 | 0.001528 | 0.001870 |
| mp_fold_q.test | RUN | 0.272790 | 1.505316 | 1.157074 | 0.001660 | 0.001896 | 0.001984 |
| mp_fold_q_sf.test | RUN | 0.255080 | 0.706085 | 0.918157 | 0.001934 | 0.001931 | 0.002073 |
| mp_reverse_fold.test | RUN | 0.491878 | 3.273599 | 1.585974 | 0.001872 | 0.001917 | 0.001868 |
| mp_reverse_fold_q.test | RUN | 0.276027 | 1.837289 | 1.203954 | 0.001724 | 0.001994 | 0.001954 |
| mp_unique.test | RUN | 0.289514 | 1.661902 | 1.173527 | 0.001998 | 0.001936 | 0.001988 |
| mp_unique_if.test | RUN | 0.506910 | 3.376740 | 1.811982 | 0.001708 | 0.001832 | 0.001471 |
| mp_unique_if_q.test | RUN | 0.437709 | 3.326513 | 1.478617 | 0.001772 | 0.002080 | 0.001948 |
| mp_all_of.test | RUN | 0.678415 | 1.810419 | 1.989575 | 0.002032 | 0.002031 | 0.001992 |
| mp_all_of_q.test | RUN | 0.251907 | 0.829487 | 0.850055 | 0.001716 | 0.001951 | 0.002148 |
| mp_any_of.test | RUN | 0.646083 | 1.895836 | 1.966014 | 0.002132 | 0.001937 | 0.002010 |
| mp_any_of_q.test | RUN | 0.241814 | 0.805127 | 0.897612 | 0.001993 | 0.001833 | 0.002009 |
| mp_none_of.test | RUN | 0.682724 | 1.893439 | 1.932963 | 0.001786 | 0.001838 | 0.001754 |
| mp_none_of_q.test | RUN | 0.261530 | 0.843658 | 0.863486 | 0.001828 | 0.001886 | 0.001826 |
| mp_replace_at.test | RUN | 0.299628 | 1.663318 | 1.184783 | 0.001940 | 0.002096 | 0.001880 |
| mp_replace_at_c.test | RUN | 0.302463 | 1.660857 | 1.340716 | 0.001814 | 0.001910 | 0.001923 |
| mp_for_each.test | RUN | 0.289803 | 1.205114 | 1.512021 | 0.001994 | 0.001839 | 0.001979 |
| mp_insert.test | RUN | 0.463880 | 3.304761 | 1.871983 | 0.001966 | 0.002076 | 0.002039 |
| mp_insert_2.test | RUN | 0.040068 | 0.080951 | 0.143370 | 0.000820 | 0.000727 | 0.001904 |
| mp_erase.test | RUN | 0.508922 | 3.517768 | 2.122009 | 0.001703 | 0.001933 | 0.001984 |
| mp_erase_2.test | RUN | 0.038661 | 0.079524 | 0.128403 | 0.000757 | 0.000833 | 0.001898 |
| mp_with_index.test | RUN | 0.704252 | 7.183980 | 4.733578 | 0.002738 | 0.002254 | 0.002238 |
| mp_with_index_cx.test | RUN | 0.003850 | 0.023142 | 0.030635 | 0.000812 | 0.000858 | 0.001985 |
| mp_from_sequence.test | RUN | 0.282932 | 1.900513 | 1.360503 | 0.002016 | 0.001793 | 0.001920 |
| mp_from_sequence_2.test | RUN | 0.294843 | 2.216877 | 1.346669 | 0.001872 | 0.001817 | 0.002080 |
| mp_from_sequence_3.test | RUN | 0.246451 | 0.998154 | 1.006684 | 0.001998 | 0.001962 | 0.001716 |
| mp_min_element.test | RUN | 0.250053 | 0.908622 | 0.943104 | 0.001858 | 0.002130 | 0.001933 |
| mp_min_element_2.test | RUN | 0.038179 | 0.077367 | 0.140538 | 0.000884 | 0.000797 | 0.001777 |
| mp_min_element_q.test | RUN | 0.255618 | 0.899974 | 0.941323 | 0.001951 | 0.001806 | 0.001990 |
| mp_min_element_q_2.test | RUN | 0.035555 | 0.082610 | 0.136834 | 0.000859 | 0.000875 | 0.001833 |
| mp_max_element.test | RUN | 0.252866 | 0.925056 | 0.950656 | 0.001907 | 0.002050 | 0.001654 |
| mp_max_element_2.test | RUN | 0.036965 | 0.077864 | 0.129387 | 0.000754 | 0.000773 | 0.001863 |
| mp_max_element_q.test | RUN | 0.258446 | 0.908141 | 0.905659 | 0.001986 | 0.002068 | 0.001513 |
| mp_max_element_q_2.test | RUN | 0.036718 | 0.076856 | 0.120841 | 0.000785 | 0.000826 | 0.001649 |
| mp_nth_element.test | RUN | 0.295698 | 1.244433 | 1.187416 | 0.001970 | 0.001864 | 0.001655 |
| mp_nth_element_q.test | RUN | 0.267984 | 1.269807 | 1.175638 | 0.001934 | 0.001780 | 0.001640 |
| mp_back.test | RUN | 0.267300 | 1.066267 | 1.059923 | 0.001984 | 0.001740 | 0.001960 |
| mp_back_2.test | RUN | 0.039918 | 0.076891 | 0.138725 | 0.000846 | 0.000788 | 0.001942 |
| mp_pop_back.test | RUN | 0.750325 | 6.710125 | 2.133262 | 0.001834 | 0.001606 | 0.001736 |
| mp_pop_back_2.test | RUN | 0.039951 | 0.079320 | 0.128795 | 0.000939 | 0.000706 | 0.001804 |
| mp_flatten.test | RUN | 0.316829 | 2.394113 | 1.481589 | 0.001881 | 0.001881 | 0.001826 |
| mp_rotate_left.test | RUN | 0.325286 | 2.586424 | 1.474695 | 0.001886 | 0.001724 | 0.002062 |
| mp_rotate_right.test | RUN | 0.316586 | 2.590986 | 1.471373 | 0.001970 | 0.001732 | 0.001817 |
| mp_power_set.test | RUN | 0.306034 | 2.464556 | 1.455122 | 0.002250 | 0.002013 | 0.001560 |
| mp_partial_sum.test | RUN | 0.447369 | 3.284394 | 1.661896 | 0.001874 | 0.002048 | 0.001750 |
| mp_iterate.test | RUN | 0.287525 | 1.016631 | 1.183508 | 0.001742 | 0.002028 | 0.001822 |
| mp_pairwise_fold.test | RUN | 0.307730 | 2.266746 | 1.486613 | 0.002020 | 0.002148 | 0.001614 |
| mp_pairwise_fold_q.test | RUN | 0.244436 | 0.682171 | 0.922369 | 0.002086 | 0.001867 | 0.001966 |
| mp_sliding_fold.test | RUN | 0.624990 | 4.370222 | 2.728613 | 0.002244 | 0.001937 | 0.001845 |
| mp_sliding_fold_q.test | RUN | 0.612278 | 4.326804 | 2.659621 | 0.001880 | 0.001807 | 0.002094 |
| mp_intersperse.test | RUN | 0.298330 | 1.680166 | 1.343715 | 0.002013 | 0.002020 | 0.001846 |
| mp_split.test | RUN | 0.433935 | 3.176067 | 1.727340 | 0.002064 | 0.001980 | 0.001644 |
| mp_join.test | RUN | 0.322127 | 2.646221 | 1.558915 | 0.001883 | 0.002061 | 0.002023 |
| integral.test | RUN | 0.249134 | 1.194020 | 0.967709 | 0.001967 | 0.002004 | 0.001932 |
| mp_value.test | RUN | 0.015966 | 0.041051 | 0.061329 | 0.000891 | 0.000841 | 0.001973 |
| mp_identity.test | RUN | 0.246320 | 1.104005 | 0.939368 | 0.001975 | 0.001888 | 0.001969 |
| mp_inherit.test | RUN | 0.246331 | 0.817537 | 0.880801 | 0.002014 | 0.001862 | 0.001914 |
| mp_if.test | RUN | 0.243325 | 0.882103 | 0.921877 | 0.001951 | 0.001858 | 0.002027 |
| mp_if_sf.test | RUN | 0.227278 | 0.673505 | 0.810531 | 0.002014 | 0.001875 | 0.001973 |
| mp_eval_if.test | RUN | 0.234404 | 0.967300 | 0.908496 | 0.001916 | 0.001748 | 0.001748 |
| mp_eval_if_sf.test | RUN | 0.231200 | 0.692459 | 0.807453 | 0.001943 | 0.001994 | 0.001922 |
| mp_valid.test | RUN | 0.234833 | 0.702478 | 0.897168 | 0.001924 | 0.001884 | 0.001960 |
| mp_defer.test | RUN | 0.250071 | 1.177599 | 1.003895 | 0.001845 | 0.002082 | 0.001894 |
| mp_quote.test | RUN | 0.256049 | 1.183923 | 0.995634 | 0.001827 | 0.002081 | 0.001925 |
| mp_invoke_q.test | RUN | 0.276605 | 1.541845 | 1.173684 | 0.002053 | 0.002044 | 0.001951 |
| mp_invoke_q_sf.test | RUN | 0.241519 | 0.679268 | 0.846380 | 0.001974 | 0.002078 | 0.001966 |
| mp_quote_trait.test | RUN | 0.242838 | 1.291260 | 0.951251 | 0.001903 | 0.002112 | 0.001846 |
| mp_cond.test | RUN | 0.243429 | 0.812888 | 0.864613 | 0.002032 | 0.002085 | 0.002034 |
| mp_cond_sf.test | RUN | 0.230255 | 0.698316 | 0.864809 | 0.001948 | 0.002118 | 0.002036 |
| mp_not_fn.test | RUN | 0.227780 | 0.696581 | 0.816676 | 0.001527 | 0.002110 | 0.001887 |
| mp_eval_if_not.test | RUN | 0.237281 | 0.977906 | 0.874037 | 0.002036 | 0.001828 | 0.001953 |
| mp_eval_or.test | RUN | 0.224395 | 0.532611 | 0.855253 | 0.002036 | 0.001843 | 0.001900 |
| mp_compose.test | RUN | 0.254884 | 1.595922 | 1.087651 | 0.001844 | 0.001784 | 0.001956 |
| mp_valid_and_true.test | RUN | 0.230775 | 0.813533 | 0.843613 | 0.001724 | 0.002102 | 0.001947 |
| mp_compose_sf.test | COMPILE | 0.055013 | 0.103513 | 0.213637 | — | — | — |
| integer_sequence.test | RUN | 0.284701 | 1.514278 | 1.219813 | 0.001785 | 0.002091 | 0.002007 |
| tuple_for_each.test | RUN | 0.249025 | 0.597630 | 0.872321 | 0.001774 | 0.001820 | 0.002010 |
| tuple_for_each_cx.test | COMPILE | 0.045002 | 0.091173 | 0.153129 | — | — | — |
| tuple_apply.test | RUN | 0.242000 | 0.599083 | 0.926907 | 0.001740 | 0.002092 | 0.001929 |
| tuple_apply_cx.test | COMPILE | 0.060432 | 0.125942 | 0.229641 | — | — | — |
| construct_from_tuple.test | RUN | 0.247192 | 0.656198 | 0.893139 | 0.002019 | 0.001805 | 0.001820 |
| construct_from_tuple_cx.test | COMPILE | 0.060869 | 0.124192 | 0.212507 | — | — | — |
| tuple_transform.test | RUN | 0.376269 | 1.270128 | 1.795399 | 0.002155 | 0.001795 | 0.001842 |
| tuple_transform_2.test | RUN | 0.342242 | 0.952706 | 1.617138 | 0.001966 | 0.001792 | 0.001717 |
| tuple_transform_cx.test | COMPILE | 0.057081 | 0.117465 | 0.218146 | — | — | — |
| mp_set_contains.test | RUN | 0.251482 | 0.842084 | 0.934227 | 0.001868 | 0.001829 | 0.001706 |
| mp_set_push_back.test | RUN | 0.290123 | 2.492270 | 1.494841 | 0.002104 | 0.001862 | 0.001972 |
| mp_set_push_front.test | RUN | 0.404268 | 2.950077 | 1.667327 | 0.001930 | 0.001950 | 0.001736 |
| mp_is_set.test | RUN | 0.251706 | 0.816917 | 0.913920 | 0.001702 | 0.001864 | 0.001968 |
| mp_set_union.test | RUN | 0.298448 | 2.113440 | 1.395544 | 0.001963 | 0.001972 | 0.002022 |
| mp_set_union_sf.test | RUN | 0.234472 | 0.663133 | 0.846378 | 0.001966 | 0.001845 | 0.001882 |
| mp_set_difference.test | RUN | 0.267945 | 1.653331 | 1.202303 | 0.002000 | 0.001929 | 0.002003 |
| mp_set_difference_sf.test | RUN | 0.235166 | 0.695104 | 0.845557 | 0.001826 | 0.002102 | 0.001866 |
| mp_set_intersection.test | RUN | 0.275712 | 1.649863 | 1.189517 | 0.001930 | 0.002012 | 0.002132 |
| mp_set_intersection_sf.test | RUN | 0.231069 | 0.679440 | 0.831524 | 0.001829 | 0.001942 | 0.002093 |
| mp_all.test | RUN | 0.235563 | 0.811909 | 0.872446 | 0.001741 | 0.002068 | 0.002020 |
| mp_all_2.test | RUN | 0.680567 | 1.683060 | 1.963602 | 0.002106 | 0.002201 | 0.001908 |
| mp_and.test | RUN | 0.227824 | 0.857388 | 0.895520 | 0.001998 | 0.001968 | 0.001772 |
| mp_any.test | RUN | 0.246509 | 0.838596 | 0.923764 | 0.001960 | 0.002104 | 0.002009 |
| mp_any_2.test | RUN | 0.681599 | 1.656718 | 1.931823 | 0.001760 | 0.002146 | 0.001611 |
| mp_or.test | RUN | 0.228974 | 0.810974 | 0.842711 | 0.002046 | 0.001921 | 0.001982 |
| mp_same.test | RUN | 0.492223 | 1.389287 | 1.278474 | 0.001716 | 0.001774 | 0.001780 |
| mp_plus.test | RUN | 0.254964 | 0.961685 | 1.020750 | 0.001800 | 0.001793 | 0.001664 |
| mp_less.test | RUN | 0.237381 | 0.808806 | 0.928810 | 0.002080 | 0.002094 | 0.001672 |
| mp_min.test | RUN | 0.231195 | 0.757400 | 0.899201 | 0.001926 | 0.002068 | 0.001778 |
| mp_max.test | RUN | 0.239684 | 0.846014 | 0.929885 | 0.001686 | 0.001872 | 0.001594 |
| mp_similar.test | RUN | 0.235780 | 0.821409 | 0.919878 | 0.001557 | 0.001712 | 0.001960 |
| mp_map_find.test | RUN | 0.267839 | 1.492239 | 1.147514 | 0.002029 | 0.001680 | 0.001934 |
| mp_map_find_2.test | RUN | 0.257386 | 0.598915 | 1.033521 | 0.001882 | 0.001819 | 0.001764 |
| mp_map_find_3.test | RUN | 0.254896 | 0.591149 | 1.035144 | 0.001709 | 0.001804 | 0.001588 |
| mp_map_find_4.test | RUN | 0.250651 | 0.558706 | 0.911473 | 0.001802 | 0.001798 | 0.002081 |
| mp_map_contains.test | RUN | 0.247229 | 0.845602 | 0.975439 | 0.002062 | 0.002094 | 0.001904 |
| mp_map_insert.test | RUN | 0.321301 | 2.766745 | 1.570461 | 0.001950 | 0.002255 | 0.001865 |
| mp_map_replace.test | RUN | 0.440321 | 3.181793 | 1.822021 | 0.002000 | 0.002102 | 0.001635 |
| mp_map_erase.test | RUN | 0.313545 | 2.349706 | 1.542617 | 0.001705 | 0.002112 | 0.001811 |
| mp_map_update.test | RUN | 0.278037 | 1.560931 | 1.221730 | 0.001781 | 0.002054 | 0.001798 |
| mp_map_update_q.test | RUN | 0.274210 | 1.579111 | 1.208392 | 0.001942 | 0.002201 | 0.001972 |
| mp_map_keys.test | RUN | 0.281942 | 1.387291 | 1.190357 | 0.001655 | 0.001944 | 0.001778 |
| mp_is_map.test | RUN | 0.263726 | 0.866024 | 0.993255 | 0.001734 | 0.001864 | 0.001772 |
| mp_bind.test | RUN | 0.299197 | 2.435770 | 1.351232 | 0.001842 | 0.001799 | 0.001942 |
| mp_bind_q.test | RUN | 0.274409 | 1.513548 | 1.163157 | 0.002052 | 0.001871 | 0.001768 |
| mp_bind_front.test | RUN | 0.267146 | 1.672054 | 1.137005 | 0.001696 | 0.001765 | 0.001626 |
| mp_bind_back.test | RUN | 0.272874 | 1.673427 | 1.105499 | 0.001944 | 0.002096 | 0.002010 |
| mp_lambda.test | RUN | 0.619917 | 4.876623 | 2.769219 | 0.001750 | 0.001515 | 0.002056 |
| mpl.test | RUN | 0.537623 | 1.321710 | 2.220530 | 0.002044 | 0.001926 | 0.001716 |
| mpl_list.test | RUN | 0.297480 | 1.013182 | 1.108561 | 0.001830 | 0.001899 | 0.002127 |
| mpl_tuple.test | RUN | 0.302099 | 1.031931 | 1.092066 | 0.001899 | 0.002009 | 0.001949 |
| version.test | RUN | 0.160316 | 0.369274 | 0.584022 | 0.001756 | 0.002098 | 0.001710 |
| mp11_version.test | RUN | 0.188030 | 0.435398 | 0.641762 | 0.001699 | 0.002016 | 0.002002 |
| list_version.test | RUN | 0.161629 | 0.382566 | 0.559345 | 0.001881 | 0.001763 | 0.001912 |
| algorithm_version.test | RUN | 0.176914 | 0.405164 | 0.631757 | 0.001894 | 0.002116 | 0.001820 |
| integral_version.test | RUN | 0.159890 | 0.381803 | 0.559043 | 0.001756 | 0.001934 | 0.001682 |
| utility_version.test | RUN | 0.154180 | 0.380127 | 0.552431 | 0.001712 | 0.001713 | 0.001573 |
| function_version.test | RUN | 0.163925 | 0.380058 | 0.564089 | 0.001966 | 0.002118 | 0.001908 |
| map_version.test | RUN | 0.181220 | 0.413744 | 0.601185 | 0.002037 | 0.001808 | 0.001562 |
| set_version.test | RUN | 0.165609 | 0.387828 | 0.611854 | 0.001943 | 0.001872 | 0.001693 |
| bind_version.test | RUN | 0.186145 | 0.407499 | 0.654260 | 0.001712 | 0.002044 | 0.001870 |
| integer_sequence_version.test | RUN | 0.163110 | 0.377138 | 0.508963 | 0.002035 | 0.001942 | 0.001355 |
| tuple_version.test | RUN | 0.171073 | 0.410864 | 0.399413 | 0.001521 | 0.001924 | 0.001350 |
| mpl_version.test | RUN | 0.122028 | 0.327783 | 0.522486 | 0.001564 | 0.001401 | 0.001435 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 1.001×, 0.986× | 1.005× |
| clang | 1.093× | 1.094×, 1.093× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.001110s | 0.001090s | 0.001076s | byte equality observed |
| bind_version.test | 10 | 0.001103s | 0.001081s | 0.001080s | byte equality observed |
| construct_from_tuple.test | 10 | 0.001121s | 0.001127s | 0.001098s | byte equality observed |
| function_version.test | 10 | 0.001116s | 0.001089s | 0.001122s | byte equality observed |
| integer_sequence.test | 10 | 0.001105s | 0.001093s | 0.001110s | byte equality observed |
| integer_sequence_version.test | 10 | 0.001116s | 0.001082s | 0.001125s | byte equality observed |
| integral.test | 10 | 0.001117s | 0.001097s | 0.001160s | byte equality observed |
| integral_version.test | 10 | 0.001120s | 0.001083s | 0.001227s | byte equality observed |
| list_version.test | 10 | 0.001117s | 0.001080s | 0.001264s | byte equality observed |
| map_version.test | 10 | 0.001105s | 0.001081s | 0.001217s | byte equality observed |
| mp11_version.test | 10 | 0.001107s | 0.001091s | 0.001256s | byte equality observed |
| mp_all.test | 10 | 0.001117s | 0.001103s | 0.001239s | byte equality observed |
| mp_all_2.test | 10 | 0.001116s | 0.001093s | 0.001208s | byte equality observed |
| mp_all_of.test | 10 | 0.001109s | 0.001089s | 0.001220s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001122s | 0.001087s | 0.001217s | byte equality observed |
| mp_and.test | 10 | 0.001129s | 0.001094s | 0.001211s | byte equality observed |
| mp_any.test | 10 | 0.001110s | 0.001080s | 0.001239s | byte equality observed |
| mp_any_2.test | 10 | 0.001114s | 0.001107s | 0.001257s | byte equality observed |
| mp_any_of.test | 10 | 0.001118s | 0.001102s | 0.001216s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001150s | 0.001100s | 0.001229s | byte equality observed |
| mp_append.test | 10 | 0.001199s | 0.001098s | 0.001188s | byte equality observed |
| mp_append_2.test | 10 | 0.001259s | 0.001121s | 0.001181s | byte equality observed |
| mp_append_3.test | 10 | 0.000575s | 0.000550s | 0.001181s | byte equality observed |
| mp_append_sf.test | 10 | 0.001205s | 0.001109s | 0.001174s | byte equality observed |
| mp_apply_q.test | 10 | 0.001179s | 0.001103s | 0.001206s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001225s | 0.001087s | 0.001208s | byte equality observed |
| mp_assign.test | 10 | 0.001196s | 0.001121s | 0.001214s | byte equality observed |
| mp_assign_2.test | 10 | 0.000580s | 0.000553s | 0.001164s | byte equality observed |
| mp_at.test | 10 | 0.001227s | 0.001160s | 0.001155s | byte equality observed |
| mp_at_2.test | 10 | 0.000564s | 0.000558s | 0.001208s | byte equality observed |
| mp_at_sf.test | 10 | 0.001209s | 0.001187s | 0.001205s | byte equality observed |
| mp_back.test | 10 | 0.001199s | 0.001198s | 0.001180s | byte equality observed |
| mp_back_2.test | 10 | 0.000578s | 0.000554s | 0.001190s | byte equality observed |
| mp_bind.test | 10 | 0.001210s | 0.001260s | 0.001153s | byte equality observed |
| mp_bind_back.test | 10 | 0.001197s | 0.001208s | 0.001192s | byte equality observed |
| mp_bind_front.test | 10 | 0.001236s | 0.001169s | 0.001214s | byte equality observed |
| mp_bind_q.test | 10 | 0.001224s | 0.001219s | 0.001190s | byte equality observed |
| mp_clear.test | 10 | 0.001223s | 0.001205s | 0.001244s | byte equality observed |
| mp_clear_2.test | 10 | 0.000584s | 0.000553s | 0.001258s | byte equality observed |
| mp_compose.test | 10 | 0.001184s | 0.001223s | 0.001204s | byte equality observed |
| mp_cond.test | 10 | 0.001219s | 0.001232s | 0.001222s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001183s | 0.001224s | 0.001195s | byte equality observed |
| mp_contains.test | 10 | 0.001230s | 0.001234s | 0.001251s | byte equality observed |
| mp_copy_if.test | 10 | 0.001185s | 0.001258s | 0.001235s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001181s | 0.001216s | 0.001221s | byte equality observed |
| mp_count.test | 10 | 0.001203s | 0.001220s | 0.001274s | byte equality observed |
| mp_count_if.test | 10 | 0.001220s | 0.001227s | 0.001238s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001228s | 0.001228s | 0.001183s | byte equality observed |
| mp_defer.test | 10 | 0.001197s | 0.001196s | 0.001180s | byte equality observed |
| mp_drop.test | 10 | 0.001212s | 0.001221s | 0.001191s | byte equality observed |
| mp_drop_2.test | 10 | 0.000569s | 0.000569s | 0.001160s | byte equality observed |
| mp_empty.test | 10 | 0.001224s | 0.001229s | 0.001213s | byte equality observed |
| mp_empty_2.test | 10 | 0.000569s | 0.000554s | 0.001189s | byte equality observed |
| mp_erase.test | 10 | 0.001232s | 0.001263s | 0.001183s | byte equality observed |
| mp_erase_2.test | 10 | 0.000572s | 0.000562s | 0.001174s | byte equality observed |
| mp_eval_if.test | 10 | 0.001179s | 0.001235s | 0.001184s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001183s | 0.001198s | 0.001272s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001237s | 0.001213s | 0.001218s | byte equality observed |
| mp_eval_or.test | 10 | 0.001239s | 0.001255s | 0.001245s | byte equality observed |
| mp_fill.test | 10 | 0.001234s | 0.001197s | 0.001195s | byte equality observed |
| mp_fill_2.test | 10 | 0.000580s | 0.000576s | 0.001196s | byte equality observed |
| mp_filter.test | 10 | 0.001220s | 0.001146s | 0.001210s | byte equality observed |
| mp_find.test | 10 | 0.001194s | 0.001166s | 0.001221s | byte equality observed |
| mp_find_if.test | 10 | 0.001218s | 0.001177s | 0.001216s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001184s | 0.001190s | 0.001218s | byte equality observed |
| mp_flatten.test | 10 | 0.001198s | 0.001180s | 0.001247s | byte equality observed |
| mp_fold.test | 10 | 0.001239s | 0.001194s | 0.001193s | byte equality observed |
| mp_fold_q.test | 10 | 0.001237s | 0.001241s | 0.001248s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001215s | 0.001242s | 0.001210s | byte equality observed |
| mp_for_each.test | 10 | 0.001189s | 0.001201s | 0.001201s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001165s | 0.001253s | 0.001195s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001232s | 0.001193s | 0.001192s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001199s | 0.001177s | 0.001253s | byte equality observed |
| mp_front.test | 10 | 0.001240s | 0.001232s | 0.001188s | byte equality observed |
| mp_front_2.test | 10 | 0.000575s | 0.000570s | 0.001197s | byte equality observed |
| mp_identity.test | 10 | 0.001241s | 0.001179s | 0.001211s | byte equality observed |
| mp_if.test | 10 | 0.001161s | 0.001158s | 0.001203s | byte equality observed |
| mp_if_sf.test | 10 | 0.001176s | 0.001170s | 0.001227s | byte equality observed |
| mp_inherit.test | 10 | 0.001173s | 0.001170s | 0.001215s | byte equality observed |
| mp_insert.test | 10 | 0.001227s | 0.001217s | 0.001227s | byte equality observed |
| mp_insert_2.test | 10 | 0.000562s | 0.000555s | 0.001168s | byte equality observed |
| mp_intersperse.test | 10 | 0.001193s | 0.001195s | 0.001187s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001180s | 0.001219s | 0.001198s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001221s | 0.001228s | 0.001206s | byte equality observed |
| mp_iota.test | 10 | 0.001221s | 0.001174s | 0.001219s | byte equality observed |
| mp_iota_2.test | 10 | 0.001183s | 0.001204s | 0.001250s | byte equality observed |
| mp_is_list.test | 10 | 0.001255s | 0.001180s | 0.001212s | byte equality observed |
| mp_is_map.test | 10 | 0.001202s | 0.001229s | 0.001220s | byte equality observed |
| mp_is_set.test | 10 | 0.001201s | 0.001197s | 0.001220s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001173s | 0.001202s | 0.001194s | byte equality observed |
| mp_iterate.test | 10 | 0.001199s | 0.001205s | 0.001166s | byte equality observed |
| mp_join.test | 10 | 0.001202s | 0.001190s | 0.001186s | byte equality observed |
| mp_lambda.test | 10 | 0.001225s | 0.001211s | 0.001248s | byte equality observed |
| mp_less.test | 10 | 0.001192s | 0.001182s | 0.001215s | byte equality observed |
| mp_list_c.test | 10 | 0.001164s | 0.001169s | 0.001167s | byte equality observed |
| mp_list_v.test | 10 | 0.000579s | 0.000565s | 0.001132s | byte equality observed |
| mp_map_contains.test | 10 | 0.001203s | 0.001195s | 0.001194s | byte equality observed |
| mp_map_erase.test | 10 | 0.001194s | 0.001218s | 0.001187s | byte equality observed |
| mp_map_find.test | 10 | 0.001190s | 0.001215s | 0.001204s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001224s | 0.001210s | 0.001211s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001220s | 0.001211s | 0.001227s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001199s | 0.001165s | 0.001160s | byte equality observed |
| mp_map_insert.test | 10 | 0.001243s | 0.001195s | 0.001186s | byte equality observed |
| mp_map_keys.test | 10 | 0.001184s | 0.001280s | 0.001229s | byte equality observed |
| mp_map_replace.test | 10 | 0.001235s | 0.001225s | 0.001219s | byte equality observed |
| mp_map_update.test | 10 | 0.001215s | 0.001236s | 0.001242s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001246s | 0.001218s | 0.001208s | byte equality observed |
| mp_max.test | 10 | 0.001238s | 0.001236s | 0.001198s | byte equality observed |
| mp_max_element.test | 10 | 0.001220s | 0.001247s | 0.001181s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000584s | 0.000566s | 0.001202s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001249s | 0.001251s | 0.001192s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000571s | 0.000583s | 0.001197s | byte equality observed |
| mp_min.test | 10 | 0.001213s | 0.001197s | 0.001243s | byte equality observed |
| mp_min_element.test | 10 | 0.001226s | 0.001187s | 0.001204s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000575s | 0.000580s | 0.001221s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001206s | 0.001223s | 0.001161s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000573s | 0.000570s | 0.001207s | byte equality observed |
| mp_none_of.test | 10 | 0.001206s | 0.001198s | 0.001201s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001195s | 0.001188s | 0.001281s | byte equality observed |
| mp_not_fn.test | 10 | 0.001238s | 0.001206s | 0.001233s | byte equality observed |
| mp_nth_element.test | 10 | 0.001225s | 0.001177s | 0.001216s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001211s | 0.001228s | 0.001273s | byte equality observed |
| mp_or.test | 10 | 0.001225s | 0.001270s | 0.001211s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001222s | 0.001229s | 0.001276s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001226s | 0.001202s | 0.001255s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001227s | 0.001184s | 0.001184s | byte equality observed |
| mp_partition.test | 10 | 0.001220s | 0.001235s | 0.001261s | byte equality observed |
| mp_partition_q.test | 10 | 0.001186s | 0.001229s | 0.001214s | byte equality observed |
| mp_plus.test | 10 | 0.001171s | 0.001221s | 0.001223s | byte equality observed |
| mp_pop_back.test | 10 | 0.001221s | 0.001210s | 0.001202s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000560s | 0.000558s | 0.001147s | byte equality observed |
| mp_pop_front.test | 10 | 0.001208s | 0.001203s | 0.001193s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000570s | 0.000569s | 0.001152s | byte equality observed |
| mp_power_set.test | 10 | 0.001203s | 0.001229s | 0.001194s | byte equality observed |
| mp_product.test | 10 | 0.001224s | 0.001207s | 0.001213s | byte equality observed |
| mp_push_back.test | 10 | 0.001217s | 0.001197s | 0.001189s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000572s | 0.000574s | 0.001216s | byte equality observed |
| mp_push_front.test | 10 | 0.001235s | 0.001195s | 0.001160s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000563s | 0.000567s | 0.001183s | byte equality observed |
| mp_quote.test | 10 | 0.001223s | 0.001196s | 0.001197s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001198s | 0.001197s | 0.001260s | byte equality observed |
| mp_remove.test | 10 | 0.001191s | 0.001215s | 0.001208s | byte equality observed |
| mp_remove_if.test | 10 | 0.001187s | 0.001246s | 0.001247s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001215s | 0.001222s | 0.001199s | byte equality observed |
| mp_rename.test | 10 | 0.001235s | 0.001241s | 0.001235s | byte equality observed |
| mp_rename_2.test | 10 | 0.000588s | 0.000568s | 0.001187s | byte equality observed |
| mp_rename_v.test | 10 | 0.000580s | 0.000576s | 0.001138s | byte equality observed |
| mp_repeat.test | 10 | 0.001212s | 0.001219s | 0.001177s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000569s | 0.000571s | 0.001143s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001201s | 0.001210s | 0.001214s | byte equality observed |
| mp_replace.test | 10 | 0.001259s | 0.001192s | 0.001221s | byte equality observed |
| mp_replace_at.test | 10 | 0.001244s | 0.001282s | 0.001197s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001216s | 0.001249s | 0.001245s | byte equality observed |
| mp_replace_front.test | 10 | 0.001204s | 0.001207s | 0.001201s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000575s | 0.000575s | 0.001190s | byte equality observed |
| mp_replace_if.test | 10 | 0.001229s | 0.001232s | 0.001219s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001204s | 0.001219s | 0.001245s | byte equality observed |
| mp_replace_second.test | 10 | 0.001235s | 0.001195s | 0.001186s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000569s | 0.000576s | 0.001226s | byte equality observed |
| mp_replace_third.test | 10 | 0.001226s | 0.001204s | 0.001180s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000571s | 0.000578s | 0.001164s | byte equality observed |
| mp_reverse.test | 10 | 0.001212s | 0.001239s | 0.001221s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001253s | 0.001239s | 0.001220s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001192s | 0.001280s | 0.001219s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001207s | 0.001212s | 0.001215s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001198s | 0.001259s | 0.001247s | byte equality observed |
| mp_same.test | 10 | 0.001258s | 0.001222s | 0.001211s | byte equality observed |
| mp_second.test | 10 | 0.001217s | 0.001249s | 0.001158s | byte equality observed |
| mp_second_2.test | 10 | 0.000574s | 0.000558s | 0.001240s | byte equality observed |
| mp_set_contains.test | 10 | 0.001233s | 0.001228s | 0.001217s | byte equality observed |
| mp_set_difference.test | 10 | 0.001218s | 0.001194s | 0.001197s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001212s | 0.001201s | 0.001190s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001222s | 0.001179s | 0.001213s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001210s | 0.001193s | 0.001183s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001245s | 0.001250s | 0.001223s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001219s | 0.001215s | 0.001209s | byte equality observed |
| mp_set_union.test | 10 | 0.001210s | 0.001229s | 0.001200s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001213s | 0.001212s | 0.001229s | byte equality observed |
| mp_similar.test | 10 | 0.001243s | 0.001219s | 0.001224s | byte equality observed |
| mp_size.test | 10 | 0.001213s | 0.001213s | 0.001188s | byte equality observed |
| mp_size_2.test | 10 | 0.000578s | 0.000573s | 0.001165s | byte equality observed |
| mp_slice.test | 10 | 0.001218s | 0.001231s | 0.001154s | byte equality observed |
| mp_slice_2.test | 10 | 0.000571s | 0.000542s | 0.001207s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001231s | 0.001229s | 0.001213s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001218s | 0.001177s | 0.001250s | byte equality observed |
| mp_sort.test | 10 | 0.001185s | 0.001189s | 0.001181s | byte equality observed |
| mp_sort_q.test | 10 | 0.001178s | 0.001267s | 0.001181s | byte equality observed |
| mp_split.test | 10 | 0.001210s | 0.001245s | 0.001219s | byte equality observed |
| mp_starts_with.test | 10 | 0.001261s | 0.001234s | 0.001208s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001235s | 0.001229s | 0.001232s | byte equality observed |
| mp_take.test | 10 | 0.001235s | 0.001254s | 0.001236s | byte equality observed |
| mp_take_2.test | 10 | 0.000570s | 0.000575s | 0.001181s | byte equality observed |
| mp_third.test | 10 | 0.001222s | 0.001227s | 0.001187s | byte equality observed |
| mp_third_2.test | 10 | 0.000569s | 0.000578s | 0.001182s | byte equality observed |
| mp_transform.test | 10 | 0.001195s | 0.001196s | 0.001155s | byte equality observed |
| mp_transform_2.test | 10 | 0.001151s | 0.001175s | 0.001150s | byte equality observed |
| mp_transform_front.test | 10 | 0.001197s | 0.001210s | 0.001210s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000564s | 0.000574s | 0.001166s | byte equality observed |
| mp_transform_if.test | 10 | 0.001283s | 0.001163s | 0.001178s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001208s | 0.001232s | 0.001232s | byte equality observed |
| mp_transform_q.test | 10 | 0.001256s | 0.001227s | 0.001227s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001201s | 0.001191s | 0.001235s | byte equality observed |
| mp_transform_second.test | 10 | 0.001218s | 0.001198s | 0.001223s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000566s | 0.000561s | 0.001209s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001166s | 0.001234s | 0.001164s | byte equality observed |
| mp_transform_third.test | 10 | 0.001206s | 0.001194s | 0.001237s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000572s | 0.000566s | 0.001159s | byte equality observed |
| mp_unique.test | 10 | 0.001197s | 0.001283s | 0.001212s | byte equality observed |
| mp_unique_if.test | 10 | 0.001205s | 0.001220s | 0.001171s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001230s | 0.001196s | 0.001189s | byte equality observed |
| mp_valid.test | 10 | 0.001268s | 0.001211s | 0.001220s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001223s | 0.001233s | 0.001225s | byte equality observed |
| mp_value.test | 10 | 0.000567s | 0.000566s | 0.001184s | byte equality observed |
| mp_with_index.test | 10 | 0.001644s | 0.001577s | 0.001500s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000562s | 0.000569s | 0.001156s | byte equality observed |
| mpl.test | 10 | 0.001175s | 0.001199s | 0.001203s | byte equality observed |
| mpl_list.test | 10 | 0.001188s | 0.001192s | 0.001273s | byte equality observed |
| mpl_tuple.test | 10 | 0.001178s | 0.001215s | 0.001231s | byte equality observed |
| mpl_version.test | 10 | 0.001211s | 0.001276s | 0.001209s | byte equality observed |
| set_version.test | 10 | 0.001180s | 0.001223s | 0.001248s | byte equality observed |
| tuple_apply.test | 10 | 0.001209s | 0.001231s | 0.001235s | byte equality observed |
| tuple_for_each.test | 10 | 0.001214s | 0.001201s | 0.001236s | byte equality observed |
| tuple_transform.test | 10 | 0.001209s | 0.001207s | 0.001231s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001185s | 0.001233s | 0.001240s | byte equality observed |
| tuple_version.test | 10 | 0.001204s | 0.001164s | 0.001231s | byte equality observed |
| utility_version.test | 10 | 0.001259s | 0.001200s | 0.001202s | byte equality observed |
| version.test | 10 | 0.001192s | 0.001191s | 0.001179s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
