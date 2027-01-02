# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029932 | 0.057802 | 0.077597 | — | — | — |
| complex_h.test | COMPILE | 0.119651 | 0.256533 | 0.328065 | — | — | — |
| mp_size.test | RUN | 0.147826 | 0.821404 | 0.427677 | 0.001444 | 0.001906 | 0.001430 |
| mp_size_2.test | RUN | 0.012502 | 0.028694 | 0.040257 | 0.000623 | 0.000701 | 0.001586 |
| mp_empty.test | RUN | 0.145863 | 0.497688 | 0.400302 | 0.001754 | 0.001884 | 0.001520 |
| mp_empty_2.test | RUN | 0.012729 | 0.032867 | 0.044878 | 0.000543 | 0.000774 | 0.001374 |
| mp_assign.test | RUN | 0.157117 | 1.084142 | 0.562027 | 0.001693 | 0.001772 | 0.001515 |
| mp_assign_2.test | RUN | 0.014404 | 0.033379 | 0.041231 | 0.000663 | 0.000792 | 0.001225 |
| mp_clear.test | RUN | 0.142922 | 0.444168 | 0.440266 | 0.001794 | 0.001545 | 0.001485 |
| mp_clear_2.test | RUN | 0.014148 | 0.033516 | 0.042634 | 0.000609 | 0.000580 | 0.001562 |
| mp_front.test | RUN | 0.147262 | 0.728879 | 0.477730 | 0.001544 | 0.001741 | 0.001686 |
| mp_front_2.test | RUN | 0.013590 | 0.031367 | 0.065737 | 0.000549 | 0.000692 | 0.001339 |
| mp_pop_front.test | RUN | 0.140422 | 0.777856 | 0.463473 | 0.001215 | 0.001626 | 0.001740 |
| mp_pop_front_2.test | RUN | 0.013291 | 0.032340 | 0.044347 | 0.000572 | 0.000790 | 0.001632 |
| mp_second.test | RUN | 0.131205 | 0.510418 | 0.421244 | 0.001424 | 0.001478 | 0.001419 |
| mp_second_2.test | RUN | 0.012801 | 0.033067 | 0.043720 | 0.000690 | 0.000641 | 0.001568 |
| mp_third.test | RUN | 0.129507 | 0.452967 | 0.413955 | 0.001482 | 0.001458 | 0.001470 |
| mp_third_2.test | RUN | 0.012471 | 0.032580 | 0.041585 | 0.000638 | 0.000652 | 0.001417 |
| mp_push_front.test | RUN | 0.179265 | 1.622304 | 0.733111 | 0.001425 | 0.001802 | 0.001550 |
| mp_push_front_2.test | RUN | 0.013585 | 0.032935 | 0.043611 | 0.000534 | 0.000817 | 0.001483 |
| mp_push_back.test | RUN | 0.178088 | 1.638701 | 0.777249 | 0.001687 | 0.001638 | 0.001591 |
| mp_push_back_2.test | RUN | 0.013343 | 0.033164 | 0.044301 | 0.000754 | 0.000889 | 0.001550 |
| mp_rename.test | RUN | 0.166797 | 1.512439 | 0.671846 | 0.001612 | 0.001695 | 0.001580 |
| mp_rename_2.test | RUN | 0.013244 | 0.034061 | 0.044490 | 0.000618 | 0.000811 | 0.001523 |
| mp_append.test | RUN | 0.183744 | 1.719625 | 0.719902 | 0.001352 | 0.001723 | 0.001540 |
| mp_append_2.test | RUN | 0.378553 | 3.890308 | 0.976193 | 0.001499 | 0.001814 | 0.001477 |
| mp_append_3.test | RUN | 0.012181 | 0.029678 | 0.043293 | 0.000799 | 0.000785 | 0.001636 |
| mp_append_sf.test | RUN | 0.139703 | 0.408530 | 0.386231 | 0.001675 | 0.001426 | 0.001302 |
| mp_replace_front.test | RUN | 0.160466 | 1.203367 | 0.586351 | 0.001412 | 0.001913 | 0.001275 |
| mp_replace_front_2.test | RUN | 0.013615 | 0.033468 | 0.041512 | 0.000615 | 0.000815 | 0.001554 |
| mp_replace_second.test | RUN | 0.161091 | 0.821596 | 0.498122 | 0.001534 | 0.001740 | 0.001616 |
| mp_replace_second_2.test | RUN | 0.012513 | 0.034595 | 0.045196 | 0.000505 | 0.000790 | 0.001404 |
| mp_replace_third.test | RUN | 0.150517 | 0.659949 | 0.445821 | 0.001577 | 0.001918 | 0.001557 |
| mp_replace_third_2.test | RUN | 0.012647 | 0.034317 | 0.038535 | 0.000554 | 0.000839 | 0.001348 |
| mp_apply_q.test | RUN | 0.165108 | 1.533341 | 0.626820 | 0.001672 | 0.001681 | 0.001202 |
| mp_apply_q_sf.test | RUN | 0.131120 | 0.464161 | 0.395703 | 0.001406 | 0.001722 | 0.001631 |
| mp_is_list.test | RUN | 0.143354 | 0.562163 | 0.382590 | 0.001697 | 0.001950 | 0.001583 |
| mp_list_c.test | RUN | 0.139234 | 0.631681 | 0.434946 | 0.001385 | 0.001732 | 0.001628 |
| mp_transform_front.test | RUN | 0.158919 | 1.233446 | 0.529605 | 0.001551 | 0.001769 | 0.001118 |
| mp_transform_front_2.test | RUN | 0.011956 | 0.034708 | 0.040697 | 0.000714 | 0.000699 | 0.001539 |
| mp_transform_second.test | RUN | 0.151642 | 1.066751 | 0.499334 | 0.001449 | 0.001906 | 0.001304 |
| mp_transform_second_2.test | RUN | 0.015488 | 0.034675 | 0.044473 | 0.000829 | 0.000598 | 0.001458 |
| mp_transform_third.test | RUN | 0.152233 | 0.843638 | 0.443908 | 0.001412 | 0.001861 | 0.001431 |
| mp_transform_third_2.test | RUN | 0.013604 | 0.034233 | 0.040625 | 0.000685 | 0.000631 | 0.001458 |
| mp_list_v.test | RUN | 0.013594 | 0.030637 | 0.041076 | 0.000575 | 0.000865 | 0.001221 |
| mp_rename_v.test | RUN | 0.014045 | 0.035465 | 0.042116 | 0.000538 | 0.000860 | 0.001115 |
| mp_is_value_list.test | RUN | 0.138197 | 0.335448 | 0.350641 | 0.001783 | 0.001854 | 0.001582 |
| mp_transform.test | RUN | 0.316675 | 2.629586 | 1.186908 | 0.001742 | 0.001800 | 0.001581 |
| mp_transform_2.test | RUN | 0.131584 | 0.293243 | 0.351481 | 0.001503 | 0.001742 | 0.001518 |
| mp_transform_q.test | RUN | 0.310494 | 2.525286 | 1.138287 | 0.001577 | 0.001626 | 0.001472 |
| mp_transform_q_2.test | RUN | 0.314920 | 0.804719 | 1.527738 | 0.001426 | 0.001576 | 0.001334 |
| mp_transform_sf.test | RUN | 0.144857 | 0.464936 | 0.419796 | 0.001828 | 0.001721 | 0.001456 |
| mp_transform_if.test | RUN | 0.168513 | 1.254461 | 0.624738 | 0.001650 | 0.001800 | 0.001792 |
| mp_transform_if_q.test | RUN | 0.168813 | 1.255107 | 0.638205 | 0.001496 | 0.001852 | 0.001718 |
| mp_filter.test | RUN | 0.151575 | 0.753918 | 0.467877 | 0.001659 | 0.001798 | 0.001370 |
| mp_fill.test | RUN | 0.157048 | 0.579510 | 0.460744 | 0.001715 | 0.001432 | 0.001555 |
| mp_fill_2.test | RUN | 0.027776 | 0.046688 | 0.069469 | 0.000522 | 0.000791 | 0.001612 |
| mp_count.test | RUN | 0.296832 | 1.342317 | 0.712347 | 0.001468 | 0.001584 | 0.001371 |
| mp_count_if.test | RUN | 0.305677 | 1.336786 | 0.799795 | 0.001610 | 0.001648 | 0.001643 |
| mp_count_if_q.test | RUN | 0.147775 | 0.895999 | 0.445367 | 0.001434 | 0.001838 | 0.001300 |
| mp_contains.test | RUN | 0.151677 | 0.554025 | 0.437680 | 0.001766 | 0.001948 | 0.001670 |
| mp_starts_with.test | RUN | 0.158433 | 0.554762 | 0.416718 | 0.001306 | 0.001526 | 0.001084 |
| mp_starts_with_sf.test | RUN | 0.153289 | 0.450949 | 0.395208 | 0.001428 | 0.001859 | 0.001092 |
| mp_repeat.test | RUN | 0.193200 | 2.207418 | 0.783702 | 0.001862 | 0.001831 | 0.001149 |
| mp_repeat_2.test | RUN | 0.025538 | 0.049799 | 0.068626 | 0.000651 | 0.000792 | 0.001420 |
| mp_repeat_3.test | RUN | 0.193364 | 0.287974 | 0.384641 | 0.001347 | 0.001764 | 0.001542 |
| mp_product.test | RUN | 0.166482 | 1.404224 | 0.555483 | 0.001337 | 0.001699 | 0.001696 |
| mp_drop.test | RUN | 0.185236 | 1.640669 | 0.648177 | 0.001360 | 0.001729 | 0.001253 |
| mp_drop_2.test | RUN | 0.026452 | 0.052497 | 0.066032 | 0.000647 | 0.000778 | 0.001460 |
| mp_iota.test | RUN | 0.172549 | 1.440988 | 0.574221 | 0.001600 | 0.001644 | 0.001715 |
| mp_iota_2.test | RUN | 0.177895 | 1.698549 | 0.691849 | 0.001172 | 0.001783 | 0.001514 |
| mp_at.test | RUN | 0.151603 | 0.737951 | 0.479090 | 0.001243 | 0.001795 | 0.001511 |
| mp_at_2.test | RUN | 0.023940 | 0.050770 | 0.061638 | 0.000738 | 0.000789 | 0.001524 |
| mp_at_sf.test | RUN | 0.140314 | 0.473778 | 0.425696 | 0.001541 | 0.001914 | 0.001460 |
| mp_take.test | RUN | 0.228639 | 2.191214 | 0.803264 | 0.001523 | 0.001810 | 0.001552 |
| mp_take_2.test | RUN | 0.024450 | 0.052541 | 0.064648 | 0.000621 | 0.000812 | 0.001353 |
| mp_slice.test | RUN | 0.282014 | 2.248197 | 1.077115 | 0.001812 | 0.001900 | 0.001608 |
| mp_slice_2.test | RUN | 0.024251 | 0.052328 | 0.068264 | 0.000630 | 0.000815 | 0.001606 |
| mp_replace.test | RUN | 0.177437 | 1.154569 | 0.678762 | 0.001692 | 0.001917 | 0.001566 |
| mp_replace_if.test | RUN | 0.178526 | 1.046231 | 0.621596 | 0.001543 | 0.001868 | 0.001434 |
| mp_replace_if_q.test | RUN | 0.178940 | 1.012492 | 0.579017 | 0.001365 | 0.001835 | 0.001617 |
| mp_copy_if.test | RUN | 0.172261 | 1.428607 | 0.581241 | 0.001738 | 0.001946 | 0.001656 |
| mp_copy_if_q.test | RUN | 0.169150 | 1.441394 | 0.576051 | 0.001488 | 0.001834 | 0.001739 |
| mp_remove.test | RUN | 0.171666 | 0.935861 | 0.596607 | 0.001826 | 0.001732 | 0.001599 |
| mp_remove_if.test | RUN | 0.178839 | 1.565606 | 0.624644 | 0.001604 | 0.001872 | 0.001646 |
| mp_remove_if_q.test | RUN | 0.220943 | 1.521519 | 0.639017 | 0.001820 | 0.001812 | 0.001569 |
| mp_partition.test | RUN | 0.221088 | 1.410969 | 0.659258 | 0.001746 | 0.001572 | 0.001438 |
| mp_partition_q.test | RUN | 0.180585 | 1.406224 | 0.636263 | 0.001690 | 0.001902 | 0.001483 |
| mp_sort.test | RUN | 0.176203 | 0.990227 | 0.589353 | 0.001510 | 0.001987 | 0.001562 |
| mp_sort_q.test | RUN | 0.173979 | 0.988673 | 0.580042 | 0.001914 | 0.001702 | 0.001488 |
| mp_find.test | RUN | 0.174172 | 1.075004 | 0.486293 | 0.001743 | 0.001621 | 0.001428 |
| mp_find_if.test | RUN | 0.162437 | 0.983049 | 0.449733 | 0.001726 | 0.001668 | 0.001424 |
| mp_find_if_q.test | RUN | 0.177309 | 1.123965 | 0.556699 | 0.001640 | 0.001940 | 0.001700 |
| mp_reverse.test | RUN | 0.337261 | 2.904582 | 1.131589 | 0.001962 | 0.001810 | 0.001703 |
| mp_fold.test | RUN | 0.577629 | 2.303304 | 2.956440 | 0.001783 | 0.001906 | 0.001416 |
| mp_fold_q.test | RUN | 0.170073 | 0.983272 | 0.540998 | 0.001429 | 0.001913 | 0.001739 |
| mp_fold_q_sf.test | RUN | 0.157553 | 0.484962 | 0.415077 | 0.001481 | 0.001854 | 0.001699 |
| mp_reverse_fold.test | RUN | 0.286815 | 2.175058 | 0.797217 | 0.001765 | 0.001760 | 0.001338 |
| mp_reverse_fold_q.test | RUN | 0.164873 | 1.239508 | 0.580720 | 0.001707 | 0.001604 | 0.001609 |
| mp_unique.test | RUN | 0.162765 | 1.089606 | 0.563282 | 0.001493 | 0.001765 | 0.001571 |
| mp_unique_if.test | RUN | 0.306755 | 2.257488 | 0.907415 | 0.001827 | 0.001566 | 0.001772 |
| mp_unique_if_q.test | RUN | 0.262390 | 2.204716 | 0.727307 | 0.001522 | 0.001764 | 0.001652 |
| mp_all_of.test | RUN | 0.416891 | 1.252058 | 0.961990 | 0.001858 | 0.001743 | 0.001342 |
| mp_all_of_q.test | RUN | 0.144163 | 0.544659 | 0.444296 | 0.001414 | 0.001848 | 0.001527 |
| mp_any_of.test | RUN | 0.438221 | 1.245572 | 0.970699 | 0.001658 | 0.001798 | 0.001402 |
| mp_any_of_q.test | RUN | 0.155452 | 0.520267 | 0.430842 | 0.002158 | 0.001758 | 0.001659 |
| mp_none_of.test | RUN | 0.450967 | 1.228882 | 0.967138 | 0.001794 | 0.001837 | 0.001542 |
| mp_none_of_q.test | RUN | 0.149142 | 0.518840 | 0.401196 | 0.001685 | 0.001560 | 0.001361 |
| mp_replace_at.test | RUN | 0.174981 | 1.044333 | 0.615295 | 0.001640 | 0.001384 | 0.001508 |
| mp_replace_at_c.test | RUN | 0.172363 | 1.069185 | 0.645616 | 0.001415 | 0.001752 | 0.001380 |
| mp_for_each.test | RUN | 0.166908 | 0.688993 | 0.671282 | 0.001274 | 0.001668 | 0.001478 |
| mp_insert.test | RUN | 0.255405 | 2.110993 | 0.909777 | 0.001728 | 0.001464 | 0.001562 |
| mp_insert_2.test | RUN | 0.022053 | 0.043958 | 0.071094 | 0.000535 | 0.000776 | 0.001324 |
| mp_erase.test | RUN | 0.295371 | 2.259767 | 1.068116 | 0.001643 | 0.001752 | 0.001502 |
| mp_erase_2.test | RUN | 0.021159 | 0.046248 | 0.065813 | 0.000822 | 0.000731 | 0.001606 |
| mp_with_index.test | RUN | 0.383874 | 4.707959 | 2.273582 | 0.001886 | 0.002358 | 0.001608 |
| mp_with_index_cx.test | RUN | 0.003253 | 0.016543 | 0.024656 | 0.000737 | 0.000741 | 0.001474 |
| mp_from_sequence.test | RUN | 0.171731 | 1.230667 | 0.617721 | 0.001515 | 0.001632 | 0.001544 |
| mp_from_sequence_2.test | RUN | 0.179238 | 1.379257 | 0.684205 | 0.001536 | 0.001662 | 0.001568 |
| mp_from_sequence_3.test | RUN | 0.150865 | 0.623923 | 0.483677 | 0.001583 | 0.001811 | 0.001556 |
| mp_min_element.test | RUN | 0.147741 | 0.589109 | 0.445836 | 0.001686 | 0.001727 | 0.001572 |
| mp_min_element_2.test | RUN | 0.023021 | 0.050427 | 0.062026 | 0.000740 | 0.000841 | 0.001624 |
| mp_min_element_q.test | RUN | 0.150946 | 0.574754 | 0.449787 | 0.001662 | 0.001541 | 0.001438 |
| mp_min_element_q_2.test | RUN | 0.022837 | 0.046850 | 0.066362 | 0.000543 | 0.000697 | 0.001506 |
| mp_max_element.test | RUN | 0.147042 | 0.567998 | 0.424799 | 0.001656 | 0.001738 | 0.001390 |
| mp_max_element_2.test | RUN | 0.023060 | 0.050658 | 0.066573 | 0.000728 | 0.000710 | 0.001588 |
| mp_max_element_q.test | RUN | 0.150766 | 0.563315 | 0.436652 | 0.001746 | 0.001884 | 0.001599 |
| mp_max_element_q_2.test | RUN | 0.023772 | 0.049703 | 0.070091 | 0.000660 | 0.000858 | 0.001538 |
| mp_nth_element.test | RUN | 0.167044 | 0.815763 | 0.543294 | 0.001713 | 0.001700 | 0.001442 |
| mp_nth_element_q.test | RUN | 0.162199 | 0.806317 | 0.544027 | 0.001489 | 0.001455 | 0.001371 |
| mp_back.test | RUN | 0.164360 | 0.671206 | 0.468057 | 0.001698 | 0.001900 | 0.001482 |
| mp_back_2.test | RUN | 0.023385 | 0.043307 | 0.069112 | 0.000587 | 0.000540 | 0.001276 |
| mp_pop_back.test | RUN | 0.434173 | 4.415781 | 1.116993 | 0.001511 | 0.001898 | 0.001602 |
| mp_pop_back_2.test | RUN | 0.023102 | 0.048418 | 0.068321 | 0.000782 | 0.000607 | 0.001531 |
| mp_flatten.test | RUN | 0.184878 | 1.567660 | 0.713266 | 0.001534 | 0.001727 | 0.001516 |
| mp_rotate_left.test | RUN | 0.182634 | 1.678880 | 0.709346 | 0.001424 | 0.001605 | 0.001617 |
| mp_rotate_right.test | RUN | 0.191137 | 1.694228 | 0.720526 | 0.001452 | 0.001580 | 0.001663 |
| mp_power_set.test | RUN | 0.186792 | 1.585517 | 0.747352 | 0.001564 | 0.001680 | 0.001417 |
| mp_partial_sum.test | RUN | 0.248582 | 2.130696 | 0.847895 | 0.001828 | 0.001414 | 0.001499 |
| mp_iterate.test | RUN | 0.159620 | 0.643858 | 0.585457 | 0.001480 | 0.001789 | 0.001523 |
| mp_pairwise_fold.test | RUN | 0.179528 | 1.439086 | 0.789835 | 0.001388 | 0.001810 | 0.001632 |
| mp_pairwise_fold_q.test | RUN | 0.146818 | 0.452147 | 0.422475 | 0.001630 | 0.001603 | 0.001680 |
| mp_sliding_fold.test | RUN | 0.348907 | 2.857784 | 1.445076 | 0.001564 | 0.001768 | 0.001606 |
| mp_sliding_fold_q.test | RUN | 0.346743 | 2.856417 | 1.415831 | 0.001582 | 0.001672 | 0.001602 |
| mp_intersperse.test | RUN | 0.178975 | 1.056520 | 0.647445 | 0.001423 | 0.001938 | 0.001646 |
| mp_split.test | RUN | 0.247592 | 2.027123 | 0.907923 | 0.001410 | 0.001924 | 0.001114 |
| mp_join.test | RUN | 0.201577 | 1.715030 | 0.792657 | 0.001688 | 0.001516 | 0.001818 |
| integral.test | RUN | 0.154619 | 0.772279 | 0.509761 | 0.001665 | 0.001824 | 0.001613 |
| mp_value.test | RUN | 0.010158 | 0.030096 | 0.042497 | 0.000691 | 0.000581 | 0.001612 |
| mp_identity.test | RUN | 0.144698 | 0.711320 | 0.489805 | 0.001528 | 0.001798 | 0.001277 |
| mp_inherit.test | RUN | 0.139803 | 0.491812 | 0.432254 | 0.001473 | 0.001673 | 0.001712 |
| mp_if.test | RUN | 0.146629 | 0.596670 | 0.431146 | 0.001452 | 0.001448 | 0.001494 |
| mp_if_sf.test | RUN | 0.135612 | 0.434018 | 0.407697 | 0.001624 | 0.001799 | 0.001574 |
| mp_eval_if.test | RUN | 0.136959 | 0.603270 | 0.454671 | 0.001366 | 0.001209 | 0.001507 |
| mp_eval_if_sf.test | RUN | 0.127276 | 0.430036 | 0.374612 | 0.001416 | 0.001784 | 0.001583 |
| mp_valid.test | RUN | 0.134212 | 0.437744 | 0.377832 | 0.001756 | 0.001295 | 0.001746 |
| mp_defer.test | RUN | 0.134737 | 0.724594 | 0.498326 | 0.001806 | 0.001840 | 0.001446 |
| mp_quote.test | RUN | 0.147663 | 0.735452 | 0.509765 | 0.001771 | 0.001848 | 0.001546 |
| mp_invoke_q.test | RUN | 0.164329 | 0.944444 | 0.553416 | 0.001626 | 0.001680 | 0.001614 |
| mp_invoke_q_sf.test | RUN | 0.133170 | 0.427815 | 0.414102 | 0.001394 | 0.001818 | 0.001484 |
| mp_quote_trait.test | RUN | 0.151043 | 0.807160 | 0.482195 | 0.001792 | 0.001685 | 0.001427 |
| mp_cond.test | RUN | 0.136862 | 0.510839 | 0.419797 | 0.001518 | 0.001889 | 0.001344 |
| mp_cond_sf.test | RUN | 0.139205 | 0.433183 | 0.410249 | 0.001526 | 0.001702 | 0.001720 |
| mp_not_fn.test | RUN | 0.137288 | 0.429641 | 0.402790 | 0.001524 | 0.001798 | 0.001400 |
| mp_eval_if_not.test | RUN | 0.146283 | 0.584626 | 0.436782 | 0.001734 | 0.001613 | 0.001387 |
| mp_eval_or.test | RUN | 0.137661 | 0.325552 | 0.391377 | 0.001292 | 0.002032 | 0.001358 |
| mp_compose.test | RUN | 0.152250 | 1.011582 | 0.540024 | 0.001579 | 0.001430 | 0.001316 |
| mp_valid_and_true.test | RUN | 0.136945 | 0.523855 | 0.427278 | 0.001742 | 0.001774 | 0.001617 |
| mp_compose_sf.test | COMPILE | 0.035579 | 0.062468 | 0.093097 | — | — | — |
| integer_sequence.test | RUN | 0.162861 | 0.998565 | 0.635805 | 0.001497 | 0.001353 | 0.001282 |
| tuple_for_each.test | RUN | 0.144966 | 0.390932 | 0.462211 | 0.001453 | 0.001628 | 0.001682 |
| tuple_for_each_cx.test | COMPILE | 0.027051 | 0.056140 | 0.095129 | — | — | — |
| tuple_apply.test | RUN | 0.154391 | 0.388549 | 0.438567 | 0.001643 | 0.001582 | 0.001689 |
| tuple_apply_cx.test | COMPILE | 0.040068 | 0.069082 | 0.103206 | — | — | — |
| construct_from_tuple.test | RUN | 0.147188 | 0.398345 | 0.435177 | 0.001844 | 0.001499 | 0.001536 |
| construct_from_tuple_cx.test | COMPILE | 0.039123 | 0.080344 | 0.103068 | — | — | — |
| tuple_transform.test | RUN | 0.229492 | 0.785093 | 0.853679 | 0.001666 | 0.001216 | 0.001378 |
| tuple_transform_2.test | RUN | 0.201868 | 0.596031 | 0.769022 | 0.001640 | 0.001521 | 0.001283 |
| tuple_transform_cx.test | COMPILE | 0.033201 | 0.068039 | 0.099028 | — | — | — |
| mp_set_contains.test | RUN | 0.145136 | 0.505682 | 0.434257 | 0.001521 | 0.001385 | 0.001483 |
| mp_set_push_back.test | RUN | 0.184056 | 1.611556 | 0.751926 | 0.001829 | 0.001715 | 0.001711 |
| mp_set_push_front.test | RUN | 0.253649 | 1.904128 | 0.858595 | 0.001566 | 0.001410 | 0.001341 |
| mp_is_set.test | RUN | 0.142301 | 0.508872 | 0.424605 | 0.001558 | 0.001846 | 0.001679 |
| mp_set_union.test | RUN | 0.182413 | 1.364678 | 0.713606 | 0.001270 | 0.001762 | 0.001401 |
| mp_set_union_sf.test | RUN | 0.138308 | 0.443126 | 0.384579 | 0.001767 | 0.001998 | 0.001464 |
| mp_set_difference.test | RUN | 0.163426 | 1.052622 | 0.584483 | 0.001454 | 0.001826 | 0.001603 |
| mp_set_difference_sf.test | RUN | 0.142422 | 0.441554 | 0.390499 | 0.001391 | 0.001608 | 0.001583 |
| mp_set_intersection.test | RUN | 0.159267 | 1.059616 | 0.568244 | 0.001557 | 0.001791 | 0.001561 |
| mp_set_intersection_sf.test | RUN | 0.139335 | 0.422321 | 0.383111 | 0.001685 | 0.001755 | 0.001263 |
| mp_all.test | RUN | 0.141984 | 0.514900 | 0.428469 | 0.001658 | 0.001607 | 0.001641 |
| mp_all_2.test | RUN | 0.426272 | 1.130042 | 0.960941 | 0.001722 | 0.001807 | 0.001438 |
| mp_and.test | RUN | 0.142671 | 0.522168 | 0.419499 | 0.001769 | 0.001629 | 0.001646 |
| mp_any.test | RUN | 0.147857 | 0.537816 | 0.428150 | 0.001757 | 0.001614 | 0.001657 |
| mp_any_2.test | RUN | 0.421680 | 1.120294 | 0.932551 | 0.001622 | 0.001307 | 0.001625 |
| mp_or.test | RUN | 0.146886 | 0.521564 | 0.419720 | 0.001748 | 0.001464 | 0.001681 |
| mp_same.test | RUN | 0.286555 | 0.909484 | 0.674042 | 0.001488 | 0.001492 | 0.001333 |
| mp_plus.test | RUN | 0.153290 | 0.606306 | 0.459181 | 0.001398 | 0.001686 | 0.001343 |
| mp_less.test | RUN | 0.147371 | 0.488229 | 0.401183 | 0.001748 | 0.001495 | 0.001377 |
| mp_min.test | RUN | 0.140742 | 0.447917 | 0.402498 | 0.001456 | 0.001894 | 0.001511 |
| mp_max.test | RUN | 0.144852 | 0.518713 | 0.413128 | 0.001472 | 0.001776 | 0.001411 |
| mp_similar.test | RUN | 0.140529 | 0.506394 | 0.403098 | 0.001577 | 0.001902 | 0.001545 |
| mp_map_find.test | RUN | 0.169618 | 0.944686 | 0.531105 | 0.001860 | 0.001456 | 0.001470 |
| mp_map_find_2.test | RUN | 0.152638 | 0.377634 | 0.440212 | 0.001512 | 0.001652 | 0.001466 |
| mp_map_find_3.test | RUN | 0.150702 | 0.364653 | 0.465645 | 0.001454 | 0.001482 | 0.001494 |
| mp_map_find_4.test | RUN | 0.141707 | 0.345352 | 0.422689 | 0.001410 | 0.001477 | 0.001438 |
| mp_map_contains.test | RUN | 0.149146 | 0.539668 | 0.399333 | 0.001742 | 0.001888 | 0.001447 |
| mp_map_insert.test | RUN | 0.184810 | 1.751870 | 0.754709 | 0.001680 | 0.001854 | 0.001500 |
| mp_map_replace.test | RUN | 0.257377 | 2.014266 | 0.880021 | 0.001442 | 0.001810 | 0.001284 |
| mp_map_erase.test | RUN | 0.183791 | 1.479992 | 0.720158 | 0.001400 | 0.001841 | 0.001469 |
| mp_map_update.test | RUN | 0.164527 | 0.990574 | 0.559980 | 0.001693 | 0.001822 | 0.001194 |
| mp_map_update_q.test | RUN | 0.162550 | 0.995653 | 0.555601 | 0.001818 | 0.001646 | 0.001407 |
| mp_map_keys.test | RUN | 0.163877 | 0.886467 | 0.546242 | 0.001414 | 0.001537 | 0.001516 |
| mp_is_map.test | RUN | 0.153377 | 0.557091 | 0.442202 | 0.001518 | 0.001699 | 0.001275 |
| mp_bind.test | RUN | 0.182471 | 1.559829 | 0.663893 | 0.001723 | 0.001730 | 0.001575 |
| mp_bind_q.test | RUN | 0.162375 | 0.966866 | 0.547140 | 0.001471 | 0.001553 | 0.001258 |
| mp_bind_front.test | RUN | 0.159523 | 1.093807 | 0.519123 | 0.001533 | 0.001445 | 0.001441 |
| mp_bind_back.test | RUN | 0.164181 | 1.110344 | 0.532183 | 0.001697 | 0.001670 | 0.001411 |
| mp_lambda.test | RUN | 0.363919 | 3.304849 | 1.447030 | 0.001502 | 0.001364 | 0.001405 |
| mpl.test | RUN | 0.312948 | 0.840061 | 1.134087 | 0.001412 | 0.001818 | 0.001536 |
| mpl_list.test | RUN | 0.181175 | 0.632041 | 0.517033 | 0.001529 | 0.001486 | 0.001546 |
| mpl_tuple.test | RUN | 0.180307 | 0.631474 | 0.505428 | 0.001624 | 0.001436 | 0.001412 |
| version.test | RUN | 0.091090 | 0.245790 | 0.300326 | 0.001642 | 0.001828 | 0.001251 |
| mp11_version.test | RUN | 0.111856 | 0.262242 | 0.329006 | 0.001432 | 0.001482 | 0.001268 |
| list_version.test | RUN | 0.093558 | 0.235245 | 0.261383 | 0.001604 | 0.001485 | 0.001586 |
| algorithm_version.test | RUN | 0.105254 | 0.249102 | 0.284047 | 0.001576 | 0.001696 | 0.001398 |
| integral_version.test | RUN | 0.096557 | 0.249381 | 0.262817 | 0.001498 | 0.001475 | 0.001233 |
| utility_version.test | RUN | 0.096192 | 0.240482 | 0.250100 | 0.001472 | 0.001683 | 0.001286 |
| function_version.test | RUN | 0.097823 | 0.234065 | 0.263612 | 0.001603 | 0.001659 | 0.001191 |
| map_version.test | RUN | 0.110627 | 0.267141 | 0.280562 | 0.001460 | 0.001742 | 0.001414 |
| set_version.test | RUN | 0.092695 | 0.243916 | 0.256284 | 0.001456 | 0.001542 | 0.001391 |
| bind_version.test | RUN | 0.105725 | 0.252656 | 0.281768 | 0.001452 | 0.001717 | 0.001403 |
| integer_sequence_version.test | RUN | 0.093943 | 0.248691 | 0.261172 | 0.001720 | 0.001659 | 0.001370 |
| tuple_version.test | RUN | 0.108177 | 0.254176 | 0.179180 | 0.001416 | 0.001194 | 0.000993 |
| mpl_version.test | RUN | 0.084424 | 0.199244 | 0.279759 | 0.001211 | 0.001327 | 0.001146 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.019× | 1.039×, 0.998× | 0.971× |
| clang | 1.090×† | 1.055×, 1.126× | 1.024× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000874s | 0.000864s | 0.000920s | byte equality observed |
| bind_version.test | 10 | 0.000872s | 0.000867s | 0.000924s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000901s | 0.000863s | 0.000942s | byte equality observed |
| function_version.test | 10 | 0.000892s | 0.000867s | 0.000912s | byte equality observed |
| integer_sequence.test | 10 | 0.000894s | 0.000863s | 0.000942s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000881s | 0.000858s | 0.000937s | byte equality observed |
| integral.test | 10 | 0.000889s | 0.000845s | 0.000921s | byte equality observed |
| integral_version.test | 10 | 0.000880s | 0.000848s | 0.000930s | byte equality observed |
| list_version.test | 10 | 0.000884s | 0.000858s | 0.000945s | byte equality observed |
| map_version.test | 10 | 0.000885s | 0.000853s | 0.000941s | byte equality observed |
| mp11_version.test | 10 | 0.000889s | 0.000872s | 0.000902s | byte equality observed |
| mp_all.test | 10 | 0.000878s | 0.000891s | 0.000929s | byte equality observed |
| mp_all_2.test | 10 | 0.000910s | 0.000874s | 0.000918s | byte equality observed |
| mp_all_of.test | 10 | 0.000894s | 0.000903s | 0.000965s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000898s | 0.000917s | 0.000915s | byte equality observed |
| mp_and.test | 10 | 0.000896s | 0.000898s | 0.000915s | byte equality observed |
| mp_any.test | 10 | 0.000907s | 0.000885s | 0.000922s | byte equality observed |
| mp_any_2.test | 10 | 0.000907s | 0.000879s | 0.000940s | byte equality observed |
| mp_any_of.test | 10 | 0.000900s | 0.000899s | 0.000912s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000911s | 0.000933s | 0.000921s | byte equality observed |
| mp_append.test | 10 | 0.000908s | 0.000942s | 0.000922s | byte equality observed |
| mp_append_2.test | 10 | 0.000925s | 0.000925s | 0.000920s | byte equality observed |
| mp_append_3.test | 10 | 0.000421s | 0.000437s | 0.000891s | byte equality observed |
| mp_append_sf.test | 10 | 0.000894s | 0.000904s | 0.000911s | byte equality observed |
| mp_apply_q.test | 10 | 0.000873s | 0.000891s | 0.000920s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000893s | 0.000899s | 0.000923s | byte equality observed |
| mp_assign.test | 10 | 0.000902s | 0.000886s | 0.000931s | byte equality observed |
| mp_assign_2.test | 10 | 0.000437s | 0.000416s | 0.000903s | byte equality observed |
| mp_at.test | 10 | 0.000923s | 0.000888s | 0.000913s | byte equality observed |
| mp_at_2.test | 10 | 0.000425s | 0.000419s | 0.000901s | byte equality observed |
| mp_at_sf.test | 10 | 0.000888s | 0.000918s | 0.000931s | byte equality observed |
| mp_back.test | 10 | 0.000890s | 0.000896s | 0.000917s | byte equality observed |
| mp_back_2.test | 10 | 0.000441s | 0.000420s | 0.000911s | byte equality observed |
| mp_bind.test | 10 | 0.000908s | 0.000931s | 0.000937s | byte equality observed |
| mp_bind_back.test | 10 | 0.000870s | 0.000873s | 0.000922s | byte equality observed |
| mp_bind_front.test | 10 | 0.000889s | 0.000934s | 0.000918s | byte equality observed |
| mp_bind_q.test | 10 | 0.000897s | 0.000941s | 0.000915s | byte equality observed |
| mp_clear.test | 10 | 0.000917s | 0.000909s | 0.000911s | byte equality observed |
| mp_clear_2.test | 10 | 0.000429s | 0.000422s | 0.000905s | byte equality observed |
| mp_compose.test | 10 | 0.000890s | 0.000891s | 0.000913s | byte equality observed |
| mp_cond.test | 10 | 0.000894s | 0.000867s | 0.000937s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000914s | 0.000883s | 0.000925s | byte equality observed |
| mp_contains.test | 10 | 0.000898s | 0.000881s | 0.000930s | byte equality observed |
| mp_copy_if.test | 10 | 0.000928s | 0.000865s | 0.000916s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000896s | 0.000873s | 0.000922s | byte equality observed |
| mp_count.test | 10 | 0.000898s | 0.000867s | 0.000953s | byte equality observed |
| mp_count_if.test | 10 | 0.000915s | 0.000888s | 0.000940s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000886s | 0.000869s | 0.000930s | byte equality observed |
| mp_defer.test | 10 | 0.000883s | 0.000903s | 0.000946s | byte equality observed |
| mp_drop.test | 10 | 0.000925s | 0.000873s | 0.000922s | byte equality observed |
| mp_drop_2.test | 10 | 0.000431s | 0.000419s | 0.000903s | byte equality observed |
| mp_empty.test | 10 | 0.000911s | 0.000881s | 0.000939s | byte equality observed |
| mp_empty_2.test | 10 | 0.000417s | 0.000410s | 0.000899s | byte equality observed |
| mp_erase.test | 10 | 0.000928s | 0.000908s | 0.000919s | byte equality observed |
| mp_erase_2.test | 10 | 0.000432s | 0.000415s | 0.000901s | byte equality observed |
| mp_eval_if.test | 10 | 0.000896s | 0.000893s | 0.000904s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000891s | 0.000892s | 0.000951s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000892s | 0.000876s | 0.000948s | byte equality observed |
| mp_eval_or.test | 10 | 0.000906s | 0.000912s | 0.000918s | byte equality observed |
| mp_fill.test | 10 | 0.000891s | 0.000892s | 0.000924s | byte equality observed |
| mp_fill_2.test | 10 | 0.000436s | 0.000406s | 0.000919s | byte equality observed |
| mp_filter.test | 10 | 0.000897s | 0.000876s | 0.000917s | byte equality observed |
| mp_find.test | 10 | 0.000886s | 0.000866s | 0.000961s | byte equality observed |
| mp_find_if.test | 10 | 0.000898s | 0.000863s | 0.000924s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000899s | 0.000867s | 0.000911s | byte equality observed |
| mp_flatten.test | 10 | 0.000907s | 0.000863s | 0.000933s | byte equality observed |
| mp_fold.test | 10 | 0.000930s | 0.000872s | 0.000922s | byte equality observed |
| mp_fold_q.test | 10 | 0.000894s | 0.000880s | 0.000921s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000923s | 0.000865s | 0.000905s | byte equality observed |
| mp_for_each.test | 10 | 0.000898s | 0.000867s | 0.000899s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000892s | 0.000879s | 0.000915s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000903s | 0.000867s | 0.000906s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000895s | 0.000869s | 0.000900s | byte equality observed |
| mp_front.test | 10 | 0.000899s | 0.000882s | 0.000918s | byte equality observed |
| mp_front_2.test | 10 | 0.000431s | 0.000406s | 0.000912s | byte equality observed |
| mp_identity.test | 10 | 0.000905s | 0.000868s | 0.000914s | byte equality observed |
| mp_if.test | 10 | 0.000884s | 0.000850s | 0.000940s | byte equality observed |
| mp_if_sf.test | 10 | 0.000894s | 0.000864s | 0.000923s | byte equality observed |
| mp_inherit.test | 10 | 0.000909s | 0.000879s | 0.000922s | byte equality observed |
| mp_insert.test | 10 | 0.000932s | 0.000889s | 0.000919s | byte equality observed |
| mp_insert_2.test | 10 | 0.000428s | 0.000417s | 0.000915s | byte equality observed |
| mp_intersperse.test | 10 | 0.000890s | 0.000912s | 0.000926s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000887s | 0.000907s | 0.000925s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000894s | 0.000905s | 0.000932s | byte equality observed |
| mp_iota.test | 10 | 0.000897s | 0.000907s | 0.000917s | byte equality observed |
| mp_iota_2.test | 10 | 0.000901s | 0.000917s | 0.000918s | byte equality observed |
| mp_is_list.test | 10 | 0.000897s | 0.000946s | 0.000927s | byte equality observed |
| mp_is_map.test | 10 | 0.000888s | 0.000926s | 0.000942s | byte equality observed |
| mp_is_set.test | 10 | 0.000885s | 0.000925s | 0.000913s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000894s | 0.000877s | 0.000923s | byte equality observed |
| mp_iterate.test | 10 | 0.000880s | 0.000874s | 0.000914s | byte equality observed |
| mp_join.test | 10 | 0.000914s | 0.000911s | 0.000914s | byte equality observed |
| mp_lambda.test | 10 | 0.000925s | 0.000916s | 0.000912s | byte equality observed |
| mp_less.test | 10 | 0.000883s | 0.000880s | 0.000916s | byte equality observed |
| mp_list_c.test | 10 | 0.000908s | 0.000873s | 0.000904s | byte equality observed |
| mp_list_v.test | 10 | 0.000428s | 0.000420s | 0.000901s | byte equality observed |
| mp_map_contains.test | 10 | 0.000921s | 0.000895s | 0.000907s | byte equality observed |
| mp_map_erase.test | 10 | 0.000898s | 0.000869s | 0.000898s | byte equality observed |
| mp_map_find.test | 10 | 0.000904s | 0.000882s | 0.000921s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000907s | 0.000889s | 0.000935s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000901s | 0.000878s | 0.000946s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000910s | 0.000850s | 0.000946s | byte equality observed |
| mp_map_insert.test | 10 | 0.000901s | 0.000895s | 0.000909s | byte equality observed |
| mp_map_keys.test | 10 | 0.000894s | 0.000899s | 0.000918s | byte equality observed |
| mp_map_replace.test | 10 | 0.000923s | 0.000879s | 0.000911s | byte equality observed |
| mp_map_update.test | 10 | 0.000883s | 0.000907s | 0.000910s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000873s | 0.000870s | 0.000900s | byte equality observed |
| mp_max.test | 10 | 0.000895s | 0.000901s | 0.000928s | byte equality observed |
| mp_max_element.test | 10 | 0.000902s | 0.000880s | 0.000914s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000421s | 0.000414s | 0.000898s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000895s | 0.000872s | 0.000904s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000423s | 0.000411s | 0.000893s | byte equality observed |
| mp_min.test | 10 | 0.000863s | 0.000937s | 0.000926s | byte equality observed |
| mp_min_element.test | 10 | 0.000882s | 0.000878s | 0.000909s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000425s | 0.000411s | 0.000900s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000888s | 0.000865s | 0.000927s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000416s | 0.000423s | 0.000899s | byte equality observed |
| mp_none_of.test | 10 | 0.000878s | 0.000879s | 0.000914s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000880s | 0.000887s | 0.000939s | byte equality observed |
| mp_not_fn.test | 10 | 0.000884s | 0.000859s | 0.000915s | byte equality observed |
| mp_nth_element.test | 10 | 0.000859s | 0.000855s | 0.000899s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000871s | 0.000856s | 0.000921s | byte equality observed |
| mp_or.test | 10 | 0.000871s | 0.000862s | 0.000909s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000877s | 0.000860s | 0.000914s | byte equality observed |
| mp_pairwise_fold_q.test | 7 | 0.000884s | 0.000880s | 0.000912s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000916s | 0.000875s | 0.000937s | byte equality observed |
| mp_partition.test | 10 | 0.000879s | 0.000867s | 0.000916s | byte equality observed |
| mp_partition_q.test | 10 | 0.000910s | 0.000870s | 0.000940s | byte equality observed |
| mp_plus.test | 10 | 0.000886s | 0.000846s | 0.000929s | byte equality observed |
| mp_pop_back.test | 10 | 0.000894s | 0.000878s | 0.000930s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000413s | 0.000408s | 0.000900s | byte equality observed |
| mp_pop_front.test | 10 | 0.000896s | 0.000858s | 0.000916s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000417s | 0.000412s | 0.000902s | byte equality observed |
| mp_power_set.test | 10 | 0.000907s | 0.000847s | 0.000929s | byte equality observed |
| mp_product.test | 10 | 0.000875s | 0.000873s | 0.000923s | byte equality observed |
| mp_push_back.test | 10 | 0.000878s | 0.000885s | 0.000933s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000420s | 0.000422s | 0.000909s | byte equality observed |
| mp_push_front.test | 10 | 0.000900s | 0.000880s | 0.000914s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000427s | 0.000417s | 0.000883s | byte equality observed |
| mp_quote.test | 10 | 0.000903s | 0.000918s | 0.000922s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000889s | 0.000870s | 0.000927s | byte equality observed |
| mp_remove.test | 10 | 0.000901s | 0.000918s | 0.000916s | byte equality observed |
| mp_remove_if.test | 10 | 0.000907s | 0.000908s | 0.000935s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000906s | 0.000865s | 0.000915s | byte equality observed |
| mp_rename.test | 10 | 0.000913s | 0.000904s | 0.000908s | byte equality observed |
| mp_rename_2.test | 10 | 0.000423s | 0.000445s | 0.000896s | byte equality observed |
| mp_rename_v.test | 10 | 0.000429s | 0.000427s | 0.000913s | byte equality observed |
| mp_repeat.test | 10 | 0.000965s | 0.000964s | 0.000925s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000416s | 0.000416s | 0.000907s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000902s | 0.000913s | 0.000920s | byte equality observed |
| mp_replace.test | 10 | 0.000892s | 0.000894s | 0.000926s | byte equality observed |
| mp_replace_at.test | 10 | 0.000903s | 0.000890s | 0.000922s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000882s | 0.000877s | 0.000944s | byte equality observed |
| mp_replace_front.test | 10 | 0.000896s | 0.000918s | 0.000917s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000426s | 0.000419s | 0.000915s | byte equality observed |
| mp_replace_if.test | 10 | 0.000896s | 0.000879s | 0.000965s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000907s | 0.000894s | 0.000950s | byte equality observed |
| mp_replace_second.test | 10 | 0.000916s | 0.000882s | 0.000944s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000422s | 0.000421s | 0.000916s | byte equality observed |
| mp_replace_third.test | 10 | 0.000908s | 0.000879s | 0.000931s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000430s | 0.000413s | 0.000895s | byte equality observed |
| mp_reverse.test | 10 | 0.000926s | 0.000879s | 0.000941s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000911s | 0.000882s | 0.000906s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000898s | 0.000860s | 0.001000s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000900s | 0.000903s | 0.000923s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000912s | 0.000903s | 0.000958s | byte equality observed |
| mp_same.test | 10 | 0.000902s | 0.000871s | 0.000946s | byte equality observed |
| mp_second.test | 10 | 0.000925s | 0.000903s | 0.000948s | byte equality observed |
| mp_second_2.test | 10 | 0.000426s | 0.000418s | 0.000922s | byte equality observed |
| mp_set_contains.test | 10 | 0.000866s | 0.000892s | 0.000928s | byte equality observed |
| mp_set_difference.test | 10 | 0.000895s | 0.000867s | 0.000914s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000881s | 0.000874s | 0.000931s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000910s | 0.000901s | 0.000923s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000884s | 0.000890s | 0.000906s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000882s | 0.000888s | 0.000921s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000898s | 0.000945s | 0.000924s | byte equality observed |
| mp_set_union.test | 10 | 0.000922s | 0.000889s | 0.000909s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000887s | 0.000886s | 0.000917s | byte equality observed |
| mp_similar.test | 10 | 0.000892s | 0.000889s | 0.000926s | byte equality observed |
| mp_size.test | 10 | 0.000893s | 0.000889s | 0.000934s | byte equality observed |
| mp_size_2.test | 10 | 0.000421s | 0.000415s | 0.000908s | byte equality observed |
| mp_slice.test | 10 | 0.000921s | 0.000909s | 0.000914s | byte equality observed |
| mp_slice_2.test | 10 | 0.000417s | 0.000406s | 0.000912s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000915s | 0.000891s | 0.000943s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000921s | 0.000901s | 0.000919s | byte equality observed |
| mp_sort.test | 10 | 0.000886s | 0.000875s | 0.000909s | byte equality observed |
| mp_sort_q.test | 10 | 0.000862s | 0.000871s | 0.000915s | byte equality observed |
| mp_split.test | 10 | 0.000890s | 0.000883s | 0.000916s | byte equality observed |
| mp_starts_with.test | 10 | 0.000889s | 0.000877s | 0.000942s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000876s | 0.000859s | 0.000918s | byte equality observed |
| mp_take.test | 10 | 0.000914s | 0.000893s | 0.000908s | byte equality observed |
| mp_take_2.test | 10 | 0.000414s | 0.000408s | 0.000886s | byte equality observed |
| mp_third.test | 10 | 0.000900s | 0.000889s | 0.000919s | byte equality observed |
| mp_third_2.test | 10 | 0.000420s | 0.000409s | 0.000913s | byte equality observed |
| mp_transform.test | 10 | 0.000909s | 0.000876s | 0.000927s | byte equality observed |
| mp_transform_2.test | 10 | 0.000846s | 0.000859s | 0.000898s | byte equality observed |
| mp_transform_front.test | 10 | 0.000895s | 0.000894s | 0.000911s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000420s | 0.000412s | 0.000913s | byte equality observed |
| mp_transform_if.test | 10 | 0.000908s | 0.000892s | 0.000921s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000879s | 0.000878s | 0.000948s | byte equality observed |
| mp_transform_q.test | 10 | 0.000900s | 0.000881s | 0.000932s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000906s | 0.000866s | 0.000916s | byte equality observed |
| mp_transform_second.test | 10 | 0.000885s | 0.000907s | 0.000911s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000422s | 0.000417s | 0.000913s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000882s | 0.000883s | 0.000940s | byte equality observed |
| mp_transform_third.test | 10 | 0.000890s | 0.000907s | 0.000914s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000424s | 0.000419s | 0.000889s | byte equality observed |
| mp_unique.test | 10 | 0.000883s | 0.000880s | 0.000926s | byte equality observed |
| mp_unique_if.test | 10 | 0.000882s | 0.000895s | 0.000955s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000897s | 0.000892s | 0.000912s | byte equality observed |
| mp_valid.test | 10 | 0.000867s | 0.000885s | 0.000930s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000894s | 0.000897s | 0.000923s | byte equality observed |
| mp_value.test | 10 | 0.000427s | 0.000415s | 0.000908s | byte equality observed |
| mp_with_index.test | 10 | 0.001288s | 0.001301s | 0.001255s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000422s | 0.000423s | 0.000897s | byte equality observed |
| mpl.test | 10 | 0.000906s | 0.000907s | 0.000923s | byte equality observed |
| mpl_list.test | 10 | 0.000889s | 0.000899s | 0.000918s | byte equality observed |
| mpl_tuple.test | 10 | 0.000892s | 0.000895s | 0.000925s | byte equality observed |
| mpl_version.test | 10 | 0.000880s | 0.000895s | 0.000917s | byte equality observed |
| set_version.test | 10 | 0.000877s | 0.000880s | 0.000911s | byte equality observed |
| tuple_apply.test | 10 | 0.000874s | 0.000867s | 0.000929s | byte equality observed |
| tuple_for_each.test | 10 | 0.000906s | 0.000892s | 0.000926s | byte equality observed |
| tuple_transform.test | 10 | 0.000885s | 0.000866s | 0.000926s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000878s | 0.000868s | 0.000927s | byte equality observed |
| tuple_version.test | 10 | 0.000889s | 0.000872s | 0.000903s | byte equality observed |
| utility_version.test | 10 | 0.000895s | 0.000860s | 0.000940s | byte equality observed |
| version.test | 10 | 0.000889s | 0.000875s | 0.000941s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
