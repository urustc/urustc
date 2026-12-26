# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.042605 | 0.084537 | 0.125985 | — | — | — |
| complex_h.test | COMPILE | 0.176243 | 0.372360 | 0.502986 | — | — | — |
| mp_size.test | RUN | 0.208448 | 1.199223 | 0.633352 | 0.001710 | 0.001612 | 0.001554 |
| mp_size_2.test | RUN | 0.016902 | 0.041116 | 0.055330 | 0.000722 | 0.000718 | 0.001674 |
| mp_empty.test | RUN | 0.197427 | 0.725730 | 0.617455 | 0.001600 | 0.001724 | 0.001608 |
| mp_empty_2.test | RUN | 0.018063 | 0.042439 | 0.060805 | 0.000714 | 0.000681 | 0.001617 |
| mp_assign.test | RUN | 0.223347 | 1.591757 | 0.844198 | 0.001508 | 0.001759 | 0.001360 |
| mp_assign_2.test | RUN | 0.017672 | 0.042411 | 0.060113 | 0.000801 | 0.000786 | 0.001443 |
| mp_clear.test | RUN | 0.193486 | 0.665023 | 0.638583 | 0.001594 | 0.001461 | 0.001726 |
| mp_clear_2.test | RUN | 0.018154 | 0.042830 | 0.056662 | 0.000854 | 0.000774 | 0.001591 |
| mp_front.test | RUN | 0.207604 | 1.063462 | 0.694263 | 0.001512 | 0.001694 | 0.001432 |
| mp_front_2.test | RUN | 0.017763 | 0.039315 | 0.058635 | 0.000795 | 0.000711 | 0.001596 |
| mp_pop_front.test | RUN | 0.203542 | 1.111433 | 0.731477 | 0.001676 | 0.001599 | 0.001390 |
| mp_pop_front_2.test | RUN | 0.017840 | 0.041576 | 0.059141 | 0.000639 | 0.000733 | 0.001406 |
| mp_second.test | RUN | 0.200540 | 0.709808 | 0.690304 | 0.001586 | 0.001764 | 0.001440 |
| mp_second_2.test | RUN | 0.017404 | 0.042676 | 0.056602 | 0.000691 | 0.000736 | 0.001648 |
| mp_third.test | RUN | 0.195345 | 0.642811 | 0.609640 | 0.001644 | 0.001740 | 0.001709 |
| mp_third_2.test | RUN | 0.017539 | 0.041807 | 0.060901 | 0.000756 | 0.000638 | 0.001392 |
| mp_push_front.test | RUN | 0.258253 | 2.386037 | 1.151437 | 0.001598 | 0.001828 | 0.001677 |
| mp_push_front_2.test | RUN | 0.017664 | 0.041096 | 0.059594 | 0.000640 | 0.000818 | 0.001643 |
| mp_push_back.test | RUN | 0.262795 | 2.381816 | 1.177152 | 0.001686 | 0.001666 | 0.001642 |
| mp_push_back_2.test | RUN | 0.017707 | 0.043496 | 0.059800 | 0.000778 | 0.000640 | 0.001613 |
| mp_rename.test | RUN | 0.242449 | 2.187860 | 1.010416 | 0.001594 | 0.001628 | 0.001644 |
| mp_rename_2.test | RUN | 0.017287 | 0.041783 | 0.059665 | 0.000590 | 0.000835 | 0.001576 |
| mp_append.test | RUN | 0.252347 | 2.489233 | 1.076329 | 0.001707 | 0.001779 | 0.001703 |
| mp_append_2.test | RUN | 0.623005 | 5.594956 | 1.471400 | 0.001478 | 0.001603 | 0.001640 |
| mp_append_3.test | RUN | 0.017634 | 0.043014 | 0.060227 | 0.000738 | 0.000592 | 0.001660 |
| mp_append_sf.test | RUN | 0.188862 | 0.612234 | 0.601337 | 0.001611 | 0.001768 | 0.001612 |
| mp_replace_front.test | RUN | 0.231656 | 1.765801 | 0.862584 | 0.001597 | 0.001742 | 0.001380 |
| mp_replace_front_2.test | RUN | 0.016935 | 0.043672 | 0.060465 | 0.000582 | 0.000598 | 0.001649 |
| mp_replace_second.test | RUN | 0.221267 | 1.135124 | 0.815517 | 0.001605 | 0.001608 | 0.001692 |
| mp_replace_second_2.test | RUN | 0.017554 | 0.042414 | 0.059082 | 0.000676 | 0.000775 | 0.001470 |
| mp_replace_third.test | RUN | 0.216180 | 0.932938 | 0.725855 | 0.001554 | 0.001497 | 0.001636 |
| mp_replace_third_2.test | RUN | 0.017126 | 0.042698 | 0.060150 | 0.000596 | 0.000654 | 0.001631 |
| mp_apply_q.test | RUN | 0.245422 | 2.202857 | 0.983489 | 0.001694 | 0.001690 | 0.001595 |
| mp_apply_q_sf.test | RUN | 0.193559 | 0.623807 | 0.591246 | 0.001620 | 0.001662 | 0.001611 |
| mp_is_list.test | RUN | 0.197295 | 0.741666 | 0.633700 | 0.001464 | 0.001740 | 0.001624 |
| mp_list_c.test | RUN | 0.203525 | 0.891897 | 0.680515 | 0.001526 | 0.001802 | 0.001645 |
| mp_transform_front.test | RUN | 0.227012 | 1.768439 | 0.874710 | 0.001609 | 0.001804 | 0.001614 |
| mp_transform_front_2.test | RUN | 0.017752 | 0.042377 | 0.059860 | 0.000654 | 0.000706 | 0.001676 |
| mp_transform_second.test | RUN | 0.216061 | 1.521070 | 0.813699 | 0.001596 | 0.001700 | 0.001642 |
| mp_transform_second_2.test | RUN | 0.017369 | 0.042561 | 0.057606 | 0.000733 | 0.000767 | 0.001617 |
| mp_transform_third.test | RUN | 0.204691 | 1.147535 | 0.695982 | 0.001218 | 0.001791 | 0.001686 |
| mp_transform_third_2.test | RUN | 0.017677 | 0.043167 | 0.059430 | 0.000742 | 0.000738 | 0.001461 |
| mp_list_v.test | RUN | 0.016841 | 0.042979 | 0.058268 | 0.000648 | 0.000744 | 0.001544 |
| mp_rename_v.test | RUN | 0.016762 | 0.042087 | 0.057525 | 0.000677 | 0.000789 | 0.001418 |
| mp_is_value_list.test | RUN | 0.189377 | 0.456836 | 0.585916 | 0.001700 | 0.001566 | 0.001826 |
| mp_transform.test | RUN | 0.493805 | 3.738383 | 1.855523 | 0.001765 | 0.001604 | 0.001719 |
| mp_transform_2.test | RUN | 0.185772 | 0.406219 | 0.536548 | 0.001582 | 0.001804 | 0.001702 |
| mp_transform_q.test | RUN | 0.486206 | 3.557179 | 1.799219 | 0.001728 | 0.001735 | 0.001713 |
| mp_transform_q_2.test | RUN | 0.469994 | 1.111999 | 2.326657 | 0.001673 | 0.001722 | 0.001427 |
| mp_transform_sf.test | RUN | 0.203183 | 0.627291 | 0.641354 | 0.001626 | 0.001720 | 0.001734 |
| mp_transform_if.test | RUN | 0.244387 | 1.773222 | 0.975081 | 0.001677 | 0.001478 | 0.001746 |
| mp_transform_if_q.test | RUN | 0.249690 | 1.792472 | 0.988238 | 0.001724 | 0.001528 | 0.001702 |
| mp_filter.test | RUN | 0.220531 | 1.040652 | 0.739348 | 0.001442 | 0.001673 | 0.001576 |
| mp_fill.test | RUN | 0.208230 | 0.785228 | 0.697703 | 0.001717 | 0.001654 | 0.001751 |
| mp_fill_2.test | RUN | 0.030097 | 0.066909 | 0.094874 | 0.000750 | 0.000731 | 0.001652 |
| mp_count.test | RUN | 0.406591 | 1.904388 | 1.095565 | 0.001475 | 0.001597 | 0.001658 |
| mp_count_if.test | RUN | 0.420234 | 1.942069 | 1.207234 | 0.001523 | 0.001541 | 0.001513 |
| mp_count_if_q.test | RUN | 0.204366 | 1.252914 | 0.678989 | 0.001497 | 0.001658 | 0.001623 |
| mp_contains.test | RUN | 0.194291 | 0.752082 | 0.643847 | 0.001520 | 0.001744 | 0.001690 |
| mp_starts_with.test | RUN | 0.203746 | 0.762475 | 0.646699 | 0.001577 | 0.001680 | 0.001582 |
| mp_starts_with_sf.test | RUN | 0.200346 | 0.625791 | 0.631755 | 0.001552 | 0.001619 | 0.001667 |
| mp_repeat.test | RUN | 0.274148 | 3.167771 | 1.235996 | 0.001674 | 0.001705 | 0.001728 |
| mp_repeat_2.test | RUN | 0.031509 | 0.067788 | 0.098995 | 0.000679 | 0.000829 | 0.001773 |
| mp_repeat_3.test | RUN | 0.257529 | 0.398065 | 0.633167 | 0.001662 | 0.001727 | 0.001662 |
| mp_product.test | RUN | 0.238355 | 1.899727 | 0.933026 | 0.001578 | 0.001728 | 0.001656 |
| mp_drop.test | RUN | 0.253991 | 2.382195 | 1.058885 | 0.001485 | 0.001373 | 0.001721 |
| mp_drop_2.test | RUN | 0.031710 | 0.067053 | 0.094420 | 0.000641 | 0.000804 | 0.001616 |
| mp_iota.test | RUN | 0.243352 | 2.002231 | 0.916733 | 0.001755 | 0.001736 | 0.001724 |
| mp_iota_2.test | RUN | 0.261234 | 2.410937 | 1.035489 | 0.001546 | 0.001655 | 0.001570 |
| mp_at.test | RUN | 0.214983 | 1.039448 | 0.749585 | 0.001580 | 0.001651 | 0.001660 |
| mp_at_2.test | RUN | 0.031928 | 0.063707 | 0.099273 | 0.000690 | 0.000777 | 0.001682 |
| mp_at_sf.test | RUN | 0.203266 | 0.636000 | 0.625901 | 0.001685 | 0.001706 | 0.001638 |
| mp_take.test | RUN | 0.327988 | 3.138661 | 1.238049 | 0.001617 | 0.001687 | 0.001671 |
| mp_take_2.test | RUN | 0.032508 | 0.064016 | 0.098444 | 0.000809 | 0.000751 | 0.001561 |
| mp_slice.test | RUN | 0.433736 | 3.175477 | 1.610821 | 0.002012 | 0.001724 | 0.001552 |
| mp_slice_2.test | RUN | 0.031493 | 0.066964 | 0.101167 | 0.000751 | 0.000770 | 0.001633 |
| mp_replace.test | RUN | 0.242331 | 1.605438 | 1.017408 | 0.001572 | 0.001691 | 0.001672 |
| mp_replace_if.test | RUN | 0.235720 | 1.406134 | 0.924133 | 0.001814 | 0.001720 | 0.001512 |
| mp_replace_if_q.test | RUN | 0.236234 | 1.412431 | 0.941292 | 0.001616 | 0.001780 | 0.001761 |
| mp_copy_if.test | RUN | 0.240183 | 1.966225 | 0.895684 | 0.001795 | 0.001681 | 0.001675 |
| mp_copy_if_q.test | RUN | 0.243868 | 1.977153 | 0.879158 | 0.001721 | 0.001738 | 0.001828 |
| mp_remove.test | RUN | 0.234972 | 1.325119 | 0.919188 | 0.001781 | 0.001833 | 0.001516 |
| mp_remove_if.test | RUN | 0.243667 | 2.080588 | 0.948317 | 0.001718 | 0.001687 | 0.001717 |
| mp_remove_if_q.test | RUN | 0.244404 | 2.091274 | 0.979362 | 0.001578 | 0.001616 | 0.001602 |
| mp_partition.test | RUN | 0.247277 | 1.948006 | 1.005790 | 0.001598 | 0.001717 | 0.001544 |
| mp_partition_q.test | RUN | 0.248506 | 1.970843 | 1.037894 | 0.001875 | 0.001774 | 0.001680 |
| mp_sort.test | RUN | 0.237472 | 1.411109 | 0.900556 | 0.001607 | 0.001780 | 0.001682 |
| mp_sort_q.test | RUN | 0.235180 | 1.413429 | 0.889196 | 0.001853 | 0.001692 | 0.001614 |
| mp_find.test | RUN | 0.225441 | 1.500041 | 0.769746 | 0.001746 | 0.001670 | 0.001458 |
| mp_find_if.test | RUN | 0.216420 | 1.387424 | 0.736411 | 0.001820 | 0.001788 | 0.001537 |
| mp_find_if_q.test | RUN | 0.243053 | 1.553749 | 0.886021 | 0.001734 | 0.001704 | 0.001732 |
| mp_reverse.test | RUN | 0.499112 | 4.152401 | 1.765442 | 0.001516 | 0.001782 | 0.001704 |
| mp_fold.test | RUN | 0.856471 | 3.192717 | 4.541342 | 0.001576 | 0.001698 | 0.001631 |
| mp_fold_q.test | RUN | 0.226478 | 1.418913 | 0.849602 | 0.001710 | 0.001743 | 0.001699 |
| mp_fold_q_sf.test | RUN | 0.204196 | 0.631108 | 0.652814 | 0.001616 | 0.001583 | 0.001724 |
| mp_reverse_fold.test | RUN | 0.429200 | 3.072355 | 1.236846 | 0.001729 | 0.001620 | 0.001668 |
| mp_reverse_fold_q.test | RUN | 0.235550 | 1.685120 | 0.898899 | 0.001480 | 0.001711 | 0.001609 |
| mp_unique.test | RUN | 0.233798 | 1.526704 | 0.886392 | 0.001336 | 0.001367 | 0.001671 |
| mp_unique_if.test | RUN | 0.433885 | 3.237274 | 1.418153 | 0.001612 | 0.001747 | 0.001623 |
| mp_unique_if_q.test | RUN | 0.394672 | 3.186668 | 1.135422 | 0.001514 | 0.001748 | 0.001578 |
| mp_all_of.test | RUN | 0.587638 | 1.714378 | 1.513367 | 0.002119 | 0.001738 | 0.001738 |
| mp_all_of_q.test | RUN | 0.204615 | 0.730158 | 0.634126 | 0.001784 | 0.001724 | 0.001668 |
| mp_any_of.test | RUN | 0.555493 | 1.750827 | 1.477739 | 0.001703 | 0.001658 | 0.001584 |
| mp_any_of_q.test | RUN | 0.203531 | 0.681179 | 0.625786 | 0.001825 | 0.001676 | 0.001702 |
| mp_none_of.test | RUN | 0.588464 | 1.656563 | 1.490192 | 0.001623 | 0.001742 | 0.001645 |
| mp_none_of_q.test | RUN | 0.212603 | 0.752435 | 0.659551 | 0.001610 | 0.001700 | 0.001557 |
| mp_replace_at.test | RUN | 0.243110 | 1.548931 | 1.004518 | 0.001748 | 0.001793 | 0.001785 |
| mp_replace_at_c.test | RUN | 0.245287 | 1.520213 | 0.973146 | 0.001691 | 0.001581 | 0.001639 |
| mp_for_each.test | RUN | 0.239363 | 1.034253 | 1.038334 | 0.001479 | 0.001568 | 0.001636 |
| mp_insert.test | RUN | 0.407261 | 3.167153 | 1.474206 | 0.001597 | 0.001553 | 0.001642 |
| mp_insert_2.test | RUN | 0.031378 | 0.064179 | 0.093607 | 0.000598 | 0.000761 | 0.001553 |
| mp_erase.test | RUN | 0.444900 | 3.177921 | 1.719722 | 0.001853 | 0.001795 | 0.001628 |
| mp_erase_2.test | RUN | 0.031229 | 0.063411 | 0.095689 | 0.000780 | 0.000767 | 0.001734 |
| mp_with_index.test | RUN | 0.598740 | 6.574068 | 3.687074 | 0.002747 | 0.002084 | 0.001968 |
| mp_with_index_cx.test | RUN | 0.003440 | 0.020315 | 0.028219 | 0.000775 | 0.000767 | 0.001625 |
| mp_from_sequence.test | RUN | 0.241848 | 1.743373 | 0.955098 | 0.001551 | 0.001714 | 0.001580 |
| mp_from_sequence_2.test | RUN | 0.258204 | 2.073775 | 1.039251 | 0.001505 | 0.001766 | 0.001689 |
| mp_from_sequence_3.test | RUN | 0.213389 | 0.903522 | 0.725472 | 0.001737 | 0.001757 | 0.001497 |
| mp_min_element.test | RUN | 0.207576 | 0.825720 | 0.674252 | 0.001633 | 0.001597 | 0.001492 |
| mp_min_element_2.test | RUN | 0.030069 | 0.066928 | 0.099836 | 0.000703 | 0.000764 | 0.001533 |
| mp_min_element_q.test | RUN | 0.207063 | 0.827188 | 0.664699 | 0.001520 | 0.001771 | 0.001571 |
| mp_min_element_q_2.test | RUN | 0.032076 | 0.066064 | 0.098046 | 0.000661 | 0.000786 | 0.001636 |
| mp_max_element.test | RUN | 0.208287 | 0.822047 | 0.669787 | 0.001606 | 0.001507 | 0.001593 |
| mp_max_element_2.test | RUN | 0.032280 | 0.065789 | 0.099517 | 0.000694 | 0.000739 | 0.001710 |
| mp_max_element_q.test | RUN | 0.204379 | 0.819394 | 0.668448 | 0.001729 | 0.001699 | 0.001676 |
| mp_max_element_q_2.test | RUN | 0.031364 | 0.064078 | 0.099079 | 0.000666 | 0.000580 | 0.001451 |
| mp_nth_element.test | RUN | 0.227002 | 1.164879 | 0.827355 | 0.001493 | 0.001576 | 0.001534 |
| mp_nth_element_q.test | RUN | 0.227709 | 1.163809 | 0.829392 | 0.001738 | 0.001478 | 0.001476 |
| mp_back.test | RUN | 0.224613 | 0.948898 | 0.766078 | 0.001505 | 0.001730 | 0.001494 |
| mp_back_2.test | RUN | 0.031755 | 0.066211 | 0.097443 | 0.000657 | 0.000801 | 0.001493 |
| mp_pop_back.test | RUN | 0.683599 | 6.184322 | 1.678847 | 0.001696 | 0.001527 | 0.001717 |
| mp_pop_back_2.test | RUN | 0.030974 | 0.064008 | 0.093317 | 0.000851 | 0.000762 | 0.001622 |
| mp_flatten.test | RUN | 0.261196 | 2.260345 | 1.134728 | 0.001690 | 0.001730 | 0.001571 |
| mp_rotate_left.test | RUN | 0.262132 | 2.447645 | 1.106696 | 0.001604 | 0.001686 | 0.001724 |
| mp_rotate_right.test | RUN | 0.269144 | 2.454784 | 1.111376 | 0.001813 | 0.001782 | 0.001660 |
| mp_power_set.test | RUN | 0.263407 | 2.303188 | 1.120962 | 0.001685 | 0.001608 | 0.001510 |
| mp_partial_sum.test | RUN | 0.373685 | 3.121450 | 1.289972 | 0.001837 | 0.001761 | 0.001519 |
| mp_iterate.test | RUN | 0.234720 | 0.927697 | 0.875978 | 0.001696 | 0.001773 | 0.001481 |
| mp_pairwise_fold.test | RUN | 0.264478 | 2.149591 | 1.151020 | 0.001614 | 0.001841 | 0.001640 |
| mp_pairwise_fold_q.test | RUN | 0.198963 | 0.602457 | 0.626022 | 0.002418 | 0.001482 | 0.001700 |
| mp_sliding_fold.test | RUN | 0.567752 | 4.159786 | 2.136664 | 0.001669 | 0.001297 | 0.001578 |
| mp_sliding_fold_q.test | RUN | 0.555312 | 4.142476 | 2.137568 | 0.001610 | 0.001543 | 0.001640 |
| mp_intersperse.test | RUN | 0.246699 | 1.540679 | 0.978602 | 0.001524 | 0.001764 | 0.001688 |
| mp_split.test | RUN | 0.382062 | 2.957049 | 1.372622 | 0.001486 | 0.001761 | 0.001670 |
| mp_join.test | RUN | 0.270142 | 2.485836 | 1.238838 | 0.001483 | 0.001716 | 0.001708 |
| integral.test | RUN | 0.208521 | 1.093284 | 0.733595 | 0.001588 | 0.001906 | 0.001660 |
| mp_value.test | RUN | 0.013413 | 0.035795 | 0.045228 | 0.000737 | 0.000673 | 0.001576 |
| mp_identity.test | RUN | 0.199106 | 1.003800 | 0.705556 | 0.001587 | 0.001578 | 0.001941 |
| mp_inherit.test | RUN | 0.194735 | 0.705784 | 0.654785 | 0.001720 | 0.001614 | 0.001554 |
| mp_if.test | RUN | 0.200237 | 0.814375 | 0.645918 | 0.001536 | 0.001547 | 0.001710 |
| mp_if_sf.test | RUN | 0.189746 | 0.595481 | 0.581029 | 0.001313 | 0.001727 | 0.001697 |
| mp_eval_if.test | RUN | 0.201837 | 0.869216 | 0.671874 | 0.001755 | 0.001690 | 0.001485 |
| mp_eval_if_sf.test | RUN | 0.192666 | 0.609754 | 0.605888 | 0.001623 | 0.001879 | 0.001659 |
| mp_valid.test | RUN | 0.189031 | 0.627532 | 0.589313 | 0.001624 | 0.001732 | 0.001657 |
| mp_defer.test | RUN | 0.207390 | 1.061548 | 0.736709 | 0.001580 | 0.001718 | 0.001704 |
| mp_quote.test | RUN | 0.213506 | 1.071944 | 0.747399 | 0.001808 | 0.001808 | 0.001584 |
| mp_invoke_q.test | RUN | 0.219046 | 1.401036 | 0.841899 | 0.001739 | 0.001799 | 0.001685 |
| mp_invoke_q_sf.test | RUN | 0.191162 | 0.620071 | 0.589801 | 0.001443 | 0.001792 | 0.001636 |
| mp_quote_trait.test | RUN | 0.214945 | 1.180514 | 0.728259 | 0.001658 | 0.001711 | 0.001678 |
| mp_cond.test | RUN | 0.196093 | 0.707462 | 0.637954 | 0.001524 | 0.001744 | 0.001594 |
| mp_cond_sf.test | RUN | 0.191282 | 0.618507 | 0.596116 | 0.001542 | 0.001654 | 0.001495 |
| mp_not_fn.test | RUN | 0.185659 | 0.608600 | 0.582611 | 0.001570 | 0.001759 | 0.001558 |
| mp_eval_if_not.test | RUN | 0.199342 | 0.874701 | 0.672295 | 0.001712 | 0.001713 | 0.001686 |
| mp_eval_or.test | RUN | 0.185812 | 0.464278 | 0.617401 | 0.001696 | 0.001678 | 0.001597 |
| mp_compose.test | RUN | 0.214298 | 1.459180 | 0.804750 | 0.001535 | 0.001518 | 0.001635 |
| mp_valid_and_true.test | RUN | 0.191622 | 0.740598 | 0.630090 | 0.001430 | 0.001786 | 0.001517 |
| mp_compose_sf.test | COMPILE | 0.045061 | 0.084809 | 0.129707 | — | — | — |
| integer_sequence.test | RUN | 0.230788 | 1.435549 | 0.915721 | 0.001497 | 0.001817 | 0.001412 |
| tuple_for_each.test | RUN | 0.196270 | 0.517238 | 0.659938 | 0.001549 | 0.001742 | 0.001587 |
| tuple_for_each_cx.test | COMPILE | 0.036194 | 0.072819 | 0.104492 | — | — | — |
| tuple_apply.test | RUN | 0.195619 | 0.526366 | 0.647382 | 0.001510 | 0.001678 | 0.001491 |
| tuple_apply_cx.test | COMPILE | 0.053190 | 0.100409 | 0.153801 | — | — | — |
| construct_from_tuple.test | RUN | 0.199106 | 0.559168 | 0.646130 | 0.001459 | 0.001587 | 0.001612 |
| construct_from_tuple_cx.test | COMPILE | 0.053764 | 0.105808 | 0.150622 | — | — | — |
| tuple_transform.test | RUN | 0.307859 | 1.125446 | 1.261542 | 0.001680 | 0.001432 | 0.001643 |
| tuple_transform_2.test | RUN | 0.271897 | 0.819493 | 1.150955 | 0.001910 | 0.001800 | 0.001692 |
| tuple_transform_cx.test | COMPILE | 0.046220 | 0.102806 | 0.141798 | — | — | — |
| mp_set_contains.test | RUN | 0.200462 | 0.749914 | 0.648334 | 0.001580 | 0.001534 | 0.001694 |
| mp_set_push_back.test | RUN | 0.260425 | 2.331758 | 1.128926 | 0.001636 | 0.001650 | 0.001666 |
| mp_set_push_front.test | RUN | 0.364700 | 2.772091 | 1.284499 | 0.001693 | 0.001827 | 0.001631 |
| mp_is_set.test | RUN | 0.201275 | 0.755165 | 0.666926 | 0.001673 | 0.001740 | 0.001660 |
| mp_set_union.test | RUN | 0.252725 | 1.931603 | 1.081565 | 0.001570 | 0.001692 | 0.001580 |
| mp_set_union_sf.test | RUN | 0.194600 | 0.591699 | 0.611756 | 0.001774 | 0.001535 | 0.001644 |
| mp_set_difference.test | RUN | 0.227646 | 1.545441 | 0.902634 | 0.001554 | 0.001654 | 0.001607 |
| mp_set_difference_sf.test | RUN | 0.193723 | 0.599458 | 0.597253 | 0.001494 | 0.001732 | 0.001518 |
| mp_set_intersection.test | RUN | 0.229121 | 1.521023 | 0.872052 | 0.001735 | 0.001656 | 0.001656 |
| mp_set_intersection_sf.test | RUN | 0.199333 | 0.597632 | 0.598306 | 0.001728 | 0.001670 | 0.001654 |
| mp_all.test | RUN | 0.201629 | 0.743161 | 0.646077 | 0.001598 | 0.001516 | 0.001703 |
| mp_all_2.test | RUN | 0.596121 | 1.627755 | 1.489244 | 0.001695 | 0.001818 | 0.001730 |
| mp_and.test | RUN | 0.203208 | 0.737265 | 0.641640 | 0.001642 | 0.001642 | 0.001707 |
| mp_any.test | RUN | 0.190491 | 0.737132 | 0.661450 | 0.001650 | 0.001790 | 0.001668 |
| mp_any_2.test | RUN | 0.603430 | 1.607298 | 1.451565 | 0.001395 | 0.001610 | 0.001542 |
| mp_or.test | RUN | 0.201045 | 0.723955 | 0.663605 | 0.001821 | 0.001660 | 0.001646 |
| mp_same.test | RUN | 0.397316 | 1.226631 | 1.046457 | 0.001674 | 0.001711 | 0.001480 |
| mp_plus.test | RUN | 0.199399 | 0.879195 | 0.705665 | 0.001411 | 0.001647 | 0.001673 |
| mp_less.test | RUN | 0.197414 | 0.738698 | 0.621111 | 0.001784 | 0.001587 | 0.001664 |
| mp_min.test | RUN | 0.195998 | 0.679253 | 0.633727 | 0.001658 | 0.001685 | 0.001698 |
| mp_max.test | RUN | 0.201572 | 0.751408 | 0.641523 | 0.001474 | 0.001830 | 0.001510 |
| mp_similar.test | RUN | 0.196314 | 0.734963 | 0.646235 | 0.001542 | 0.001452 | 0.001524 |
| mp_map_find.test | RUN | 0.225891 | 1.365460 | 0.856318 | 0.001748 | 0.001670 | 0.001631 |
| mp_map_find_2.test | RUN | 0.217279 | 0.520839 | 0.728063 | 0.001563 | 0.001548 | 0.001718 |
| mp_map_find_3.test | RUN | 0.212574 | 0.515026 | 0.718171 | 0.001441 | 0.001403 | 0.001288 |
| mp_map_find_4.test | RUN | 0.202122 | 0.487621 | 0.667288 | 0.001702 | 0.001411 | 0.001472 |
| mp_map_contains.test | RUN | 0.204972 | 0.745169 | 0.660830 | 0.001746 | 0.001746 | 0.001709 |
| mp_map_insert.test | RUN | 0.266908 | 2.589990 | 1.226011 | 0.001164 | 0.001758 | 0.001567 |
| mp_map_replace.test | RUN | 0.385568 | 2.958750 | 1.429353 | 0.001724 | 0.001734 | 0.001595 |
| mp_map_erase.test | RUN | 0.260953 | 2.183906 | 1.174494 | 0.001672 | 0.001715 | 0.001459 |
| mp_map_update.test | RUN | 0.236316 | 1.421010 | 0.904558 | 0.001558 | 0.001625 | 0.001661 |
| mp_map_update_q.test | RUN | 0.229833 | 1.401254 | 0.896195 | 0.001349 | 0.001646 | 0.001289 |
| mp_map_keys.test | RUN | 0.228638 | 1.237484 | 0.867519 | 0.001612 | 0.001561 | 0.001369 |
| mp_is_map.test | RUN | 0.211973 | 0.757409 | 0.697551 | 0.001682 | 0.001755 | 0.001389 |
| mp_bind.test | RUN | 0.256117 | 2.287557 | 1.056331 | 0.001671 | 0.001642 | 0.001625 |
| mp_bind_q.test | RUN | 0.228710 | 1.419533 | 0.841105 | 0.001409 | 0.001716 | 0.001267 |
| mp_bind_front.test | RUN | 0.223173 | 1.533105 | 0.819271 | 0.001335 | 0.001766 | 0.001513 |
| mp_bind_back.test | RUN | 0.229008 | 1.543514 | 0.817497 | 0.001664 | 0.001546 | 0.001532 |
| mp_lambda.test | RUN | 0.551805 | 4.621983 | 2.219094 | 0.001550 | 0.001254 | 0.001603 |
| mpl.test | RUN | 0.464108 | 1.187658 | 1.760476 | 0.001712 | 0.001656 | 0.001742 |
| mpl_list.test | RUN | 0.253748 | 0.914797 | 0.797054 | 0.001478 | 0.001456 | 0.001583 |
| mpl_tuple.test | RUN | 0.256634 | 0.921177 | 0.802267 | 0.001626 | 0.001622 | 0.001508 |
| version.test | RUN | 0.132152 | 0.326911 | 0.404872 | 0.001800 | 0.001707 | 0.001654 |
| mp11_version.test | RUN | 0.158434 | 0.371038 | 0.475115 | 0.001635 | 0.001544 | 0.001370 |
| list_version.test | RUN | 0.132640 | 0.338721 | 0.416012 | 0.001448 | 0.001606 | 0.001769 |
| algorithm_version.test | RUN | 0.152851 | 0.355099 | 0.437679 | 0.001636 | 0.001628 | 0.001428 |
| integral_version.test | RUN | 0.128611 | 0.324593 | 0.400279 | 0.001654 | 0.001375 | 0.001554 |
| utility_version.test | RUN | 0.132966 | 0.334404 | 0.403053 | 0.001676 | 0.001596 | 0.001752 |
| function_version.test | RUN | 0.133029 | 0.332836 | 0.420656 | 0.001546 | 0.001469 | 0.001571 |
| map_version.test | RUN | 0.145066 | 0.352995 | 0.446032 | 0.001300 | 0.001480 | 0.001517 |
| set_version.test | RUN | 0.134387 | 0.339103 | 0.418212 | 0.001704 | 0.001635 | 0.001468 |
| bind_version.test | RUN | 0.146664 | 0.347420 | 0.440893 | 0.001672 | 0.001659 | 0.001706 |
| integer_sequence_version.test | RUN | 0.128749 | 0.324678 | 0.401800 | 0.001562 | 0.001708 | 0.001294 |
| tuple_version.test | RUN | 0.143061 | 0.351791 | 0.399640 | 0.001191 | 0.001802 | 0.001248 |
| mpl_version.test | RUN | 0.101632 | 0.252929 | 0.336614 | 0.001225 | 0.001234 | 0.001186 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.007×, 1.017× | 1.006× |
| clang | 1.084× | 1.083×, 1.085× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000988s | 0.001022s | 0.001012s | byte equality observed |
| bind_version.test | 10 | 0.000994s | 0.001029s | 0.001000s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000991s | 0.001023s | 0.001026s | byte equality observed |
| function_version.test | 10 | 0.000988s | 0.001004s | 0.001062s | byte equality observed |
| integer_sequence.test | 10 | 0.000985s | 0.001028s | 0.001034s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000991s | 0.001001s | 0.001039s | byte equality observed |
| integral.test | 10 | 0.000986s | 0.001008s | 0.001027s | byte equality observed |
| integral_version.test | 10 | 0.000988s | 0.001009s | 0.001059s | byte equality observed |
| list_version.test | 10 | 0.000984s | 0.001041s | 0.001056s | byte equality observed |
| map_version.test | 10 | 0.000964s | 0.000998s | 0.001067s | byte equality observed |
| mp11_version.test | 10 | 0.000963s | 0.001018s | 0.001108s | byte equality observed |
| mp_all.test | 10 | 0.000961s | 0.001002s | 0.001071s | byte equality observed |
| mp_all_2.test | 10 | 0.000966s | 0.000992s | 0.001040s | byte equality observed |
| mp_all_of.test | 10 | 0.000962s | 0.000999s | 0.001042s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000960s | 0.001015s | 0.001105s | byte equality observed |
| mp_and.test | 10 | 0.000987s | 0.001032s | 0.001065s | byte equality observed |
| mp_any.test | 10 | 0.001000s | 0.001035s | 0.001062s | byte equality observed |
| mp_any_2.test | 10 | 0.000976s | 0.000995s | 0.001070s | byte equality observed |
| mp_any_of.test | 10 | 0.000977s | 0.001021s | 0.001043s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000986s | 0.001042s | 0.001066s | byte equality observed |
| mp_append.test | 10 | 0.001039s | 0.001082s | 0.001039s | byte equality observed |
| mp_append_2.test | 10 | 0.001048s | 0.001096s | 0.001049s | byte equality observed |
| mp_append_3.test | 10 | 0.000482s | 0.000492s | 0.001023s | byte equality observed |
| mp_append_sf.test | 10 | 0.001046s | 0.001037s | 0.001019s | byte equality observed |
| mp_apply_q.test | 10 | 0.001070s | 0.001042s | 0.001040s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.001105s | 0.001054s | 0.001008s | byte equality observed |
| mp_assign.test | 10 | 0.001083s | 0.001070s | 0.001024s | byte equality observed |
| mp_assign_2.test | 10 | 0.000482s | 0.000465s | 0.001024s | byte equality observed |
| mp_at.test | 10 | 0.001069s | 0.001084s | 0.001007s | byte equality observed |
| mp_at_2.test | 10 | 0.000492s | 0.000488s | 0.001033s | byte equality observed |
| mp_at_sf.test | 10 | 0.001070s | 0.001047s | 0.001033s | byte equality observed |
| mp_back.test | 10 | 0.001058s | 0.001056s | 0.001028s | byte equality observed |
| mp_back_2.test | 10 | 0.000488s | 0.000481s | 0.001025s | byte equality observed |
| mp_bind.test | 10 | 0.001068s | 0.001082s | 0.001043s | byte equality observed |
| mp_bind_back.test | 10 | 0.001047s | 0.001099s | 0.001030s | byte equality observed |
| mp_bind_front.test | 10 | 0.001034s | 0.001072s | 0.001065s | byte equality observed |
| mp_bind_q.test | 10 | 0.001058s | 0.001059s | 0.001047s | byte equality observed |
| mp_clear.test | 10 | 0.001052s | 0.001060s | 0.001042s | byte equality observed |
| mp_clear_2.test | 10 | 0.000472s | 0.000475s | 0.001019s | byte equality observed |
| mp_compose.test | 10 | 0.001059s | 0.001063s | 0.001034s | byte equality observed |
| mp_cond.test | 10 | 0.001071s | 0.001097s | 0.001038s | byte equality observed |
| mp_cond_sf.test | 10 | 0.001052s | 0.001093s | 0.001059s | byte equality observed |
| mp_contains.test | 10 | 0.001050s | 0.001050s | 0.001029s | byte equality observed |
| mp_copy_if.test | 10 | 0.001061s | 0.001061s | 0.001034s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001046s | 0.001071s | 0.001034s | byte equality observed |
| mp_count.test | 10 | 0.001038s | 0.001069s | 0.001058s | byte equality observed |
| mp_count_if.test | 10 | 0.001072s | 0.001081s | 0.001057s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001066s | 0.001061s | 0.001022s | byte equality observed |
| mp_defer.test | 10 | 0.001051s | 0.001089s | 0.001024s | byte equality observed |
| mp_drop.test | 10 | 0.001042s | 0.001079s | 0.001062s | byte equality observed |
| mp_drop_2.test | 10 | 0.000492s | 0.000479s | 0.001032s | byte equality observed |
| mp_empty.test | 10 | 0.001067s | 0.001084s | 0.001022s | byte equality observed |
| mp_empty_2.test | 10 | 0.000498s | 0.000495s | 0.001031s | byte equality observed |
| mp_erase.test | 10 | 0.001102s | 0.001110s | 0.001037s | byte equality observed |
| mp_erase_2.test | 10 | 0.000478s | 0.000491s | 0.001014s | byte equality observed |
| mp_eval_if.test | 10 | 0.001054s | 0.001070s | 0.001071s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.001040s | 0.001102s | 0.001068s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.001070s | 0.001093s | 0.001073s | byte equality observed |
| mp_eval_or.test | 10 | 0.001059s | 0.001024s | 0.001028s | byte equality observed |
| mp_fill.test | 10 | 0.001056s | 0.001064s | 0.001044s | byte equality observed |
| mp_fill_2.test | 10 | 0.000493s | 0.000481s | 0.001051s | byte equality observed |
| mp_filter.test | 10 | 0.001034s | 0.001086s | 0.001060s | byte equality observed |
| mp_find.test | 10 | 0.001039s | 0.001073s | 0.001055s | byte equality observed |
| mp_find_if.test | 10 | 0.001035s | 0.001042s | 0.001045s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001061s | 0.001049s | 0.001050s | byte equality observed |
| mp_flatten.test | 10 | 0.001057s | 0.001053s | 0.001016s | byte equality observed |
| mp_fold.test | 10 | 0.001081s | 0.001071s | 0.001069s | byte equality observed |
| mp_fold_q.test | 10 | 0.001032s | 0.001079s | 0.001058s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.001047s | 0.001053s | 0.001055s | byte equality observed |
| mp_for_each.test | 10 | 0.001028s | 0.001074s | 0.001077s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001051s | 0.001055s | 0.001062s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.001040s | 0.001066s | 0.001036s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001066s | 0.001101s | 0.001063s | byte equality observed |
| mp_front.test | 10 | 0.001065s | 0.001104s | 0.001039s | byte equality observed |
| mp_front_2.test | 10 | 0.000476s | 0.000474s | 0.001026s | byte equality observed |
| mp_identity.test | 10 | 0.001048s | 0.001071s | 0.001012s | byte equality observed |
| mp_if.test | 10 | 0.001050s | 0.001072s | 0.001076s | byte equality observed |
| mp_if_sf.test | 10 | 0.001068s | 0.001053s | 0.001041s | byte equality observed |
| mp_inherit.test | 10 | 0.001046s | 0.001081s | 0.001076s | byte equality observed |
| mp_insert.test | 10 | 0.001080s | 0.001078s | 0.001054s | byte equality observed |
| mp_insert_2.test | 10 | 0.000485s | 0.000463s | 0.001002s | byte equality observed |
| mp_intersperse.test | 10 | 0.001066s | 0.001044s | 0.001047s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001056s | 0.001066s | 0.001075s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001062s | 0.001070s | 0.001021s | byte equality observed |
| mp_iota.test | 10 | 0.001038s | 0.001056s | 0.001069s | byte equality observed |
| mp_iota_2.test | 10 | 0.001043s | 0.001102s | 0.001033s | byte equality observed |
| mp_is_list.test | 10 | 0.001038s | 0.001038s | 0.001035s | byte equality observed |
| mp_is_map.test | 10 | 0.001063s | 0.001061s | 0.001063s | byte equality observed |
| mp_is_set.test | 10 | 0.001063s | 0.001017s | 0.001077s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001053s | 0.001053s | 0.001026s | byte equality observed |
| mp_iterate.test | 10 | 0.001032s | 0.001031s | 0.001035s | byte equality observed |
| mp_join.test | 10 | 0.001051s | 0.001089s | 0.001032s | byte equality observed |
| mp_lambda.test | 10 | 0.001090s | 0.001038s | 0.001050s | byte equality observed |
| mp_less.test | 10 | 0.001043s | 0.001081s | 0.001055s | byte equality observed |
| mp_list_c.test | 10 | 0.001066s | 0.001071s | 0.001056s | byte equality observed |
| mp_list_v.test | 10 | 0.000486s | 0.000472s | 0.000999s | byte equality observed |
| mp_map_contains.test | 10 | 0.001038s | 0.001056s | 0.001041s | byte equality observed |
| mp_map_erase.test | 10 | 0.001053s | 0.001057s | 0.001061s | byte equality observed |
| mp_map_find.test | 10 | 0.001014s | 0.001078s | 0.001039s | byte equality observed |
| mp_map_find_2.test | 10 | 0.001014s | 0.001022s | 0.001046s | byte equality observed |
| mp_map_find_3.test | 10 | 0.001030s | 0.001094s | 0.001055s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001067s | 0.001052s | 0.001018s | byte equality observed |
| mp_map_insert.test | 10 | 0.001046s | 0.001066s | 0.001068s | byte equality observed |
| mp_map_keys.test | 10 | 0.001053s | 0.001063s | 0.001050s | byte equality observed |
| mp_map_replace.test | 10 | 0.001077s | 0.001093s | 0.001059s | byte equality observed |
| mp_map_update.test | 10 | 0.001066s | 0.001037s | 0.001069s | byte equality observed |
| mp_map_update_q.test | 10 | 0.001050s | 0.001040s | 0.001039s | byte equality observed |
| mp_max.test | 10 | 0.001074s | 0.001086s | 0.001036s | byte equality observed |
| mp_max_element.test | 10 | 0.001058s | 0.001054s | 0.001056s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000481s | 0.000477s | 0.001009s | byte equality observed |
| mp_max_element_q.test | 10 | 0.001065s | 0.001066s | 0.001039s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000466s | 0.000480s | 0.001030s | byte equality observed |
| mp_min.test | 10 | 0.001027s | 0.001062s | 0.001055s | byte equality observed |
| mp_min_element.test | 10 | 0.001047s | 0.001060s | 0.001085s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000480s | 0.000479s | 0.001005s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001053s | 0.001066s | 0.001034s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000474s | 0.000488s | 0.001033s | byte equality observed |
| mp_none_of.test | 10 | 0.001029s | 0.001095s | 0.001045s | byte equality observed |
| mp_none_of_q.test | 10 | 0.001054s | 0.001026s | 0.001033s | byte equality observed |
| mp_not_fn.test | 10 | 0.001044s | 0.001064s | 0.001009s | byte equality observed |
| mp_nth_element.test | 10 | 0.001041s | 0.001050s | 0.001055s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.001043s | 0.001057s | 0.001066s | byte equality observed |
| mp_or.test | 10 | 0.001023s | 0.001023s | 0.001035s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001032s | 0.001066s | 0.001052s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001027s | 0.001024s | 0.001040s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001064s | 0.001071s | 0.001046s | byte equality observed |
| mp_partition.test | 10 | 0.001037s | 0.001038s | 0.001046s | byte equality observed |
| mp_partition_q.test | 10 | 0.001043s | 0.001030s | 0.001037s | byte equality observed |
| mp_plus.test | 10 | 0.001045s | 0.001057s | 0.001049s | byte equality observed |
| mp_pop_back.test | 10 | 0.001065s | 0.001068s | 0.001022s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000475s | 0.000474s | 0.001036s | byte equality observed |
| mp_pop_front.test | 10 | 0.001058s | 0.001067s | 0.001038s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000473s | 0.000481s | 0.000969s | byte equality observed |
| mp_power_set.test | 10 | 0.001061s | 0.001074s | 0.001014s | byte equality observed |
| mp_product.test | 10 | 0.001035s | 0.001059s | 0.001027s | byte equality observed |
| mp_push_back.test | 10 | 0.001053s | 0.001045s | 0.001047s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000489s | 0.000485s | 0.001006s | byte equality observed |
| mp_push_front.test | 10 | 0.001057s | 0.001090s | 0.001021s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000482s | 0.000504s | 0.001051s | byte equality observed |
| mp_quote.test | 10 | 0.001036s | 0.001040s | 0.001039s | byte equality observed |
| mp_quote_trait.test | 10 | 0.001069s | 0.001052s | 0.001075s | byte equality observed |
| mp_remove.test | 10 | 0.001068s | 0.001048s | 0.001071s | byte equality observed |
| mp_remove_if.test | 10 | 0.001047s | 0.001047s | 0.001041s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.001050s | 0.001043s | 0.001045s | byte equality observed |
| mp_rename.test | 10 | 0.001069s | 0.001052s | 0.001063s | byte equality observed |
| mp_rename_2.test | 10 | 0.000482s | 0.000487s | 0.001038s | byte equality observed |
| mp_rename_v.test | 10 | 0.000475s | 0.000482s | 0.001022s | byte equality observed |
| mp_repeat.test | 10 | 0.001064s | 0.001099s | 0.001020s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000485s | 0.000479s | 0.001018s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001087s | 0.001047s | 0.001038s | byte equality observed |
| mp_replace.test | 10 | 0.001057s | 0.001027s | 0.001073s | byte equality observed |
| mp_replace_at.test | 10 | 0.001047s | 0.001109s | 0.001048s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001043s | 0.001032s | 0.001032s | byte equality observed |
| mp_replace_front.test | 10 | 0.001061s | 0.001051s | 0.001035s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000480s | 0.000497s | 0.001023s | byte equality observed |
| mp_replace_if.test | 10 | 0.001054s | 0.001065s | 0.001037s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001056s | 0.001038s | 0.001076s | byte equality observed |
| mp_replace_second.test | 10 | 0.001071s | 0.001049s | 0.001007s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000470s | 0.000478s | 0.001026s | byte equality observed |
| mp_replace_third.test | 10 | 0.001044s | 0.001084s | 0.001031s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000477s | 0.000479s | 0.001040s | byte equality observed |
| mp_reverse.test | 10 | 0.001062s | 0.001057s | 0.001040s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001089s | 0.001109s | 0.001011s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.001064s | 0.001049s | 0.001095s | byte equality observed |
| mp_rotate_left.test | 10 | 0.001057s | 0.001045s | 0.001029s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001086s | 0.001029s | 0.001028s | byte equality observed |
| mp_same.test | 10 | 0.001029s | 0.001059s | 0.001064s | byte equality observed |
| mp_second.test | 10 | 0.001051s | 0.001037s | 0.001049s | byte equality observed |
| mp_second_2.test | 10 | 0.000471s | 0.000491s | 0.001009s | byte equality observed |
| mp_set_contains.test | 10 | 0.001063s | 0.001034s | 0.001030s | byte equality observed |
| mp_set_difference.test | 10 | 0.001037s | 0.001102s | 0.001035s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001044s | 0.001079s | 0.001022s | byte equality observed |
| mp_set_intersection.test | 10 | 0.001041s | 0.001064s | 0.001068s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.001049s | 0.001057s | 0.001035s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001053s | 0.001058s | 0.001065s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001055s | 0.001089s | 0.001030s | byte equality observed |
| mp_set_union.test | 10 | 0.001061s | 0.001050s | 0.001032s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.001065s | 0.001059s | 0.001015s | byte equality observed |
| mp_similar.test | 10 | 0.001026s | 0.001072s | 0.001055s | byte equality observed |
| mp_size.test | 10 | 0.001039s | 0.001084s | 0.001041s | byte equality observed |
| mp_size_2.test | 10 | 0.000472s | 0.000484s | 0.001006s | byte equality observed |
| mp_slice.test | 10 | 0.001065s | 0.001057s | 0.001048s | byte equality observed |
| mp_slice_2.test | 10 | 0.000469s | 0.000464s | 0.001019s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001077s | 0.001094s | 0.001015s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001066s | 0.001045s | 0.001025s | byte equality observed |
| mp_sort.test | 10 | 0.001019s | 0.001075s | 0.001015s | byte equality observed |
| mp_sort_q.test | 10 | 0.001088s | 0.001100s | 0.001033s | byte equality observed |
| mp_split.test | 10 | 0.001065s | 0.001086s | 0.001053s | byte equality observed |
| mp_starts_with.test | 10 | 0.001030s | 0.001062s | 0.001007s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.001036s | 0.001058s | 0.001019s | byte equality observed |
| mp_take.test | 10 | 0.001079s | 0.001053s | 0.001028s | byte equality observed |
| mp_take_2.test | 10 | 0.000462s | 0.000475s | 0.000988s | byte equality observed |
| mp_third.test | 10 | 0.001048s | 0.001044s | 0.001033s | byte equality observed |
| mp_third_2.test | 10 | 0.000480s | 0.000470s | 0.001021s | byte equality observed |
| mp_transform.test | 10 | 0.001085s | 0.001046s | 0.001026s | byte equality observed |
| mp_transform_2.test | 10 | 0.001028s | 0.001020s | 0.001020s | byte equality observed |
| mp_transform_front.test | 10 | 0.001032s | 0.001061s | 0.001040s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000486s | 0.000477s | 0.001027s | byte equality observed |
| mp_transform_if.test | 10 | 0.001058s | 0.001028s | 0.001047s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.001037s | 0.001108s | 0.001060s | byte equality observed |
| mp_transform_q.test | 10 | 0.001062s | 0.001067s | 0.001051s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001066s | 0.001040s | 0.001064s | byte equality observed |
| mp_transform_second.test | 10 | 0.001025s | 0.001071s | 0.001046s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000481s | 0.000467s | 0.001010s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001062s | 0.001079s | 0.001021s | byte equality observed |
| mp_transform_third.test | 10 | 0.001043s | 0.001078s | 0.001084s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000488s | 0.000488s | 0.001027s | byte equality observed |
| mp_unique.test | 10 | 0.001058s | 0.001045s | 0.001031s | byte equality observed |
| mp_unique_if.test | 10 | 0.001083s | 0.001062s | 0.001022s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001064s | 0.001059s | 0.001018s | byte equality observed |
| mp_valid.test | 10 | 0.001037s | 0.001053s | 0.001075s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001031s | 0.001049s | 0.001020s | byte equality observed |
| mp_value.test | 10 | 0.000484s | 0.000470s | 0.001015s | byte equality observed |
| mp_with_index.test | 10 | 0.001514s | 0.001406s | 0.001311s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000456s | 0.000469s | 0.001021s | byte equality observed |
| mpl.test | 10 | 0.001068s | 0.001018s | 0.001016s | byte equality observed |
| mpl_list.test | 10 | 0.001055s | 0.001022s | 0.001044s | byte equality observed |
| mpl_tuple.test | 10 | 0.001040s | 0.001095s | 0.001008s | byte equality observed |
| mpl_version.test | 10 | 0.001033s | 0.001080s | 0.001041s | byte equality observed |
| set_version.test | 10 | 0.001054s | 0.001026s | 0.001036s | byte equality observed |
| tuple_apply.test | 10 | 0.001082s | 0.001012s | 0.001043s | byte equality observed |
| tuple_for_each.test | 10 | 0.001033s | 0.001041s | 0.001047s | byte equality observed |
| tuple_transform.test | 10 | 0.001057s | 0.001056s | 0.001026s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001014s | 0.001043s | 0.001050s | byte equality observed |
| tuple_version.test | 10 | 0.001036s | 0.001061s | 0.001045s | byte equality observed |
| utility_version.test | 10 | 0.001060s | 0.001043s | 0.001092s | byte equality observed |
| version.test | 10 | 0.001063s | 0.001027s | 0.001045s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
