# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.039193 | 0.066097 | 0.111904 | — | — | — |
| complex_h.test | COMPILE | 0.159867 | 0.298452 | 0.484144 | — | — | — |
| mp_size.test | RUN | 0.174652 | 0.924823 | 0.601674 | 0.001487 | 0.001689 | 0.001654 |
| mp_size_2.test | RUN | 0.016028 | 0.036168 | 0.055046 | 0.000579 | 0.000752 | 0.001355 |
| mp_empty.test | RUN | 0.176186 | 0.595530 | 0.537428 | 0.001555 | 0.001744 | 0.001737 |
| mp_empty_2.test | RUN | 0.014794 | 0.037695 | 0.058342 | 0.000628 | 0.000740 | 0.001533 |
| mp_assign.test | RUN | 0.195593 | 1.235468 | 0.734725 | 0.001484 | 0.001734 | 0.001500 |
| mp_assign_2.test | RUN | 0.016130 | 0.036077 | 0.060517 | 0.000717 | 0.000759 | 0.001545 |
| mp_clear.test | RUN | 0.168545 | 0.538999 | 0.565573 | 0.001622 | 0.001557 | 0.001703 |
| mp_clear_2.test | RUN | 0.015114 | 0.037687 | 0.058049 | 0.000730 | 0.000677 | 0.001685 |
| mp_front.test | RUN | 0.178649 | 0.843263 | 0.600350 | 0.001612 | 0.001646 | 0.001658 |
| mp_front_2.test | RUN | 0.016362 | 0.034539 | 0.058710 | 0.000734 | 0.000617 | 0.001423 |
| mp_pop_front.test | RUN | 0.181825 | 0.887421 | 0.600225 | 0.001567 | 0.001673 | 0.001670 |
| mp_pop_front_2.test | RUN | 0.016318 | 0.034898 | 0.052792 | 0.000642 | 0.000662 | 0.001452 |
| mp_second.test | RUN | 0.174152 | 0.577822 | 0.621410 | 0.001602 | 0.001567 | 0.001725 |
| mp_second_2.test | RUN | 0.016286 | 0.036910 | 0.056249 | 0.000741 | 0.000663 | 0.001694 |
| mp_third.test | RUN | 0.164737 | 0.520243 | 0.600282 | 0.001488 | 0.001733 | 0.001355 |
| mp_third_2.test | RUN | 0.015630 | 0.037441 | 0.053624 | 0.000674 | 0.000628 | 0.001121 |
| mp_push_front.test | RUN | 0.217893 | 1.851225 | 0.950790 | 0.001548 | 0.001684 | 0.001717 |
| mp_push_front_2.test | RUN | 0.016554 | 0.035221 | 0.052205 | 0.000653 | 0.000650 | 0.001590 |
| mp_push_back.test | RUN | 0.214990 | 1.863192 | 1.018104 | 0.001613 | 0.001689 | 0.001546 |
| mp_push_back_2.test | RUN | 0.016258 | 0.038524 | 0.058574 | 0.000711 | 0.000728 | 0.001642 |
| mp_rename.test | RUN | 0.200460 | 1.704960 | 0.895434 | 0.001573 | 0.001761 | 0.001677 |
| mp_rename_2.test | RUN | 0.015594 | 0.037452 | 0.058164 | 0.000596 | 0.000745 | 0.001636 |
| mp_append.test | RUN | 0.219697 | 1.921038 | 0.951988 | 0.001635 | 0.001705 | 0.001676 |
| mp_append_2.test | RUN | 0.438350 | 4.294575 | 1.239150 | 0.001662 | 0.001740 | 0.001478 |
| mp_append_3.test | RUN | 0.014977 | 0.036851 | 0.051971 | 0.000771 | 0.000716 | 0.001629 |
| mp_append_sf.test | RUN | 0.164971 | 0.497964 | 0.527772 | 0.001760 | 0.001754 | 0.001666 |
| mp_replace_front.test | RUN | 0.195778 | 1.379840 | 0.780156 | 0.001308 | 0.001740 | 0.001415 |
| mp_replace_front_2.test | RUN | 0.016764 | 0.035260 | 0.058835 | 0.000578 | 0.000767 | 0.001749 |
| mp_replace_second.test | RUN | 0.191960 | 0.893775 | 0.721137 | 0.001416 | 0.001778 | 0.001533 |
| mp_replace_second_2.test | RUN | 0.015947 | 0.036899 | 0.052742 | 0.000700 | 0.000719 | 0.001270 |
| mp_replace_third.test | RUN | 0.187579 | 0.743335 | 0.610271 | 0.001631 | 0.001748 | 0.001699 |
| mp_replace_third_2.test | RUN | 0.015945 | 0.036274 | 0.055447 | 0.000550 | 0.000647 | 0.001587 |
| mp_apply_q.test | RUN | 0.209614 | 1.699592 | 0.889271 | 0.001748 | 0.001743 | 0.001348 |
| mp_apply_q_sf.test | RUN | 0.164391 | 0.502834 | 0.568692 | 0.001565 | 0.001659 | 0.001452 |
| mp_is_list.test | RUN | 0.170351 | 0.595416 | 0.562001 | 0.001532 | 0.001751 | 0.001468 |
| mp_list_c.test | RUN | 0.168464 | 0.711304 | 0.644570 | 0.001644 | 0.001764 | 0.001514 |
| mp_transform_front.test | RUN | 0.199259 | 1.394223 | 0.743764 | 0.001511 | 0.001780 | 0.001618 |
| mp_transform_front_2.test | RUN | 0.015217 | 0.038044 | 0.055704 | 0.000700 | 0.000708 | 0.001436 |
| mp_transform_second.test | RUN | 0.188557 | 1.196671 | 0.699165 | 0.001413 | 0.001697 | 0.001538 |
| mp_transform_second_2.test | RUN | 0.015352 | 0.035951 | 0.059086 | 0.000589 | 0.000651 | 0.001742 |
| mp_transform_third.test | RUN | 0.177322 | 0.896636 | 0.633844 | 0.001506 | 0.001268 | 0.001658 |
| mp_transform_third_2.test | RUN | 0.013980 | 0.038509 | 0.054456 | 0.000654 | 0.000724 | 0.001595 |
| mp_list_v.test | RUN | 0.015157 | 0.036528 | 0.052850 | 0.000582 | 0.000752 | 0.001668 |
| mp_rename_v.test | RUN | 0.014488 | 0.037488 | 0.050314 | 0.000604 | 0.000703 | 0.001566 |
| mp_is_value_list.test | RUN | 0.162672 | 0.379610 | 0.542805 | 0.001688 | 0.001612 | 0.001795 |
| mp_transform.test | RUN | 0.362251 | 2.902549 | 1.539227 | 0.001768 | 0.001717 | 0.001661 |
| mp_transform_2.test | RUN | 0.162038 | 0.339243 | 0.509908 | 0.001522 | 0.001770 | 0.001524 |
| mp_transform_q.test | RUN | 0.365255 | 2.744952 | 1.560418 | 0.001527 | 0.001551 | 0.001727 |
| mp_transform_q_2.test | RUN | 0.402079 | 0.906422 | 1.985639 | 0.001738 | 0.001687 | 0.001454 |
| mp_transform_sf.test | RUN | 0.179498 | 0.518827 | 0.587200 | 0.001778 | 0.001696 | 0.001811 |
| mp_transform_if.test | RUN | 0.213270 | 1.394071 | 0.864771 | 0.001682 | 0.001668 | 0.001735 |
| mp_transform_if_q.test | RUN | 0.214654 | 1.400227 | 0.881806 | 0.001606 | 0.001730 | 0.001705 |
| mp_filter.test | RUN | 0.187662 | 0.833366 | 0.665339 | 0.001501 | 0.001698 | 0.001634 |
| mp_fill.test | RUN | 0.184911 | 0.626207 | 0.614253 | 0.001698 | 0.001711 | 0.001668 |
| mp_fill_2.test | RUN | 0.027364 | 0.058139 | 0.087733 | 0.000588 | 0.000762 | 0.001642 |
| mp_count.test | RUN | 0.361619 | 1.521113 | 0.966807 | 0.001603 | 0.001723 | 0.001614 |
| mp_count_if.test | RUN | 0.366610 | 1.536483 | 1.111459 | 0.001681 | 0.001607 | 0.001343 |
| mp_count_if_q.test | RUN | 0.187471 | 0.998985 | 0.614561 | 0.001790 | 0.001658 | 0.001650 |
| mp_contains.test | RUN | 0.182371 | 0.600032 | 0.563164 | 0.001283 | 0.001632 | 0.001751 |
| mp_starts_with.test | RUN | 0.184827 | 0.609085 | 0.580787 | 0.001598 | 0.001721 | 0.001585 |
| mp_starts_with_sf.test | RUN | 0.176720 | 0.507900 | 0.543120 | 0.001487 | 0.001398 | 0.001525 |
| mp_repeat.test | RUN | 0.254857 | 2.460173 | 1.093013 | 0.001774 | 0.001766 | 0.001562 |
| mp_repeat_2.test | RUN | 0.028557 | 0.057596 | 0.097000 | 0.000711 | 0.000727 | 0.001661 |
| mp_repeat_3.test | RUN | 0.218358 | 0.352689 | 0.553523 | 0.001576 | 0.001720 | 0.001746 |
| mp_product.test | RUN | 0.206882 | 1.488662 | 0.813099 | 0.001499 | 0.001734 | 0.001789 |
| mp_drop.test | RUN | 0.220923 | 1.840681 | 0.869247 | 0.001575 | 0.001827 | 0.001522 |
| mp_drop_2.test | RUN | 0.027291 | 0.057340 | 0.097374 | 0.000583 | 0.000733 | 0.001586 |
| mp_iota.test | RUN | 0.207839 | 1.567149 | 0.768157 | 0.001673 | 0.001347 | 0.001690 |
| mp_iota_2.test | RUN | 0.222344 | 1.882697 | 0.921209 | 0.001443 | 0.001832 | 0.001615 |
| mp_at.test | RUN | 0.188003 | 0.835677 | 0.694118 | 0.001486 | 0.001750 | 0.001475 |
| mp_at_2.test | RUN | 0.029739 | 0.054356 | 0.098896 | 0.000629 | 0.000594 | 0.001650 |
| mp_at_sf.test | RUN | 0.180931 | 0.516382 | 0.541115 | 0.001608 | 0.001482 | 0.001662 |
| mp_take.test | RUN | 0.281708 | 2.433620 | 1.089061 | 0.001652 | 0.001758 | 0.001726 |
| mp_take_2.test | RUN | 0.029136 | 0.056272 | 0.085972 | 0.000792 | 0.000719 | 0.001523 |
| mp_slice.test | RUN | 0.331728 | 2.469993 | 1.411334 | 0.001625 | 0.001761 | 0.001760 |
| mp_slice_2.test | RUN | 0.028255 | 0.057530 | 0.087058 | 0.000712 | 0.000704 | 0.001717 |
| mp_replace.test | RUN | 0.217079 | 1.257564 | 0.882352 | 0.001681 | 0.001581 | 0.001672 |
| mp_replace_if.test | RUN | 0.204729 | 1.119814 | 0.829128 | 0.001852 | 0.001668 | 0.001707 |
| mp_replace_if_q.test | RUN | 0.201929 | 1.120687 | 0.813237 | 0.001614 | 0.001754 | 0.001674 |
| mp_copy_if.test | RUN | 0.209288 | 1.550270 | 0.792193 | 0.001640 | 0.001740 | 0.001610 |
| mp_copy_if_q.test | RUN | 0.213052 | 1.561293 | 0.794680 | 0.001506 | 0.001571 | 0.001748 |
| mp_remove.test | RUN | 0.206258 | 1.049479 | 0.793150 | 0.001794 | 0.001804 | 0.001648 |
| mp_remove_if.test | RUN | 0.207910 | 1.638786 | 0.830062 | 0.001608 | 0.001788 | 0.001715 |
| mp_remove_if_q.test | RUN | 0.218745 | 1.636041 | 0.845456 | 0.001594 | 0.001591 | 0.001598 |
| mp_partition.test | RUN | 0.217672 | 1.534417 | 0.892163 | 0.001680 | 0.001538 | 0.001654 |
| mp_partition_q.test | RUN | 0.213437 | 1.540714 | 0.892700 | 0.001744 | 0.001681 | 0.001650 |
| mp_sort.test | RUN | 0.204209 | 1.121423 | 0.785279 | 0.001594 | 0.001712 | 0.001627 |
| mp_sort_q.test | RUN | 0.208061 | 1.098480 | 0.799547 | 0.001571 | 0.001477 | 0.001521 |
| mp_find.test | RUN | 0.202557 | 1.195392 | 0.705018 | 0.001570 | 0.001817 | 0.001739 |
| mp_find_if.test | RUN | 0.188329 | 1.101435 | 0.646437 | 0.001646 | 0.001557 | 0.001605 |
| mp_find_if_q.test | RUN | 0.209016 | 1.235509 | 0.818585 | 0.001649 | 0.001834 | 0.001663 |
| mp_reverse.test | RUN | 0.370765 | 3.228292 | 1.481936 | 0.001639 | 0.001771 | 0.001756 |
| mp_fold.test | RUN | 0.673293 | 2.525073 | 3.773156 | 0.001614 | 0.001681 | 0.001683 |
| mp_fold_q.test | RUN | 0.201735 | 1.106135 | 0.763645 | 0.001530 | 0.001733 | 0.001693 |
| mp_fold_q_sf.test | RUN | 0.181453 | 0.539156 | 0.604910 | 0.001690 | 0.001722 | 0.001644 |
| mp_reverse_fold.test | RUN | 0.328645 | 2.413119 | 1.080548 | 0.001491 | 0.001672 | 0.001651 |
| mp_reverse_fold_q.test | RUN | 0.204677 | 1.326031 | 0.800734 | 0.001531 | 0.001851 | 0.001374 |
| mp_unique.test | RUN | 0.202167 | 1.214841 | 0.773947 | 0.001610 | 0.001736 | 0.001448 |
| mp_unique_if.test | RUN | 0.354726 | 2.505688 | 1.235160 | 0.001546 | 0.001566 | 0.001459 |
| mp_unique_if_q.test | RUN | 0.310267 | 2.449759 | 0.983177 | 0.001620 | 0.001884 | 0.001548 |
| mp_all_of.test | RUN | 0.516407 | 1.372906 | 1.347810 | 0.001712 | 0.001467 | 0.001691 |
| mp_all_of_q.test | RUN | 0.176046 | 0.610975 | 0.601346 | 0.001738 | 0.001791 | 0.001778 |
| mp_any_of.test | RUN | 0.509008 | 1.439978 | 1.277186 | 0.001524 | 0.001749 | 0.001474 |
| mp_any_of_q.test | RUN | 0.176579 | 0.603565 | 0.599927 | 0.001679 | 0.001724 | 0.001774 |
| mp_none_of.test | RUN | 0.506888 | 1.430281 | 1.268240 | 0.001316 | 0.001807 | 0.001577 |
| mp_none_of_q.test | RUN | 0.171208 | 0.606013 | 0.601154 | 0.001627 | 0.001780 | 0.001592 |
| mp_replace_at.test | RUN | 0.211247 | 1.222727 | 0.892648 | 0.001597 | 0.001705 | 0.001684 |
| mp_replace_at_c.test | RUN | 0.213332 | 1.181243 | 0.859714 | 0.001600 | 0.001668 | 0.001495 |
| mp_for_each.test | RUN | 0.213939 | 0.882284 | 0.980316 | 0.001368 | 0.001874 | 0.001724 |
| mp_insert.test | RUN | 0.307547 | 2.437832 | 1.231425 | 0.001785 | 0.001670 | 0.001558 |
| mp_insert_2.test | RUN | 0.030176 | 0.055828 | 0.096472 | 0.000699 | 0.000625 | 0.001586 |
| mp_erase.test | RUN | 0.338195 | 2.604356 | 1.453198 | 0.001706 | 0.001751 | 0.001560 |
| mp_erase_2.test | RUN | 0.029422 | 0.058810 | 0.084330 | 0.000641 | 0.000716 | 0.001632 |
| mp_with_index.test | RUN | 0.450504 | 5.318370 | 3.152217 | 0.002192 | 0.002034 | 0.001988 |
| mp_with_index_cx.test | RUN | 0.003052 | 0.018532 | 0.026361 | 0.000661 | 0.000747 | 0.001598 |
| mp_from_sequence.test | RUN | 0.211103 | 1.394802 | 0.886312 | 0.001812 | 0.001647 | 0.001505 |
| mp_from_sequence_2.test | RUN | 0.218907 | 1.621046 | 0.892823 | 0.001738 | 0.001644 | 0.001580 |
| mp_from_sequence_3.test | RUN | 0.184640 | 0.744063 | 0.672102 | 0.001520 | 0.001770 | 0.001694 |
| mp_min_element.test | RUN | 0.183287 | 0.676007 | 0.592934 | 0.001726 | 0.001760 | 0.001632 |
| mp_min_element_2.test | RUN | 0.028481 | 0.057779 | 0.097348 | 0.000640 | 0.000719 | 0.001634 |
| mp_min_element_q.test | RUN | 0.178054 | 0.652620 | 0.621352 | 0.001650 | 0.001791 | 0.001563 |
| mp_min_element_q_2.test | RUN | 0.029196 | 0.058089 | 0.091851 | 0.000679 | 0.000572 | 0.001748 |
| mp_max_element.test | RUN | 0.183581 | 0.668758 | 0.624300 | 0.001658 | 0.001799 | 0.001587 |
| mp_max_element_2.test | RUN | 0.029768 | 0.058334 | 0.092216 | 0.000593 | 0.000628 | 0.001504 |
| mp_max_element_q.test | RUN | 0.182860 | 0.677494 | 0.613871 | 0.001708 | 0.001768 | 0.001677 |
| mp_max_element_q_2.test | RUN | 0.028396 | 0.057822 | 0.091964 | 0.000696 | 0.000708 | 0.001328 |
| mp_nth_element.test | RUN | 0.196960 | 0.903250 | 0.733629 | 0.001625 | 0.001628 | 0.001654 |
| mp_nth_element_q.test | RUN | 0.202540 | 0.923161 | 0.775525 | 0.001606 | 0.001368 | 0.001695 |
| mp_back.test | RUN | 0.196002 | 0.783958 | 0.734945 | 0.001513 | 0.001614 | 0.001496 |
| mp_back_2.test | RUN | 0.029181 | 0.054665 | 0.098703 | 0.000614 | 0.000645 | 0.001611 |
| mp_pop_back.test | RUN | 0.504118 | 4.960206 | 1.407732 | 0.001557 | 0.001812 | 0.001588 |
| mp_pop_back_2.test | RUN | 0.029167 | 0.059411 | 0.087554 | 0.000768 | 0.000672 | 0.001590 |
| mp_flatten.test | RUN | 0.229035 | 1.768187 | 1.009180 | 0.001696 | 0.001745 | 0.001472 |
| mp_rotate_left.test | RUN | 0.229060 | 1.900241 | 0.964324 | 0.001728 | 0.001758 | 0.001489 |
| mp_rotate_right.test | RUN | 0.225396 | 1.903539 | 0.980601 | 0.001574 | 0.001515 | 0.001482 |
| mp_power_set.test | RUN | 0.215798 | 1.823310 | 0.970061 | 0.001707 | 0.001715 | 0.001296 |
| mp_partial_sum.test | RUN | 0.289233 | 2.411483 | 1.093871 | 0.001414 | 0.001645 | 0.001626 |
| mp_iterate.test | RUN | 0.205073 | 0.740913 | 0.792774 | 0.001661 | 0.001816 | 0.001602 |
| mp_pairwise_fold.test | RUN | 0.224608 | 1.666268 | 0.982773 | 0.001480 | 0.001848 | 0.001589 |
| mp_pairwise_fold_q.test | RUN | 0.169624 | 0.509027 | 0.609163 | 0.001672 | 0.001652 | 0.001678 |
| mp_sliding_fold.test | RUN | 0.405145 | 3.207312 | 1.816723 | 0.001810 | 0.001859 | 0.001512 |
| mp_sliding_fold_q.test | RUN | 0.411951 | 3.202086 | 1.815016 | 0.001461 | 0.001606 | 0.001740 |
| mp_intersperse.test | RUN | 0.216260 | 1.219446 | 0.889374 | 0.001628 | 0.001674 | 0.001603 |
| mp_split.test | RUN | 0.298596 | 2.321158 | 1.168404 | 0.001540 | 0.001704 | 0.001682 |
| mp_join.test | RUN | 0.233278 | 1.933042 | 1.039228 | 0.001585 | 0.001742 | 0.001612 |
| integral.test | RUN | 0.184660 | 0.872139 | 0.648160 | 0.001684 | 0.001844 | 0.001656 |
| mp_value.test | RUN | 0.012024 | 0.030512 | 0.047555 | 0.000692 | 0.000749 | 0.001445 |
| mp_identity.test | RUN | 0.176214 | 0.802978 | 0.629007 | 0.001544 | 0.001526 | 0.001702 |
| mp_inherit.test | RUN | 0.173364 | 0.578197 | 0.595343 | 0.001549 | 0.001774 | 0.001673 |
| mp_if.test | RUN | 0.177077 | 0.659384 | 0.611599 | 0.001599 | 0.001668 | 0.001745 |
| mp_if_sf.test | RUN | 0.167652 | 0.486923 | 0.505761 | 0.001698 | 0.001501 | 0.001712 |
| mp_eval_if.test | RUN | 0.175208 | 0.697193 | 0.594087 | 0.001579 | 0.001528 | 0.001495 |
| mp_eval_if_sf.test | RUN | 0.170204 | 0.508899 | 0.536006 | 0.001729 | 0.001508 | 0.001648 |
| mp_valid.test | RUN | 0.170096 | 0.507118 | 0.548767 | 0.001670 | 0.001818 | 0.001680 |
| mp_defer.test | RUN | 0.180517 | 0.837695 | 0.661704 | 0.001776 | 0.001796 | 0.001663 |
| mp_quote.test | RUN | 0.181873 | 0.846140 | 0.667319 | 0.001588 | 0.001778 | 0.001523 |
| mp_invoke_q.test | RUN | 0.194608 | 1.110499 | 0.743191 | 0.001780 | 0.001778 | 0.001724 |
| mp_invoke_q_sf.test | RUN | 0.163351 | 0.506008 | 0.562473 | 0.001601 | 0.001752 | 0.001332 |
| mp_quote_trait.test | RUN | 0.175780 | 0.927363 | 0.612114 | 0.001743 | 0.001799 | 0.001784 |
| mp_cond.test | RUN | 0.171994 | 0.573731 | 0.577784 | 0.001668 | 0.001668 | 0.001484 |
| mp_cond_sf.test | RUN | 0.163128 | 0.513998 | 0.531534 | 0.001712 | 0.001624 | 0.001596 |
| mp_not_fn.test | RUN | 0.164194 | 0.492232 | 0.540920 | 0.001542 | 0.001689 | 0.001247 |
| mp_eval_if_not.test | RUN | 0.176023 | 0.702198 | 0.612806 | 0.001598 | 0.001622 | 0.001650 |
| mp_eval_or.test | RUN | 0.167443 | 0.380888 | 0.558684 | 0.001584 | 0.001704 | 0.001503 |
| mp_compose.test | RUN | 0.183156 | 1.164913 | 0.724919 | 0.001656 | 0.001404 | 0.001758 |
| mp_valid_and_true.test | RUN | 0.168549 | 0.604697 | 0.584643 | 0.001415 | 0.001857 | 0.001569 |
| mp_compose_sf.test | COMPILE | 0.042664 | 0.072175 | 0.115060 | — | — | — |
| integer_sequence.test | RUN | 0.202814 | 1.124257 | 0.800093 | 0.001690 | 0.001658 | 0.001527 |
| tuple_for_each.test | RUN | 0.174718 | 0.432973 | 0.578473 | 0.001614 | 0.001554 | 0.001725 |
| tuple_for_each_cx.test | COMPILE | 0.032307 | 0.063803 | 0.102122 | — | — | — |
| tuple_apply.test | RUN | 0.174925 | 0.432290 | 0.589474 | 0.001542 | 0.001595 | 0.001557 |
| tuple_apply_cx.test | COMPILE | 0.048017 | 0.084116 | 0.151051 | — | — | — |
| construct_from_tuple.test | RUN | 0.173042 | 0.458703 | 0.589041 | 0.001585 | 0.001628 | 0.001771 |
| construct_from_tuple_cx.test | COMPILE | 0.047991 | 0.089953 | 0.131402 | — | — | — |
| tuple_transform.test | RUN | 0.281946 | 0.933860 | 1.173620 | 0.001753 | 0.001584 | 0.001561 |
| tuple_transform_2.test | RUN | 0.241945 | 0.696088 | 1.089254 | 0.001481 | 0.001594 | 0.001677 |
| tuple_transform_cx.test | COMPILE | 0.043551 | 0.086841 | 0.136876 | — | — | — |
| mp_set_contains.test | RUN | 0.176703 | 0.606602 | 0.623948 | 0.001675 | 0.001374 | 0.001708 |
| mp_set_push_back.test | RUN | 0.228961 | 1.823823 | 0.996461 | 0.001751 | 0.001740 | 0.001653 |
| mp_set_push_front.test | RUN | 0.274467 | 2.191553 | 1.126273 | 0.001721 | 0.001713 | 0.001503 |
| mp_is_set.test | RUN | 0.181339 | 0.604635 | 0.622648 | 0.001616 | 0.001721 | 0.001692 |
| mp_set_union.test | RUN | 0.224500 | 1.549669 | 0.908043 | 0.001678 | 0.001820 | 0.001496 |
| mp_set_union_sf.test | RUN | 0.175777 | 0.482352 | 0.570319 | 0.001604 | 0.001756 | 0.001445 |
| mp_set_difference.test | RUN | 0.199106 | 1.217015 | 0.798132 | 0.001580 | 0.001736 | 0.001309 |
| mp_set_difference_sf.test | RUN | 0.169656 | 0.482973 | 0.553277 | 0.001566 | 0.001693 | 0.001574 |
| mp_set_intersection.test | RUN | 0.196556 | 1.185365 | 0.767657 | 0.001686 | 0.001722 | 0.001678 |
| mp_set_intersection_sf.test | RUN | 0.165330 | 0.491668 | 0.555682 | 0.001712 | 0.001707 | 0.001568 |
| mp_all.test | RUN | 0.175316 | 0.605712 | 0.613522 | 0.001735 | 0.001542 | 0.001611 |
| mp_all_2.test | RUN | 0.528839 | 1.287415 | 1.354355 | 0.001802 | 0.001860 | 0.001448 |
| mp_and.test | RUN | 0.175646 | 0.575677 | 0.572065 | 0.001732 | 0.001704 | 0.001412 |
| mp_any.test | RUN | 0.175425 | 0.597023 | 0.606797 | 0.001546 | 0.001849 | 0.001728 |
| mp_any_2.test | RUN | 0.540350 | 1.286143 | 1.296080 | 0.001489 | 0.001786 | 0.001528 |
| mp_or.test | RUN | 0.179467 | 0.570690 | 0.554734 | 0.001813 | 0.001824 | 0.001516 |
| mp_same.test | RUN | 0.336753 | 0.995173 | 0.885020 | 0.001578 | 0.001498 | 0.001879 |
| mp_plus.test | RUN | 0.191904 | 0.682690 | 0.674988 | 0.001514 | 0.001632 | 0.001519 |
| mp_less.test | RUN | 0.173391 | 0.601081 | 0.611042 | 0.001716 | 0.001583 | 0.001403 |
| mp_min.test | RUN | 0.169993 | 0.558392 | 0.591341 | 0.001525 | 0.001696 | 0.001454 |
| mp_max.test | RUN | 0.173428 | 0.589330 | 0.606932 | 0.001526 | 0.001355 | 0.001358 |
| mp_similar.test | RUN | 0.173402 | 0.580967 | 0.604343 | 0.001552 | 0.001720 | 0.001708 |
| mp_map_find.test | RUN | 0.199535 | 1.080181 | 0.784419 | 0.001812 | 0.001479 | 0.001625 |
| mp_map_find_2.test | RUN | 0.187820 | 0.449002 | 0.648605 | 0.001671 | 0.001712 | 0.001525 |
| mp_map_find_3.test | RUN | 0.190009 | 0.425563 | 0.645208 | 0.001554 | 0.001760 | 0.001537 |
| mp_map_find_4.test | RUN | 0.178720 | 0.401122 | 0.600848 | 0.001492 | 0.001661 | 0.001660 |
| mp_map_contains.test | RUN | 0.176258 | 0.603838 | 0.604234 | 0.001762 | 0.001829 | 0.001669 |
| mp_map_insert.test | RUN | 0.234689 | 2.022065 | 1.056995 | 0.001630 | 0.001736 | 0.001607 |
| mp_map_replace.test | RUN | 0.294814 | 2.291400 | 1.214756 | 0.001634 | 0.001742 | 0.001432 |
| mp_map_erase.test | RUN | 0.220656 | 1.710548 | 1.025066 | 0.001545 | 0.001738 | 0.001508 |
| mp_map_update.test | RUN | 0.203908 | 1.115381 | 0.807862 | 0.001684 | 0.001704 | 0.001480 |
| mp_map_update_q.test | RUN | 0.204295 | 1.123297 | 0.798905 | 0.001710 | 0.001580 | 0.001516 |
| mp_map_keys.test | RUN | 0.200877 | 1.008738 | 0.775099 | 0.001555 | 0.001647 | 0.001689 |
| mp_is_map.test | RUN | 0.185037 | 0.606851 | 0.637157 | 0.001482 | 0.001497 | 0.001387 |
| mp_bind.test | RUN | 0.219334 | 1.791454 | 0.931455 | 0.001764 | 0.001802 | 0.001632 |
| mp_bind_q.test | RUN | 0.202438 | 1.111897 | 0.741935 | 0.001610 | 0.001575 | 0.001482 |
| mp_bind_front.test | RUN | 0.190573 | 1.211384 | 0.743339 | 0.001524 | 0.001639 | 0.001423 |
| mp_bind_back.test | RUN | 0.201558 | 1.223922 | 0.745315 | 0.001625 | 0.001612 | 0.001500 |
| mp_lambda.test | RUN | 0.411555 | 3.647091 | 1.870305 | 0.001666 | 0.001304 | 0.001487 |
| mpl.test | RUN | 0.372507 | 0.966398 | 1.511143 | 0.001569 | 0.001653 | 0.001455 |
| mpl_list.test | RUN | 0.222282 | 0.743027 | 0.726410 | 0.001550 | 0.001590 | 0.001622 |
| mpl_tuple.test | RUN | 0.226666 | 0.758091 | 0.723988 | 0.001718 | 0.001697 | 0.001572 |
| version.test | RUN | 0.114763 | 0.263140 | 0.380313 | 0.001670 | 0.001648 | 0.001516 |
| mp11_version.test | RUN | 0.142230 | 0.320308 | 0.441250 | 0.001560 | 0.001630 | 0.001554 |
| list_version.test | RUN | 0.117238 | 0.274299 | 0.379240 | 0.001570 | 0.001503 | 0.001538 |
| algorithm_version.test | RUN | 0.134098 | 0.295578 | 0.418193 | 0.001576 | 0.001608 | 0.001560 |
| integral_version.test | RUN | 0.114877 | 0.274729 | 0.368363 | 0.001622 | 0.001692 | 0.001622 |
| utility_version.test | RUN | 0.115909 | 0.282502 | 0.359608 | 0.001526 | 0.001505 | 0.001306 |
| function_version.test | RUN | 0.119323 | 0.280375 | 0.371609 | 0.001588 | 0.001524 | 0.001644 |
| map_version.test | RUN | 0.131454 | 0.305060 | 0.424720 | 0.001676 | 0.001738 | 0.001621 |
| set_version.test | RUN | 0.121526 | 0.279048 | 0.399946 | 0.001680 | 0.001366 | 0.001465 |
| bind_version.test | RUN | 0.133425 | 0.294643 | 0.389109 | 0.001642 | 0.001544 | 0.001410 |
| integer_sequence_version.test | RUN | 0.117945 | 0.272657 | 0.295515 | 0.001283 | 0.001594 | 0.001240 |
| tuple_version.test | RUN | 0.133163 | 0.303167 | 0.339370 | 0.001347 | 0.001592 | 0.001205 |
| mpl_version.test | RUN | 0.103459 | 0.227354 | 0.358409 | 0.001245 | 0.001786 | 0.001172 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.005×, 1.003× | 1.004× |
| clang | 1.079× | 1.083×, 1.075× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000938s | 0.000947s | 0.000956s | byte equality observed |
| bind_version.test | 10 | 0.000946s | 0.000924s | 0.000941s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000952s | 0.000935s | 0.000971s | byte equality observed |
| function_version.test | 10 | 0.000938s | 0.000947s | 0.000993s | byte equality observed |
| integer_sequence.test | 10 | 0.000937s | 0.000977s | 0.001002s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000939s | 0.000979s | 0.001008s | byte equality observed |
| integral.test | 10 | 0.000952s | 0.000956s | 0.000993s | byte equality observed |
| integral_version.test | 10 | 0.000941s | 0.000978s | 0.000975s | byte equality observed |
| list_version.test | 10 | 0.000974s | 0.000969s | 0.000962s | byte equality observed |
| map_version.test | 10 | 0.000986s | 0.000971s | 0.000982s | byte equality observed |
| mp11_version.test | 10 | 0.000962s | 0.000961s | 0.000975s | byte equality observed |
| mp_all.test | 10 | 0.001031s | 0.001005s | 0.001006s | byte equality observed |
| mp_all_2.test | 10 | 0.001001s | 0.001010s | 0.000968s | byte equality observed |
| mp_all_of.test | 10 | 0.000964s | 0.000984s | 0.000995s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000981s | 0.000976s | 0.000994s | byte equality observed |
| mp_and.test | 10 | 0.000999s | 0.001005s | 0.000992s | byte equality observed |
| mp_any.test | 10 | 0.000988s | 0.000985s | 0.001000s | byte equality observed |
| mp_any_2.test | 10 | 0.000993s | 0.000971s | 0.001001s | byte equality observed |
| mp_any_of.test | 10 | 0.000980s | 0.001046s | 0.000983s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000984s | 0.000986s | 0.001012s | byte equality observed |
| mp_append.test | 10 | 0.001011s | 0.001004s | 0.000994s | byte equality observed |
| mp_append_2.test | 10 | 0.001014s | 0.000993s | 0.000967s | byte equality observed |
| mp_append_3.test | 10 | 0.000472s | 0.000477s | 0.000961s | byte equality observed |
| mp_append_sf.test | 10 | 0.000997s | 0.000991s | 0.000980s | byte equality observed |
| mp_apply_q.test | 10 | 0.001010s | 0.001032s | 0.000995s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000992s | 0.000992s | 0.001004s | byte equality observed |
| mp_assign.test | 10 | 0.000987s | 0.001057s | 0.000973s | byte equality observed |
| mp_assign_2.test | 10 | 0.000474s | 0.000472s | 0.000955s | byte equality observed |
| mp_at.test | 10 | 0.001009s | 0.001027s | 0.000968s | byte equality observed |
| mp_at_2.test | 10 | 0.000471s | 0.000472s | 0.000957s | byte equality observed |
| mp_at_sf.test | 10 | 0.000978s | 0.001001s | 0.000990s | byte equality observed |
| mp_back.test | 10 | 0.000980s | 0.001016s | 0.000973s | byte equality observed |
| mp_back_2.test | 10 | 0.000476s | 0.000467s | 0.000996s | byte equality observed |
| mp_bind.test | 10 | 0.001005s | 0.001007s | 0.000974s | byte equality observed |
| mp_bind_back.test | 10 | 0.001008s | 0.000981s | 0.000989s | byte equality observed |
| mp_bind_front.test | 10 | 0.000974s | 0.000988s | 0.000997s | byte equality observed |
| mp_bind_q.test | 10 | 0.000977s | 0.000980s | 0.001006s | byte equality observed |
| mp_clear.test | 10 | 0.001001s | 0.001001s | 0.000974s | byte equality observed |
| mp_clear_2.test | 10 | 0.000472s | 0.000469s | 0.000977s | byte equality observed |
| mp_compose.test | 10 | 0.000977s | 0.000971s | 0.000982s | byte equality observed |
| mp_cond.test | 10 | 0.000987s | 0.000980s | 0.001028s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000990s | 0.000972s | 0.000973s | byte equality observed |
| mp_contains.test | 10 | 0.000994s | 0.001022s | 0.000972s | byte equality observed |
| mp_copy_if.test | 10 | 0.000981s | 0.001017s | 0.000996s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001002s | 0.001002s | 0.000954s | byte equality observed |
| mp_count.test | 10 | 0.000996s | 0.000983s | 0.000961s | byte equality observed |
| mp_count_if.test | 10 | 0.001003s | 0.000989s | 0.000978s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000989s | 0.000992s | 0.000973s | byte equality observed |
| mp_defer.test | 10 | 0.000973s | 0.001005s | 0.000974s | byte equality observed |
| mp_drop.test | 10 | 0.001004s | 0.001030s | 0.000996s | byte equality observed |
| mp_drop_2.test | 10 | 0.000475s | 0.000468s | 0.000929s | byte equality observed |
| mp_empty.test | 10 | 0.000988s | 0.000998s | 0.000977s | byte equality observed |
| mp_empty_2.test | 10 | 0.000469s | 0.000467s | 0.000961s | byte equality observed |
| mp_erase.test | 10 | 0.000998s | 0.000991s | 0.000969s | byte equality observed |
| mp_erase_2.test | 10 | 0.000467s | 0.000479s | 0.000969s | byte equality observed |
| mp_eval_if.test | 10 | 0.000990s | 0.000988s | 0.000970s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000979s | 0.000996s | 0.000957s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000970s | 0.000993s | 0.000979s | byte equality observed |
| mp_eval_or.test | 10 | 0.000986s | 0.001013s | 0.000980s | byte equality observed |
| mp_fill.test | 10 | 0.000994s | 0.001020s | 0.000972s | byte equality observed |
| mp_fill_2.test | 10 | 0.000472s | 0.000469s | 0.000976s | byte equality observed |
| mp_filter.test | 10 | 0.000983s | 0.000994s | 0.000969s | byte equality observed |
| mp_find.test | 10 | 0.001003s | 0.000990s | 0.000992s | byte equality observed |
| mp_find_if.test | 10 | 0.000979s | 0.001041s | 0.001007s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000972s | 0.001005s | 0.000985s | byte equality observed |
| mp_flatten.test | 10 | 0.000973s | 0.000997s | 0.000992s | byte equality observed |
| mp_fold.test | 10 | 0.001030s | 0.001031s | 0.000968s | byte equality observed |
| mp_fold_q.test | 10 | 0.000981s | 0.001033s | 0.000975s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000963s | 0.000993s | 0.000988s | byte equality observed |
| mp_for_each.test | 10 | 0.000989s | 0.000968s | 0.000966s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001000s | 0.000984s | 0.001020s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000979s | 0.000994s | 0.001018s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001007s | 0.000984s | 0.000992s | byte equality observed |
| mp_front.test | 10 | 0.000997s | 0.000995s | 0.000975s | byte equality observed |
| mp_front_2.test | 10 | 0.000467s | 0.000469s | 0.000989s | byte equality observed |
| mp_identity.test | 10 | 0.000963s | 0.000982s | 0.000976s | byte equality observed |
| mp_if.test | 10 | 0.000986s | 0.001018s | 0.001018s | byte equality observed |
| mp_if_sf.test | 10 | 0.000974s | 0.000991s | 0.001030s | byte equality observed |
| mp_inherit.test | 10 | 0.001004s | 0.001004s | 0.000986s | byte equality observed |
| mp_insert.test | 10 | 0.001002s | 0.001015s | 0.000992s | byte equality observed |
| mp_insert_2.test | 10 | 0.000463s | 0.000476s | 0.000973s | byte equality observed |
| mp_intersperse.test | 10 | 0.000989s | 0.001019s | 0.000979s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001001s | 0.000985s | 0.001010s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000991s | 0.000974s | 0.000970s | byte equality observed |
| mp_iota.test | 10 | 0.000970s | 0.000982s | 0.001008s | byte equality observed |
| mp_iota_2.test | 10 | 0.000967s | 0.000978s | 0.000972s | byte equality observed |
| mp_is_list.test | 10 | 0.000961s | 0.000981s | 0.000959s | byte equality observed |
| mp_is_map.test | 10 | 0.000966s | 0.000970s | 0.000964s | byte equality observed |
| mp_is_set.test | 10 | 0.000967s | 0.000969s | 0.000960s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000968s | 0.001009s | 0.000953s | byte equality observed |
| mp_iterate.test | 10 | 0.000976s | 0.000973s | 0.000981s | byte equality observed |
| mp_join.test | 10 | 0.000979s | 0.001001s | 0.000998s | byte equality observed |
| mp_lambda.test | 10 | 0.001019s | 0.001002s | 0.000967s | byte equality observed |
| mp_less.test | 10 | 0.000977s | 0.000995s | 0.001007s | byte equality observed |
| mp_list_c.test | 10 | 0.001001s | 0.000987s | 0.000973s | byte equality observed |
| mp_list_v.test | 10 | 0.000467s | 0.000461s | 0.000969s | byte equality observed |
| mp_map_contains.test | 10 | 0.001009s | 0.001009s | 0.000991s | byte equality observed |
| mp_map_erase.test | 10 | 0.000991s | 0.000969s | 0.000999s | byte equality observed |
| mp_map_find.test | 10 | 0.000974s | 0.000988s | 0.000989s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000992s | 0.001004s | 0.000981s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001008s | 0.000999s | 0.000995s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000971s | 0.000981s | 0.000974s | byte equality observed |
| mp_map_insert.test | 10 | 0.000975s | 0.000994s | 0.000968s | byte equality observed |
| mp_map_keys.test | 10 | 0.000983s | 0.000978s | 0.000974s | byte equality observed |
| mp_map_replace.test | 10 | 0.001010s | 0.000990s | 0.000978s | byte equality observed |
| mp_map_update.test | 10 | 0.001007s | 0.001004s | 0.000996s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001006s | 0.001020s | 0.000974s | byte equality observed |
| mp_max.test | 10 | 0.000981s | 0.000986s | 0.000952s | byte equality observed |
| mp_max_element.test | 10 | 0.001003s | 0.001001s | 0.000967s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000464s | 0.000465s | 0.000977s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000997s | 0.001007s | 0.000969s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000467s | 0.000471s | 0.000965s | byte equality observed |
| mp_min.test | 10 | 0.000974s | 0.000991s | 0.000963s | byte equality observed |
| mp_min_element.test | 10 | 0.000978s | 0.000988s | 0.000957s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000466s | 0.000468s | 0.000966s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000993s | 0.000989s | 0.000964s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000469s | 0.000474s | 0.000975s | byte equality observed |
| mp_none_of.test | 10 | 0.000978s | 0.000973s | 0.000977s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000981s | 0.000992s | 0.000972s | byte equality observed |
| mp_not_fn.test | 10 | 0.000976s | 0.000970s | 0.001019s | byte equality observed |
| mp_nth_element.test | 10 | 0.000986s | 0.000970s | 0.001015s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000956s | 0.000983s | 0.000987s | byte equality observed |
| mp_or.test | 10 | 0.000975s | 0.000998s | 0.000998s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000995s | 0.000998s | 0.000981s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000972s | 0.001018s | 0.000995s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001013s | 0.001013s | 0.000994s | byte equality observed |
| mp_partition.test | 10 | 0.000998s | 0.001019s | 0.000984s | byte equality observed |
| mp_partition_q.test | 10 | 0.000971s | 0.001012s | 0.000995s | byte equality observed |
| mp_plus.test | 10 | 0.000999s | 0.000992s | 0.000966s | byte equality observed |
| mp_pop_back.test | 10 | 0.001011s | 0.001010s | 0.000983s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000466s | 0.000466s | 0.000944s | byte equality observed |
| mp_pop_front.test | 10 | 0.001006s | 0.000996s | 0.000972s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000466s | 0.000465s | 0.000974s | byte equality observed |
| mp_power_set.test | 10 | 0.000983s | 0.000968s | 0.000977s | byte equality observed |
| mp_product.test | 10 | 0.000974s | 0.001006s | 0.000990s | byte equality observed |
| mp_push_back.test | 10 | 0.001009s | 0.001013s | 0.000993s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000467s | 0.000458s | 0.000987s | byte equality observed |
| mp_push_front.test | 10 | 0.000990s | 0.001006s | 0.000984s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000466s | 0.000471s | 0.000940s | byte equality observed |
| mp_quote.test | 10 | 0.000979s | 0.001008s | 0.000971s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000998s | 0.000985s | 0.001007s | byte equality observed |
| mp_remove.test | 10 | 0.000985s | 0.000997s | 0.000997s | byte equality observed |
| mp_remove_if.test | 10 | 0.001012s | 0.001012s | 0.000997s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000987s | 0.001006s | 0.000976s | byte equality observed |
| mp_rename.test | 10 | 0.000990s | 0.001002s | 0.000981s | byte equality observed |
| mp_rename_2.test | 10 | 0.000478s | 0.000480s | 0.000982s | byte equality observed |
| mp_rename_v.test | 10 | 0.000470s | 0.000475s | 0.000968s | byte equality observed |
| mp_repeat.test | 10 | 0.001012s | 0.001021s | 0.000993s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000474s | 0.000469s | 0.000972s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000991s | 0.000963s | 0.001013s | byte equality observed |
| mp_replace.test | 10 | 0.000995s | 0.000989s | 0.000997s | byte equality observed |
| mp_replace_at.test | 10 | 0.001007s | 0.001009s | 0.000985s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001001s | 0.000996s | 0.001031s | byte equality observed |
| mp_replace_front.test | 10 | 0.001007s | 0.000993s | 0.000968s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000473s | 0.000470s | 0.000980s | byte equality observed |
| mp_replace_if.test | 10 | 0.000989s | 0.001002s | 0.000969s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000994s | 0.001015s | 0.000978s | byte equality observed |
| mp_replace_second.test | 10 | 0.001000s | 0.001004s | 0.000987s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000473s | 0.000468s | 0.000950s | byte equality observed |
| mp_replace_third.test | 10 | 0.001000s | 0.000991s | 0.000984s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000469s | 0.000470s | 0.000960s | byte equality observed |
| mp_reverse.test | 10 | 0.001008s | 0.001001s | 0.000990s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001028s | 0.000977s | 0.000995s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000981s | 0.000971s | 0.000995s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000975s | 0.001002s | 0.000975s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000976s | 0.000977s | 0.000974s | byte equality observed |
| mp_same.test | 10 | 0.000973s | 0.000991s | 0.001010s | byte equality observed |
| mp_second.test | 10 | 0.000994s | 0.000999s | 0.000955s | byte equality observed |
| mp_second_2.test | 10 | 0.000470s | 0.000461s | 0.000939s | byte equality observed |
| mp_set_contains.test | 10 | 0.000996s | 0.001000s | 0.001009s | byte equality observed |
| mp_set_difference.test | 10 | 0.000989s | 0.001011s | 0.000963s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000994s | 0.001011s | 0.001020s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000988s | 0.000979s | 0.000987s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000982s | 0.000977s | 0.001019s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001012s | 0.000982s | 0.000993s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000999s | 0.001002s | 0.000949s | byte equality observed |
| mp_set_union.test | 10 | 0.000990s | 0.000980s | 0.000954s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000972s | 0.000986s | 0.000958s | byte equality observed |
| mp_similar.test | 10 | 0.001012s | 0.000996s | 0.000950s | byte equality observed |
| mp_size.test | 10 | 0.000993s | 0.000990s | 0.000971s | byte equality observed |
| mp_size_2.test | 10 | 0.000474s | 0.000463s | 0.000957s | byte equality observed |
| mp_slice.test | 10 | 0.001011s | 0.001005s | 0.000972s | byte equality observed |
| mp_slice_2.test | 10 | 0.000467s | 0.000469s | 0.000992s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001035s | 0.001018s | 0.000981s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000993s | 0.000989s | 0.000991s | byte equality observed |
| mp_sort.test | 10 | 0.000995s | 0.000989s | 0.000984s | byte equality observed |
| mp_sort_q.test | 10 | 0.000982s | 0.000984s | 0.000984s | byte equality observed |
| mp_split.test | 10 | 0.001023s | 0.000984s | 0.000985s | byte equality observed |
| mp_starts_with.test | 10 | 0.000994s | 0.000988s | 0.000995s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001006s | 0.000994s | 0.000956s | byte equality observed |
| mp_take.test | 10 | 0.000997s | 0.000975s | 0.000978s | byte equality observed |
| mp_take_2.test | 10 | 0.000468s | 0.000466s | 0.000977s | byte equality observed |
| mp_third.test | 10 | 0.001011s | 0.000973s | 0.000978s | byte equality observed |
| mp_third_2.test | 10 | 0.000470s | 0.000462s | 0.000950s | byte equality observed |
| mp_transform.test | 10 | 0.000999s | 0.000986s | 0.000986s | byte equality observed |
| mp_transform_2.test | 10 | 0.000966s | 0.000958s | 0.000961s | byte equality observed |
| mp_transform_front.test | 10 | 0.000995s | 0.000993s | 0.000965s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000470s | 0.000463s | 0.000974s | byte equality observed |
| mp_transform_if.test | 10 | 0.000986s | 0.000992s | 0.000994s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000999s | 0.000970s | 0.000985s | byte equality observed |
| mp_transform_q.test | 10 | 0.001023s | 0.001006s | 0.001000s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001005s | 0.000966s | 0.001010s | byte equality observed |
| mp_transform_second.test | 10 | 0.000985s | 0.001000s | 0.000983s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000472s | 0.000463s | 0.000980s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000971s | 0.000979s | 0.000971s | byte equality observed |
| mp_transform_third.test | 10 | 0.000990s | 0.000996s | 0.000971s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000469s | 0.000468s | 0.000957s | byte equality observed |
| mp_unique.test | 10 | 0.000990s | 0.000997s | 0.000968s | byte equality observed |
| mp_unique_if.test | 10 | 0.000998s | 0.000985s | 0.000967s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001033s | 0.001003s | 0.000973s | byte equality observed |
| mp_valid.test | 10 | 0.000984s | 0.001014s | 0.000978s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001000s | 0.001001s | 0.000965s | byte equality observed |
| mp_value.test | 10 | 0.000464s | 0.000480s | 0.000961s | byte equality observed |
| mp_with_index.test | 10 | 0.001352s | 0.001297s | 0.001246s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000465s | 0.000464s | 0.000956s | byte equality observed |
| mpl.test | 10 | 0.000983s | 0.000974s | 0.000968s | byte equality observed |
| mpl_list.test | 10 | 0.000984s | 0.000988s | 0.000969s | byte equality observed |
| mpl_tuple.test | 10 | 0.000979s | 0.000989s | 0.001007s | byte equality observed |
| mpl_version.test | 10 | 0.000984s | 0.000974s | 0.000969s | byte equality observed |
| set_version.test | 10 | 0.000982s | 0.000992s | 0.000981s | byte equality observed |
| tuple_apply.test | 10 | 0.000993s | 0.000993s | 0.000967s | byte equality observed |
| tuple_for_each.test | 10 | 0.000977s | 0.000984s | 0.000990s | byte equality observed |
| tuple_transform.test | 10 | 0.000978s | 0.000975s | 0.000992s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000971s | 0.000985s | 0.000964s | byte equality observed |
| tuple_version.test | 10 | 0.000957s | 0.001023s | 0.000981s | byte equality observed |
| utility_version.test | 10 | 0.000964s | 0.000986s | 0.000978s | byte equality observed |
| version.test | 10 | 0.000977s | 0.000976s | 0.001015s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
