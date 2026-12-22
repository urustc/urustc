# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.039121 | 0.070531 | 0.126777 | — | — | — |
| complex_h.test | COMPILE | 0.154903 | 0.305568 | 0.469768 | — | — | — |
| mp_size.test | RUN | 0.179705 | 0.935303 | 0.574467 | 0.001770 | 0.001670 | 0.001359 |
| mp_size_2.test | RUN | 0.015896 | 0.034443 | 0.055678 | 0.000677 | 0.000743 | 0.001494 |
| mp_empty.test | RUN | 0.168489 | 0.597524 | 0.559267 | 0.001575 | 0.001731 | 0.001592 |
| mp_empty_2.test | RUN | 0.016281 | 0.037958 | 0.059581 | 0.000577 | 0.000702 | 0.001597 |
| mp_assign.test | RUN | 0.193012 | 1.215167 | 0.733803 | 0.001409 | 0.001727 | 0.001300 |
| mp_assign_2.test | RUN | 0.016553 | 0.035925 | 0.057411 | 0.000713 | 0.000745 | 0.001360 |
| mp_clear.test | RUN | 0.169255 | 0.541915 | 0.540643 | 0.001563 | 0.001612 | 0.001530 |
| mp_clear_2.test | RUN | 0.016041 | 0.038462 | 0.059248 | 0.000642 | 0.000609 | 0.001706 |
| mp_front.test | RUN | 0.181725 | 0.848516 | 0.623763 | 0.001908 | 0.001753 | 0.001580 |
| mp_front_2.test | RUN | 0.016066 | 0.034070 | 0.058409 | 0.000612 | 0.000675 | 0.001466 |
| mp_pop_front.test | RUN | 0.177506 | 0.901194 | 0.619569 | 0.001486 | 0.001644 | 0.001802 |
| mp_pop_front_2.test | RUN | 0.015357 | 0.036375 | 0.055431 | 0.000598 | 0.000689 | 0.001688 |
| mp_second.test | RUN | 0.173465 | 0.579933 | 0.570464 | 0.001465 | 0.001516 | 0.001304 |
| mp_second_2.test | RUN | 0.016464 | 0.036138 | 0.059077 | 0.000598 | 0.000703 | 0.001658 |
| mp_third.test | RUN | 0.169923 | 0.527700 | 0.568742 | 0.001575 | 0.001531 | 0.001492 |
| mp_third_2.test | RUN | 0.016328 | 0.038324 | 0.055429 | 0.000716 | 0.000644 | 0.001363 |
| mp_push_front.test | RUN | 0.225082 | 1.858052 | 0.937715 | 0.001447 | 0.001678 | 0.001627 |
| mp_push_front_2.test | RUN | 0.016010 | 0.036193 | 0.060053 | 0.000679 | 0.000681 | 0.001596 |
| mp_push_back.test | RUN | 0.222534 | 1.858090 | 1.010791 | 0.001605 | 0.001649 | 0.001681 |
| mp_push_back_2.test | RUN | 0.015662 | 0.035402 | 0.055495 | 0.000736 | 0.000718 | 0.001612 |
| mp_rename.test | RUN | 0.209808 | 1.716702 | 0.898587 | 0.001752 | 0.001670 | 0.001646 |
| mp_rename_2.test | RUN | 0.015941 | 0.037669 | 0.056161 | 0.000631 | 0.000811 | 0.001657 |
| mp_append.test | RUN | 0.221641 | 1.941110 | 0.890992 | 0.001678 | 0.001756 | 0.001722 |
| mp_append_2.test | RUN | 0.493283 | 4.314503 | 1.218395 | 0.001558 | 0.001812 | 0.001330 |
| mp_append_3.test | RUN | 0.015379 | 0.036301 | 0.059016 | 0.000628 | 0.000689 | 0.001560 |
| mp_append_sf.test | RUN | 0.174919 | 0.503690 | 0.570560 | 0.001541 | 0.001672 | 0.001564 |
| mp_replace_front.test | RUN | 0.198916 | 1.377201 | 0.737874 | 0.001526 | 0.001558 | 0.001538 |
| mp_replace_front_2.test | RUN | 0.016026 | 0.036450 | 0.059150 | 0.000616 | 0.000730 | 0.001348 |
| mp_replace_second.test | RUN | 0.199489 | 0.891106 | 0.713222 | 0.001482 | 0.001580 | 0.001622 |
| mp_replace_second_2.test | RUN | 0.016033 | 0.036765 | 0.060447 | 0.000638 | 0.000740 | 0.001625 |
| mp_replace_third.test | RUN | 0.187942 | 0.748682 | 0.663658 | 0.001655 | 0.001692 | 0.001678 |
| mp_replace_third_2.test | RUN | 0.015631 | 0.035561 | 0.058150 | 0.000714 | 0.000648 | 0.001391 |
| mp_apply_q.test | RUN | 0.210030 | 1.702988 | 0.876983 | 0.001542 | 0.001664 | 0.001679 |
| mp_apply_q_sf.test | RUN | 0.166497 | 0.514994 | 0.530428 | 0.001728 | 0.001724 | 0.001567 |
| mp_is_list.test | RUN | 0.172112 | 0.597507 | 0.541395 | 0.001352 | 0.001739 | 0.001735 |
| mp_list_c.test | RUN | 0.176595 | 0.714011 | 0.628639 | 0.001551 | 0.001682 | 0.001608 |
| mp_transform_front.test | RUN | 0.197518 | 1.396301 | 0.766834 | 0.001636 | 0.001670 | 0.001508 |
| mp_transform_front_2.test | RUN | 0.015530 | 0.037370 | 0.050321 | 0.000597 | 0.000679 | 0.001650 |
| mp_transform_second.test | RUN | 0.187022 | 1.183830 | 0.704779 | 0.001469 | 0.001856 | 0.001571 |
| mp_transform_second_2.test | RUN | 0.015506 | 0.036949 | 0.060309 | 0.000730 | 0.000778 | 0.001460 |
| mp_transform_third.test | RUN | 0.178093 | 0.897335 | 0.630665 | 0.001561 | 0.001623 | 0.001797 |
| mp_transform_third_2.test | RUN | 0.015462 | 0.036537 | 0.058291 | 0.000631 | 0.000650 | 0.001326 |
| mp_list_v.test | RUN | 0.015422 | 0.037138 | 0.051540 | 0.000670 | 0.000720 | 0.001258 |
| mp_rename_v.test | RUN | 0.014983 | 0.036420 | 0.051697 | 0.000587 | 0.000632 | 0.001104 |
| mp_is_value_list.test | RUN | 0.165665 | 0.374845 | 0.552480 | 0.001512 | 0.001804 | 0.001422 |
| mp_transform.test | RUN | 0.413741 | 2.881245 | 1.565518 | 0.001675 | 0.001738 | 0.001666 |
| mp_transform_2.test | RUN | 0.159801 | 0.334802 | 0.522367 | 0.001587 | 0.001734 | 0.001380 |
| mp_transform_q.test | RUN | 0.396909 | 2.752483 | 1.526366 | 0.001434 | 0.001637 | 0.001754 |
| mp_transform_q_2.test | RUN | 0.411024 | 0.905536 | 1.979697 | 0.001662 | 0.001414 | 0.001387 |
| mp_transform_sf.test | RUN | 0.188642 | 0.534044 | 0.603044 | 0.001586 | 0.001748 | 0.001723 |
| mp_transform_if.test | RUN | 0.216601 | 1.394264 | 0.856842 | 0.001776 | 0.001554 | 0.001729 |
| mp_transform_if_q.test | RUN | 0.211957 | 1.401576 | 0.862134 | 0.001690 | 0.001539 | 0.001522 |
| mp_filter.test | RUN | 0.195400 | 0.838587 | 0.683719 | 0.001566 | 0.001631 | 0.001383 |
| mp_fill.test | RUN | 0.188285 | 0.645786 | 0.588353 | 0.001514 | 0.001716 | 0.001659 |
| mp_fill_2.test | RUN | 0.027675 | 0.053762 | 0.098248 | 0.000763 | 0.000784 | 0.001718 |
| mp_count.test | RUN | 0.350656 | 1.487009 | 0.973268 | 0.001614 | 0.001563 | 0.001410 |
| mp_count_if.test | RUN | 0.364002 | 1.520166 | 1.076295 | 0.001719 | 0.001784 | 0.001580 |
| mp_count_if_q.test | RUN | 0.185697 | 0.998501 | 0.631764 | 0.001568 | 0.001763 | 0.001639 |
| mp_contains.test | RUN | 0.175864 | 0.613489 | 0.604682 | 0.001591 | 0.001786 | 0.001538 |
| mp_starts_with.test | RUN | 0.179500 | 0.607064 | 0.613151 | 0.001550 | 0.001596 | 0.001691 |
| mp_starts_with_sf.test | RUN | 0.176269 | 0.508995 | 0.530897 | 0.001498 | 0.001743 | 0.001608 |
| mp_repeat.test | RUN | 0.236564 | 2.467922 | 1.103242 | 0.001692 | 0.001537 | 0.001652 |
| mp_repeat_2.test | RUN | 0.028658 | 0.057808 | 0.097604 | 0.000735 | 0.000761 | 0.001616 |
| mp_repeat_3.test | RUN | 0.222276 | 0.350164 | 0.547780 | 0.001660 | 0.001705 | 0.001606 |
| mp_product.test | RUN | 0.205306 | 1.499343 | 0.765395 | 0.001515 | 0.001773 | 0.001584 |
| mp_drop.test | RUN | 0.214657 | 1.869755 | 0.901458 | 0.001554 | 0.001757 | 0.001800 |
| mp_drop_2.test | RUN | 0.028889 | 0.056723 | 0.097781 | 0.000605 | 0.000722 | 0.001700 |
| mp_iota.test | RUN | 0.211133 | 1.565172 | 0.819504 | 0.001700 | 0.001715 | 0.001756 |
| mp_iota_2.test | RUN | 0.226044 | 1.891174 | 0.921878 | 0.001704 | 0.001756 | 0.001662 |
| mp_at.test | RUN | 0.185635 | 0.825734 | 0.608081 | 0.001288 | 0.001708 | 0.001571 |
| mp_at_2.test | RUN | 0.028093 | 0.055433 | 0.097133 | 0.000704 | 0.000613 | 0.001806 |
| mp_at_sf.test | RUN | 0.177314 | 0.506054 | 0.545601 | 0.001506 | 0.001606 | 0.001552 |
| mp_take.test | RUN | 0.278926 | 2.407514 | 1.078561 | 0.001683 | 0.001664 | 0.001708 |
| mp_take_2.test | RUN | 0.026038 | 0.052759 | 0.098567 | 0.000617 | 0.000717 | 0.001552 |
| mp_slice.test | RUN | 0.352594 | 2.463720 | 1.399994 | 0.001745 | 0.001796 | 0.001654 |
| mp_slice_2.test | RUN | 0.028835 | 0.058868 | 0.083130 | 0.000644 | 0.000756 | 0.001622 |
| mp_replace.test | RUN | 0.217925 | 1.269265 | 0.890997 | 0.001820 | 0.001581 | 0.001404 |
| mp_replace_if.test | RUN | 0.204876 | 1.106112 | 0.835268 | 0.001670 | 0.001536 | 0.001520 |
| mp_replace_if_q.test | RUN | 0.203757 | 1.115106 | 0.817590 | 0.001656 | 0.001767 | 0.001714 |
| mp_copy_if.test | RUN | 0.208198 | 1.551089 | 0.811247 | 0.001712 | 0.001588 | 0.001492 |
| mp_copy_if_q.test | RUN | 0.207331 | 1.556301 | 0.807382 | 0.001630 | 0.001546 | 0.001523 |
| mp_remove.test | RUN | 0.207211 | 1.058949 | 0.796618 | 0.001712 | 0.001720 | 0.001615 |
| mp_remove_if.test | RUN | 0.212075 | 1.644387 | 0.838973 | 0.001724 | 0.001753 | 0.001716 |
| mp_remove_if_q.test | RUN | 0.217809 | 1.633289 | 0.861896 | 0.001692 | 0.001494 | 0.001597 |
| mp_partition.test | RUN | 0.213087 | 1.545661 | 0.913247 | 0.001616 | 0.001691 | 0.001697 |
| mp_partition_q.test | RUN | 0.210854 | 1.537879 | 0.893244 | 0.001710 | 0.001668 | 0.001700 |
| mp_sort.test | RUN | 0.204898 | 1.117472 | 0.788012 | 0.001714 | 0.001732 | 0.001648 |
| mp_sort_q.test | RUN | 0.209776 | 1.108861 | 0.807481 | 0.001737 | 0.001635 | 0.001647 |
| mp_find.test | RUN | 0.195365 | 1.193389 | 0.705809 | 0.001753 | 0.001592 | 0.001433 |
| mp_find_if.test | RUN | 0.190900 | 1.103192 | 0.643935 | 0.001672 | 0.001754 | 0.001530 |
| mp_find_if_q.test | RUN | 0.206652 | 1.238572 | 0.819151 | 0.001395 | 0.001709 | 0.001647 |
| mp_reverse.test | RUN | 0.411720 | 3.224739 | 1.474590 | 0.001365 | 0.001639 | 0.001751 |
| mp_fold.test | RUN | 0.698354 | 2.549296 | 3.818030 | 0.001912 | 0.001734 | 0.001722 |
| mp_fold_q.test | RUN | 0.194714 | 1.090988 | 0.766857 | 0.001638 | 0.001708 | 0.001609 |
| mp_fold_q_sf.test | RUN | 0.175497 | 0.512397 | 0.607816 | 0.001145 | 0.001810 | 0.001640 |
| mp_reverse_fold.test | RUN | 0.341430 | 2.419737 | 1.079687 | 0.001788 | 0.001623 | 0.001515 |
| mp_reverse_fold_q.test | RUN | 0.202466 | 1.363106 | 0.803983 | 0.001382 | 0.001822 | 0.001556 |
| mp_unique.test | RUN | 0.200595 | 1.204940 | 0.799996 | 0.001493 | 0.001737 | 0.001765 |
| mp_unique_if.test | RUN | 0.371465 | 2.516537 | 1.193121 | 0.001370 | 0.001673 | 0.001412 |
| mp_unique_if_q.test | RUN | 0.309662 | 2.483937 | 1.015539 | 0.001506 | 0.001626 | 0.001556 |
| mp_all_of.test | RUN | 0.487295 | 1.368792 | 1.343007 | 0.001715 | 0.001698 | 0.001644 |
| mp_all_of_q.test | RUN | 0.185440 | 0.609203 | 0.591657 | 0.001501 | 0.001752 | 0.001821 |
| mp_any_of.test | RUN | 0.502198 | 1.429584 | 1.307426 | 0.001463 | 0.001670 | 0.001706 |
| mp_any_of_q.test | RUN | 0.177499 | 0.615017 | 0.603668 | 0.001696 | 0.001637 | 0.001730 |
| mp_none_of.test | RUN | 0.506003 | 1.449601 | 1.256235 | 0.001544 | 0.001700 | 0.001602 |
| mp_none_of_q.test | RUN | 0.172702 | 0.613169 | 0.595506 | 0.001957 | 0.001867 | 0.001454 |
| mp_replace_at.test | RUN | 0.213940 | 1.228170 | 0.904801 | 0.001640 | 0.001690 | 0.001681 |
| mp_replace_at_c.test | RUN | 0.211312 | 1.168311 | 0.866985 | 0.001808 | 0.001504 | 0.001612 |
| mp_for_each.test | RUN | 0.211634 | 0.889049 | 0.991303 | 0.001701 | 0.001682 | 0.001539 |
| mp_insert.test | RUN | 0.336716 | 2.450161 | 1.262937 | 0.001628 | 0.001716 | 0.001774 |
| mp_insert_2.test | RUN | 0.029409 | 0.052151 | 0.096142 | 0.000772 | 0.000618 | 0.001632 |
| mp_erase.test | RUN | 0.364966 | 2.616692 | 1.412133 | 0.001759 | 0.001710 | 0.001644 |
| mp_erase_2.test | RUN | 0.027306 | 0.053209 | 0.094927 | 0.000658 | 0.000667 | 0.001610 |
| mp_with_index.test | RUN | 0.507828 | 5.296727 | 3.229106 | 0.002209 | 0.002000 | 0.002130 |
| mp_with_index_cx.test | RUN | 0.003083 | 0.018407 | 0.027140 | 0.000653 | 0.000743 | 0.001597 |
| mp_from_sequence.test | RUN | 0.206640 | 1.393323 | 0.829805 | 0.001581 | 0.001778 | 0.001740 |
| mp_from_sequence_2.test | RUN | 0.220242 | 1.628635 | 0.954600 | 0.001888 | 0.001608 | 0.001665 |
| mp_from_sequence_3.test | RUN | 0.189997 | 0.732343 | 0.684303 | 0.001324 | 0.001757 | 0.001644 |
| mp_min_element.test | RUN | 0.184864 | 0.663862 | 0.650158 | 0.001628 | 0.001820 | 0.001580 |
| mp_min_element_2.test | RUN | 0.027456 | 0.057182 | 0.094366 | 0.000705 | 0.000723 | 0.001450 |
| mp_min_element_q.test | RUN | 0.183997 | 0.652230 | 0.614843 | 0.001768 | 0.001797 | 0.001492 |
| mp_min_element_q_2.test | RUN | 0.028481 | 0.056281 | 0.087808 | 0.000688 | 0.000662 | 0.001692 |
| mp_max_element.test | RUN | 0.185946 | 0.654392 | 0.579418 | 0.001635 | 0.001736 | 0.001532 |
| mp_max_element_2.test | RUN | 0.028267 | 0.056503 | 0.099843 | 0.000575 | 0.000731 | 0.001630 |
| mp_max_element_q.test | RUN | 0.175936 | 0.669509 | 0.639348 | 0.001697 | 0.001785 | 0.001662 |
| mp_max_element_q_2.test | RUN | 0.028832 | 0.056055 | 0.084312 | 0.000631 | 0.000756 | 0.001634 |
| mp_nth_element.test | RUN | 0.201737 | 0.906278 | 0.780958 | 0.001681 | 0.001482 | 0.001606 |
| mp_nth_element_q.test | RUN | 0.200771 | 0.916987 | 0.711497 | 0.001753 | 0.001399 | 0.001574 |
| mp_back.test | RUN | 0.196746 | 0.770531 | 0.706251 | 0.001489 | 0.001740 | 0.001658 |
| mp_back_2.test | RUN | 0.026912 | 0.055776 | 0.095803 | 0.000572 | 0.000686 | 0.001439 |
| mp_pop_back.test | RUN | 0.542773 | 4.979562 | 1.438570 | 0.001756 | 0.001579 | 0.001622 |
| mp_pop_back_2.test | RUN | 0.028480 | 0.053688 | 0.088570 | 0.000718 | 0.000716 | 0.001364 |
| mp_flatten.test | RUN | 0.226298 | 1.773570 | 1.011386 | 0.001662 | 0.001771 | 0.001726 |
| mp_rotate_left.test | RUN | 0.226641 | 1.911429 | 0.995035 | 0.001515 | 0.001414 | 0.001474 |
| mp_rotate_right.test | RUN | 0.232012 | 1.919346 | 0.994724 | 0.001654 | 0.001629 | 0.001507 |
| mp_power_set.test | RUN | 0.225969 | 1.827173 | 0.981885 | 0.001561 | 0.001768 | 0.001481 |
| mp_partial_sum.test | RUN | 0.309706 | 2.432164 | 1.116341 | 0.001556 | 0.001773 | 0.001710 |
| mp_iterate.test | RUN | 0.200251 | 0.754322 | 0.780874 | 0.001542 | 0.001730 | 0.001639 |
| mp_pairwise_fold.test | RUN | 0.224583 | 1.671697 | 0.998194 | 0.001730 | 0.001785 | 0.001380 |
| mp_pairwise_fold_q.test | RUN | 0.179404 | 0.504743 | 0.580583 | 0.001695 | 0.001608 | 0.001647 |
| mp_sliding_fold.test | RUN | 0.453300 | 3.223362 | 1.784252 | 0.001546 | 0.001705 | 0.001690 |
| mp_sliding_fold_q.test | RUN | 0.444274 | 3.217386 | 1.843994 | 0.001561 | 0.001557 | 0.001596 |
| mp_intersperse.test | RUN | 0.218961 | 1.207374 | 0.897068 | 0.001539 | 0.001772 | 0.001603 |
| mp_split.test | RUN | 0.312931 | 2.317519 | 1.166263 | 0.001634 | 0.001715 | 0.001768 |
| mp_join.test | RUN | 0.233665 | 1.935355 | 1.063226 | 0.001642 | 0.001758 | 0.001576 |
| integral.test | RUN | 0.184357 | 0.870482 | 0.611630 | 0.001603 | 0.001768 | 0.001585 |
| mp_value.test | RUN | 0.011712 | 0.030192 | 0.046939 | 0.000679 | 0.000645 | 0.001616 |
| mp_identity.test | RUN | 0.178988 | 0.797975 | 0.610948 | 0.001810 | 0.001662 | 0.001599 |
| mp_inherit.test | RUN | 0.173952 | 0.586234 | 0.566883 | 0.001610 | 0.001640 | 0.001608 |
| mp_if.test | RUN | 0.169932 | 0.649281 | 0.580136 | 0.001618 | 0.001671 | 0.001727 |
| mp_if_sf.test | RUN | 0.168083 | 0.496673 | 0.523301 | 0.001703 | 0.001801 | 0.001579 |
| mp_eval_if.test | RUN | 0.169010 | 0.697193 | 0.587830 | 0.001730 | 0.001734 | 0.001826 |
| mp_eval_if_sf.test | RUN | 0.168831 | 0.500812 | 0.541248 | 0.001674 | 0.001708 | 0.001517 |
| mp_valid.test | RUN | 0.169282 | 0.513252 | 0.552123 | 0.001580 | 0.001517 | 0.001632 |
| mp_defer.test | RUN | 0.177955 | 0.843403 | 0.648323 | 0.001682 | 0.001681 | 0.001672 |
| mp_quote.test | RUN | 0.186529 | 0.851855 | 0.667209 | 0.001608 | 0.001768 | 0.001124 |
| mp_invoke_q.test | RUN | 0.198526 | 1.115348 | 0.734171 | 0.001729 | 0.001777 | 0.001650 |
| mp_invoke_q_sf.test | RUN | 0.166015 | 0.490508 | 0.553326 | 0.001553 | 0.001638 | 0.001736 |
| mp_quote_trait.test | RUN | 0.179003 | 0.931069 | 0.620492 | 0.001776 | 0.001798 | 0.001747 |
| mp_cond.test | RUN | 0.174234 | 0.587276 | 0.558254 | 0.001805 | 0.001755 | 0.001561 |
| mp_cond_sf.test | RUN | 0.164915 | 0.496716 | 0.542236 | 0.001718 | 0.001774 | 0.001320 |
| mp_not_fn.test | RUN | 0.162517 | 0.497159 | 0.553212 | 0.001519 | 0.001786 | 0.001732 |
| mp_eval_if_not.test | RUN | 0.174633 | 0.705880 | 0.587005 | 0.001720 | 0.001827 | 0.001678 |
| mp_eval_or.test | RUN | 0.164361 | 0.379222 | 0.554324 | 0.001639 | 0.001707 | 0.001654 |
| mp_compose.test | RUN | 0.187790 | 1.152303 | 0.732643 | 0.001552 | 0.001650 | 0.001754 |
| mp_valid_and_true.test | RUN | 0.171902 | 0.584347 | 0.598820 | 0.001299 | 0.001741 | 0.001431 |
| mp_compose_sf.test | COMPILE | 0.041263 | 0.074621 | 0.133661 | — | — | — |
| integer_sequence.test | RUN | 0.202854 | 1.125210 | 0.771659 | 0.001466 | 0.001549 | 0.001498 |
| tuple_for_each.test | RUN | 0.171322 | 0.434713 | 0.586469 | 0.001526 | 0.001512 | 0.001684 |
| tuple_for_each_cx.test | COMPILE | 0.032578 | 0.063923 | 0.110226 | — | — | — |
| tuple_apply.test | RUN | 0.173861 | 0.442040 | 0.604482 | 0.001717 | 0.001604 | 0.001725 |
| tuple_apply_cx.test | COMPILE | 0.046458 | 0.085908 | 0.146566 | — | — | — |
| construct_from_tuple.test | RUN | 0.172102 | 0.453066 | 0.623498 | 0.001784 | 0.001672 | 0.001819 |
| construct_from_tuple_cx.test | COMPILE | 0.047843 | 0.090670 | 0.131044 | — | — | — |
| tuple_transform.test | RUN | 0.267214 | 0.933065 | 1.211674 | 0.001505 | 0.001750 | 0.001229 |
| tuple_transform_2.test | RUN | 0.240409 | 0.695302 | 1.044988 | 0.001560 | 0.001313 | 0.001457 |
| tuple_transform_cx.test | COMPILE | 0.040124 | 0.087770 | 0.149896 | — | — | — |
| mp_set_contains.test | RUN | 0.177069 | 0.611051 | 0.613776 | 0.001627 | 0.001580 | 0.001432 |
| mp_set_push_back.test | RUN | 0.215244 | 1.836649 | 0.983278 | 0.001744 | 0.001634 | 0.001680 |
| mp_set_push_front.test | RUN | 0.306749 | 2.192464 | 1.127381 | 0.001670 | 0.001727 | 0.001523 |
| mp_is_set.test | RUN | 0.171929 | 0.602715 | 0.584642 | 0.001624 | 0.001702 | 0.001675 |
| mp_set_union.test | RUN | 0.224028 | 1.543708 | 0.950009 | 0.001538 | 0.002024 | 0.001672 |
| mp_set_union_sf.test | RUN | 0.169830 | 0.483398 | 0.535348 | 0.001587 | 0.001657 | 0.001388 |
| mp_set_difference.test | RUN | 0.197624 | 1.214030 | 0.815096 | 0.001582 | 0.001763 | 0.001512 |
| mp_set_difference_sf.test | RUN | 0.169477 | 0.486753 | 0.557878 | 0.001530 | 0.001634 | 0.001556 |
| mp_set_intersection.test | RUN | 0.200883 | 1.220399 | 0.798109 | 0.001600 | 0.001712 | 0.001706 |
| mp_set_intersection_sf.test | RUN | 0.173706 | 0.492252 | 0.574443 | 0.001517 | 0.001749 | 0.001720 |
| mp_all.test | RUN | 0.172479 | 0.593702 | 0.606518 | 0.001651 | 0.001782 | 0.001341 |
| mp_all_2.test | RUN | 0.504401 | 1.284212 | 1.331709 | 0.001554 | 0.001840 | 0.001681 |
| mp_and.test | RUN | 0.172330 | 0.598976 | 0.580761 | 0.001586 | 0.001938 | 0.001706 |
| mp_any.test | RUN | 0.173335 | 0.569060 | 0.606280 | 0.001545 | 0.001722 | 0.001772 |
| mp_any_2.test | RUN | 0.493761 | 1.287861 | 1.267059 | 0.001564 | 0.001867 | 0.001586 |
| mp_or.test | RUN | 0.168894 | 0.575238 | 0.601684 | 0.001705 | 0.001828 | 0.001577 |
| mp_same.test | RUN | 0.340606 | 1.013282 | 0.944467 | 0.001598 | 0.001704 | 0.001663 |
| mp_plus.test | RUN | 0.179055 | 0.674869 | 0.608204 | 0.001595 | 0.001501 | 0.001498 |
| mp_less.test | RUN | 0.175586 | 0.596893 | 0.547394 | 0.001758 | 0.001817 | 0.001734 |
| mp_min.test | RUN | 0.171149 | 0.558900 | 0.575040 | 0.001552 | 0.001792 | 0.001608 |
| mp_max.test | RUN | 0.172547 | 0.615991 | 0.585452 | 0.001494 | 0.001712 | 0.001579 |
| mp_similar.test | RUN | 0.174845 | 0.602911 | 0.580962 | 0.001625 | 0.001464 | 0.001456 |
| mp_map_find.test | RUN | 0.198597 | 1.077538 | 0.754696 | 0.001793 | 0.001654 | 0.001671 |
| mp_map_find_2.test | RUN | 0.187476 | 0.449876 | 0.671571 | 0.001616 | 0.001702 | 0.001543 |
| mp_map_find_3.test | RUN | 0.184071 | 0.436858 | 0.642906 | 0.001514 | 0.001435 | 0.001550 |
| mp_map_find_4.test | RUN | 0.180669 | 0.409071 | 0.612712 | 0.001556 | 0.001390 | 0.001361 |
| mp_map_contains.test | RUN | 0.183426 | 0.610882 | 0.602463 | 0.001779 | 0.001822 | 0.001669 |
| mp_map_insert.test | RUN | 0.228983 | 2.041418 | 1.066481 | 0.001746 | 0.001758 | 0.001442 |
| mp_map_replace.test | RUN | 0.325731 | 2.312087 | 1.202398 | 0.001560 | 0.001808 | 0.001572 |
| mp_map_erase.test | RUN | 0.235096 | 1.720512 | 1.033458 | 0.001554 | 0.001814 | 0.001491 |
| mp_map_update.test | RUN | 0.198719 | 1.125340 | 0.816118 | 0.001762 | 0.001704 | 0.001637 |
| mp_map_update_q.test | RUN | 0.203199 | 1.139124 | 0.781398 | 0.001519 | 0.001637 | 0.001764 |
| mp_map_keys.test | RUN | 0.198448 | 1.027316 | 0.785463 | 0.001250 | 0.001656 | 0.001445 |
| mp_is_map.test | RUN | 0.181764 | 0.611787 | 0.652761 | 0.001532 | 0.001663 | 0.001420 |
| mp_bind.test | RUN | 0.220185 | 1.806758 | 0.927815 | 0.001706 | 0.001552 | 0.001749 |
| mp_bind_q.test | RUN | 0.200841 | 1.119200 | 0.735623 | 0.001568 | 0.001619 | 0.001705 |
| mp_bind_front.test | RUN | 0.199876 | 1.218107 | 0.749626 | 0.001281 | 0.001590 | 0.001450 |
| mp_bind_back.test | RUN | 0.196334 | 1.225413 | 0.754712 | 0.001678 | 0.001512 | 0.001563 |
| mp_lambda.test | RUN | 0.451924 | 3.679676 | 1.864209 | 0.001692 | 0.001362 | 0.001531 |
| mpl.test | RUN | 0.393339 | 0.984575 | 1.505654 | 0.001680 | 0.001802 | 0.001544 |
| mpl_list.test | RUN | 0.222074 | 0.756289 | 0.726898 | 0.001568 | 0.001565 | 0.001668 |
| mpl_tuple.test | RUN | 0.220443 | 0.744682 | 0.732749 | 0.001412 | 0.001637 | 0.001602 |
| version.test | RUN | 0.113281 | 0.268856 | 0.358917 | 0.001493 | 0.001840 | 0.001450 |
| mp11_version.test | RUN | 0.140359 | 0.315796 | 0.444808 | 0.001495 | 0.001620 | 0.001403 |
| list_version.test | RUN | 0.118591 | 0.279413 | 0.391753 | 0.001552 | 0.001775 | 0.001432 |
| algorithm_version.test | RUN | 0.128437 | 0.293172 | 0.418670 | 0.001640 | 0.001732 | 0.001266 |
| integral_version.test | RUN | 0.112491 | 0.274161 | 0.385200 | 0.001684 | 0.001454 | 0.001667 |
| utility_version.test | RUN | 0.118814 | 0.278198 | 0.393608 | 0.001636 | 0.001717 | 0.001502 |
| function_version.test | RUN | 0.118712 | 0.280257 | 0.364969 | 0.001388 | 0.001715 | 0.001561 |
| map_version.test | RUN | 0.131031 | 0.294787 | 0.408212 | 0.001552 | 0.001560 | 0.001518 |
| set_version.test | RUN | 0.122563 | 0.285568 | 0.371554 | 0.001770 | 0.001753 | 0.001378 |
| bind_version.test | RUN | 0.131142 | 0.290489 | 0.411115 | 0.001346 | 0.001578 | 0.001659 |
| integer_sequence_version.test | RUN | 0.115768 | 0.273211 | 0.310413 | 0.001575 | 0.001530 | 0.001231 |
| tuple_version.test | RUN | 0.126917 | 0.293720 | 0.368352 | 0.001270 | 0.001318 | 0.001322 |
| mpl_version.test | RUN | 0.094168 | 0.232719 | 0.361939 | 0.001235 | 0.001318 | 0.001160 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.004×, 1.001× | 1.004× |
| clang | 1.084× | 1.086×, 1.082× | 0.977× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000934s | 0.000987s | 0.000949s | byte equality observed |
| bind_version.test | 10 | 0.000931s | 0.000972s | 0.000958s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000943s | 0.000958s | 0.000975s | byte equality observed |
| function_version.test | 10 | 0.000938s | 0.000969s | 0.000997s | byte equality observed |
| integer_sequence.test | 10 | 0.000933s | 0.001007s | 0.000976s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000946s | 0.000970s | 0.000997s | byte equality observed |
| integral.test | 10 | 0.000935s | 0.000982s | 0.000962s | byte equality observed |
| integral_version.test | 10 | 0.000934s | 0.000960s | 0.001006s | byte equality observed |
| list_version.test | 10 | 0.000954s | 0.000953s | 0.000998s | byte equality observed |
| map_version.test | 10 | 0.000936s | 0.000955s | 0.000985s | byte equality observed |
| mp11_version.test | 10 | 0.000957s | 0.000949s | 0.000970s | byte equality observed |
| mp_all.test | 10 | 0.000971s | 0.000966s | 0.001018s | byte equality observed |
| mp_all_2.test | 10 | 0.000971s | 0.000998s | 0.000953s | byte equality observed |
| mp_all_of.test | 10 | 0.000975s | 0.000979s | 0.000996s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000983s | 0.000979s | 0.000977s | byte equality observed |
| mp_and.test | 10 | 0.000964s | 0.001030s | 0.000949s | byte equality observed |
| mp_any.test | 10 | 0.000967s | 0.001006s | 0.000965s | byte equality observed |
| mp_any_2.test | 10 | 0.000953s | 0.001031s | 0.000974s | byte equality observed |
| mp_any_of.test | 10 | 0.000974s | 0.000979s | 0.000968s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001001s | 0.001014s | 0.000973s | byte equality observed |
| mp_append.test | 10 | 0.000989s | 0.001005s | 0.000974s | byte equality observed |
| mp_append_2.test | 10 | 0.001013s | 0.001021s | 0.000958s | byte equality observed |
| mp_append_3.test | 10 | 0.000469s | 0.000466s | 0.000937s | byte equality observed |
| mp_append_sf.test | 10 | 0.000980s | 0.000999s | 0.000996s | byte equality observed |
| mp_apply_q.test | 10 | 0.001005s | 0.001017s | 0.000946s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001002s | 0.001002s | 0.000945s | byte equality observed |
| mp_assign.test | 10 | 0.000992s | 0.001009s | 0.000969s | byte equality observed |
| mp_assign_2.test | 10 | 0.000465s | 0.000470s | 0.000952s | byte equality observed |
| mp_at.test | 10 | 0.001001s | 0.001020s | 0.000989s | byte equality observed |
| mp_at_2.test | 10 | 0.000463s | 0.000456s | 0.000956s | byte equality observed |
| mp_at_sf.test | 10 | 0.000992s | 0.000974s | 0.000988s | byte equality observed |
| mp_back.test | 10 | 0.000991s | 0.001033s | 0.001036s | byte equality observed |
| mp_back_2.test | 10 | 0.000463s | 0.000476s | 0.000979s | byte equality observed |
| mp_bind.test | 10 | 0.000991s | 0.001016s | 0.000975s | byte equality observed |
| mp_bind_back.test | 10 | 0.000994s | 0.000978s | 0.000991s | byte equality observed |
| mp_bind_front.test | 10 | 0.000993s | 0.001001s | 0.000972s | byte equality observed |
| mp_bind_q.test | 10 | 0.000968s | 0.000998s | 0.000999s | byte equality observed |
| mp_clear.test | 10 | 0.000980s | 0.000995s | 0.000972s | byte equality observed |
| mp_clear_2.test | 10 | 0.000473s | 0.000470s | 0.000936s | byte equality observed |
| mp_compose.test | 10 | 0.000960s | 0.001005s | 0.000981s | byte equality observed |
| mp_cond.test | 10 | 0.000991s | 0.001015s | 0.000965s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000984s | 0.001032s | 0.000958s | byte equality observed |
| mp_contains.test | 10 | 0.000979s | 0.001006s | 0.000981s | byte equality observed |
| mp_copy_if.test | 10 | 0.000983s | 0.000986s | 0.000994s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000988s | 0.001002s | 0.000999s | byte equality observed |
| mp_count.test | 10 | 0.000986s | 0.000995s | 0.000979s | byte equality observed |
| mp_count_if.test | 10 | 0.000994s | 0.000982s | 0.000981s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000983s | 0.001000s | 0.000982s | byte equality observed |
| mp_defer.test | 10 | 0.000981s | 0.000982s | 0.001004s | byte equality observed |
| mp_drop.test | 10 | 0.000981s | 0.001006s | 0.000969s | byte equality observed |
| mp_drop_2.test | 10 | 0.000468s | 0.000463s | 0.000957s | byte equality observed |
| mp_empty.test | 10 | 0.001007s | 0.001013s | 0.000974s | byte equality observed |
| mp_empty_2.test | 10 | 0.000465s | 0.000468s | 0.000970s | byte equality observed |
| mp_erase.test | 10 | 0.001035s | 0.001025s | 0.000971s | byte equality observed |
| mp_erase_2.test | 10 | 0.000470s | 0.000460s | 0.000949s | byte equality observed |
| mp_eval_if.test | 10 | 0.000999s | 0.000982s | 0.000985s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001006s | 0.001000s | 0.000991s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000984s | 0.001001s | 0.000999s | byte equality observed |
| mp_eval_or.test | 10 | 0.000972s | 0.000992s | 0.000964s | byte equality observed |
| mp_fill.test | 10 | 0.000993s | 0.001003s | 0.000983s | byte equality observed |
| mp_fill_2.test | 10 | 0.000468s | 0.000465s | 0.000940s | byte equality observed |
| mp_filter.test | 10 | 0.000963s | 0.000976s | 0.000963s | byte equality observed |
| mp_find.test | 10 | 0.000978s | 0.000983s | 0.000975s | byte equality observed |
| mp_find_if.test | 10 | 0.000975s | 0.001007s | 0.000967s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001005s | 0.001009s | 0.000973s | byte equality observed |
| mp_flatten.test | 10 | 0.000988s | 0.000984s | 0.000957s | byte equality observed |
| mp_fold.test | 10 | 0.001013s | 0.001010s | 0.000952s | byte equality observed |
| mp_fold_q.test | 10 | 0.000978s | 0.000993s | 0.000962s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000983s | 0.000991s | 0.000991s | byte equality observed |
| mp_for_each.test | 10 | 0.000981s | 0.000968s | 0.000963s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000983s | 0.000972s | 0.000965s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000991s | 0.001004s | 0.000965s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000975s | 0.000986s | 0.000957s | byte equality observed |
| mp_front.test | 10 | 0.000987s | 0.000998s | 0.000958s | byte equality observed |
| mp_front_2.test | 10 | 0.000472s | 0.000474s | 0.000936s | byte equality observed |
| mp_identity.test | 10 | 0.000983s | 0.000998s | 0.000974s | byte equality observed |
| mp_if.test | 10 | 0.000979s | 0.001038s | 0.000963s | byte equality observed |
| mp_if_sf.test | 10 | 0.000976s | 0.000975s | 0.000970s | byte equality observed |
| mp_inherit.test | 10 | 0.000964s | 0.000997s | 0.000965s | byte equality observed |
| mp_insert.test | 10 | 0.001011s | 0.001032s | 0.000959s | byte equality observed |
| mp_insert_2.test | 10 | 0.000469s | 0.000462s | 0.000944s | byte equality observed |
| mp_intersperse.test | 10 | 0.000994s | 0.000998s | 0.000977s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000995s | 0.000987s | 0.000989s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001005s | 0.000994s | 0.000986s | byte equality observed |
| mp_iota.test | 10 | 0.000996s | 0.001043s | 0.000967s | byte equality observed |
| mp_iota_2.test | 10 | 0.000980s | 0.001010s | 0.000976s | byte equality observed |
| mp_is_list.test | 10 | 0.000980s | 0.001012s | 0.000950s | byte equality observed |
| mp_is_map.test | 10 | 0.001003s | 0.000997s | 0.000944s | byte equality observed |
| mp_is_set.test | 10 | 0.000986s | 0.001027s | 0.000992s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000975s | 0.001053s | 0.001022s | byte equality observed |
| mp_iterate.test | 10 | 0.000961s | 0.000994s | 0.000960s | byte equality observed |
| mp_join.test | 10 | 0.000987s | 0.001017s | 0.000964s | byte equality observed |
| mp_lambda.test | 10 | 0.000994s | 0.001029s | 0.000956s | byte equality observed |
| mp_less.test | 10 | 0.000981s | 0.001009s | 0.000951s | byte equality observed |
| mp_list_c.test | 10 | 0.000996s | 0.001007s | 0.000970s | byte equality observed |
| mp_list_v.test | 10 | 0.000469s | 0.000470s | 0.000959s | byte equality observed |
| mp_map_contains.test | 10 | 0.000993s | 0.000994s | 0.000971s | byte equality observed |
| mp_map_erase.test | 10 | 0.000982s | 0.000989s | 0.000997s | byte equality observed |
| mp_map_find.test | 10 | 0.000987s | 0.001013s | 0.000978s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000986s | 0.001006s | 0.000975s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000977s | 0.001025s | 0.000986s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000972s | 0.000964s | 0.000950s | byte equality observed |
| mp_map_insert.test | 10 | 0.000975s | 0.000990s | 0.000957s | byte equality observed |
| mp_map_keys.test | 10 | 0.000990s | 0.000979s | 0.000965s | byte equality observed |
| mp_map_replace.test | 10 | 0.001004s | 0.000991s | 0.001000s | byte equality observed |
| mp_map_update.test | 10 | 0.001010s | 0.000988s | 0.000967s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000980s | 0.001012s | 0.000996s | byte equality observed |
| mp_max.test | 10 | 0.000981s | 0.001003s | 0.000998s | byte equality observed |
| mp_max_element.test | 10 | 0.001005s | 0.000968s | 0.001018s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000478s | 0.000466s | 0.000949s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001012s | 0.001024s | 0.000996s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000467s | 0.000466s | 0.000946s | byte equality observed |
| mp_min.test | 10 | 0.000980s | 0.000980s | 0.000986s | byte equality observed |
| mp_min_element.test | 10 | 0.000998s | 0.000993s | 0.001020s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000465s | 0.000466s | 0.000997s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001006s | 0.001015s | 0.000997s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000472s | 0.000461s | 0.000986s | byte equality observed |
| mp_none_of.test | 10 | 0.001001s | 0.000975s | 0.001013s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001008s | 0.001001s | 0.000986s | byte equality observed |
| mp_not_fn.test | 10 | 0.000970s | 0.000997s | 0.000960s | byte equality observed |
| mp_nth_element.test | 10 | 0.000999s | 0.000992s | 0.000968s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000992s | 0.001001s | 0.000987s | byte equality observed |
| mp_or.test | 10 | 0.000975s | 0.000975s | 0.001001s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000984s | 0.000995s | 0.001003s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000992s | 0.000999s | 0.001014s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000989s | 0.000988s | 0.000999s | byte equality observed |
| mp_partition.test | 10 | 0.000997s | 0.001016s | 0.000992s | byte equality observed |
| mp_partition_q.test | 10 | 0.001004s | 0.000995s | 0.000991s | byte equality observed |
| mp_plus.test | 10 | 0.000987s | 0.000995s | 0.000983s | byte equality observed |
| mp_pop_back.test | 10 | 0.001043s | 0.001014s | 0.000976s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000472s | 0.000470s | 0.000963s | byte equality observed |
| mp_pop_front.test | 10 | 0.000994s | 0.001022s | 0.000979s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000465s | 0.000465s | 0.000974s | byte equality observed |
| mp_power_set.test | 10 | 0.000985s | 0.000977s | 0.001000s | byte equality observed |
| mp_product.test | 10 | 0.000990s | 0.000974s | 0.001007s | byte equality observed |
| mp_push_back.test | 10 | 0.001003s | 0.001039s | 0.000988s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000472s | 0.000468s | 0.000980s | byte equality observed |
| mp_push_front.test | 10 | 0.001000s | 0.001038s | 0.000987s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000468s | 0.000473s | 0.000962s | byte equality observed |
| mp_quote.test | 10 | 0.000992s | 0.000974s | 0.000998s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000981s | 0.001032s | 0.001012s | byte equality observed |
| mp_remove.test | 10 | 0.000989s | 0.001014s | 0.000989s | byte equality observed |
| mp_remove_if.test | 10 | 0.000999s | 0.000996s | 0.000981s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000992s | 0.001021s | 0.000974s | byte equality observed |
| mp_rename.test | 10 | 0.000991s | 0.001005s | 0.001022s | byte equality observed |
| mp_rename_2.test | 10 | 0.000483s | 0.000477s | 0.000992s | byte equality observed |
| mp_rename_v.test | 10 | 0.000477s | 0.000467s | 0.000975s | byte equality observed |
| mp_repeat.test | 10 | 0.001012s | 0.001038s | 0.000982s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000474s | 0.000463s | 0.000995s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000992s | 0.001008s | 0.000988s | byte equality observed |
| mp_replace.test | 10 | 0.000986s | 0.000992s | 0.001027s | byte equality observed |
| mp_replace_at.test | 10 | 0.001009s | 0.000975s | 0.000991s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000998s | 0.000999s | 0.001013s | byte equality observed |
| mp_replace_front.test | 10 | 0.000999s | 0.001010s | 0.000984s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000463s | 0.000468s | 0.000946s | byte equality observed |
| mp_replace_if.test | 10 | 0.000985s | 0.000983s | 0.000982s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000981s | 0.000990s | 0.000985s | byte equality observed |
| mp_replace_second.test | 10 | 0.000992s | 0.001019s | 0.000983s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000470s | 0.000479s | 0.000974s | byte equality observed |
| mp_replace_third.test | 10 | 0.001023s | 0.001026s | 0.000978s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000472s | 0.000469s | 0.000961s | byte equality observed |
| mp_reverse.test | 10 | 0.001004s | 0.001014s | 0.000985s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000989s | 0.001008s | 0.000981s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001006s | 0.000997s | 0.000998s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001002s | 0.000979s | 0.001008s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000987s | 0.001011s | 0.000998s | byte equality observed |
| mp_same.test | 10 | 0.001017s | 0.000981s | 0.001011s | byte equality observed |
| mp_second.test | 10 | 0.000993s | 0.001014s | 0.000996s | byte equality observed |
| mp_second_2.test | 10 | 0.000472s | 0.000468s | 0.000979s | byte equality observed |
| mp_set_contains.test | 10 | 0.000987s | 0.000975s | 0.000971s | byte equality observed |
| mp_set_difference.test | 10 | 0.000962s | 0.000972s | 0.000991s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000983s | 0.000982s | 0.000991s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001003s | 0.000981s | 0.000985s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001011s | 0.000988s | 0.000986s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000999s | 0.001004s | 0.000983s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000997s | 0.001013s | 0.000982s | byte equality observed |
| mp_set_union.test | 10 | 0.001000s | 0.000996s | 0.000976s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000975s | 0.000980s | 0.000964s | byte equality observed |
| mp_similar.test | 10 | 0.000993s | 0.000983s | 0.000962s | byte equality observed |
| mp_size.test | 10 | 0.000996s | 0.000992s | 0.001000s | byte equality observed |
| mp_size_2.test | 10 | 0.000467s | 0.000468s | 0.000953s | byte equality observed |
| mp_slice.test | 10 | 0.001021s | 0.001011s | 0.000979s | byte equality observed |
| mp_slice_2.test | 10 | 0.000471s | 0.000467s | 0.000951s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001002s | 0.000984s | 0.000982s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000996s | 0.000997s | 0.000980s | byte equality observed |
| mp_sort.test | 10 | 0.000982s | 0.000989s | 0.000974s | byte equality observed |
| mp_sort_q.test | 10 | 0.001017s | 0.000970s | 0.000981s | byte equality observed |
| mp_split.test | 10 | 0.001002s | 0.001008s | 0.000980s | byte equality observed |
| mp_starts_with.test | 10 | 0.000977s | 0.001005s | 0.001007s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000984s | 0.000993s | 0.000963s | byte equality observed |
| mp_take.test | 10 | 0.001005s | 0.000986s | 0.001006s | byte equality observed |
| mp_take_2.test | 10 | 0.000468s | 0.000465s | 0.000980s | byte equality observed |
| mp_third.test | 10 | 0.001017s | 0.001002s | 0.000973s | byte equality observed |
| mp_third_2.test | 10 | 0.000466s | 0.000476s | 0.000945s | byte equality observed |
| mp_transform.test | 10 | 0.001004s | 0.000984s | 0.000991s | byte equality observed |
| mp_transform_2.test | 10 | 0.000957s | 0.000951s | 0.000935s | byte equality observed |
| mp_transform_front.test | 10 | 0.000986s | 0.001007s | 0.000995s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000469s | 0.000477s | 0.000962s | byte equality observed |
| mp_transform_if.test | 10 | 0.000980s | 0.000991s | 0.000966s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001000s | 0.000980s | 0.000999s | byte equality observed |
| mp_transform_q.test | 10 | 0.000985s | 0.000978s | 0.001012s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000987s | 0.000971s | 0.000996s | byte equality observed |
| mp_transform_second.test | 10 | 0.001017s | 0.000989s | 0.000968s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000464s | 0.000464s | 0.000974s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000976s | 0.001014s | 0.000970s | byte equality observed |
| mp_transform_third.test | 10 | 0.000990s | 0.000992s | 0.000981s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000464s | 0.000467s | 0.000987s | byte equality observed |
| mp_unique.test | 10 | 0.000994s | 0.000988s | 0.000971s | byte equality observed |
| mp_unique_if.test | 10 | 0.000997s | 0.000995s | 0.000979s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001033s | 0.000982s | 0.000979s | byte equality observed |
| mp_valid.test | 10 | 0.001006s | 0.000989s | 0.000990s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000999s | 0.001028s | 0.000990s | byte equality observed |
| mp_value.test | 10 | 0.000471s | 0.000468s | 0.000984s | byte equality observed |
| mp_with_index.test | 10 | 0.001370s | 0.001322s | 0.001244s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000466s | 0.000480s | 0.001003s | byte equality observed |
| mpl.test | 10 | 0.000977s | 0.000978s | 0.000984s | byte equality observed |
| mpl_list.test | 10 | 0.000982s | 0.000982s | 0.001002s | byte equality observed |
| mpl_tuple.test | 10 | 0.000985s | 0.000988s | 0.000979s | byte equality observed |
| mpl_version.test | 10 | 0.000978s | 0.001003s | 0.000969s | byte equality observed |
| set_version.test | 10 | 0.000985s | 0.000984s | 0.000985s | byte equality observed |
| tuple_apply.test | 10 | 0.000999s | 0.001011s | 0.000990s | byte equality observed |
| tuple_for_each.test | 10 | 0.001000s | 0.000974s | 0.000981s | byte equality observed |
| tuple_transform.test | 10 | 0.000996s | 0.000975s | 0.000987s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001010s | 0.000994s | 0.000966s | byte equality observed |
| tuple_version.test | 10 | 0.000986s | 0.000996s | 0.000991s | byte equality observed |
| utility_version.test | 10 | 0.000979s | 0.000981s | 0.000983s | byte equality observed |
| version.test | 10 | 0.001010s | 0.001007s | 0.000979s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
