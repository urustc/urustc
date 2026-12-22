# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.039600 | 0.072081 | 0.128982 | — | — | — |
| complex_h.test | COMPILE | 0.160349 | 0.319632 | 0.491717 | — | — | — |
| mp_size.test | RUN | 0.183525 | 0.983235 | 0.562533 | 0.001763 | 0.001770 | 0.001842 |
| mp_size_2.test | RUN | 0.016205 | 0.035143 | 0.056625 | 0.000920 | 0.000840 | 0.001672 |
| mp_empty.test | RUN | 0.172342 | 0.630823 | 0.590217 | 0.001464 | 0.001802 | 0.001664 |
| mp_empty_2.test | RUN | 0.015784 | 0.039627 | 0.060099 | 0.000643 | 0.000757 | 0.001612 |
| mp_assign.test | RUN | 0.193447 | 1.260477 | 0.739819 | 0.001522 | 0.001748 | 0.001565 |
| mp_assign_2.test | RUN | 0.015513 | 0.036963 | 0.050935 | 0.000649 | 0.000873 | 0.001579 |
| mp_clear.test | RUN | 0.171273 | 0.573615 | 0.555734 | 0.001810 | 0.001988 | 0.001350 |
| mp_clear_2.test | RUN | 0.016823 | 0.035992 | 0.058685 | 0.000763 | 0.000607 | 0.001696 |
| mp_front.test | RUN | 0.186130 | 0.881960 | 0.654659 | 0.001600 | 0.001775 | 0.001480 |
| mp_front_2.test | RUN | 0.016666 | 0.036177 | 0.058087 | 0.000603 | 0.000826 | 0.001668 |
| mp_pop_front.test | RUN | 0.186292 | 0.930867 | 0.687845 | 0.001761 | 0.001876 | 0.001778 |
| mp_pop_front_2.test | RUN | 0.016431 | 0.038984 | 0.060937 | 0.000625 | 0.000659 | 0.001672 |
| mp_second.test | RUN | 0.185527 | 0.581716 | 0.660110 | 0.001609 | 0.001659 | 0.001576 |
| mp_second_2.test | RUN | 0.016905 | 0.039420 | 0.054207 | 0.000727 | 0.000791 | 0.001774 |
| mp_third.test | RUN | 0.176172 | 0.554659 | 0.556529 | 0.001560 | 0.001952 | 0.001653 |
| mp_third_2.test | RUN | 0.016768 | 0.034433 | 0.059893 | 0.000744 | 0.000838 | 0.001441 |
| mp_push_front.test | RUN | 0.215567 | 1.953297 | 0.965549 | 0.001654 | 0.001924 | 0.001659 |
| mp_push_front_2.test | RUN | 0.016838 | 0.035820 | 0.059514 | 0.000682 | 0.000881 | 0.001625 |
| mp_push_back.test | RUN | 0.222666 | 1.942523 | 1.035378 | 0.001752 | 0.001649 | 0.001900 |
| mp_push_back_2.test | RUN | 0.016695 | 0.039733 | 0.060574 | 0.000633 | 0.000850 | 0.001673 |
| mp_rename.test | RUN | 0.215273 | 1.773225 | 0.924331 | 0.001534 | 0.001732 | 0.001729 |
| mp_rename_2.test | RUN | 0.015844 | 0.037729 | 0.059930 | 0.000575 | 0.000834 | 0.001688 |
| mp_append.test | RUN | 0.225935 | 2.043135 | 0.922713 | 0.001628 | 0.001931 | 0.001769 |
| mp_append_2.test | RUN | 0.500133 | 4.503026 | 1.267118 | 0.001632 | 0.001894 | 0.001601 |
| mp_append_3.test | RUN | 0.014687 | 0.035758 | 0.062749 | 0.000810 | 0.000601 | 0.001726 |
| mp_append_sf.test | RUN | 0.187933 | 0.507861 | 0.594877 | 0.001830 | 0.001678 | 0.001761 |
| mp_replace_front.test | RUN | 0.211581 | 1.460912 | 0.788382 | 0.001757 | 0.001728 | 0.001605 |
| mp_replace_front_2.test | RUN | 0.018099 | 0.036031 | 0.069327 | 0.000688 | 0.000761 | 0.001677 |
| mp_replace_second.test | RUN | 0.202038 | 0.942228 | 0.758254 | 0.001790 | 0.001624 | 0.002065 |
| mp_replace_second_2.test | RUN | 0.016844 | 0.038172 | 0.052426 | 0.000620 | 0.000777 | 0.001731 |
| mp_replace_third.test | RUN | 0.193468 | 0.793340 | 0.683746 | 0.001854 | 0.001803 | 0.001759 |
| mp_replace_third_2.test | RUN | 0.016528 | 0.036184 | 0.059696 | 0.000613 | 0.000813 | 0.001728 |
| mp_apply_q.test | RUN | 0.218312 | 1.758587 | 0.893437 | 0.001580 | 0.001651 | 0.001608 |
| mp_apply_q_sf.test | RUN | 0.177485 | 0.540742 | 0.578569 | 0.001801 | 0.001777 | 0.001769 |
| mp_is_list.test | RUN | 0.176113 | 0.620778 | 0.603962 | 0.001626 | 0.001846 | 0.001511 |
| mp_list_c.test | RUN | 0.182460 | 0.744186 | 0.654552 | 0.001742 | 0.001821 | 0.001618 |
| mp_transform_front.test | RUN | 0.196737 | 1.426190 | 0.753766 | 0.001808 | 0.001868 | 0.001775 |
| mp_transform_front_2.test | RUN | 0.016843 | 0.039039 | 0.060676 | 0.000612 | 0.000839 | 0.001580 |
| mp_transform_second.test | RUN | 0.196915 | 1.204950 | 0.686148 | 0.001622 | 0.001847 | 0.001565 |
| mp_transform_second_2.test | RUN | 0.016145 | 0.038847 | 0.062372 | 0.000709 | 0.000770 | 0.001806 |
| mp_transform_third.test | RUN | 0.186141 | 0.945111 | 0.615403 | 0.001640 | 0.001382 | 0.001667 |
| mp_transform_third_2.test | RUN | 0.016259 | 0.038117 | 0.062133 | 0.000690 | 0.000760 | 0.001840 |
| mp_list_v.test | RUN | 0.015634 | 0.039255 | 0.058827 | 0.000694 | 0.000776 | 0.001419 |
| mp_rename_v.test | RUN | 0.016032 | 0.037733 | 0.050356 | 0.000601 | 0.000842 | 0.001560 |
| mp_is_value_list.test | RUN | 0.172716 | 0.392271 | 0.548152 | 0.001718 | 0.001759 | 0.001549 |
| mp_transform.test | RUN | 0.403731 | 3.002937 | 1.607511 | 0.001691 | 0.001862 | 0.001545 |
| mp_transform_2.test | RUN | 0.167051 | 0.350170 | 0.516954 | 0.001793 | 0.001952 | 0.001734 |
| mp_transform_q.test | RUN | 0.392486 | 2.784384 | 1.570622 | 0.001679 | 0.001964 | 0.001622 |
| mp_transform_q_2.test | RUN | 0.407717 | 0.948258 | 2.058730 | 0.001856 | 0.001826 | 0.001678 |
| mp_transform_sf.test | RUN | 0.182677 | 0.533287 | 0.620772 | 0.001657 | 0.001916 | 0.001699 |
| mp_transform_if.test | RUN | 0.219688 | 1.437868 | 0.902804 | 0.001539 | 0.001698 | 0.001445 |
| mp_transform_if_q.test | RUN | 0.219804 | 1.447583 | 0.895476 | 0.001626 | 0.001629 | 0.001412 |
| mp_filter.test | RUN | 0.199184 | 0.857400 | 0.686372 | 0.001714 | 0.001649 | 0.001415 |
| mp_fill.test | RUN | 0.181065 | 0.653201 | 0.659606 | 0.001582 | 0.001761 | 0.001688 |
| mp_fill_2.test | RUN | 0.027625 | 0.060383 | 0.088270 | 0.000681 | 0.000840 | 0.001725 |
| mp_count.test | RUN | 0.358004 | 1.568277 | 0.991071 | 0.001666 | 0.001743 | 0.001632 |
| mp_count_if.test | RUN | 0.383177 | 1.534582 | 1.134695 | 0.001817 | 0.001652 | 0.001808 |
| mp_count_if_q.test | RUN | 0.183181 | 1.030755 | 0.628044 | 0.001276 | 0.001494 | 0.001614 |
| mp_contains.test | RUN | 0.184567 | 0.627226 | 0.582811 | 0.001492 | 0.001527 | 0.001740 |
| mp_starts_with.test | RUN | 0.185375 | 0.637365 | 0.606791 | 0.001775 | 0.001779 | 0.001499 |
| mp_starts_with_sf.test | RUN | 0.180288 | 0.551197 | 0.613908 | 0.001456 | 0.001542 | 0.001549 |
| mp_repeat.test | RUN | 0.242140 | 2.535820 | 1.122326 | 0.001819 | 0.001652 | 0.001470 |
| mp_repeat_2.test | RUN | 0.029195 | 0.055542 | 0.106402 | 0.000781 | 0.000858 | 0.001509 |
| mp_repeat_3.test | RUN | 0.224966 | 0.364285 | 0.597694 | 0.001596 | 0.001772 | 0.001696 |
| mp_product.test | RUN | 0.201755 | 1.552731 | 0.806193 | 0.001360 | 0.001890 | 0.001696 |
| mp_drop.test | RUN | 0.219790 | 1.901536 | 0.911829 | 0.001634 | 0.001888 | 0.001595 |
| mp_drop_2.test | RUN | 0.029055 | 0.058008 | 0.096266 | 0.000683 | 0.000771 | 0.001611 |
| mp_iota.test | RUN | 0.209155 | 1.632595 | 0.776315 | 0.001471 | 0.001772 | 0.001819 |
| mp_iota_2.test | RUN | 0.230319 | 1.990921 | 0.932317 | 0.001761 | 0.001936 | 0.001477 |
| mp_at.test | RUN | 0.194458 | 0.890799 | 0.703361 | 0.001432 | 0.001845 | 0.001575 |
| mp_at_2.test | RUN | 0.029192 | 0.056680 | 0.099377 | 0.000757 | 0.000601 | 0.001733 |
| mp_at_sf.test | RUN | 0.167561 | 0.552151 | 0.578740 | 0.001587 | 0.001829 | 0.001714 |
| mp_take.test | RUN | 0.237206 | 2.526609 | 1.091526 | 0.001593 | 0.001692 | 0.001798 |
| mp_take_2.test | RUN | 0.030853 | 0.060306 | 0.086843 | 0.000632 | 0.000833 | 0.001548 |
| mp_slice.test | RUN | 0.365203 | 2.545037 | 1.398595 | 0.001724 | 0.001823 | 0.001477 |
| mp_slice_2.test | RUN | 0.030242 | 0.058680 | 0.102294 | 0.000826 | 0.000809 | 0.001720 |
| mp_replace.test | RUN | 0.222244 | 1.295689 | 0.931392 | 0.001722 | 0.001758 | 0.001721 |
| mp_replace_if.test | RUN | 0.213935 | 1.140099 | 0.821267 | 0.001565 | 0.001686 | 0.001424 |
| mp_replace_if_q.test | RUN | 0.210831 | 1.156516 | 0.879918 | 0.001793 | 0.001901 | 0.001782 |
| mp_copy_if.test | RUN | 0.223756 | 1.634152 | 0.802255 | 0.001832 | 0.001644 | 0.001724 |
| mp_copy_if_q.test | RUN | 0.216106 | 1.627014 | 0.830225 | 0.001810 | 0.001622 | 0.001690 |
| mp_remove.test | RUN | 0.214243 | 1.073549 | 0.847766 | 0.001678 | 0.001880 | 0.001437 |
| mp_remove_if.test | RUN | 0.228074 | 1.713690 | 0.853049 | 0.001927 | 0.001828 | 0.001758 |
| mp_remove_if_q.test | RUN | 0.223361 | 1.710157 | 0.856313 | 0.001744 | 0.001510 | 0.001801 |
| mp_partition.test | RUN | 0.225016 | 1.583172 | 0.929033 | 0.001818 | 0.001674 | 0.001704 |
| mp_partition_q.test | RUN | 0.217929 | 1.607692 | 0.935250 | 0.001514 | 0.001841 | 0.001634 |
| mp_sort.test | RUN | 0.212392 | 1.145310 | 0.800205 | 0.001801 | 0.001828 | 0.001802 |
| mp_sort_q.test | RUN | 0.211543 | 1.150162 | 0.814324 | 0.001722 | 0.001821 | 0.001540 |
| mp_find.test | RUN | 0.204275 | 1.232368 | 0.725435 | 0.001684 | 0.001553 | 0.001808 |
| mp_find_if.test | RUN | 0.202975 | 1.150919 | 0.675418 | 0.001546 | 0.001594 | 0.001533 |
| mp_find_if_q.test | RUN | 0.221408 | 1.263186 | 0.822235 | 0.001964 | 0.001945 | 0.001771 |
| mp_reverse.test | RUN | 0.412635 | 3.357414 | 1.584978 | 0.001577 | 0.001932 | 0.001868 |
| mp_fold.test | RUN | 0.727248 | 2.609930 | 4.017579 | 0.001809 | 0.001837 | 0.001718 |
| mp_fold_q.test | RUN | 0.212456 | 1.146135 | 0.764774 | 0.001808 | 0.001799 | 0.001792 |
| mp_fold_q_sf.test | RUN | 0.189935 | 0.547562 | 0.602269 | 0.001546 | 0.001872 | 0.001572 |
| mp_reverse_fold.test | RUN | 0.368483 | 2.517777 | 1.090846 | 0.001544 | 0.001773 | 0.001806 |
| mp_reverse_fold_q.test | RUN | 0.212111 | 1.345805 | 0.814783 | 0.001505 | 0.001810 | 0.001751 |
| mp_unique.test | RUN | 0.209367 | 1.227832 | 0.807243 | 0.001619 | 0.001828 | 0.001790 |
| mp_unique_if.test | RUN | 0.377728 | 2.579585 | 1.270335 | 0.002122 | 0.001888 | 0.001503 |
| mp_unique_if_q.test | RUN | 0.330439 | 2.621896 | 1.009675 | 0.001636 | 0.002123 | 0.001596 |
| mp_all_of.test | RUN | 0.583323 | 1.444278 | 1.391309 | 0.002422 | 0.001834 | 0.001459 |
| mp_all_of_q.test | RUN | 0.186614 | 0.631624 | 0.604045 | 0.001769 | 0.001978 | 0.001738 |
| mp_any_of.test | RUN | 0.559074 | 1.520499 | 1.352299 | 0.001674 | 0.001811 | 0.001536 |
| mp_any_of_q.test | RUN | 0.189046 | 0.634989 | 0.650352 | 0.001713 | 0.001756 | 0.001782 |
| mp_none_of.test | RUN | 0.527183 | 1.529042 | 1.375458 | 0.001689 | 0.001872 | 0.001985 |
| mp_none_of_q.test | RUN | 0.180932 | 0.625319 | 0.567810 | 0.001774 | 0.002122 | 0.001371 |
| mp_replace_at.test | RUN | 0.224313 | 1.223700 | 0.931564 | 0.001815 | 0.001777 | 0.001850 |
| mp_replace_at_c.test | RUN | 0.214060 | 1.195363 | 0.927983 | 0.001538 | 0.001818 | 0.001693 |
| mp_for_each.test | RUN | 0.218653 | 0.926686 | 1.029540 | 0.001575 | 0.001760 | 0.001385 |
| mp_insert.test | RUN | 0.347745 | 2.556914 | 1.242952 | 0.001585 | 0.001858 | 0.001822 |
| mp_insert_2.test | RUN | 0.028882 | 0.062772 | 0.091135 | 0.000706 | 0.000743 | 0.001437 |
| mp_erase.test | RUN | 0.383475 | 2.705734 | 1.569331 | 0.001719 | 0.001831 | 0.001650 |
| mp_erase_2.test | RUN | 0.028091 | 0.056393 | 0.101419 | 0.000631 | 0.000822 | 0.001748 |
| mp_with_index.test | RUN | 0.517177 | 5.494815 | 3.525790 | 0.002454 | 0.002277 | 0.001836 |
| mp_with_index_cx.test | RUN | 0.003010 | 0.018278 | 0.028168 | 0.000778 | 0.000830 | 0.001650 |
| mp_from_sequence.test | RUN | 0.219601 | 1.446072 | 0.868034 | 0.001538 | 0.001728 | 0.001880 |
| mp_from_sequence_2.test | RUN | 0.224768 | 1.656300 | 0.967199 | 0.001635 | 0.001672 | 0.001904 |
| mp_from_sequence_3.test | RUN | 0.189692 | 0.741976 | 0.735152 | 0.001620 | 0.001797 | 0.001401 |
| mp_min_element.test | RUN | 0.184726 | 0.679344 | 0.690797 | 0.001478 | 0.001816 | 0.001404 |
| mp_min_element_2.test | RUN | 0.029275 | 0.057704 | 0.101342 | 0.000629 | 0.000779 | 0.001658 |
| mp_min_element_q.test | RUN | 0.189002 | 0.694175 | 0.648530 | 0.001512 | 0.001968 | 0.001744 |
| mp_min_element_q_2.test | RUN | 0.029481 | 0.058546 | 0.099351 | 0.000669 | 0.000831 | 0.001910 |
| mp_max_element.test | RUN | 0.183475 | 0.698049 | 0.626320 | 0.001779 | 0.001974 | 0.001842 |
| mp_max_element_2.test | RUN | 0.029059 | 0.056159 | 0.103456 | 0.000639 | 0.000825 | 0.001678 |
| mp_max_element_q.test | RUN | 0.187575 | 0.685674 | 0.638228 | 0.001673 | 0.001970 | 0.001787 |
| mp_max_element_q_2.test | RUN | 0.029157 | 0.060477 | 0.092818 | 0.000635 | 0.000796 | 0.001206 |
| mp_nth_element.test | RUN | 0.205979 | 0.979654 | 0.764201 | 0.001643 | 0.001575 | 0.001801 |
| mp_nth_element_q.test | RUN | 0.202724 | 0.980903 | 0.802592 | 0.001512 | 0.001854 | 0.001465 |
| mp_back.test | RUN | 0.197101 | 0.832288 | 0.755960 | 0.001469 | 0.001828 | 0.001653 |
| mp_back_2.test | RUN | 0.029397 | 0.062151 | 0.099752 | 0.000721 | 0.000850 | 0.001670 |
| mp_pop_back.test | RUN | 0.542130 | 5.246885 | 1.480230 | 0.001828 | 0.001743 | 0.001649 |
| mp_pop_back_2.test | RUN | 0.028710 | 0.057505 | 0.103061 | 0.000786 | 0.000813 | 0.001714 |
| mp_flatten.test | RUN | 0.237447 | 1.839357 | 1.029852 | 0.001623 | 0.001886 | 0.001746 |
| mp_rotate_left.test | RUN | 0.231693 | 2.001318 | 1.014789 | 0.001620 | 0.002003 | 0.001471 |
| mp_rotate_right.test | RUN | 0.233311 | 2.019805 | 1.031268 | 0.001624 | 0.002052 | 0.001629 |
| mp_power_set.test | RUN | 0.234957 | 1.907102 | 1.011889 | 0.001951 | 0.001847 | 0.001694 |
| mp_partial_sum.test | RUN | 0.331927 | 2.543942 | 1.153997 | 0.001871 | 0.001812 | 0.001552 |
| mp_iterate.test | RUN | 0.231611 | 0.761168 | 0.821693 | 0.001613 | 0.001834 | 0.001690 |
| mp_pairwise_fold.test | RUN | 0.255984 | 1.737074 | 1.032191 | 0.001641 | 0.002156 | 0.001426 |
| mp_pairwise_fold_q.test | RUN | 0.188510 | 0.522033 | 0.619451 | 0.001948 | 0.001563 | 0.001800 |
| mp_sliding_fold.test | RUN | 0.457129 | 3.317823 | 1.874432 | 0.001780 | 0.001556 | 0.001446 |
| mp_sliding_fold_q.test | RUN | 0.463608 | 3.332852 | 1.860005 | 0.001636 | 0.001864 | 0.001796 |
| mp_intersperse.test | RUN | 0.231843 | 1.256829 | 0.909094 | 0.001892 | 0.001850 | 0.001805 |
| mp_split.test | RUN | 0.328233 | 2.403554 | 1.239489 | 0.001855 | 0.002072 | 0.001624 |
| mp_join.test | RUN | 0.243563 | 2.010094 | 1.087786 | 0.001675 | 0.001972 | 0.001853 |
| integral.test | RUN | 0.198831 | 0.921275 | 0.690055 | 0.001711 | 0.001901 | 0.001738 |
| mp_value.test | RUN | 0.013822 | 0.030177 | 0.048745 | 0.000825 | 0.000734 | 0.001727 |
| mp_identity.test | RUN | 0.186056 | 0.834912 | 0.659204 | 0.001838 | 0.001860 | 0.001855 |
| mp_inherit.test | RUN | 0.175023 | 0.594920 | 0.625002 | 0.001862 | 0.001924 | 0.001708 |
| mp_if.test | RUN | 0.178879 | 0.689840 | 0.623444 | 0.001813 | 0.001650 | 0.001762 |
| mp_if_sf.test | RUN | 0.173321 | 0.462030 | 0.565807 | 0.001634 | 0.001986 | 0.001905 |
| mp_eval_if.test | RUN | 0.176120 | 0.722700 | 0.632792 | 0.001795 | 0.001840 | 0.001800 |
| mp_eval_if_sf.test | RUN | 0.168056 | 0.530745 | 0.547877 | 0.001871 | 0.001523 | 0.001773 |
| mp_valid.test | RUN | 0.175157 | 0.526565 | 0.569911 | 0.001650 | 0.001749 | 0.001855 |
| mp_defer.test | RUN | 0.186947 | 0.891412 | 0.707313 | 0.001648 | 0.001816 | 0.001708 |
| mp_quote.test | RUN | 0.187727 | 0.811434 | 0.700117 | 0.001741 | 0.001707 | 0.001829 |
| mp_invoke_q.test | RUN | 0.199458 | 1.132310 | 0.778486 | 0.001816 | 0.001972 | 0.001434 |
| mp_invoke_q_sf.test | RUN | 0.169397 | 0.532884 | 0.586287 | 0.001606 | 0.001719 | 0.001458 |
| mp_quote_trait.test | RUN | 0.184476 | 0.968003 | 0.685374 | 0.001820 | 0.001606 | 0.001267 |
| mp_cond.test | RUN | 0.177817 | 0.608412 | 0.609030 | 0.001837 | 0.001735 | 0.001920 |
| mp_cond_sf.test | RUN | 0.171649 | 0.506612 | 0.592781 | 0.001847 | 0.001633 | 0.001690 |
| mp_not_fn.test | RUN | 0.171816 | 0.515675 | 0.582848 | 0.001767 | 0.002022 | 0.001752 |
| mp_eval_if_not.test | RUN | 0.186073 | 0.737297 | 0.609996 | 0.001838 | 0.001763 | 0.001775 |
| mp_eval_or.test | RUN | 0.178268 | 0.410360 | 0.576763 | 0.001816 | 0.001820 | 0.001736 |
| mp_compose.test | RUN | 0.191356 | 1.196665 | 0.719244 | 0.001774 | 0.001376 | 0.001835 |
| mp_valid_and_true.test | RUN | 0.175382 | 0.625075 | 0.580823 | 0.001657 | 0.001962 | 0.001572 |
| mp_compose_sf.test | COMPILE | 0.042115 | 0.075494 | 0.147265 | — | — | — |
| integer_sequence.test | RUN | 0.208404 | 1.189898 | 0.809654 | 0.001630 | 0.001623 | 0.001729 |
| tuple_for_each.test | RUN | 0.180297 | 0.448225 | 0.607027 | 0.001786 | 0.002006 | 0.001904 |
| tuple_for_each_cx.test | COMPILE | 0.034140 | 0.063688 | 0.113693 | — | — | — |
| tuple_apply.test | RUN | 0.178312 | 0.451241 | 0.615590 | 0.001572 | 0.001716 | 0.001699 |
| tuple_apply_cx.test | COMPILE | 0.046346 | 0.095209 | 0.156299 | — | — | — |
| construct_from_tuple.test | RUN | 0.182950 | 0.496320 | 0.604875 | 0.002617 | 0.001898 | 0.001634 |
| construct_from_tuple_cx.test | COMPILE | 0.046505 | 0.094084 | 0.128425 | — | — | — |
| tuple_transform.test | RUN | 0.310628 | 0.962016 | 1.211158 | 0.002220 | 0.001814 | 0.001547 |
| tuple_transform_2.test | RUN | 0.290448 | 0.732638 | 1.060397 | 0.001735 | 0.001574 | 0.001814 |
| tuple_transform_cx.test | COMPILE | 0.045369 | 0.092146 | 0.150233 | — | — | — |
| mp_set_contains.test | RUN | 0.212025 | 0.621905 | 0.626323 | 0.001653 | 0.001730 | 0.001732 |
| mp_set_push_back.test | RUN | 0.241090 | 1.899393 | 1.011469 | 0.001826 | 0.001693 | 0.001795 |
| mp_set_push_front.test | RUN | 0.313532 | 2.235472 | 1.169866 | 0.001620 | 0.001850 | 0.001722 |
| mp_is_set.test | RUN | 0.182877 | 0.630628 | 0.629437 | 0.001608 | 0.001976 | 0.001825 |
| mp_set_union.test | RUN | 0.222515 | 1.585757 | 0.966559 | 0.001548 | 0.001874 | 0.001704 |
| mp_set_union_sf.test | RUN | 0.174785 | 0.501645 | 0.559203 | 0.001830 | 0.001741 | 0.001444 |
| mp_set_difference.test | RUN | 0.209872 | 1.261763 | 0.804922 | 0.001703 | 0.001745 | 0.001493 |
| mp_set_difference_sf.test | RUN | 0.174660 | 0.523356 | 0.566878 | 0.001591 | 0.001765 | 0.001890 |
| mp_set_intersection.test | RUN | 0.206177 | 1.229045 | 0.789926 | 0.001776 | 0.001843 | 0.001740 |
| mp_set_intersection_sf.test | RUN | 0.174925 | 0.510896 | 0.559410 | 0.001753 | 0.001806 | 0.001708 |
| mp_all.test | RUN | 0.181130 | 0.624231 | 0.632457 | 0.001740 | 0.001943 | 0.001597 |
| mp_all_2.test | RUN | 0.535272 | 1.329228 | 1.395422 | 0.001853 | 0.001797 | 0.001804 |
| mp_and.test | RUN | 0.184975 | 0.629887 | 0.604521 | 0.001764 | 0.001853 | 0.001854 |
| mp_any.test | RUN | 0.192378 | 0.634636 | 0.620416 | 0.001857 | 0.001953 | 0.001791 |
| mp_any_2.test | RUN | 0.535840 | 1.299365 | 1.312728 | 0.001570 | 0.001806 | 0.001682 |
| mp_or.test | RUN | 0.181216 | 0.629048 | 0.622234 | 0.001794 | 0.001718 | 0.001779 |
| mp_same.test | RUN | 0.357794 | 1.080564 | 0.979054 | 0.001715 | 0.001836 | 0.001490 |
| mp_plus.test | RUN | 0.187971 | 0.734891 | 0.624852 | 0.001580 | 0.001750 | 0.001403 |
| mp_less.test | RUN | 0.179905 | 0.614354 | 0.558772 | 0.001783 | 0.001703 | 0.001829 |
| mp_min.test | RUN | 0.174896 | 0.570476 | 0.604517 | 0.001687 | 0.001835 | 0.001436 |
| mp_max.test | RUN | 0.177806 | 0.632100 | 0.588747 | 0.001229 | 0.001524 | 0.001765 |
| mp_similar.test | RUN | 0.182921 | 0.612493 | 0.622501 | 0.001612 | 0.001595 | 0.001704 |
| mp_map_find.test | RUN | 0.207659 | 1.128118 | 0.773919 | 0.001796 | 0.001596 | 0.001881 |
| mp_map_find_2.test | RUN | 0.187529 | 0.458482 | 0.707758 | 0.001498 | 0.001670 | 0.001678 |
| mp_map_find_3.test | RUN | 0.191396 | 0.448099 | 0.707371 | 0.001831 | 0.001601 | 0.001365 |
| mp_map_find_4.test | RUN | 0.182635 | 0.420858 | 0.600427 | 0.001638 | 0.001578 | 0.001743 |
| mp_map_contains.test | RUN | 0.184406 | 0.645295 | 0.635587 | 0.001812 | 0.001913 | 0.001785 |
| mp_map_insert.test | RUN | 0.237872 | 2.103218 | 1.102447 | 0.001810 | 0.001906 | 0.001519 |
| mp_map_replace.test | RUN | 0.323930 | 2.373890 | 1.248273 | 0.001622 | 0.001878 | 0.001589 |
| mp_map_erase.test | RUN | 0.236528 | 1.774264 | 1.059423 | 0.001689 | 0.001831 | 0.001534 |
| mp_map_update.test | RUN | 0.208964 | 1.172199 | 0.843464 | 0.001706 | 0.001828 | 0.001790 |
| mp_map_update_q.test | RUN | 0.209246 | 1.135026 | 0.839434 | 0.001782 | 0.001789 | 0.001634 |
| mp_map_keys.test | RUN | 0.204083 | 1.030237 | 0.816887 | 0.001600 | 0.001792 | 0.001496 |
| mp_is_map.test | RUN | 0.188202 | 0.645456 | 0.673806 | 0.001392 | 0.001746 | 0.001616 |
| mp_bind.test | RUN | 0.224200 | 1.854207 | 0.968822 | 0.001830 | 0.001814 | 0.001902 |
| mp_bind_q.test | RUN | 0.206424 | 1.155194 | 0.786900 | 0.001944 | 0.001778 | 0.001575 |
| mp_bind_front.test | RUN | 0.199967 | 1.309996 | 0.734837 | 0.001566 | 0.001733 | 0.001775 |
| mp_bind_back.test | RUN | 0.203559 | 1.322278 | 0.775264 | 0.001654 | 0.001832 | 0.001461 |
| mp_lambda.test | RUN | 0.466426 | 3.826490 | 1.975539 | 0.001766 | 0.001390 | 0.001627 |
| mpl.test | RUN | 0.401786 | 1.036638 | 1.620032 | 0.001811 | 0.002122 | 0.001505 |
| mpl_list.test | RUN | 0.229647 | 0.761958 | 0.763764 | 0.001756 | 0.001761 | 0.001431 |
| mpl_tuple.test | RUN | 0.228599 | 0.767892 | 0.766273 | 0.001556 | 0.001612 | 0.001451 |
| version.test | RUN | 0.115805 | 0.304429 | 0.364495 | 0.001728 | 0.001712 | 0.001633 |
| mp11_version.test | RUN | 0.145229 | 0.341901 | 0.475283 | 0.001673 | 0.001647 | 0.001698 |
| list_version.test | RUN | 0.120919 | 0.297517 | 0.402893 | 0.001529 | 0.001640 | 0.001769 |
| algorithm_version.test | RUN | 0.136395 | 0.305774 | 0.425829 | 0.001541 | 0.001928 | 0.001603 |
| integral_version.test | RUN | 0.114462 | 0.284304 | 0.401130 | 0.001680 | 0.001880 | 0.001862 |
| utility_version.test | RUN | 0.120372 | 0.291946 | 0.408075 | 0.001321 | 0.001830 | 0.001811 |
| function_version.test | RUN | 0.120655 | 0.291774 | 0.372682 | 0.001384 | 0.001720 | 0.001930 |
| map_version.test | RUN | 0.134560 | 0.307698 | 0.431540 | 0.001554 | 0.001741 | 0.001591 |
| set_version.test | RUN | 0.125276 | 0.297338 | 0.405661 | 0.001652 | 0.001917 | 0.001589 |
| bind_version.test | RUN | 0.138923 | 0.305882 | 0.400000 | 0.001268 | 0.001868 | 0.001845 |
| integer_sequence_version.test | RUN | 0.119269 | 0.289049 | 0.338829 | 0.001618 | 0.001794 | 0.001384 |
| tuple_version.test | RUN | 0.134297 | 0.305813 | 0.385196 | 0.001429 | 0.001856 | 0.001289 |
| mpl_version.test | RUN | 0.113329 | 0.252405 | 0.374782 | 0.001333 | 0.001424 | 0.001372 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.018×† | 0.993×, 1.043× | 1.049× |
| clang | 1.066× | 1.069×, 1.063× | 1.039× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000977s | 0.000951s | 0.000995s | byte equality observed |
| bind_version.test | 10 | 0.000962s | 0.000960s | 0.000994s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000989s | 0.000992s | 0.000982s | byte equality observed |
| function_version.test | 10 | 0.000974s | 0.000966s | 0.000989s | byte equality observed |
| integer_sequence.test | 10 | 0.000989s | 0.000979s | 0.001029s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000973s | 0.000984s | 0.000987s | byte equality observed |
| integral.test | 10 | 0.000987s | 0.000962s | 0.001011s | byte equality observed |
| integral_version.test | 10 | 0.001013s | 0.000984s | 0.000992s | byte equality observed |
| list_version.test | 10 | 0.000984s | 0.000980s | 0.001021s | byte equality observed |
| map_version.test | 10 | 0.000994s | 0.000979s | 0.001003s | byte equality observed |
| mp11_version.test | 10 | 0.000992s | 0.000974s | 0.001006s | byte equality observed |
| mp_all.test | 10 | 0.000999s | 0.001013s | 0.000986s | byte equality observed |
| mp_all_2.test | 10 | 0.000984s | 0.000981s | 0.000998s | byte equality observed |
| mp_all_of.test | 10 | 0.001001s | 0.001010s | 0.001001s | byte equality observed |
| mp_all_of_q.test | 10 | 0.001001s | 0.000998s | 0.001010s | byte equality observed |
| mp_and.test | 10 | 0.000984s | 0.000991s | 0.000997s | byte equality observed |
| mp_any.test | 10 | 0.000989s | 0.000976s | 0.000983s | byte equality observed |
| mp_any_2.test | 10 | 0.001024s | 0.000968s | 0.000994s | byte equality observed |
| mp_any_of.test | 10 | 0.000985s | 0.001039s | 0.000983s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000965s | 0.001006s | 0.000972s | byte equality observed |
| mp_append.test | 10 | 0.001017s | 0.001001s | 0.000967s | byte equality observed |
| mp_append_2.test | 10 | 0.001029s | 0.001013s | 0.000965s | byte equality observed |
| mp_append_3.test | 10 | 0.000473s | 0.000477s | 0.000928s | byte equality observed |
| mp_append_sf.test | 10 | 0.000985s | 0.001042s | 0.000976s | byte equality observed |
| mp_apply_q.test | 10 | 0.000978s | 0.001031s | 0.000997s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000996s | 0.000992s | 0.000996s | byte equality observed |
| mp_assign.test | 10 | 0.000988s | 0.001023s | 0.000995s | byte equality observed |
| mp_assign_2.test | 10 | 0.000479s | 0.000464s | 0.000944s | byte equality observed |
| mp_at.test | 10 | 0.001013s | 0.001071s | 0.000995s | byte equality observed |
| mp_at_2.test | 10 | 0.000469s | 0.000495s | 0.000963s | byte equality observed |
| mp_at_sf.test | 10 | 0.001021s | 0.001027s | 0.000991s | byte equality observed |
| mp_back.test | 10 | 0.000998s | 0.001079s | 0.001034s | byte equality observed |
| mp_back_2.test | 10 | 0.000476s | 0.000471s | 0.000961s | byte equality observed |
| mp_bind.test | 10 | 0.001012s | 0.001041s | 0.000981s | byte equality observed |
| mp_bind_back.test | 10 | 0.000993s | 0.001047s | 0.000986s | byte equality observed |
| mp_bind_front.test | 10 | 0.000983s | 0.001012s | 0.001005s | byte equality observed |
| mp_bind_q.test | 10 | 0.001009s | 0.000989s | 0.001025s | byte equality observed |
| mp_clear.test | 10 | 0.000996s | 0.001015s | 0.001000s | byte equality observed |
| mp_clear_2.test | 10 | 0.000478s | 0.000485s | 0.000995s | byte equality observed |
| mp_compose.test | 10 | 0.000986s | 0.001015s | 0.000996s | byte equality observed |
| mp_cond.test | 10 | 0.000998s | 0.001011s | 0.000989s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000984s | 0.001011s | 0.001007s | byte equality observed |
| mp_contains.test | 10 | 0.000991s | 0.000997s | 0.000969s | byte equality observed |
| mp_copy_if.test | 10 | 0.001007s | 0.000985s | 0.000988s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000999s | 0.000994s | 0.001002s | byte equality observed |
| mp_count.test | 10 | 0.001011s | 0.000977s | 0.001023s | byte equality observed |
| mp_count_if.test | 10 | 0.000987s | 0.001020s | 0.000993s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000973s | 0.000989s | 0.000980s | byte equality observed |
| mp_defer.test | 10 | 0.000979s | 0.001016s | 0.001013s | byte equality observed |
| mp_drop.test | 10 | 0.000992s | 0.001037s | 0.000983s | byte equality observed |
| mp_drop_2.test | 10 | 0.000474s | 0.000489s | 0.000984s | byte equality observed |
| mp_empty.test | 10 | 0.001017s | 0.001046s | 0.000986s | byte equality observed |
| mp_empty_2.test | 10 | 0.000475s | 0.000486s | 0.000989s | byte equality observed |
| mp_erase.test | 10 | 0.001034s | 0.001040s | 0.000988s | byte equality observed |
| mp_erase_2.test | 10 | 0.000475s | 0.000479s | 0.000969s | byte equality observed |
| mp_eval_if.test | 10 | 0.000980s | 0.001007s | 0.000980s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000986s | 0.001017s | 0.000982s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001001s | 0.001018s | 0.000989s | byte equality observed |
| mp_eval_or.test | 10 | 0.000989s | 0.001017s | 0.000989s | byte equality observed |
| mp_fill.test | 10 | 0.001001s | 0.000993s | 0.000988s | byte equality observed |
| mp_fill_2.test | 10 | 0.000478s | 0.000483s | 0.000958s | byte equality observed |
| mp_filter.test | 10 | 0.000995s | 0.001025s | 0.001018s | byte equality observed |
| mp_find.test | 10 | 0.000986s | 0.001053s | 0.000971s | byte equality observed |
| mp_find_if.test | 10 | 0.000995s | 0.001020s | 0.000971s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001017s | 0.000995s | 0.000975s | byte equality observed |
| mp_flatten.test | 10 | 0.000993s | 0.001021s | 0.000989s | byte equality observed |
| mp_fold.test | 10 | 0.001048s | 0.001007s | 0.001002s | byte equality observed |
| mp_fold_q.test | 10 | 0.001021s | 0.000996s | 0.000987s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000982s | 0.000994s | 0.000995s | byte equality observed |
| mp_for_each.test | 10 | 0.001010s | 0.001036s | 0.000978s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000971s | 0.000988s | 0.000963s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000998s | 0.001001s | 0.000979s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000987s | 0.001037s | 0.000978s | byte equality observed |
| mp_front.test | 10 | 0.001048s | 0.000997s | 0.000961s | byte equality observed |
| mp_front_2.test | 10 | 0.000477s | 0.000479s | 0.000981s | byte equality observed |
| mp_identity.test | 10 | 0.001015s | 0.001018s | 0.000987s | byte equality observed |
| mp_if.test | 10 | 0.000994s | 0.001051s | 0.000985s | byte equality observed |
| mp_if_sf.test | 10 | 0.000978s | 0.000998s | 0.001021s | byte equality observed |
| mp_inherit.test | 10 | 0.001004s | 0.001037s | 0.000976s | byte equality observed |
| mp_insert.test | 10 | 0.001025s | 0.001012s | 0.000995s | byte equality observed |
| mp_insert_2.test | 10 | 0.000470s | 0.000461s | 0.000959s | byte equality observed |
| mp_intersperse.test | 10 | 0.001021s | 0.001003s | 0.000999s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001003s | 0.001020s | 0.000979s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001010s | 0.000989s | 0.000979s | byte equality observed |
| mp_iota.test | 10 | 0.001012s | 0.001013s | 0.000981s | byte equality observed |
| mp_iota_2.test | 10 | 0.001001s | 0.001020s | 0.001000s | byte equality observed |
| mp_is_list.test | 10 | 0.001041s | 0.001010s | 0.000979s | byte equality observed |
| mp_is_map.test | 10 | 0.001005s | 0.000985s | 0.001000s | byte equality observed |
| mp_is_set.test | 10 | 0.001014s | 0.001000s | 0.000969s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000993s | 0.001013s | 0.000988s | byte equality observed |
| mp_iterate.test | 10 | 0.000996s | 0.001018s | 0.001024s | byte equality observed |
| mp_join.test | 10 | 0.001038s | 0.001000s | 0.001002s | byte equality observed |
| mp_lambda.test | 10 | 0.001032s | 0.001085s | 0.000993s | byte equality observed |
| mp_less.test | 10 | 0.001018s | 0.001000s | 0.001006s | byte equality observed |
| mp_list_c.test | 10 | 0.000991s | 0.001013s | 0.001001s | byte equality observed |
| mp_list_v.test | 10 | 0.000474s | 0.000473s | 0.000991s | byte equality observed |
| mp_map_contains.test | 10 | 0.001006s | 0.001013s | 0.001000s | byte equality observed |
| mp_map_erase.test | 10 | 0.001019s | 0.001024s | 0.001003s | byte equality observed |
| mp_map_find.test | 10 | 0.000994s | 0.001031s | 0.000987s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001007s | 0.001016s | 0.001001s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000985s | 0.001046s | 0.001027s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000991s | 0.001027s | 0.001035s | byte equality observed |
| mp_map_insert.test | 10 | 0.000990s | 0.001023s | 0.001018s | byte equality observed |
| mp_map_keys.test | 10 | 0.000998s | 0.001028s | 0.000974s | byte equality observed |
| mp_map_replace.test | 10 | 0.001041s | 0.001032s | 0.001011s | byte equality observed |
| mp_map_update.test | 10 | 0.000979s | 0.001008s | 0.000999s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001000s | 0.001010s | 0.001021s | byte equality observed |
| mp_max.test | 10 | 0.001006s | 0.000992s | 0.000997s | byte equality observed |
| mp_max_element.test | 10 | 0.001003s | 0.001050s | 0.001025s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000471s | 0.000485s | 0.000987s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001018s | 0.001033s | 0.000994s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000477s | 0.000476s | 0.000967s | byte equality observed |
| mp_min.test | 10 | 0.001023s | 0.001028s | 0.000989s | byte equality observed |
| mp_min_element.test | 10 | 0.001001s | 0.001007s | 0.001012s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000483s | 0.000475s | 0.000981s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001013s | 0.001029s | 0.000983s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000473s | 0.000467s | 0.000982s | byte equality observed |
| mp_none_of.test | 10 | 0.000998s | 0.001046s | 0.001018s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001025s | 0.001009s | 0.001017s | byte equality observed |
| mp_not_fn.test | 10 | 0.000974s | 0.001008s | 0.000998s | byte equality observed |
| mp_nth_element.test | 10 | 0.000993s | 0.001018s | 0.001008s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000977s | 0.000993s | 0.000999s | byte equality observed |
| mp_or.test | 10 | 0.001003s | 0.000983s | 0.001007s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000993s | 0.000981s | 0.000984s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000989s | 0.000985s | 0.001023s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001025s | 0.001009s | 0.000992s | byte equality observed |
| mp_partition.test | 10 | 0.001011s | 0.001009s | 0.001007s | byte equality observed |
| mp_partition_q.test | 10 | 0.000991s | 0.000990s | 0.000996s | byte equality observed |
| mp_plus.test | 10 | 0.000996s | 0.000988s | 0.001003s | byte equality observed |
| mp_pop_back.test | 10 | 0.001029s | 0.001020s | 0.000995s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000478s | 0.000481s | 0.001010s | byte equality observed |
| mp_pop_front.test | 10 | 0.001013s | 0.001006s | 0.001011s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000477s | 0.000481s | 0.001031s | byte equality observed |
| mp_power_set.test | 10 | 0.001000s | 0.001000s | 0.000999s | byte equality observed |
| mp_product.test | 10 | 0.000995s | 0.000985s | 0.001018s | byte equality observed |
| mp_push_back.test | 10 | 0.001009s | 0.001041s | 0.001025s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000474s | 0.000475s | 0.000999s | byte equality observed |
| mp_push_front.test | 10 | 0.001014s | 0.001028s | 0.001010s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000480s | 0.000485s | 0.000989s | byte equality observed |
| mp_quote.test | 10 | 0.001026s | 0.001029s | 0.001000s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001002s | 0.001044s | 0.001002s | byte equality observed |
| mp_remove.test | 10 | 0.001005s | 0.001043s | 0.000984s | byte equality observed |
| mp_remove_if.test | 10 | 0.000996s | 0.001074s | 0.000971s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000985s | 0.001004s | 0.000993s | byte equality observed |
| mp_rename.test | 10 | 0.000988s | 0.001018s | 0.000978s | byte equality observed |
| mp_rename_2.test | 10 | 0.000486s | 0.000473s | 0.000967s | byte equality observed |
| mp_rename_v.test | 10 | 0.000472s | 0.000478s | 0.000998s | byte equality observed |
| mp_repeat.test | 10 | 0.001019s | 0.001066s | 0.000993s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000472s | 0.000471s | 0.000999s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000991s | 0.001014s | 0.000970s | byte equality observed |
| mp_replace.test | 10 | 0.000997s | 0.001030s | 0.000975s | byte equality observed |
| mp_replace_at.test | 10 | 0.000977s | 0.001044s | 0.001001s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000992s | 0.000997s | 0.001023s | byte equality observed |
| mp_replace_front.test | 10 | 0.000996s | 0.001076s | 0.000982s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000480s | 0.000501s | 0.000970s | byte equality observed |
| mp_replace_if.test | 10 | 0.001020s | 0.001007s | 0.001021s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000994s | 0.001007s | 0.000999s | byte equality observed |
| mp_replace_second.test | 10 | 0.000995s | 0.001011s | 0.001001s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000476s | 0.000480s | 0.000969s | byte equality observed |
| mp_replace_third.test | 10 | 0.001017s | 0.001019s | 0.001012s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000467s | 0.000482s | 0.000969s | byte equality observed |
| mp_reverse.test | 10 | 0.001004s | 0.001008s | 0.001015s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001032s | 0.000987s | 0.001015s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001016s | 0.000999s | 0.000964s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001033s | 0.001020s | 0.000990s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001000s | 0.001046s | 0.000983s | byte equality observed |
| mp_same.test | 10 | 0.000992s | 0.001016s | 0.000977s | byte equality observed |
| mp_second.test | 10 | 0.001000s | 0.001035s | 0.001016s | byte equality observed |
| mp_second_2.test | 10 | 0.000474s | 0.000474s | 0.000952s | byte equality observed |
| mp_set_contains.test | 10 | 0.001003s | 0.001067s | 0.000998s | byte equality observed |
| mp_set_difference.test | 10 | 0.001007s | 0.001034s | 0.001006s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001007s | 0.000965s | 0.000995s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001007s | 0.001053s | 0.001057s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001015s | 0.001015s | 0.001026s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001014s | 0.001015s | 0.001021s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001003s | 0.001006s | 0.001014s | byte equality observed |
| mp_set_union.test | 10 | 0.001001s | 0.001005s | 0.001023s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000997s | 0.001050s | 0.001013s | byte equality observed |
| mp_similar.test | 10 | 0.000988s | 0.001062s | 0.000990s | byte equality observed |
| mp_size.test | 10 | 0.001035s | 0.001030s | 0.000972s | byte equality observed |
| mp_size_2.test | 10 | 0.000482s | 0.000472s | 0.000983s | byte equality observed |
| mp_slice.test | 10 | 0.001060s | 0.001050s | 0.000999s | byte equality observed |
| mp_slice_2.test | 10 | 0.000477s | 0.000483s | 0.000975s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000996s | 0.001037s | 0.000975s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000989s | 0.001071s | 0.001002s | byte equality observed |
| mp_sort.test | 10 | 0.001040s | 0.001054s | 0.001007s | byte equality observed |
| mp_sort_q.test | 10 | 0.001020s | 0.001017s | 0.000997s | byte equality observed |
| mp_split.test | 10 | 0.001037s | 0.001040s | 0.001038s | byte equality observed |
| mp_starts_with.test | 10 | 0.001054s | 0.001027s | 0.000968s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001038s | 0.001016s | 0.000987s | byte equality observed |
| mp_take.test | 10 | 0.001025s | 0.001025s | 0.001002s | byte equality observed |
| mp_take_2.test | 10 | 0.000484s | 0.000471s | 0.000990s | byte equality observed |
| mp_third.test | 10 | 0.001053s | 0.001038s | 0.000979s | byte equality observed |
| mp_third_2.test | 10 | 0.000498s | 0.000470s | 0.000979s | byte equality observed |
| mp_transform.test | 10 | 0.001038s | 0.001046s | 0.001013s | byte equality observed |
| mp_transform_2.test | 10 | 0.000999s | 0.000975s | 0.001007s | byte equality observed |
| mp_transform_front.test | 10 | 0.001052s | 0.001021s | 0.001022s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000488s | 0.000480s | 0.000962s | byte equality observed |
| mp_transform_if.test | 10 | 0.001062s | 0.001019s | 0.000980s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001088s | 0.001025s | 0.000991s | byte equality observed |
| mp_transform_q.test | 10 | 0.001048s | 0.001010s | 0.001007s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001048s | 0.000999s | 0.001000s | byte equality observed |
| mp_transform_second.test | 10 | 0.001057s | 0.001024s | 0.001006s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000490s | 0.000483s | 0.000990s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001079s | 0.001025s | 0.001010s | byte equality observed |
| mp_transform_third.test | 10 | 0.001120s | 0.001041s | 0.001009s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000480s | 0.000499s | 0.001018s | byte equality observed |
| mp_unique.test | 10 | 0.001017s | 0.001032s | 0.001011s | byte equality observed |
| mp_unique_if.test | 10 | 0.001082s | 0.001004s | 0.001024s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001059s | 0.001038s | 0.001063s | byte equality observed |
| mp_valid.test | 10 | 0.001097s | 0.001033s | 0.001059s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001064s | 0.001040s | 0.001052s | byte equality observed |
| mp_value.test | 10 | 0.000502s | 0.000470s | 0.001000s | byte equality observed |
| mp_with_index.test | 10 | 0.001446s | 0.001332s | 0.001287s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000490s | 0.000496s | 0.000993s | byte equality observed |
| mpl.test | 10 | 0.001117s | 0.001016s | 0.001004s | byte equality observed |
| mpl_list.test | 10 | 0.001098s | 0.001018s | 0.001006s | byte equality observed |
| mpl_tuple.test | 10 | 0.001127s | 0.001014s | 0.000995s | byte equality observed |
| mpl_version.test | 10 | 0.001094s | 0.000981s | 0.001000s | byte equality observed |
| set_version.test | 10 | 0.001113s | 0.000996s | 0.001016s | byte equality observed |
| tuple_apply.test | 10 | 0.001119s | 0.001068s | 0.001002s | byte equality observed |
| tuple_for_each.test | 10 | 0.001129s | 0.001009s | 0.000965s | byte equality observed |
| tuple_transform.test | 10 | 0.001120s | 0.001025s | 0.001001s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001116s | 0.001034s | 0.001061s | byte equality observed |
| tuple_version.test | 10 | 0.001104s | 0.000983s | 0.001071s | byte equality observed |
| utility_version.test | 10 | 0.001118s | 0.001002s | 0.001110s | byte equality observed |
| version.test | 10 | 0.001119s | 0.000995s | 0.001083s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
