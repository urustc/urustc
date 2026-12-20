# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.038930 | 0.071872 | 0.115987 | — | — | — |
| complex_h.test | COMPILE | 0.156736 | 0.314640 | 0.473578 | — | — | — |
| mp_size.test | RUN | 0.180050 | 0.948765 | 0.568255 | 0.001772 | 0.001714 | 0.001754 |
| mp_size_2.test | RUN | 0.016059 | 0.035082 | 0.055276 | 0.000766 | 0.000499 | 0.001651 |
| mp_empty.test | RUN | 0.163282 | 0.589423 | 0.562930 | 0.001695 | 0.001732 | 0.001754 |
| mp_empty_2.test | RUN | 0.015866 | 0.037516 | 0.058210 | 0.000609 | 0.000602 | 0.001521 |
| mp_assign.test | RUN | 0.199619 | 1.222271 | 0.705988 | 0.001687 | 0.001969 | 0.001290 |
| mp_assign_2.test | RUN | 0.016652 | 0.035077 | 0.058318 | 0.000557 | 0.000774 | 0.001387 |
| mp_clear.test | RUN | 0.166017 | 0.553994 | 0.575669 | 0.001727 | 0.001664 | 0.001715 |
| mp_clear_2.test | RUN | 0.016981 | 0.036593 | 0.059425 | 0.000578 | 0.000593 | 0.001776 |
| mp_front.test | RUN | 0.181391 | 0.863715 | 0.661849 | 0.001706 | 0.001754 | 0.001686 |
| mp_front_2.test | RUN | 0.016174 | 0.036681 | 0.055685 | 0.000708 | 0.000710 | 0.001522 |
| mp_pop_front.test | RUN | 0.182157 | 0.898243 | 0.608505 | 0.001716 | 0.001588 | 0.001766 |
| mp_pop_front_2.test | RUN | 0.016824 | 0.037109 | 0.054404 | 0.000689 | 0.000637 | 0.001395 |
| mp_second.test | RUN | 0.173978 | 0.574993 | 0.615204 | 0.001318 | 0.001531 | 0.001879 |
| mp_second_2.test | RUN | 0.015836 | 0.037661 | 0.059436 | 0.000749 | 0.000724 | 0.001656 |
| mp_third.test | RUN | 0.170646 | 0.533295 | 0.604815 | 0.001726 | 0.001828 | 0.001668 |
| mp_third_2.test | RUN | 0.015666 | 0.034319 | 0.053879 | 0.000555 | 0.000662 | 0.001322 |
| mp_push_front.test | RUN | 0.221065 | 1.867994 | 1.027983 | 0.001614 | 0.001452 | 0.001725 |
| mp_push_front_2.test | RUN | 0.015470 | 0.036632 | 0.050549 | 0.000762 | 0.000591 | 0.001724 |
| mp_push_back.test | RUN | 0.221399 | 1.867162 | 0.976404 | 0.001741 | 0.001610 | 0.001768 |
| mp_push_back_2.test | RUN | 0.016857 | 0.036046 | 0.056885 | 0.000775 | 0.000753 | 0.001682 |
| mp_rename.test | RUN | 0.213173 | 1.700126 | 0.895081 | 0.001819 | 0.001770 | 0.001666 |
| mp_rename_2.test | RUN | 0.016083 | 0.037597 | 0.059575 | 0.000690 | 0.000798 | 0.001750 |
| mp_append.test | RUN | 0.228676 | 1.959573 | 0.928970 | 0.001740 | 0.001747 | 0.001801 |
| mp_append_2.test | RUN | 0.474258 | 4.340080 | 1.180297 | 0.001657 | 0.001620 | 0.001446 |
| mp_append_3.test | RUN | 0.014453 | 0.036173 | 0.056634 | 0.000764 | 0.000729 | 0.001686 |
| mp_append_sf.test | RUN | 0.169205 | 0.488485 | 0.568920 | 0.001653 | 0.001603 | 0.001571 |
| mp_replace_front.test | RUN | 0.209559 | 1.390673 | 0.796157 | 0.001482 | 0.001784 | 0.001554 |
| mp_replace_front_2.test | RUN | 0.017141 | 0.035786 | 0.060425 | 0.000634 | 0.000761 | 0.001505 |
| mp_replace_second.test | RUN | 0.197130 | 0.906646 | 0.693921 | 0.001594 | 0.001760 | 0.001834 |
| mp_replace_second_2.test | RUN | 0.015193 | 0.036977 | 0.050289 | 0.000767 | 0.000768 | 0.001122 |
| mp_replace_third.test | RUN | 0.185411 | 0.747484 | 0.673963 | 0.001746 | 0.001770 | 0.001734 |
| mp_replace_third_2.test | RUN | 0.015828 | 0.036598 | 0.055886 | 0.000796 | 0.000730 | 0.001774 |
| mp_apply_q.test | RUN | 0.205866 | 1.718017 | 0.912178 | 0.001801 | 0.001682 | 0.001898 |
| mp_apply_q_sf.test | RUN | 0.170892 | 0.506057 | 0.549050 | 0.001782 | 0.001623 | 0.001725 |
| mp_is_list.test | RUN | 0.172545 | 0.597356 | 0.566694 | 0.001706 | 0.001873 | 0.001628 |
| mp_list_c.test | RUN | 0.180198 | 0.716446 | 0.642072 | 0.001650 | 0.001621 | 0.001633 |
| mp_transform_front.test | RUN | 0.195982 | 1.403462 | 0.786230 | 0.001704 | 0.001652 | 0.001577 |
| mp_transform_front_2.test | RUN | 0.016241 | 0.037837 | 0.053325 | 0.000618 | 0.000758 | 0.001377 |
| mp_transform_second.test | RUN | 0.184934 | 1.228174 | 0.674065 | 0.001713 | 0.001640 | 0.001414 |
| mp_transform_second_2.test | RUN | 0.016583 | 0.036855 | 0.059189 | 0.000646 | 0.000799 | 0.001743 |
| mp_transform_third.test | RUN | 0.180394 | 0.919943 | 0.615019 | 0.001439 | 0.001364 | 0.001788 |
| mp_transform_third_2.test | RUN | 0.015056 | 0.035697 | 0.059499 | 0.000698 | 0.000651 | 0.001682 |
| mp_list_v.test | RUN | 0.015499 | 0.035011 | 0.048167 | 0.000626 | 0.000648 | 0.001381 |
| mp_rename_v.test | RUN | 0.014800 | 0.035494 | 0.060675 | 0.000745 | 0.000711 | 0.001504 |
| mp_is_value_list.test | RUN | 0.166721 | 0.373157 | 0.550818 | 0.001706 | 0.001652 | 0.001540 |
| mp_transform.test | RUN | 0.391844 | 2.927046 | 1.612978 | 0.001888 | 0.001721 | 0.001610 |
| mp_transform_2.test | RUN | 0.164982 | 0.347811 | 0.519069 | 0.001427 | 0.001819 | 0.001736 |
| mp_transform_q.test | RUN | 0.385420 | 2.772518 | 1.551365 | 0.001692 | 0.001587 | 0.001766 |
| mp_transform_q_2.test | RUN | 0.395723 | 0.922235 | 2.029048 | 0.001754 | 0.001650 | 0.001587 |
| mp_transform_sf.test | RUN | 0.182342 | 0.519484 | 0.609502 | 0.001470 | 0.001449 | 0.001772 |
| mp_transform_if.test | RUN | 0.215560 | 1.412035 | 0.873567 | 0.001786 | 0.001642 | 0.001500 |
| mp_transform_if_q.test | RUN | 0.219277 | 1.394019 | 0.873467 | 0.001350 | 0.001788 | 0.001364 |
| mp_filter.test | RUN | 0.192424 | 0.857523 | 0.695494 | 0.001784 | 0.001679 | 0.001618 |
| mp_fill.test | RUN | 0.179695 | 0.659362 | 0.644567 | 0.001593 | 0.001708 | 0.001680 |
| mp_fill_2.test | RUN | 0.029083 | 0.056369 | 0.095501 | 0.000746 | 0.000818 | 0.001707 |
| mp_count.test | RUN | 0.359037 | 1.506323 | 0.969690 | 0.001434 | 0.001670 | 0.001512 |
| mp_count_if.test | RUN | 0.381954 | 1.535049 | 1.126864 | 0.001486 | 0.001570 | 0.001684 |
| mp_count_if_q.test | RUN | 0.194049 | 1.006048 | 0.626578 | 0.001598 | 0.001711 | 0.001774 |
| mp_contains.test | RUN | 0.176022 | 0.614087 | 0.596441 | 0.001598 | 0.001849 | 0.001792 |
| mp_starts_with.test | RUN | 0.183941 | 0.612875 | 0.575883 | 0.001679 | 0.001652 | 0.001440 |
| mp_starts_with_sf.test | RUN | 0.178534 | 0.511604 | 0.575928 | 0.001614 | 0.001672 | 0.001676 |
| mp_repeat.test | RUN | 0.243921 | 2.466522 | 1.108998 | 0.001698 | 0.001612 | 0.001726 |
| mp_repeat_2.test | RUN | 0.028432 | 0.059287 | 0.100842 | 0.000629 | 0.000749 | 0.001421 |
| mp_repeat_3.test | RUN | 0.225144 | 0.332579 | 0.578221 | 0.001545 | 0.001790 | 0.001253 |
| mp_product.test | RUN | 0.213680 | 1.502033 | 0.805048 | 0.001703 | 0.001775 | 0.001639 |
| mp_drop.test | RUN | 0.230106 | 1.863706 | 0.887510 | 0.001652 | 0.001749 | 0.001657 |
| mp_drop_2.test | RUN | 0.027296 | 0.056784 | 0.091936 | 0.000772 | 0.000791 | 0.001557 |
| mp_iota.test | RUN | 0.219384 | 1.587608 | 0.835861 | 0.001444 | 0.001762 | 0.001680 |
| mp_iota_2.test | RUN | 0.234011 | 1.880944 | 0.937319 | 0.001616 | 0.001857 | 0.001668 |
| mp_at.test | RUN | 0.200965 | 0.832163 | 0.651249 | 0.001792 | 0.001737 | 0.001844 |
| mp_at_2.test | RUN | 0.030938 | 0.055252 | 0.099715 | 0.000751 | 0.000665 | 0.001726 |
| mp_at_sf.test | RUN | 0.185656 | 0.515976 | 0.576636 | 0.001804 | 0.001862 | 0.001242 |
| mp_take.test | RUN | 0.276830 | 2.440216 | 1.101005 | 0.001581 | 0.001660 | 0.001732 |
| mp_take_2.test | RUN | 0.030720 | 0.057947 | 0.098902 | 0.000691 | 0.000803 | 0.001584 |
| mp_slice.test | RUN | 0.335770 | 2.486011 | 1.381603 | 0.001762 | 0.001750 | 0.001753 |
| mp_slice_2.test | RUN | 0.029515 | 0.056795 | 0.098884 | 0.000783 | 0.000759 | 0.001712 |
| mp_replace.test | RUN | 0.218801 | 1.265279 | 0.889946 | 0.001546 | 0.001502 | 0.001822 |
| mp_replace_if.test | RUN | 0.212592 | 1.125006 | 0.852228 | 0.001782 | 0.001759 | 0.001626 |
| mp_replace_if_q.test | RUN | 0.213354 | 1.136139 | 0.841745 | 0.001600 | 0.001760 | 0.001798 |
| mp_copy_if.test | RUN | 0.208302 | 1.575304 | 0.806883 | 0.001614 | 0.001868 | 0.001809 |
| mp_copy_if_q.test | RUN | 0.222027 | 1.575353 | 0.819341 | 0.001558 | 0.001657 | 0.001636 |
| mp_remove.test | RUN | 0.212365 | 1.045655 | 0.833063 | 0.001727 | 0.001890 | 0.001798 |
| mp_remove_if.test | RUN | 0.217753 | 1.643117 | 0.841223 | 0.001611 | 0.001765 | 0.001712 |
| mp_remove_if_q.test | RUN | 0.215543 | 1.637836 | 0.893033 | 0.001692 | 0.001608 | 0.001822 |
| mp_partition.test | RUN | 0.218014 | 1.533253 | 0.923461 | 0.001766 | 0.001834 | 0.001605 |
| mp_partition_q.test | RUN | 0.220656 | 1.560353 | 0.880908 | 0.001611 | 0.001677 | 0.001704 |
| mp_sort.test | RUN | 0.203733 | 1.126035 | 0.760333 | 0.001736 | 0.001806 | 0.001742 |
| mp_sort_q.test | RUN | 0.211770 | 1.110442 | 0.825199 | 0.001806 | 0.001732 | 0.001679 |
| mp_find.test | RUN | 0.207257 | 1.200229 | 0.724930 | 0.001828 | 0.001681 | 0.001552 |
| mp_find_if.test | RUN | 0.191293 | 1.113483 | 0.645271 | 0.001767 | 0.001620 | 0.001395 |
| mp_find_if_q.test | RUN | 0.218923 | 1.245520 | 0.825818 | 0.001625 | 0.001834 | 0.001769 |
| mp_reverse.test | RUN | 0.391523 | 3.255950 | 1.530978 | 0.001557 | 0.001800 | 0.001782 |
| mp_fold.test | RUN | 0.695231 | 2.572423 | 3.853373 | 0.001742 | 0.001809 | 0.001776 |
| mp_fold_q.test | RUN | 0.204187 | 1.118757 | 0.782151 | 0.001750 | 0.001690 | 0.001734 |
| mp_fold_q_sf.test | RUN | 0.186186 | 0.517186 | 0.620192 | 0.001490 | 0.001844 | 0.001626 |
| mp_reverse_fold.test | RUN | 0.337337 | 2.435445 | 1.080174 | 0.001815 | 0.001536 | 0.001743 |
| mp_reverse_fold_q.test | RUN | 0.206578 | 1.365077 | 0.816783 | 0.001558 | 0.001635 | 0.001767 |
| mp_unique.test | RUN | 0.204965 | 1.217990 | 0.802643 | 0.001328 | 0.001654 | 0.001735 |
| mp_unique_if.test | RUN | 0.367624 | 2.546284 | 1.258935 | 0.001656 | 0.001804 | 0.001716 |
| mp_unique_if_q.test | RUN | 0.307275 | 2.493275 | 1.010736 | 0.001814 | 0.001686 | 0.001825 |
| mp_all_of.test | RUN | 0.516686 | 1.369498 | 1.369485 | 0.001778 | 0.001772 | 0.001720 |
| mp_all_of_q.test | RUN | 0.189868 | 0.585641 | 0.568359 | 0.001493 | 0.001750 | 0.001645 |
| mp_any_of.test | RUN | 0.501372 | 1.439008 | 1.324401 | 0.001647 | 0.001827 | 0.001733 |
| mp_any_of_q.test | RUN | 0.178714 | 0.585083 | 0.642157 | 0.001716 | 0.001780 | 0.001715 |
| mp_none_of.test | RUN | 0.529801 | 1.440918 | 1.335060 | 0.001715 | 0.001720 | 0.001744 |
| mp_none_of_q.test | RUN | 0.180836 | 0.604337 | 0.549676 | 0.001744 | 0.001751 | 0.001596 |
| mp_replace_at.test | RUN | 0.218450 | 1.243418 | 0.833320 | 0.001708 | 0.001816 | 0.001809 |
| mp_replace_at_c.test | RUN | 0.221463 | 1.248007 | 0.875244 | 0.001720 | 0.001555 | 0.001409 |
| mp_for_each.test | RUN | 0.213735 | 0.862362 | 1.034648 | 0.001741 | 0.001680 | 0.001644 |
| mp_insert.test | RUN | 0.330693 | 2.472985 | 1.271452 | 0.001778 | 0.001788 | 0.001789 |
| mp_insert_2.test | RUN | 0.029153 | 0.054589 | 0.097287 | 0.000631 | 0.000562 | 0.001584 |
| mp_erase.test | RUN | 0.357600 | 2.644231 | 1.447768 | 0.001871 | 0.001868 | 0.001564 |
| mp_erase_2.test | RUN | 0.027332 | 0.054690 | 0.097380 | 0.000755 | 0.000768 | 0.001492 |
| mp_with_index.test | RUN | 0.509086 | 5.347839 | 3.195234 | 0.002156 | 0.002282 | 0.002176 |
| mp_with_index_cx.test | RUN | 0.003010 | 0.017783 | 0.026813 | 0.000791 | 0.000807 | 0.001778 |
| mp_from_sequence.test | RUN | 0.211022 | 1.389946 | 0.851013 | 0.001769 | 0.001806 | 0.001438 |
| mp_from_sequence_2.test | RUN | 0.225328 | 1.648602 | 0.959491 | 0.001504 | 0.001809 | 0.001794 |
| mp_from_sequence_3.test | RUN | 0.188725 | 0.730926 | 0.695502 | 0.001774 | 0.001742 | 0.001555 |
| mp_min_element.test | RUN | 0.184912 | 0.657293 | 0.656960 | 0.001699 | 0.001828 | 0.001568 |
| mp_min_element_2.test | RUN | 0.030870 | 0.058571 | 0.095261 | 0.000740 | 0.000661 | 0.001533 |
| mp_min_element_q.test | RUN | 0.190619 | 0.667402 | 0.645996 | 0.001657 | 0.001773 | 0.001405 |
| mp_min_element_q_2.test | RUN | 0.028308 | 0.055750 | 0.090688 | 0.000674 | 0.000720 | 0.001631 |
| mp_max_element.test | RUN | 0.186110 | 0.665582 | 0.648009 | 0.001596 | 0.001804 | 0.001787 |
| mp_max_element_2.test | RUN | 0.027826 | 0.054931 | 0.090876 | 0.000717 | 0.000756 | 0.001635 |
| mp_max_element_q.test | RUN | 0.183995 | 0.664843 | 0.593276 | 0.001754 | 0.001801 | 0.001694 |
| mp_max_element_q_2.test | RUN | 0.026154 | 0.057625 | 0.087860 | 0.000607 | 0.000658 | 0.001744 |
| mp_nth_element.test | RUN | 0.201972 | 0.932325 | 0.772064 | 0.001606 | 0.001688 | 0.001576 |
| mp_nth_element_q.test | RUN | 0.205990 | 0.912947 | 0.772233 | 0.001788 | 0.001682 | 0.001438 |
| mp_back.test | RUN | 0.198727 | 0.766861 | 0.666002 | 0.001609 | 0.001541 | 0.001678 |
| mp_back_2.test | RUN | 0.030304 | 0.055765 | 0.099539 | 0.000619 | 0.000674 | 0.001724 |
| mp_pop_back.test | RUN | 0.541938 | 5.019230 | 1.461711 | 0.001581 | 0.001762 | 0.001306 |
| mp_pop_back_2.test | RUN | 0.028960 | 0.057401 | 0.104314 | 0.000792 | 0.000644 | 0.001736 |
| mp_flatten.test | RUN | 0.232790 | 1.774783 | 1.020252 | 0.001578 | 0.001770 | 0.001630 |
| mp_rotate_left.test | RUN | 0.231415 | 1.919830 | 0.984315 | 0.001254 | 0.001728 | 0.001492 |
| mp_rotate_right.test | RUN | 0.241950 | 1.905799 | 0.999243 | 0.001754 | 0.001820 | 0.001656 |
| mp_power_set.test | RUN | 0.223872 | 1.793106 | 0.985934 | 0.001675 | 0.002004 | 0.001616 |
| mp_partial_sum.test | RUN | 0.303561 | 2.481045 | 1.123948 | 0.001626 | 0.001667 | 0.003067 |
| mp_iterate.test | RUN | 0.201297 | 0.759032 | 0.804852 | 0.001554 | 0.001758 | 0.001483 |
| mp_pairwise_fold.test | RUN | 0.231376 | 1.701619 | 1.004088 | 0.001628 | 0.001875 | 0.001810 |
| mp_pairwise_fold_q.test | RUN | 0.181654 | 0.506885 | 0.620686 | 0.001816 | 0.001749 | 0.001716 |
| mp_sliding_fold.test | RUN | 0.427439 | 3.232267 | 1.859883 | 0.001756 | 0.001443 | 0.001660 |
| mp_sliding_fold_q.test | RUN | 0.432754 | 3.264423 | 1.877309 | 0.001518 | 0.001657 | 0.001149 |
| mp_intersperse.test | RUN | 0.221762 | 1.214541 | 0.902648 | 0.001550 | 0.001745 | 0.001828 |
| mp_split.test | RUN | 0.306015 | 2.327631 | 1.195669 | 0.001795 | 0.001739 | 0.001526 |
| mp_join.test | RUN | 0.237186 | 1.973027 | 1.105072 | 0.001750 | 0.001906 | 0.001748 |
| integral.test | RUN | 0.180289 | 0.877273 | 0.647921 | 0.001814 | 0.001811 | 0.001957 |
| mp_value.test | RUN | 0.012643 | 0.032152 | 0.045281 | 0.000716 | 0.000740 | 0.001742 |
| mp_identity.test | RUN | 0.177674 | 0.816116 | 0.622929 | 0.002080 | 0.001597 | 0.001707 |
| mp_inherit.test | RUN | 0.175653 | 0.567049 | 0.590814 | 0.001792 | 0.001808 | 0.001698 |
| mp_if.test | RUN | 0.181382 | 0.669195 | 0.583946 | 0.001815 | 0.001623 | 0.001720 |
| mp_if_sf.test | RUN | 0.170535 | 0.488433 | 0.576639 | 0.001901 | 0.001716 | 0.001740 |
| mp_eval_if.test | RUN | 0.177531 | 0.708943 | 0.607207 | 0.001749 | 0.001569 | 0.001662 |
| mp_eval_if_sf.test | RUN | 0.171411 | 0.506066 | 0.533834 | 0.001642 | 0.001481 | 0.001549 |
| mp_valid.test | RUN | 0.173014 | 0.515566 | 0.522738 | 0.001789 | 0.001724 | 0.001747 |
| mp_defer.test | RUN | 0.184073 | 0.849014 | 0.629324 | 0.001698 | 0.001795 | 0.001746 |
| mp_quote.test | RUN | 0.183930 | 0.865763 | 0.676189 | 0.001435 | 0.001746 | 0.001830 |
| mp_invoke_q.test | RUN | 0.200856 | 1.101526 | 0.788823 | 0.001812 | 0.001769 | 0.001776 |
| mp_invoke_q_sf.test | RUN | 0.175027 | 0.513163 | 0.567053 | 0.001717 | 0.001821 | 0.001820 |
| mp_quote_trait.test | RUN | 0.217185 | 0.925195 | 0.628399 | 0.001782 | 0.001531 | 0.001727 |
| mp_cond.test | RUN | 0.190315 | 0.587305 | 0.601005 | 0.001786 | 0.001784 | 0.001755 |
| mp_cond_sf.test | RUN | 0.170355 | 0.500924 | 0.571828 | 0.001674 | 0.001712 | 0.001424 |
| mp_not_fn.test | RUN | 0.168095 | 0.487923 | 0.504041 | 0.001646 | 0.001860 | 0.001401 |
| mp_eval_if_not.test | RUN | 0.176334 | 0.709602 | 0.632743 | 0.001816 | 0.001785 | 0.001545 |
| mp_eval_or.test | RUN | 0.165688 | 0.381491 | 0.580775 | 0.001517 | 0.001798 | 0.001604 |
| mp_compose.test | RUN | 0.191161 | 1.162759 | 0.740479 | 0.001722 | 0.001813 | 0.001532 |
| mp_valid_and_true.test | RUN | 0.172396 | 0.591470 | 0.602768 | 0.001580 | 0.001738 | 0.001547 |
| mp_compose_sf.test | COMPILE | 0.039766 | 0.077818 | 0.129944 | — | — | — |
| integer_sequence.test | RUN | 0.199251 | 1.138259 | 0.829259 | 0.001574 | 0.001672 | 0.001673 |
| tuple_for_each.test | RUN | 0.175320 | 0.424358 | 0.637950 | 0.001492 | 0.001573 | 0.001592 |
| tuple_for_each_cx.test | COMPILE | 0.033151 | 0.066311 | 0.097640 | — | — | — |
| tuple_apply.test | RUN | 0.174683 | 0.430931 | 0.616435 | 0.001656 | 0.001688 | 0.001699 |
| tuple_apply_cx.test | COMPILE | 0.045576 | 0.091977 | 0.152360 | — | — | — |
| construct_from_tuple.test | RUN | 0.175000 | 0.473663 | 0.617918 | 0.001812 | 0.001864 | 0.001657 |
| construct_from_tuple_cx.test | COMPILE | 0.048917 | 0.087529 | 0.147019 | — | — | — |
| tuple_transform.test | RUN | 0.277612 | 0.923851 | 1.186567 | 0.001806 | 0.001626 | 0.001693 |
| tuple_transform_2.test | RUN | 0.241887 | 0.708243 | 1.099211 | 0.001860 | 0.001705 | 0.001679 |
| tuple_transform_cx.test | COMPILE | 0.042753 | 0.084767 | 0.129770 | — | — | — |
| mp_set_contains.test | RUN | 0.175846 | 0.603224 | 0.603335 | 0.001558 | 0.001838 | 0.001784 |
| mp_set_push_back.test | RUN | 0.232421 | 1.838874 | 1.000609 | 0.001754 | 0.001524 | 0.001748 |
| mp_set_push_front.test | RUN | 0.297702 | 2.202968 | 1.122681 | 0.001686 | 0.001523 | 0.001614 |
| mp_is_set.test | RUN | 0.182815 | 0.615216 | 0.623634 | 0.001640 | 0.001816 | 0.001802 |
| mp_set_union.test | RUN | 0.220742 | 1.548258 | 0.962137 | 0.001792 | 0.001820 | 0.001655 |
| mp_set_union_sf.test | RUN | 0.177623 | 0.500182 | 0.572655 | 0.001798 | 0.001785 | 0.001582 |
| mp_set_difference.test | RUN | 0.201737 | 1.226876 | 0.819169 | 0.001707 | 0.001784 | 0.001554 |
| mp_set_difference_sf.test | RUN | 0.173452 | 0.496278 | 0.584147 | 0.001546 | 0.001755 | 0.001675 |
| mp_set_intersection.test | RUN | 0.201496 | 1.219430 | 0.791704 | 0.001789 | 0.001854 | 0.001718 |
| mp_set_intersection_sf.test | RUN | 0.169795 | 0.493063 | 0.551331 | 0.001855 | 0.001768 | 0.001546 |
| mp_all.test | RUN | 0.178926 | 0.606708 | 0.580774 | 0.001876 | 0.001718 | 0.001791 |
| mp_all_2.test | RUN | 0.508547 | 1.308058 | 1.337834 | 0.001868 | 0.001733 | 0.001812 |
| mp_and.test | RUN | 0.171946 | 0.576498 | 0.586119 | 0.001760 | 0.001734 | 0.001769 |
| mp_any.test | RUN | 0.178029 | 0.607853 | 0.605933 | 0.001624 | 0.001690 | 0.001562 |
| mp_any_2.test | RUN | 0.500701 | 1.298400 | 1.357834 | 0.001613 | 0.001822 | 0.001319 |
| mp_or.test | RUN | 0.177327 | 0.595540 | 0.607171 | 0.001755 | 0.001817 | 0.001569 |
| mp_same.test | RUN | 0.338181 | 1.010503 | 0.924228 | 0.001453 | 0.001688 | 0.001381 |
| mp_plus.test | RUN | 0.187846 | 0.692029 | 0.617937 | 0.001575 | 0.001705 | 0.001455 |
| mp_less.test | RUN | 0.176331 | 0.593172 | 0.556906 | 0.001762 | 0.001723 | 0.001747 |
| mp_min.test | RUN | 0.182147 | 0.551333 | 0.565401 | 0.001621 | 0.001799 | 0.001780 |
| mp_max.test | RUN | 0.181588 | 0.610346 | 0.616313 | 0.001531 | 0.001925 | 0.001768 |
| mp_similar.test | RUN | 0.180280 | 0.597624 | 0.609020 | 0.001426 | 0.001880 | 0.001438 |
| mp_map_find.test | RUN | 0.201051 | 1.086940 | 0.743016 | 0.001810 | 0.001530 | 0.001734 |
| mp_map_find_2.test | RUN | 0.190322 | 0.440015 | 0.665407 | 0.001825 | 0.001660 | 0.001306 |
| mp_map_find_3.test | RUN | 0.187992 | 0.436255 | 0.695974 | 0.001388 | 0.001655 | 0.001780 |
| mp_map_find_4.test | RUN | 0.176565 | 0.404626 | 0.581133 | 0.001600 | 0.001542 | 0.001653 |
| mp_map_contains.test | RUN | 0.187466 | 0.621502 | 0.633808 | 0.001775 | 0.001924 | 0.001756 |
| mp_map_insert.test | RUN | 0.240610 | 2.047070 | 1.071948 | 0.001690 | 0.001798 | 0.001659 |
| mp_map_replace.test | RUN | 0.315526 | 2.217953 | 1.217071 | 0.001810 | 0.001830 | 0.001676 |
| mp_map_erase.test | RUN | 0.230526 | 1.745413 | 1.032133 | 0.001696 | 0.001579 | 0.001754 |
| mp_map_update.test | RUN | 0.204359 | 1.124202 | 0.820660 | 0.001572 | 0.001701 | 0.001416 |
| mp_map_update_q.test | RUN | 0.208477 | 1.133530 | 0.813045 | 0.001706 | 0.001675 | 0.001588 |
| mp_map_keys.test | RUN | 0.201989 | 1.012230 | 0.800454 | 0.001432 | 0.001367 | 0.001784 |
| mp_is_map.test | RUN | 0.190056 | 0.619034 | 0.651328 | 0.001824 | 0.001712 | 0.001447 |
| mp_bind.test | RUN | 0.225167 | 1.815496 | 0.960912 | 0.001776 | 0.001834 | 0.001809 |
| mp_bind_q.test | RUN | 0.204517 | 1.125340 | 0.728961 | 0.001645 | 0.001832 | 0.001740 |
| mp_bind_front.test | RUN | 0.201314 | 1.228607 | 0.758573 | 0.001734 | 0.001822 | 0.001518 |
| mp_bind_back.test | RUN | 0.202752 | 1.237703 | 0.755718 | 0.001424 | 0.001623 | 0.001752 |
| mp_lambda.test | RUN | 0.452445 | 3.679933 | 1.874951 | 0.001481 | 0.001283 | 0.001652 |
| mpl.test | RUN | 0.393659 | 0.967310 | 1.524023 | 0.001773 | 0.001354 | 0.001872 |
| mpl_list.test | RUN | 0.226938 | 0.759473 | 0.744948 | 0.001638 | 0.001812 | 0.001713 |
| mpl_tuple.test | RUN | 0.226590 | 0.747660 | 0.749363 | 0.001808 | 0.001563 | 0.001765 |
| version.test | RUN | 0.111368 | 0.277402 | 0.391203 | 0.001672 | 0.001702 | 0.001517 |
| mp11_version.test | RUN | 0.146378 | 0.312913 | 0.411513 | 0.001770 | 0.001545 | 0.001569 |
| list_version.test | RUN | 0.123668 | 0.283755 | 0.375511 | 0.001834 | 0.001446 | 0.001704 |
| algorithm_version.test | RUN | 0.132668 | 0.296343 | 0.414688 | 0.001566 | 0.001620 | 0.001585 |
| integral_version.test | RUN | 0.119052 | 0.273993 | 0.377807 | 0.001773 | 0.001548 | 0.001720 |
| utility_version.test | RUN | 0.112265 | 0.279607 | 0.359260 | 0.001593 | 0.001482 | 0.001372 |
| function_version.test | RUN | 0.119369 | 0.280098 | 0.373550 | 0.001613 | 0.001758 | 0.001768 |
| map_version.test | RUN | 0.131955 | 0.299826 | 0.426174 | 0.001746 | 0.001500 | 0.001758 |
| set_version.test | RUN | 0.125717 | 0.288448 | 0.408028 | 0.001612 | 0.001577 | 0.001471 |
| bind_version.test | RUN | 0.138233 | 0.294141 | 0.399093 | 0.001653 | 0.001698 | 0.001328 |
| integer_sequence_version.test | RUN | 0.114382 | 0.279344 | 0.338201 | 0.001720 | 0.001612 | 0.001650 |
| tuple_version.test | RUN | 0.129988 | 0.301149 | 0.292660 | 0.001351 | 0.001326 | 0.001323 |
| mpl_version.test | RUN | 0.101291 | 0.208744 | 0.333857 | 0.001410 | 0.001340 | 0.001265 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.970×, 1.004× | 1.017× |
| clang | 1.074× | 1.083×, 1.066× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000962s | 0.000930s | 0.000927s | byte equality observed |
| bind_version.test | 10 | 0.000954s | 0.000938s | 0.000940s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000949s | 0.000939s | 0.000931s | byte equality observed |
| function_version.test | 10 | 0.000942s | 0.000942s | 0.000934s | byte equality observed |
| integer_sequence.test | 10 | 0.000968s | 0.000957s | 0.000941s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000957s | 0.000973s | 0.000926s | byte equality observed |
| integral.test | 10 | 0.000960s | 0.000985s | 0.000945s | byte equality observed |
| integral_version.test | 10 | 0.000955s | 0.000958s | 0.000953s | byte equality observed |
| list_version.test | 10 | 0.000968s | 0.000979s | 0.000960s | byte equality observed |
| map_version.test | 10 | 0.000963s | 0.000957s | 0.000954s | byte equality observed |
| mp11_version.test | 10 | 0.000967s | 0.000976s | 0.000992s | byte equality observed |
| mp_all.test | 10 | 0.000975s | 0.000963s | 0.000965s | byte equality observed |
| mp_all_2.test | 10 | 0.000961s | 0.000952s | 0.000963s | byte equality observed |
| mp_all_of.test | 10 | 0.000968s | 0.000974s | 0.000955s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000972s | 0.000974s | 0.000975s | byte equality observed |
| mp_and.test | 10 | 0.000986s | 0.000996s | 0.001003s | byte equality observed |
| mp_any.test | 10 | 0.000968s | 0.000984s | 0.000966s | byte equality observed |
| mp_any_2.test | 10 | 0.000973s | 0.000993s | 0.000990s | byte equality observed |
| mp_any_of.test | 10 | 0.000979s | 0.000976s | 0.001008s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000971s | 0.000984s | 0.000976s | byte equality observed |
| mp_append.test | 10 | 0.000976s | 0.001002s | 0.000981s | byte equality observed |
| mp_append_2.test | 10 | 0.000990s | 0.001007s | 0.000983s | byte equality observed |
| mp_append_3.test | 10 | 0.000470s | 0.000454s | 0.000953s | byte equality observed |
| mp_append_sf.test | 10 | 0.000985s | 0.000990s | 0.001011s | byte equality observed |
| mp_apply_q.test | 10 | 0.000969s | 0.001000s | 0.001027s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000957s | 0.000980s | 0.000992s | byte equality observed |
| mp_assign.test | 10 | 0.001003s | 0.001012s | 0.001010s | byte equality observed |
| mp_assign_2.test | 10 | 0.000454s | 0.000468s | 0.000952s | byte equality observed |
| mp_at.test | 10 | 0.001014s | 0.001018s | 0.000989s | byte equality observed |
| mp_at_2.test | 10 | 0.000462s | 0.000461s | 0.000958s | byte equality observed |
| mp_at_sf.test | 10 | 0.000972s | 0.000978s | 0.000981s | byte equality observed |
| mp_back.test | 10 | 0.000994s | 0.001004s | 0.000964s | byte equality observed |
| mp_back_2.test | 10 | 0.000467s | 0.000463s | 0.000961s | byte equality observed |
| mp_bind.test | 10 | 0.000972s | 0.001002s | 0.000968s | byte equality observed |
| mp_bind_back.test | 10 | 0.000982s | 0.000992s | 0.000975s | byte equality observed |
| mp_bind_front.test | 10 | 0.000984s | 0.000984s | 0.000961s | byte equality observed |
| mp_bind_q.test | 10 | 0.000983s | 0.001002s | 0.001009s | byte equality observed |
| mp_clear.test | 10 | 0.000993s | 0.000997s | 0.000967s | byte equality observed |
| mp_clear_2.test | 10 | 0.000466s | 0.000462s | 0.000984s | byte equality observed |
| mp_compose.test | 10 | 0.000960s | 0.001022s | 0.000981s | byte equality observed |
| mp_cond.test | 10 | 0.000973s | 0.000991s | 0.000985s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000945s | 0.001000s | 0.000996s | byte equality observed |
| mp_contains.test | 10 | 0.000983s | 0.000969s | 0.000981s | byte equality observed |
| mp_copy_if.test | 10 | 0.000964s | 0.001008s | 0.000976s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001023s | 0.000998s | 0.000991s | byte equality observed |
| mp_count.test | 10 | 0.000978s | 0.001002s | 0.000980s | byte equality observed |
| mp_count_if.test | 10 | 0.000966s | 0.000971s | 0.000974s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000985s | 0.001002s | 0.000981s | byte equality observed |
| mp_defer.test | 10 | 0.000980s | 0.000958s | 0.001010s | byte equality observed |
| mp_drop.test | 10 | 0.000978s | 0.001001s | 0.000967s | byte equality observed |
| mp_drop_2.test | 10 | 0.000471s | 0.000468s | 0.000969s | byte equality observed |
| mp_empty.test | 10 | 0.001007s | 0.001009s | 0.000978s | byte equality observed |
| mp_empty_2.test | 10 | 0.000465s | 0.000464s | 0.000962s | byte equality observed |
| mp_erase.test | 10 | 0.001016s | 0.001007s | 0.000959s | byte equality observed |
| mp_erase_2.test | 10 | 0.000465s | 0.000464s | 0.000956s | byte equality observed |
| mp_eval_if.test | 10 | 0.000997s | 0.000993s | 0.000996s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000991s | 0.000980s | 0.000991s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000976s | 0.001027s | 0.000970s | byte equality observed |
| mp_eval_or.test | 10 | 0.000967s | 0.000968s | 0.000991s | byte equality observed |
| mp_fill.test | 10 | 0.001000s | 0.000985s | 0.001006s | byte equality observed |
| mp_fill_2.test | 10 | 0.000461s | 0.000472s | 0.000934s | byte equality observed |
| mp_filter.test | 10 | 0.000978s | 0.000994s | 0.000993s | byte equality observed |
| mp_find.test | 10 | 0.000989s | 0.000990s | 0.000953s | byte equality observed |
| mp_find_if.test | 10 | 0.001001s | 0.000995s | 0.000976s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000983s | 0.000999s | 0.000987s | byte equality observed |
| mp_flatten.test | 10 | 0.000991s | 0.000986s | 0.000948s | byte equality observed |
| mp_fold.test | 10 | 0.000997s | 0.000984s | 0.000968s | byte equality observed |
| mp_fold_q.test | 10 | 0.000978s | 0.000973s | 0.000983s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000985s | 0.000981s | 0.001002s | byte equality observed |
| mp_for_each.test | 10 | 0.000987s | 0.000953s | 0.000998s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001011s | 0.000982s | 0.001002s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000991s | 0.000991s | 0.001015s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000977s | 0.001015s | 0.000980s | byte equality observed |
| mp_front.test | 10 | 0.000992s | 0.001001s | 0.000998s | byte equality observed |
| mp_front_2.test | 10 | 0.000471s | 0.000468s | 0.000968s | byte equality observed |
| mp_identity.test | 10 | 0.000994s | 0.001001s | 0.000975s | byte equality observed |
| mp_if.test | 10 | 0.001004s | 0.000977s | 0.000998s | byte equality observed |
| mp_if_sf.test | 10 | 0.001003s | 0.000959s | 0.000968s | byte equality observed |
| mp_inherit.test | 10 | 0.000974s | 0.000982s | 0.000974s | byte equality observed |
| mp_insert.test | 10 | 0.001024s | 0.000996s | 0.000964s | byte equality observed |
| mp_insert_2.test | 10 | 0.000467s | 0.000474s | 0.000959s | byte equality observed |
| mp_intersperse.test | 10 | 0.000977s | 0.001003s | 0.000959s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000987s | 0.001004s | 0.000984s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001032s | 0.000978s | 0.000953s | byte equality observed |
| mp_iota.test | 10 | 0.001004s | 0.000986s | 0.000988s | byte equality observed |
| mp_iota_2.test | 10 | 0.000982s | 0.000994s | 0.000998s | byte equality observed |
| mp_is_list.test | 10 | 0.001012s | 0.000975s | 0.000987s | byte equality observed |
| mp_is_map.test | 10 | 0.000984s | 0.000977s | 0.000968s | byte equality observed |
| mp_is_set.test | 10 | 0.000960s | 0.000974s | 0.000984s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000979s | 0.000973s | 0.000983s | byte equality observed |
| mp_iterate.test | 10 | 0.000979s | 0.000990s | 0.000987s | byte equality observed |
| mp_join.test | 10 | 0.000985s | 0.000967s | 0.000973s | byte equality observed |
| mp_lambda.test | 10 | 0.001003s | 0.001008s | 0.000958s | byte equality observed |
| mp_less.test | 10 | 0.000988s | 0.000991s | 0.000982s | byte equality observed |
| mp_list_c.test | 10 | 0.000993s | 0.000986s | 0.000980s | byte equality observed |
| mp_list_v.test | 10 | 0.000474s | 0.000471s | 0.000981s | byte equality observed |
| mp_map_contains.test | 10 | 0.000994s | 0.001013s | 0.000962s | byte equality observed |
| mp_map_erase.test | 10 | 0.000986s | 0.000981s | 0.000962s | byte equality observed |
| mp_map_find.test | 10 | 0.000989s | 0.001021s | 0.000970s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000989s | 0.001039s | 0.001004s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000985s | 0.001002s | 0.001006s | byte equality observed |
| mp_map_find_4.test | 10 | 0.001007s | 0.000966s | 0.001012s | byte equality observed |
| mp_map_insert.test | 10 | 0.000975s | 0.000972s | 0.000992s | byte equality observed |
| mp_map_keys.test | 10 | 0.000979s | 0.000972s | 0.000978s | byte equality observed |
| mp_map_replace.test | 10 | 0.001001s | 0.000992s | 0.000998s | byte equality observed |
| mp_map_update.test | 10 | 0.000974s | 0.000977s | 0.000991s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000976s | 0.000975s | 0.001024s | byte equality observed |
| mp_max.test | 10 | 0.000984s | 0.000977s | 0.000991s | byte equality observed |
| mp_max_element.test | 10 | 0.001015s | 0.000994s | 0.000973s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000465s | 0.000477s | 0.000937s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000994s | 0.001013s | 0.000967s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000468s | 0.000463s | 0.000976s | byte equality observed |
| mp_min.test | 10 | 0.000983s | 0.000989s | 0.000977s | byte equality observed |
| mp_min_element.test | 10 | 0.000982s | 0.001019s | 0.000963s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000470s | 0.000463s | 0.000969s | byte equality observed |
| mp_min_element_q.test | 10 | 0.001025s | 0.001015s | 0.000964s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000465s | 0.000466s | 0.000961s | byte equality observed |
| mp_none_of.test | 10 | 0.000974s | 0.000966s | 0.000979s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000984s | 0.000984s | 0.000998s | byte equality observed |
| mp_not_fn.test | 10 | 0.000989s | 0.000984s | 0.000995s | byte equality observed |
| mp_nth_element.test | 10 | 0.000980s | 0.000985s | 0.000979s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000985s | 0.000993s | 0.000978s | byte equality observed |
| mp_or.test | 10 | 0.000986s | 0.000977s | 0.000990s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000993s | 0.000968s | 0.001007s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001005s | 0.000977s | 0.000943s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000992s | 0.000974s | 0.000945s | byte equality observed |
| mp_partition.test | 10 | 0.000993s | 0.000991s | 0.000969s | byte equality observed |
| mp_partition_q.test | 10 | 0.000983s | 0.001009s | 0.000992s | byte equality observed |
| mp_plus.test | 10 | 0.000987s | 0.000984s | 0.000991s | byte equality observed |
| mp_pop_back.test | 10 | 0.001011s | 0.001023s | 0.000959s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000465s | 0.000464s | 0.000972s | byte equality observed |
| mp_pop_front.test | 10 | 0.001001s | 0.001003s | 0.000978s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000463s | 0.000470s | 0.000948s | byte equality observed |
| mp_power_set.test | 10 | 0.000997s | 0.000974s | 0.000959s | byte equality observed |
| mp_product.test | 10 | 0.000995s | 0.001023s | 0.000950s | byte equality observed |
| mp_push_back.test | 10 | 0.001013s | 0.000995s | 0.000976s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000474s | 0.000478s | 0.000956s | byte equality observed |
| mp_push_front.test | 10 | 0.000985s | 0.001018s | 0.000987s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000468s | 0.000472s | 0.000955s | byte equality observed |
| mp_quote.test | 10 | 0.001023s | 0.000988s | 0.000958s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000974s | 0.001041s | 0.001001s | byte equality observed |
| mp_remove.test | 10 | 0.000982s | 0.000981s | 0.000979s | byte equality observed |
| mp_remove_if.test | 10 | 0.000972s | 0.001010s | 0.000981s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000981s | 0.000984s | 0.000972s | byte equality observed |
| mp_rename.test | 10 | 0.000999s | 0.000999s | 0.000990s | byte equality observed |
| mp_rename_2.test | 10 | 0.000471s | 0.000479s | 0.000973s | byte equality observed |
| mp_rename_v.test | 10 | 0.000476s | 0.000462s | 0.000992s | byte equality observed |
| mp_repeat.test | 10 | 0.001004s | 0.001017s | 0.000983s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000467s | 0.000467s | 0.000976s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000964s | 0.000964s | 0.000986s | byte equality observed |
| mp_replace.test | 10 | 0.000967s | 0.000985s | 0.000964s | byte equality observed |
| mp_replace_at.test | 10 | 0.000960s | 0.000977s | 0.000995s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000963s | 0.000965s | 0.000982s | byte equality observed |
| mp_replace_front.test | 10 | 0.000984s | 0.000988s | 0.000983s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000467s | 0.000474s | 0.000973s | byte equality observed |
| mp_replace_if.test | 10 | 0.000980s | 0.001007s | 0.001000s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000979s | 0.000985s | 0.000983s | byte equality observed |
| mp_replace_second.test | 10 | 0.000988s | 0.000994s | 0.000979s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000472s | 0.000477s | 0.000964s | byte equality observed |
| mp_replace_third.test | 10 | 0.001008s | 0.001010s | 0.000968s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000462s | 0.000464s | 0.000985s | byte equality observed |
| mp_reverse.test | 10 | 0.001023s | 0.001026s | 0.000989s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001008s | 0.000988s | 0.001015s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000973s | 0.000982s | 0.000975s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000984s | 0.000988s | 0.001034s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000978s | 0.000979s | 0.000983s | byte equality observed |
| mp_same.test | 10 | 0.000995s | 0.000988s | 0.000987s | byte equality observed |
| mp_second.test | 10 | 0.000993s | 0.001012s | 0.000961s | byte equality observed |
| mp_second_2.test | 10 | 0.000469s | 0.000475s | 0.000970s | byte equality observed |
| mp_set_contains.test | 10 | 0.000989s | 0.001018s | 0.000980s | byte equality observed |
| mp_set_difference.test | 10 | 0.000988s | 0.001003s | 0.001002s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.001003s | 0.001011s | 0.000987s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000982s | 0.001001s | 0.001001s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000993s | 0.001007s | 0.000956s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000993s | 0.000978s | 0.000996s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000986s | 0.000978s | 0.000992s | byte equality observed |
| mp_set_union.test | 10 | 0.001010s | 0.000976s | 0.000969s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000982s | 0.000993s | 0.000997s | byte equality observed |
| mp_similar.test | 10 | 0.001001s | 0.001004s | 0.000986s | byte equality observed |
| mp_size.test | 10 | 0.001004s | 0.000997s | 0.000978s | byte equality observed |
| mp_size_2.test | 10 | 0.000466s | 0.000476s | 0.000942s | byte equality observed |
| mp_slice.test | 10 | 0.001009s | 0.001021s | 0.000994s | byte equality observed |
| mp_slice_2.test | 10 | 0.000469s | 0.000466s | 0.000987s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000983s | 0.001011s | 0.001030s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001005s | 0.001003s | 0.000979s | byte equality observed |
| mp_sort.test | 10 | 0.000981s | 0.000987s | 0.000977s | byte equality observed |
| mp_sort_q.test | 10 | 0.000991s | 0.001000s | 0.000969s | byte equality observed |
| mp_split.test | 10 | 0.000996s | 0.001012s | 0.000979s | byte equality observed |
| mp_starts_with.test | 10 | 0.000984s | 0.001001s | 0.000970s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000997s | 0.000987s | 0.000971s | byte equality observed |
| mp_take.test | 10 | 0.001012s | 0.000991s | 0.000980s | byte equality observed |
| mp_take_2.test | 10 | 0.000467s | 0.000473s | 0.000946s | byte equality observed |
| mp_third.test | 10 | 0.000993s | 0.000990s | 0.000980s | byte equality observed |
| mp_third_2.test | 10 | 0.000468s | 0.000464s | 0.000940s | byte equality observed |
| mp_transform.test | 10 | 0.001011s | 0.000988s | 0.000965s | byte equality observed |
| mp_transform_2.test | 10 | 0.000989s | 0.000946s | 0.000935s | byte equality observed |
| mp_transform_front.test | 10 | 0.001007s | 0.000996s | 0.000965s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000473s | 0.000474s | 0.000959s | byte equality observed |
| mp_transform_if.test | 10 | 0.001017s | 0.001009s | 0.000965s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000976s | 0.001000s | 0.000977s | byte equality observed |
| mp_transform_q.test | 10 | 0.000998s | 0.001001s | 0.000987s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.001033s | 0.000985s | 0.000985s | byte equality observed |
| mp_transform_second.test | 10 | 0.001039s | 0.001010s | 0.000981s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000486s | 0.000476s | 0.000935s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001011s | 0.000993s | 0.000959s | byte equality observed |
| mp_transform_third.test | 10 | 0.000996s | 0.001001s | 0.000973s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000470s | 0.000472s | 0.000953s | byte equality observed |
| mp_unique.test | 10 | 0.001025s | 0.000997s | 0.000981s | byte equality observed |
| mp_unique_if.test | 10 | 0.001013s | 0.001018s | 0.000967s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000983s | 0.000997s | 0.000961s | byte equality observed |
| mp_valid.test | 10 | 0.000990s | 0.001039s | 0.000978s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000991s | 0.001009s | 0.000989s | byte equality observed |
| mp_value.test | 10 | 0.000465s | 0.000465s | 0.000970s | byte equality observed |
| mp_with_index.test | 10 | 0.001370s | 0.001330s | 0.001235s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000458s | 0.000472s | 0.000967s | byte equality observed |
| mpl.test | 10 | 0.001001s | 0.001045s | 0.001009s | byte equality observed |
| mpl_list.test | 10 | 0.000977s | 0.001006s | 0.000972s | byte equality observed |
| mpl_tuple.test | 10 | 0.001004s | 0.001071s | 0.000983s | byte equality observed |
| mpl_version.test | 10 | 0.000996s | 0.001005s | 0.000990s | byte equality observed |
| set_version.test | 10 | 0.000998s | 0.000989s | 0.000999s | byte equality observed |
| tuple_apply.test | 10 | 0.001027s | 0.000985s | 0.000977s | byte equality observed |
| tuple_for_each.test | 10 | 0.001000s | 0.000988s | 0.001005s | byte equality observed |
| tuple_transform.test | 10 | 0.000967s | 0.001025s | 0.000964s | byte equality observed |
| tuple_transform_2.test | 10 | 0.001007s | 0.000991s | 0.000964s | byte equality observed |
| tuple_version.test | 10 | 0.000995s | 0.001008s | 0.000979s | byte equality observed |
| utility_version.test | 10 | 0.000974s | 0.000985s | 0.000987s | byte equality observed |
| version.test | 10 | 0.001013s | 0.001032s | 0.000970s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
