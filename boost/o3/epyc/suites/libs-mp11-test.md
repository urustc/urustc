# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.038628 | 0.071879 | 0.126294 | — | — | — |
| complex_h.test | COMPILE | 0.158427 | 0.314092 | 0.431992 | — | — | — |
| mp_size.test | RUN | 0.179001 | 0.986232 | 0.602368 | 0.001525 | 0.001879 | 0.001666 |
| mp_size_2.test | RUN | 0.015827 | 0.036267 | 0.054945 | 0.000770 | 0.000809 | 0.001805 |
| mp_empty.test | RUN | 0.174983 | 0.620685 | 0.574581 | 0.001652 | 0.001858 | 0.001648 |
| mp_empty_2.test | RUN | 0.015331 | 0.039722 | 0.057043 | 0.000587 | 0.000688 | 0.001504 |
| mp_assign.test | RUN | 0.196634 | 1.272858 | 0.740795 | 0.001582 | 0.001767 | 0.001407 |
| mp_assign_2.test | RUN | 0.016346 | 0.038878 | 0.059270 | 0.000675 | 0.000794 | 0.001375 |
| mp_clear.test | RUN | 0.172514 | 0.554657 | 0.578958 | 0.001669 | 0.001580 | 0.001566 |
| mp_clear_2.test | RUN | 0.015780 | 0.039934 | 0.052251 | 0.000694 | 0.000663 | 0.001620 |
| mp_front.test | RUN | 0.184641 | 0.889030 | 0.605911 | 0.001552 | 0.001809 | 0.001705 |
| mp_front_2.test | RUN | 0.015650 | 0.036507 | 0.058038 | 0.000640 | 0.000782 | 0.001349 |
| mp_pop_front.test | RUN | 0.179744 | 0.904007 | 0.598927 | 0.001575 | 0.001677 | 0.001689 |
| mp_pop_front_2.test | RUN | 0.013907 | 0.035460 | 0.051942 | 0.000658 | 0.000794 | 0.001602 |
| mp_second.test | RUN | 0.174694 | 0.583440 | 0.615302 | 0.001586 | 0.001723 | 0.001480 |
| mp_second_2.test | RUN | 0.016185 | 0.038205 | 0.059664 | 0.000767 | 0.000807 | 0.001634 |
| mp_third.test | RUN | 0.170365 | 0.544098 | 0.593856 | 0.001689 | 0.001597 | 0.001351 |
| mp_third_2.test | RUN | 0.015471 | 0.036451 | 0.051200 | 0.000581 | 0.000598 | 0.001457 |
| mp_push_front.test | RUN | 0.224833 | 1.927684 | 1.022180 | 0.001578 | 0.001846 | 0.001704 |
| mp_push_front_2.test | RUN | 0.014525 | 0.036071 | 0.060258 | 0.000642 | 0.000732 | 0.001430 |
| mp_push_back.test | RUN | 0.221382 | 1.906732 | 1.022090 | 0.001595 | 0.001790 | 0.001411 |
| mp_push_back_2.test | RUN | 0.015874 | 0.038369 | 0.051452 | 0.000628 | 0.000792 | 0.001680 |
| mp_rename.test | RUN | 0.213062 | 1.768132 | 0.828087 | 0.001659 | 0.001856 | 0.001389 |
| mp_rename_2.test | RUN | 0.015571 | 0.038937 | 0.058873 | 0.000613 | 0.000786 | 0.001720 |
| mp_append.test | RUN | 0.219481 | 1.975526 | 0.983635 | 0.001478 | 0.001902 | 0.001740 |
| mp_append_2.test | RUN | 0.489469 | 4.453591 | 1.235553 | 0.001477 | 0.001850 | 0.001494 |
| mp_append_3.test | RUN | 0.016352 | 0.037779 | 0.050790 | 0.000734 | 0.000833 | 0.001637 |
| mp_append_sf.test | RUN | 0.171367 | 0.512294 | 0.525368 | 0.001491 | 0.001646 | 0.001628 |
| mp_replace_front.test | RUN | 0.196494 | 1.358909 | 0.784607 | 0.001320 | 0.001827 | 0.001464 |
| mp_replace_front_2.test | RUN | 0.016245 | 0.035753 | 0.057704 | 0.000644 | 0.000792 | 0.001660 |
| mp_replace_second.test | RUN | 0.197297 | 0.932547 | 0.714194 | 0.001701 | 0.001747 | 0.001690 |
| mp_replace_second_2.test | RUN | 0.015656 | 0.039401 | 0.049854 | 0.000595 | 0.000806 | 0.001368 |
| mp_replace_third.test | RUN | 0.183800 | 0.768255 | 0.693934 | 0.001347 | 0.001812 | 0.001639 |
| mp_replace_third_2.test | RUN | 0.016093 | 0.036908 | 0.057314 | 0.000770 | 0.000694 | 0.001487 |
| mp_apply_q.test | RUN | 0.206344 | 1.749170 | 0.877050 | 0.001689 | 0.001600 | 0.001397 |
| mp_apply_q_sf.test | RUN | 0.167034 | 0.526723 | 0.555628 | 0.001736 | 0.001868 | 0.001411 |
| mp_is_list.test | RUN | 0.168911 | 0.629420 | 0.578986 | 0.001459 | 0.001756 | 0.001711 |
| mp_list_c.test | RUN | 0.183769 | 0.725973 | 0.642256 | 0.001554 | 0.001844 | 0.002336 |
| mp_transform_front.test | RUN | 0.201174 | 1.415382 | 0.782381 | 0.001551 | 0.001731 | 0.001584 |
| mp_transform_front_2.test | RUN | 0.015991 | 0.037355 | 0.056411 | 0.000709 | 0.000754 | 0.001646 |
| mp_transform_second.test | RUN | 0.190293 | 1.222829 | 0.686483 | 0.001637 | 0.001712 | 0.001571 |
| mp_transform_second_2.test | RUN | 0.014448 | 0.038005 | 0.056974 | 0.000621 | 0.000834 | 0.001596 |
| mp_transform_third.test | RUN | 0.177187 | 0.965113 | 0.632122 | 0.001371 | 0.001644 | 0.001788 |
| mp_transform_third_2.test | RUN | 0.014851 | 0.035836 | 0.054209 | 0.000633 | 0.000663 | 0.001532 |
| mp_list_v.test | RUN | 0.016345 | 0.036006 | 0.052582 | 0.000651 | 0.000751 | 0.001642 |
| mp_rename_v.test | RUN | 0.015758 | 0.036165 | 0.055966 | 0.000625 | 0.000582 | 0.001418 |
| mp_is_value_list.test | RUN | 0.167415 | 0.374235 | 0.538420 | 0.001763 | 0.001680 | 0.001670 |
| mp_transform.test | RUN | 0.404202 | 2.999074 | 1.607056 | 0.001823 | 0.001745 | 0.001587 |
| mp_transform_2.test | RUN | 0.160496 | 0.374249 | 0.499726 | 0.001714 | 0.001780 | 0.001702 |
| mp_transform_q.test | RUN | 0.385881 | 2.858361 | 1.541152 | 0.001466 | 0.001500 | 0.001638 |
| mp_transform_q_2.test | RUN | 0.400153 | 0.954935 | 2.041502 | 0.001637 | 0.001644 | 0.001605 |
| mp_transform_sf.test | RUN | 0.178134 | 0.542265 | 0.606699 | 0.001678 | 0.001607 | 0.001719 |
| mp_transform_if.test | RUN | 0.214176 | 1.453239 | 0.862416 | 0.001770 | 0.001782 | 0.001750 |
| mp_transform_if_q.test | RUN | 0.220906 | 1.450156 | 0.880305 | 0.001512 | 0.001657 | 0.001759 |
| mp_filter.test | RUN | 0.201552 | 0.853357 | 0.676798 | 0.001760 | 0.001541 | 0.001536 |
| mp_fill.test | RUN | 0.184682 | 0.643971 | 0.646526 | 0.001499 | 0.001617 | 0.001614 |
| mp_fill_2.test | RUN | 0.028861 | 0.059376 | 0.090505 | 0.000608 | 0.000832 | 0.001623 |
| mp_count.test | RUN | 0.372136 | 1.587374 | 1.012774 | 0.001640 | 0.001794 | 0.001682 |
| mp_count_if.test | RUN | 0.359097 | 1.584675 | 1.112166 | 0.001560 | 0.001605 | 0.001645 |
| mp_count_if_q.test | RUN | 0.197095 | 1.013467 | 0.657836 | 0.001373 | 0.001858 | 0.001455 |
| mp_contains.test | RUN | 0.188159 | 0.612743 | 0.576374 | 0.001469 | 0.001888 | 0.001652 |
| mp_starts_with.test | RUN | 0.181521 | 0.629411 | 0.639531 | 0.001582 | 0.001810 | 0.001647 |
| mp_starts_with_sf.test | RUN | 0.180580 | 0.523910 | 0.622026 | 0.001145 | 0.001693 | 0.001612 |
| mp_repeat.test | RUN | 0.242286 | 2.540250 | 1.059813 | 0.001712 | 0.001721 | 0.001762 |
| mp_repeat_2.test | RUN | 0.030365 | 0.058929 | 0.100736 | 0.000769 | 0.000789 | 0.001762 |
| mp_repeat_3.test | RUN | 0.231507 | 0.341452 | 0.561901 | 0.001604 | 0.001850 | 0.001664 |
| mp_product.test | RUN | 0.206586 | 1.562112 | 0.773863 | 0.001566 | 0.001897 | 0.001619 |
| mp_drop.test | RUN | 0.220617 | 1.895737 | 0.904139 | 0.001373 | 0.001832 | 0.001720 |
| mp_drop_2.test | RUN | 0.028709 | 0.063112 | 0.096733 | 0.000728 | 0.000783 | 0.001562 |
| mp_iota.test | RUN | 0.206364 | 1.616785 | 0.831721 | 0.001525 | 0.001651 | 0.001586 |
| mp_iota_2.test | RUN | 0.227975 | 1.930740 | 0.877279 | 0.001454 | 0.001840 | 0.001693 |
| mp_at.test | RUN | 0.186924 | 0.856238 | 0.682704 | 0.001571 | 0.001737 | 0.001508 |
| mp_at_2.test | RUN | 0.028367 | 0.055528 | 0.099767 | 0.000714 | 0.000759 | 0.001673 |
| mp_at_sf.test | RUN | 0.179132 | 0.526579 | 0.606747 | 0.001492 | 0.001597 | 0.001787 |
| mp_take.test | RUN | 0.276615 | 2.477525 | 1.106252 | 0.001512 | 0.001894 | 0.001740 |
| mp_take_2.test | RUN | 0.029182 | 0.058145 | 0.085923 | 0.000653 | 0.000787 | 0.001676 |
| mp_slice.test | RUN | 0.350657 | 2.537849 | 1.364899 | 0.001828 | 0.001854 | 0.001276 |
| mp_slice_2.test | RUN | 0.029495 | 0.058892 | 0.104333 | 0.000663 | 0.000766 | 0.001628 |
| mp_replace.test | RUN | 0.214308 | 1.287321 | 0.921080 | 0.001828 | 0.001581 | 0.001626 |
| mp_replace_if.test | RUN | 0.210552 | 1.151379 | 0.813891 | 0.001748 | 0.001788 | 0.001519 |
| mp_replace_if_q.test | RUN | 0.203731 | 1.138641 | 0.829078 | 0.001362 | 0.001692 | 0.001789 |
| mp_copy_if.test | RUN | 0.215721 | 1.600862 | 0.808559 | 0.001680 | 0.001812 | 0.001623 |
| mp_copy_if_q.test | RUN | 0.213063 | 1.601511 | 0.782944 | 0.001716 | 0.001541 | 0.001535 |
| mp_remove.test | RUN | 0.204613 | 1.068707 | 0.811205 | 0.001773 | 0.001690 | 0.001470 |
| mp_remove_if.test | RUN | 0.213276 | 1.687852 | 0.835733 | 0.001411 | 0.001872 | 0.001838 |
| mp_remove_if_q.test | RUN | 0.221243 | 1.612063 | 0.874313 | 0.001730 | 0.001685 | 0.001650 |
| mp_partition.test | RUN | 0.217962 | 1.564089 | 0.900083 | 0.001636 | 0.001657 | 0.001250 |
| mp_partition_q.test | RUN | 0.219187 | 1.574405 | 0.937491 | 0.001447 | 0.001718 | 0.001551 |
| mp_sort.test | RUN | 0.208945 | 1.149632 | 0.785210 | 0.001185 | 0.001829 | 0.001722 |
| mp_sort_q.test | RUN | 0.208706 | 1.127968 | 0.817906 | 0.001681 | 0.001781 | 0.001363 |
| mp_find.test | RUN | 0.201924 | 1.232469 | 0.721170 | 0.001309 | 0.001809 | 0.001583 |
| mp_find_if.test | RUN | 0.191765 | 1.146002 | 0.645744 | 0.001726 | 0.001772 | 0.001540 |
| mp_find_if_q.test | RUN | 0.209426 | 1.275791 | 0.825057 | 0.001555 | 0.001840 | 0.001738 |
| mp_reverse.test | RUN | 0.404598 | 3.331202 | 1.543004 | 0.001388 | 0.001747 | 0.001680 |
| mp_fold.test | RUN | 0.698806 | 2.643751 | 3.812663 | 0.001732 | 0.001813 | 0.001712 |
| mp_fold_q.test | RUN | 0.201223 | 1.149378 | 0.786307 | 0.001382 | 0.001885 | 0.001792 |
| mp_fold_q_sf.test | RUN | 0.181383 | 0.541846 | 0.615449 | 0.001681 | 0.001808 | 0.001690 |
| mp_reverse_fold.test | RUN | 0.352722 | 2.469699 | 1.075789 | 0.001765 | 0.001893 | 0.001260 |
| mp_reverse_fold_q.test | RUN | 0.202919 | 1.387152 | 0.790833 | 0.001581 | 0.001686 | 0.001661 |
| mp_unique.test | RUN | 0.197912 | 1.236874 | 0.765783 | 0.001379 | 0.001766 | 0.001720 |
| mp_unique_if.test | RUN | 0.384479 | 2.565572 | 1.221757 | 0.001661 | 0.001722 | 0.001559 |
| mp_unique_if_q.test | RUN | 0.333458 | 2.554004 | 1.018464 | 0.001372 | 0.001784 | 0.001583 |
| mp_all_of.test | RUN | 0.495536 | 1.473788 | 1.352024 | 0.001703 | 0.001741 | 0.001528 |
| mp_all_of_q.test | RUN | 0.171304 | 0.622024 | 0.569512 | 0.001355 | 0.001838 | 0.001732 |
| mp_any_of.test | RUN | 0.500728 | 1.480130 | 1.275864 | 0.001613 | 0.001847 | 0.001620 |
| mp_any_of_q.test | RUN | 0.179148 | 0.591390 | 0.602385 | 0.001682 | 0.001814 | 0.001618 |
| mp_none_of.test | RUN | 0.492321 | 1.474092 | 1.264714 | 0.001428 | 0.001758 | 0.001738 |
| mp_none_of_q.test | RUN | 0.173286 | 0.615624 | 0.606684 | 0.001769 | 0.001718 | 0.001693 |
| mp_replace_at.test | RUN | 0.208225 | 1.267229 | 0.888121 | 0.001750 | 0.001726 | 0.001666 |
| mp_replace_at_c.test | RUN | 0.212275 | 1.274569 | 0.831830 | 0.001696 | 0.001618 | 0.001759 |
| mp_for_each.test | RUN | 0.213132 | 0.869058 | 0.963426 | 0.001563 | 0.001735 | 0.001774 |
| mp_insert.test | RUN | 0.334684 | 2.491535 | 1.206977 | 0.001584 | 0.001834 | 0.001858 |
| mp_insert_2.test | RUN | 0.027333 | 0.056076 | 0.084227 | 0.000564 | 0.000653 | 0.001482 |
| mp_erase.test | RUN | 0.370431 | 2.654977 | 1.499712 | 0.001714 | 0.001909 | 0.001498 |
| mp_erase_2.test | RUN | 0.028388 | 0.060306 | 0.098988 | 0.000678 | 0.000763 | 0.001618 |
| mp_with_index.test | RUN | 0.511877 | 5.592166 | 3.211474 | 0.002122 | 0.001999 | 0.001950 |
| mp_with_index_cx.test | RUN | 0.002926 | 0.018573 | 0.025660 | 0.000714 | 0.000766 | 0.001566 |
| mp_from_sequence.test | RUN | 0.219617 | 1.441964 | 0.823268 | 0.001728 | 0.001858 | 0.001622 |
| mp_from_sequence_2.test | RUN | 0.222659 | 1.671930 | 0.913412 | 0.001688 | 0.001834 | 0.001666 |
| mp_from_sequence_3.test | RUN | 0.184520 | 0.757763 | 0.680383 | 0.001594 | 0.001854 | 0.001752 |
| mp_min_element.test | RUN | 0.184204 | 0.685938 | 0.648931 | 0.001511 | 0.001852 | 0.001437 |
| mp_min_element_2.test | RUN | 0.028775 | 0.058208 | 0.082503 | 0.000718 | 0.000826 | 0.001420 |
| mp_min_element_q.test | RUN | 0.183119 | 0.668393 | 0.593602 | 0.001615 | 0.001729 | 0.001262 |
| mp_min_element_q_2.test | RUN | 0.029501 | 0.057938 | 0.089657 | 0.000684 | 0.000815 | 0.001848 |
| mp_max_element.test | RUN | 0.184301 | 0.697055 | 0.622688 | 0.001665 | 0.001880 | 0.001618 |
| mp_max_element_2.test | RUN | 0.028727 | 0.057918 | 0.095595 | 0.000690 | 0.000763 | 0.001622 |
| mp_max_element_q.test | RUN | 0.183198 | 0.677271 | 0.596846 | 0.001673 | 0.001794 | 0.001705 |
| mp_max_element_q_2.test | RUN | 0.028080 | 0.058353 | 0.091881 | 0.000628 | 0.000710 | 0.001739 |
| mp_nth_element.test | RUN | 0.203268 | 0.953421 | 0.771689 | 0.001610 | 0.001576 | 0.001424 |
| mp_nth_element_q.test | RUN | 0.200323 | 0.962717 | 0.765749 | 0.001632 | 0.001736 | 0.001586 |
| mp_back.test | RUN | 0.195295 | 0.809837 | 0.675366 | 0.001179 | 0.001478 | 0.001439 |
| mp_back_2.test | RUN | 0.028936 | 0.057272 | 0.099884 | 0.000593 | 0.000732 | 0.001508 |
| mp_pop_back.test | RUN | 0.542264 | 5.124752 | 1.431209 | 0.001683 | 0.001722 | 0.001659 |
| mp_pop_back_2.test | RUN | 0.028384 | 0.055551 | 0.095079 | 0.000715 | 0.000661 | 0.001562 |
| mp_flatten.test | RUN | 0.226557 | 1.820600 | 1.005801 | 0.001291 | 0.001858 | 0.001530 |
| mp_rotate_left.test | RUN | 0.233914 | 1.965627 | 0.968705 | 0.001560 | 0.001720 | 0.001658 |
| mp_rotate_right.test | RUN | 0.228844 | 1.967322 | 0.979825 | 0.001715 | 0.001510 | 0.001731 |
| mp_power_set.test | RUN | 0.221584 | 1.886125 | 0.969275 | 0.001613 | 0.001809 | 0.001510 |
| mp_partial_sum.test | RUN | 0.311387 | 2.514698 | 1.103123 | 0.001572 | 0.001933 | 0.001520 |
| mp_iterate.test | RUN | 0.207183 | 0.780719 | 0.782545 | 0.001516 | 0.001816 | 0.001588 |
| mp_pairwise_fold.test | RUN | 0.221877 | 1.719815 | 0.991035 | 0.001654 | 0.001998 | 0.001694 |
| mp_pairwise_fold_q.test | RUN | 0.182280 | 0.518088 | 0.605831 | 0.001733 | 0.001571 | 0.001640 |
| mp_sliding_fold.test | RUN | 0.450171 | 3.338008 | 1.830718 | 0.001568 | 0.001841 | 0.001514 |
| mp_sliding_fold_q.test | RUN | 0.448325 | 3.342908 | 1.817549 | 0.001588 | 0.001903 | 0.001489 |
| mp_intersperse.test | RUN | 0.219537 | 1.269504 | 0.886838 | 0.001697 | 0.001866 | 0.001712 |
| mp_split.test | RUN | 0.312619 | 2.406301 | 1.177640 | 0.001540 | 0.001926 | 0.001629 |
| mp_join.test | RUN | 0.240173 | 2.016884 | 1.034074 | 0.001621 | 0.001831 | 0.001763 |
| integral.test | RUN | 0.181901 | 0.912485 | 0.681314 | 0.001644 | 0.001868 | 0.001431 |
| mp_value.test | RUN | 0.011581 | 0.031589 | 0.047893 | 0.000690 | 0.000656 | 0.001792 |
| mp_identity.test | RUN | 0.179506 | 0.833371 | 0.650268 | 0.001786 | 0.001334 | 0.001421 |
| mp_inherit.test | RUN | 0.173062 | 0.577221 | 0.588181 | 0.001558 | 0.001872 | 0.001662 |
| mp_if.test | RUN | 0.170648 | 0.688878 | 0.596093 | 0.001625 | 0.001635 | 0.001666 |
| mp_if_sf.test | RUN | 0.168106 | 0.499320 | 0.512415 | 0.001719 | 0.001215 | 0.001647 |
| mp_eval_if.test | RUN | 0.177462 | 0.730872 | 0.602696 | 0.001545 | 0.001652 | 0.001691 |
| mp_eval_if_sf.test | RUN | 0.170701 | 0.539712 | 0.578075 | 0.001463 | 0.001709 | 0.001862 |
| mp_valid.test | RUN | 0.173063 | 0.538990 | 0.592648 | 0.001590 | 0.001726 | 0.001739 |
| mp_defer.test | RUN | 0.187062 | 0.886708 | 0.632298 | 0.001806 | 0.001913 | 0.001792 |
| mp_quote.test | RUN | 0.185084 | 0.885215 | 0.678084 | 0.001701 | 0.001836 | 0.001786 |
| mp_invoke_q.test | RUN | 0.195531 | 1.116244 | 0.779758 | 0.001546 | 0.001832 | 0.001746 |
| mp_invoke_q_sf.test | RUN | 0.171717 | 0.529017 | 0.492085 | 0.001547 | 0.001841 | 0.001762 |
| mp_quote_trait.test | RUN | 0.178858 | 0.969487 | 0.657394 | 0.001745 | 0.001382 | 0.001834 |
| mp_cond.test | RUN | 0.169208 | 0.583513 | 0.572961 | 0.001672 | 0.001838 | 0.001651 |
| mp_cond_sf.test | RUN | 0.167253 | 0.526871 | 0.562309 | 0.001513 | 0.001860 | 0.001756 |
| mp_not_fn.test | RUN | 0.168420 | 0.518042 | 0.516201 | 0.001635 | 0.001901 | 0.001767 |
| mp_eval_if_not.test | RUN | 0.175935 | 0.710891 | 0.590109 | 0.001616 | 0.001747 | 0.001377 |
| mp_eval_or.test | RUN | 0.164515 | 0.390820 | 0.555589 | 0.001512 | 0.001844 | 0.001636 |
| mp_compose.test | RUN | 0.189621 | 1.186352 | 0.721893 | 0.001523 | 0.001819 | 0.001596 |
| mp_valid_and_true.test | RUN | 0.173748 | 0.638284 | 0.552657 | 0.001578 | 0.001938 | 0.001544 |
| mp_compose_sf.test | COMPILE | 0.039100 | 0.073063 | 0.139108 | — | — | — |
| integer_sequence.test | RUN | 0.201250 | 1.163234 | 0.805049 | 0.001576 | 0.001560 | 0.001639 |
| tuple_for_each.test | RUN | 0.173889 | 0.462410 | 0.580226 | 0.001331 | 0.001543 | 0.001761 |
| tuple_for_each_cx.test | COMPILE | 0.031986 | 0.066762 | 0.108640 | — | — | — |
| tuple_apply.test | RUN | 0.180659 | 0.452409 | 0.608884 | 0.001715 | 0.001662 | 0.001585 |
| tuple_apply_cx.test | COMPILE | 0.046964 | 0.086241 | 0.157351 | — | — | — |
| construct_from_tuple.test | RUN | 0.179191 | 0.484655 | 0.577270 | 0.001659 | 0.001602 | 0.001752 |
| construct_from_tuple_cx.test | COMPILE | 0.047774 | 0.095441 | 0.151294 | — | — | — |
| tuple_transform.test | RUN | 0.276408 | 0.993537 | 1.167459 | 0.001378 | 0.001610 | 0.001395 |
| tuple_transform_2.test | RUN | 0.238071 | 0.744272 | 1.079368 | 0.001632 | 0.001734 | 0.001611 |
| tuple_transform_cx.test | COMPILE | 0.042366 | 0.085272 | 0.149759 | — | — | — |
| mp_set_contains.test | RUN | 0.177285 | 0.637091 | 0.620112 | 0.001672 | 0.001537 | 0.001653 |
| mp_set_push_back.test | RUN | 0.222774 | 1.912277 | 1.016961 | 0.001664 | 0.001844 | 0.001723 |
| mp_set_push_front.test | RUN | 0.295592 | 2.249653 | 1.148248 | 0.001569 | 0.001678 | 0.001534 |
| mp_is_set.test | RUN | 0.174530 | 0.632014 | 0.612659 | 0.001560 | 0.001803 | 0.001715 |
| mp_set_union.test | RUN | 0.225296 | 1.586659 | 0.903197 | 0.001585 | 0.001934 | 0.001522 |
| mp_set_union_sf.test | RUN | 0.173474 | 0.518595 | 0.580849 | 0.001495 | 0.001860 | 0.001508 |
| mp_set_difference.test | RUN | 0.202786 | 1.255376 | 0.814805 | 0.001342 | 0.001942 | 0.001652 |
| mp_set_difference_sf.test | RUN | 0.170258 | 0.522457 | 0.560902 | 0.001346 | 0.001803 | 0.001409 |
| mp_set_intersection.test | RUN | 0.206415 | 1.244843 | 0.777484 | 0.001672 | 0.001692 | 0.001712 |
| mp_set_intersection_sf.test | RUN | 0.180459 | 0.518893 | 0.565817 | 0.001684 | 0.001659 | 0.001703 |
| mp_all.test | RUN | 0.176214 | 0.628775 | 0.581031 | 0.001571 | 0.001722 | 0.001534 |
| mp_all_2.test | RUN | 0.515668 | 1.337915 | 1.349755 | 0.001762 | 0.001721 | 0.001640 |
| mp_and.test | RUN | 0.170508 | 0.622409 | 0.591171 | 0.001670 | 0.001639 | 0.001656 |
| mp_any.test | RUN | 0.170016 | 0.631979 | 0.602170 | 0.001732 | 0.001729 | 0.001772 |
| mp_any_2.test | RUN | 0.500923 | 1.318615 | 1.307182 | 0.001501 | 0.001837 | 0.001698 |
| mp_or.test | RUN | 0.165606 | 0.621196 | 0.565780 | 0.001765 | 0.002014 | 0.001720 |
| mp_same.test | RUN | 0.335261 | 1.065142 | 0.884146 | 0.001684 | 0.001820 | 0.001486 |
| mp_plus.test | RUN | 0.182773 | 0.729457 | 0.688697 | 0.001586 | 0.001681 | 0.001585 |
| mp_less.test | RUN | 0.177457 | 0.604921 | 0.620182 | 0.001736 | 0.001796 | 0.001474 |
| mp_min.test | RUN | 0.171838 | 0.557071 | 0.593331 | 0.001584 | 0.001813 | 0.001693 |
| mp_max.test | RUN | 0.176819 | 0.638415 | 0.608188 | 0.001451 | 0.001814 | 0.001602 |
| mp_similar.test | RUN | 0.172356 | 0.630083 | 0.608262 | 0.001456 | 0.001626 | 0.001709 |
| mp_map_find.test | RUN | 0.202453 | 1.118724 | 0.778163 | 0.001727 | 0.001652 | 0.001785 |
| mp_map_find_2.test | RUN | 0.190491 | 0.464864 | 0.679386 | 0.001672 | 0.001613 | 0.001739 |
| mp_map_find_3.test | RUN | 0.187421 | 0.454359 | 0.687225 | 0.001529 | 0.001696 | 0.001648 |
| mp_map_find_4.test | RUN | 0.182311 | 0.422606 | 0.596833 | 0.001556 | 0.001760 | 0.001559 |
| mp_map_contains.test | RUN | 0.183026 | 0.648950 | 0.612585 | 0.001792 | 0.001927 | 0.001756 |
| mp_map_insert.test | RUN | 0.235929 | 2.149057 | 1.042150 | 0.001530 | 0.001900 | 0.001548 |
| mp_map_replace.test | RUN | 0.324606 | 2.379220 | 1.231973 | 0.001644 | 0.001900 | 0.001678 |
| mp_map_erase.test | RUN | 0.232229 | 1.841212 | 1.045887 | 0.001500 | 0.001830 | 0.001536 |
| mp_map_update.test | RUN | 0.205565 | 1.170978 | 0.792578 | 0.001526 | 0.001879 | 0.001310 |
| mp_map_update_q.test | RUN | 0.207452 | 1.200989 | 0.809196 | 0.001628 | 0.002010 | 0.001352 |
| mp_map_keys.test | RUN | 0.206530 | 1.039808 | 0.799762 | 0.001506 | 0.001887 | 0.001743 |
| mp_is_map.test | RUN | 0.188349 | 0.647695 | 0.634332 | 0.001601 | 0.001818 | 0.001383 |
| mp_bind.test | RUN | 0.228494 | 1.884559 | 0.939195 | 0.001761 | 0.001502 | 0.001780 |
| mp_bind_q.test | RUN | 0.199959 | 1.177043 | 0.753721 | 0.001652 | 0.001816 | 0.001634 |
| mp_bind_front.test | RUN | 0.198596 | 1.303588 | 0.715585 | 0.001541 | 0.001709 | 0.001558 |
| mp_bind_back.test | RUN | 0.204294 | 1.298097 | 0.745845 | 0.001571 | 0.001780 | 0.001674 |
| mp_lambda.test | RUN | 0.458026 | 3.917857 | 1.858867 | 0.001573 | 0.001410 | 0.001225 |
| mpl.test | RUN | 0.393349 | 1.006388 | 1.514656 | 0.001706 | 0.001546 | 0.001850 |
| mpl_list.test | RUN | 0.221944 | 0.787330 | 0.735565 | 0.001565 | 0.001721 | 0.001693 |
| mpl_tuple.test | RUN | 0.226049 | 0.768398 | 0.733938 | 0.001549 | 0.001464 | 0.001614 |
| version.test | RUN | 0.114669 | 0.287151 | 0.389786 | 0.001714 | 0.001717 | 0.001512 |
| mp11_version.test | RUN | 0.141846 | 0.225781 | 0.420063 | 0.001597 | 0.001503 | 0.001528 |
| list_version.test | RUN | 0.118310 | 0.286978 | 0.369624 | 0.001490 | 0.001758 | 0.001574 |
| algorithm_version.test | RUN | 0.135052 | 0.318213 | 0.399246 | 0.001584 | 0.001600 | 0.001474 |
| integral_version.test | RUN | 0.112931 | 0.283414 | 0.367448 | 0.001698 | 0.001464 | 0.001821 |
| utility_version.test | RUN | 0.117293 | 0.282756 | 0.363096 | 0.001586 | 0.001731 | 0.001622 |
| function_version.test | RUN | 0.120785 | 0.284598 | 0.386336 | 0.001488 | 0.001586 | 0.001789 |
| map_version.test | RUN | 0.131517 | 0.313578 | 0.403343 | 0.001622 | 0.001465 | 0.001322 |
| set_version.test | RUN | 0.117142 | 0.289958 | 0.389575 | 0.001569 | 0.001562 | 0.001674 |
| bind_version.test | RUN | 0.136419 | 0.315482 | 0.414681 | 0.001211 | 0.001576 | 0.001726 |
| integer_sequence_version.test | RUN | 0.115730 | 0.284220 | 0.371489 | 0.001616 | 0.001566 | 0.001274 |
| tuple_version.test | RUN | 0.128104 | 0.205965 | 0.287914 | 0.001357 | 0.001487 | 0.001533 |
| mpl_version.test | RUN | 0.101236 | 0.322488 | 0.388768 | 0.001254 | 0.001469 | 0.001275 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.010×, 1.003× | 0.991× |
| clang | 1.093× | 1.091×, 1.094× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000955s | 0.000942s | 0.000956s | byte equality observed |
| bind_version.test | 10 | 0.000957s | 0.000958s | 0.000963s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000962s | 0.000946s | 0.000980s | byte equality observed |
| function_version.test | 10 | 0.000964s | 0.000936s | 0.000979s | byte equality observed |
| integer_sequence.test | 10 | 0.000978s | 0.000949s | 0.001020s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000980s | 0.000967s | 0.000988s | byte equality observed |
| integral.test | 10 | 0.000960s | 0.000973s | 0.001008s | byte equality observed |
| integral_version.test | 10 | 0.000960s | 0.000961s | 0.001022s | byte equality observed |
| list_version.test | 10 | 0.000963s | 0.000935s | 0.000998s | byte equality observed |
| map_version.test | 10 | 0.000976s | 0.000938s | 0.001001s | byte equality observed |
| mp11_version.test | 10 | 0.000963s | 0.000952s | 0.000983s | byte equality observed |
| mp_all.test | 10 | 0.000979s | 0.000969s | 0.001004s | byte equality observed |
| mp_all_2.test | 10 | 0.000981s | 0.000989s | 0.001004s | byte equality observed |
| mp_all_of.test | 10 | 0.000981s | 0.000964s | 0.000988s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000993s | 0.000962s | 0.001009s | byte equality observed |
| mp_and.test | 10 | 0.000987s | 0.000968s | 0.000979s | byte equality observed |
| mp_any.test | 10 | 0.000983s | 0.000974s | 0.000994s | byte equality observed |
| mp_any_2.test | 10 | 0.001011s | 0.001029s | 0.000974s | byte equality observed |
| mp_any_of.test | 10 | 0.000993s | 0.000968s | 0.001001s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000994s | 0.000984s | 0.000987s | byte equality observed |
| mp_append.test | 10 | 0.000989s | 0.001004s | 0.000991s | byte equality observed |
| mp_append_2.test | 10 | 0.001021s | 0.000998s | 0.000982s | byte equality observed |
| mp_append_3.test | 10 | 0.000463s | 0.000459s | 0.000981s | byte equality observed |
| mp_append_sf.test | 10 | 0.000993s | 0.001010s | 0.000969s | byte equality observed |
| mp_apply_q.test | 10 | 0.001012s | 0.000997s | 0.000972s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000980s | 0.000997s | 0.000968s | byte equality observed |
| mp_assign.test | 10 | 0.001006s | 0.001000s | 0.000988s | byte equality observed |
| mp_assign_2.test | 10 | 0.000477s | 0.000474s | 0.000936s | byte equality observed |
| mp_at.test | 10 | 0.001005s | 0.001008s | 0.000982s | byte equality observed |
| mp_at_2.test | 7 | 0.000470s | 0.000474s | 0.000952s | byte equality observed |
| mp_at_sf.test | 10 | 0.001008s | 0.001019s | 0.000986s | byte equality observed |
| mp_back.test | 10 | 0.001003s | 0.001009s | 0.000992s | byte equality observed |
| mp_back_2.test | 10 | 0.000467s | 0.000475s | 0.000959s | byte equality observed |
| mp_bind.test | 10 | 0.000992s | 0.001002s | 0.001009s | byte equality observed |
| mp_bind_back.test | 10 | 0.000975s | 0.001032s | 0.000996s | byte equality observed |
| mp_bind_front.test | 10 | 0.000968s | 0.000986s | 0.001024s | byte equality observed |
| mp_bind_q.test | 10 | 0.000971s | 0.000997s | 0.000988s | byte equality observed |
| mp_clear.test | 10 | 0.001005s | 0.001028s | 0.000999s | byte equality observed |
| mp_clear_2.test | 10 | 0.000467s | 0.000472s | 0.000975s | byte equality observed |
| mp_compose.test | 10 | 0.000993s | 0.001007s | 0.000969s | byte equality observed |
| mp_cond.test | 10 | 0.000986s | 0.001006s | 0.000987s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001016s | 0.001005s | 0.001020s | byte equality observed |
| mp_contains.test | 10 | 0.000994s | 0.000994s | 0.000976s | byte equality observed |
| mp_copy_if.test | 10 | 0.000986s | 0.000989s | 0.000969s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000980s | 0.001016s | 0.000980s | byte equality observed |
| mp_count.test | 10 | 0.000999s | 0.000986s | 0.000992s | byte equality observed |
| mp_count_if.test | 10 | 0.000971s | 0.000983s | 0.000981s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000994s | 0.000994s | 0.001000s | byte equality observed |
| mp_defer.test | 10 | 0.000980s | 0.000986s | 0.000987s | byte equality observed |
| mp_drop.test | 10 | 0.000995s | 0.001031s | 0.000991s | byte equality observed |
| mp_drop_2.test | 10 | 0.000469s | 0.000470s | 0.000951s | byte equality observed |
| mp_empty.test | 10 | 0.000997s | 0.001014s | 0.000976s | byte equality observed |
| mp_empty_2.test | 10 | 0.000466s | 0.000473s | 0.000974s | byte equality observed |
| mp_erase.test | 10 | 0.001025s | 0.001017s | 0.001010s | byte equality observed |
| mp_erase_2.test | 10 | 0.000471s | 0.000471s | 0.000987s | byte equality observed |
| mp_eval_if.test | 10 | 0.000971s | 0.000989s | 0.001032s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000976s | 0.000973s | 0.000979s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000979s | 0.000978s | 0.000995s | byte equality observed |
| mp_eval_or.test | 10 | 0.001000s | 0.000993s | 0.001004s | byte equality observed |
| mp_fill.test | 10 | 0.000994s | 0.001019s | 0.000989s | byte equality observed |
| mp_fill_2.test | 10 | 0.000462s | 0.000468s | 0.000987s | byte equality observed |
| mp_filter.test | 10 | 0.000991s | 0.000986s | 0.000968s | byte equality observed |
| mp_find.test | 10 | 0.000983s | 0.000986s | 0.000976s | byte equality observed |
| mp_find_if.test | 10 | 0.001016s | 0.000983s | 0.000969s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001014s | 0.001041s | 0.000969s | byte equality observed |
| mp_flatten.test | 10 | 0.000978s | 0.001019s | 0.001005s | byte equality observed |
| mp_fold.test | 10 | 0.001003s | 0.000982s | 0.001010s | byte equality observed |
| mp_fold_q.test | 10 | 0.000976s | 0.000998s | 0.000999s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000979s | 0.000988s | 0.001002s | byte equality observed |
| mp_for_each.test | 10 | 0.000970s | 0.000977s | 0.001025s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000990s | 0.001008s | 0.001034s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000984s | 0.000990s | 0.001047s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000984s | 0.000965s | 0.000989s | byte equality observed |
| mp_front.test | 10 | 0.001015s | 0.000995s | 0.001008s | byte equality observed |
| mp_front_2.test | 10 | 0.000467s | 0.000474s | 0.000994s | byte equality observed |
| mp_identity.test | 10 | 0.000995s | 0.001013s | 0.001009s | byte equality observed |
| mp_if.test | 10 | 0.000979s | 0.000975s | 0.000978s | byte equality observed |
| mp_if_sf.test | 10 | 0.000982s | 0.001007s | 0.000982s | byte equality observed |
| mp_inherit.test | 10 | 0.000982s | 0.000995s | 0.000977s | byte equality observed |
| mp_insert.test | 10 | 0.000999s | 0.001027s | 0.000982s | byte equality observed |
| mp_insert_2.test | 10 | 0.000470s | 0.000465s | 0.000991s | byte equality observed |
| mp_intersperse.test | 10 | 0.000978s | 0.001003s | 0.000986s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000965s | 0.001009s | 0.000979s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000975s | 0.001009s | 0.001002s | byte equality observed |
| mp_iota.test | 10 | 0.000997s | 0.001017s | 0.001010s | byte equality observed |
| mp_iota_2.test | 10 | 0.000981s | 0.001004s | 0.000984s | byte equality observed |
| mp_is_list.test | 10 | 0.000977s | 0.000968s | 0.000985s | byte equality observed |
| mp_is_map.test | 10 | 0.001004s | 0.000981s | 0.001008s | byte equality observed |
| mp_is_set.test | 10 | 0.001007s | 0.000986s | 0.000988s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000993s | 0.000965s | 0.001008s | byte equality observed |
| mp_iterate.test | 10 | 0.001011s | 0.000985s | 0.001000s | byte equality observed |
| mp_join.test | 10 | 0.000997s | 0.000966s | 0.001001s | byte equality observed |
| mp_lambda.test | 10 | 0.001025s | 0.000991s | 0.000981s | byte equality observed |
| mp_less.test | 10 | 0.000979s | 0.000987s | 0.000982s | byte equality observed |
| mp_list_c.test | 10 | 0.000983s | 0.001022s | 0.001016s | byte equality observed |
| mp_list_v.test | 10 | 0.000470s | 0.000472s | 0.000949s | byte equality observed |
| mp_map_contains.test | 10 | 0.001007s | 0.000991s | 0.000988s | byte equality observed |
| mp_map_erase.test | 10 | 0.000979s | 0.001013s | 0.000983s | byte equality observed |
| mp_map_find.test | 10 | 0.000990s | 0.001035s | 0.000996s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000970s | 0.000995s | 0.000985s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000979s | 0.000992s | 0.000988s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000999s | 0.001042s | 0.000982s | byte equality observed |
| mp_map_insert.test | 10 | 0.000981s | 0.000986s | 0.001022s | byte equality observed |
| mp_map_keys.test | 10 | 0.000989s | 0.001004s | 0.000996s | byte equality observed |
| mp_map_replace.test | 10 | 0.000988s | 0.000993s | 0.001021s | byte equality observed |
| mp_map_update.test | 10 | 0.001007s | 0.000992s | 0.001009s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000967s | 0.001008s | 0.001014s | byte equality observed |
| mp_max.test | 10 | 0.000966s | 0.000993s | 0.001006s | byte equality observed |
| mp_max_element.test | 10 | 0.000985s | 0.001018s | 0.000969s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000470s | 0.000466s | 0.000988s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000998s | 0.001005s | 0.000986s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000461s | 0.000466s | 0.000959s | byte equality observed |
| mp_min.test | 10 | 0.000965s | 0.001019s | 0.000996s | byte equality observed |
| mp_min_element.test | 10 | 0.000972s | 0.001010s | 0.000971s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000464s | 0.000470s | 0.000970s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001000s | 0.001014s | 0.000966s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000469s | 0.000468s | 0.000984s | byte equality observed |
| mp_none_of.test | 10 | 0.000989s | 0.000991s | 0.000979s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001023s | 0.001019s | 0.000976s | byte equality observed |
| mp_not_fn.test | 10 | 0.000997s | 0.000984s | 0.000976s | byte equality observed |
| mp_nth_element.test | 10 | 0.000976s | 0.001007s | 0.000998s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000971s | 0.000985s | 0.000994s | byte equality observed |
| mp_or.test | 10 | 0.000976s | 0.001004s | 0.001002s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000964s | 0.001004s | 0.000979s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000973s | 0.000990s | 0.000996s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001001s | 0.000999s | 0.001016s | byte equality observed |
| mp_partition.test | 10 | 0.000982s | 0.000989s | 0.000980s | byte equality observed |
| mp_partition_q.test | 10 | 0.000989s | 0.001021s | 0.000985s | byte equality observed |
| mp_plus.test | 10 | 0.000975s | 0.000995s | 0.001003s | byte equality observed |
| mp_pop_back.test | 10 | 0.001014s | 0.001021s | 0.000974s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000466s | 0.000477s | 0.000990s | byte equality observed |
| mp_pop_front.test | 10 | 0.001004s | 0.001029s | 0.000979s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000476s | 0.000479s | 0.000966s | byte equality observed |
| mp_power_set.test | 10 | 0.000991s | 0.001023s | 0.000979s | byte equality observed |
| mp_product.test | 10 | 0.000993s | 0.001003s | 0.000991s | byte equality observed |
| mp_push_back.test | 10 | 0.000987s | 0.001040s | 0.000987s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000469s | 0.000459s | 0.000990s | byte equality observed |
| mp_push_front.test | 10 | 0.000990s | 0.001023s | 0.000968s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000472s | 0.000472s | 0.000963s | byte equality observed |
| mp_quote.test | 10 | 0.000990s | 0.000996s | 0.000990s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000988s | 0.001034s | 0.000997s | byte equality observed |
| mp_remove.test | 10 | 0.000991s | 0.001000s | 0.000996s | byte equality observed |
| mp_remove_if.test | 10 | 0.000988s | 0.001021s | 0.000998s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000967s | 0.000991s | 0.001001s | byte equality observed |
| mp_rename.test | 10 | 0.000998s | 0.001012s | 0.000999s | byte equality observed |
| mp_rename_2.test | 10 | 0.000473s | 0.000478s | 0.000968s | byte equality observed |
| mp_rename_v.test | 10 | 0.000474s | 0.000473s | 0.000975s | byte equality observed |
| mp_repeat.test | 10 | 0.001012s | 0.001047s | 0.000981s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000471s | 0.000475s | 0.000987s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000991s | 0.001002s | 0.001024s | byte equality observed |
| mp_replace.test | 10 | 0.000984s | 0.001003s | 0.001026s | byte equality observed |
| mp_replace_at.test | 10 | 0.000981s | 0.001001s | 0.001006s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000998s | 0.001009s | 0.000986s | byte equality observed |
| mp_replace_front.test | 10 | 0.001003s | 0.001019s | 0.000969s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000472s | 0.000470s | 0.000966s | byte equality observed |
| mp_replace_if.test | 10 | 0.000987s | 0.000992s | 0.000968s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000990s | 0.001025s | 0.000983s | byte equality observed |
| mp_replace_second.test | 10 | 0.000995s | 0.001037s | 0.000992s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000472s | 0.000460s | 0.000954s | byte equality observed |
| mp_replace_third.test | 10 | 0.000998s | 0.001006s | 0.000997s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000475s | 0.000474s | 0.000964s | byte equality observed |
| mp_reverse.test | 10 | 0.000996s | 0.000984s | 0.001007s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000981s | 0.001048s | 0.001003s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000985s | 0.001005s | 0.001003s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000968s | 0.001001s | 0.001006s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000965s | 0.000988s | 0.000996s | byte equality observed |
| mp_same.test | 10 | 0.000971s | 0.001017s | 0.001028s | byte equality observed |
| mp_second.test | 10 | 0.000987s | 0.001011s | 0.001002s | byte equality observed |
| mp_second_2.test | 10 | 0.000471s | 0.000468s | 0.000951s | byte equality observed |
| mp_set_contains.test | 10 | 0.000967s | 0.001002s | 0.001008s | byte equality observed |
| mp_set_difference.test | 10 | 0.000970s | 0.001021s | 0.000996s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000992s | 0.000988s | 0.000991s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000977s | 0.000982s | 0.001009s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000992s | 0.000995s | 0.001010s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000979s | 0.000981s | 0.001024s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000990s | 0.001004s | 0.000986s | byte equality observed |
| mp_set_union.test | 10 | 0.000983s | 0.000985s | 0.001005s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000972s | 0.000988s | 0.000978s | byte equality observed |
| mp_similar.test | 10 | 0.000993s | 0.000991s | 0.000982s | byte equality observed |
| mp_size.test | 10 | 0.000998s | 0.001007s | 0.000995s | byte equality observed |
| mp_size_2.test | 10 | 0.000470s | 0.000473s | 0.000951s | byte equality observed |
| mp_slice.test | 10 | 0.001021s | 0.001019s | 0.000991s | byte equality observed |
| mp_slice_2.test | 10 | 0.000463s | 0.000469s | 0.000986s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001022s | 0.000990s | 0.000982s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001014s | 0.000993s | 0.001006s | byte equality observed |
| mp_sort.test | 10 | 0.000975s | 0.001004s | 0.000989s | byte equality observed |
| mp_sort_q.test | 10 | 0.000963s | 0.000973s | 0.000979s | byte equality observed |
| mp_split.test | 10 | 0.001006s | 0.000980s | 0.000979s | byte equality observed |
| mp_starts_with.test | 10 | 0.000980s | 0.001011s | 0.001002s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001016s | 0.000989s | 0.000989s | byte equality observed |
| mp_take.test | 10 | 0.000997s | 0.001030s | 0.001015s | byte equality observed |
| mp_take_2.test | 10 | 0.000472s | 0.000470s | 0.000953s | byte equality observed |
| mp_third.test | 10 | 0.001011s | 0.001014s | 0.000982s | byte equality observed |
| mp_third_2.test | 10 | 0.000460s | 0.000476s | 0.000975s | byte equality observed |
| mp_transform.test | 10 | 0.001005s | 0.001027s | 0.000971s | byte equality observed |
| mp_transform_2.test | 10 | 0.000951s | 0.000966s | 0.000972s | byte equality observed |
| mp_transform_front.test | 10 | 0.000992s | 0.001014s | 0.000977s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000468s | 0.000461s | 0.000978s | byte equality observed |
| mp_transform_if.test | 10 | 0.000965s | 0.000963s | 0.000990s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000964s | 0.000974s | 0.001009s | byte equality observed |
| mp_transform_q.test | 10 | 0.001004s | 0.000990s | 0.000997s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000979s | 0.000964s | 0.000980s | byte equality observed |
| mp_transform_second.test | 10 | 0.000981s | 0.001029s | 0.000992s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000466s | 0.000473s | 0.000949s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000998s | 0.001009s | 0.000972s | byte equality observed |
| mp_transform_third.test | 10 | 0.000976s | 0.001009s | 0.000990s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000470s | 0.000472s | 0.000976s | byte equality observed |
| mp_unique.test | 10 | 0.000984s | 0.000996s | 0.000966s | byte equality observed |
| mp_unique_if.test | 10 | 0.000994s | 0.000998s | 0.001016s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001000s | 0.001007s | 0.001037s | byte equality observed |
| mp_valid.test | 10 | 0.000968s | 0.001024s | 0.001003s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000987s | 0.001020s | 0.000978s | byte equality observed |
| mp_value.test | 10 | 0.000467s | 0.000471s | 0.000961s | byte equality observed |
| mp_with_index.test | 10 | 0.001344s | 0.001334s | 0.001261s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000468s | 0.000473s | 0.000994s | byte equality observed |
| mpl.test | 10 | 0.000981s | 0.000991s | 0.001007s | byte equality observed |
| mpl_list.test | 10 | 0.000953s | 0.000997s | 0.000958s | byte equality observed |
| mpl_tuple.test | 10 | 0.000971s | 0.000997s | 0.000967s | byte equality observed |
| mpl_version.test | 10 | 0.000981s | 0.000988s | 0.000971s | byte equality observed |
| set_version.test | 10 | 0.000967s | 0.001009s | 0.000984s | byte equality observed |
| tuple_apply.test | 10 | 0.000978s | 0.001019s | 0.001025s | byte equality observed |
| tuple_for_each.test | 10 | 0.000980s | 0.000989s | 0.000987s | byte equality observed |
| tuple_transform.test | 10 | 0.000972s | 0.000985s | 0.000982s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000983s | 0.000990s | 0.000987s | byte equality observed |
| tuple_version.test | 10 | 0.000981s | 0.000981s | 0.001019s | byte equality observed |
| utility_version.test | 10 | 0.000986s | 0.000990s | 0.001002s | byte equality observed |
| version.test | 10 | 0.000994s | 0.000988s | 0.000990s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
