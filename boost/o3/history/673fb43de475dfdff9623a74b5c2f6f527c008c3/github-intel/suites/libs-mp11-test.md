# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.045046 | 0.090937 | 0.147021 | — | — | — |
| complex_h.test | COMPILE | 0.181136 | 0.381789 | 0.543330 | — | — | — |
| mp_size.test | RUN | 0.217157 | 1.254448 | 0.727624 | 0.001490 | 0.001546 | 0.001431 |
| mp_size_2.test | RUN | 0.018906 | 0.043463 | 0.061258 | 0.000752 | 0.000714 | 0.001566 |
| mp_empty.test | RUN | 0.200202 | 0.771613 | 0.693856 | 0.001562 | 0.001666 | 0.001495 |
| mp_empty_2.test | RUN | 0.018687 | 0.044409 | 0.062499 | 0.000528 | 0.000640 | 0.001335 |
| mp_assign.test | RUN | 0.227136 | 1.593495 | 0.905186 | 0.001392 | 0.001652 | 0.001618 |
| mp_assign_2.test | RUN | 0.018766 | 0.044292 | 0.061338 | 0.000638 | 0.000732 | 0.001487 |
| mp_clear.test | RUN | 0.198737 | 0.703394 | 0.688376 | 0.001642 | 0.001559 | 0.001593 |
| mp_clear_2.test | RUN | 0.018366 | 0.044443 | 0.059045 | 0.000618 | 0.000712 | 0.001429 |
| mp_front.test | RUN | 0.209070 | 1.108633 | 0.779724 | 0.001606 | 0.001628 | 0.001538 |
| mp_front_2.test | RUN | 0.018741 | 0.043555 | 0.063220 | 0.000573 | 0.000583 | 0.001554 |
| mp_pop_front.test | RUN | 0.213375 | 1.168899 | 0.780538 | 0.001441 | 0.001591 | 0.001662 |
| mp_pop_front_2.test | RUN | 0.016370 | 0.044218 | 0.060385 | 0.000625 | 0.000729 | 0.001529 |
| mp_second.test | RUN | 0.211959 | 0.724824 | 0.734282 | 0.001526 | 0.001522 | 0.001644 |
| mp_second_2.test | RUN | 0.018878 | 0.044291 | 0.062688 | 0.000635 | 0.000685 | 0.001580 |
| mp_third.test | RUN | 0.199390 | 0.670659 | 0.698565 | 0.001580 | 0.001558 | 0.001583 |
| mp_third_2.test | RUN | 0.016454 | 0.042995 | 0.058961 | 0.000703 | 0.000718 | 0.001552 |
| mp_push_front.test | RUN | 0.260435 | 2.461200 | 1.217353 | 0.001373 | 0.001528 | 0.001664 |
| mp_push_front_2.test | RUN | 0.016950 | 0.044528 | 0.063228 | 0.000581 | 0.000731 | 0.001480 |
| mp_push_back.test | RUN | 0.261874 | 2.452852 | 1.235904 | 0.001564 | 0.001583 | 0.001633 |
| mp_push_back_2.test | RUN | 0.019213 | 0.042815 | 0.062130 | 0.000748 | 0.000688 | 0.001616 |
| mp_rename.test | RUN | 0.252932 | 2.259244 | 1.090714 | 0.001602 | 0.001640 | 0.001570 |
| mp_rename_2.test | RUN | 0.018205 | 0.045393 | 0.064054 | 0.000689 | 0.000740 | 0.001574 |
| mp_append.test | RUN | 0.265295 | 2.567578 | 1.176575 | 0.001606 | 0.001621 | 0.001600 |
| mp_append_2.test | RUN | 0.626020 | 5.703597 | 1.549635 | 0.001554 | 0.001620 | 0.001487 |
| mp_append_3.test | RUN | 0.018139 | 0.043672 | 0.058965 | 0.000716 | 0.000758 | 0.001545 |
| mp_append_sf.test | RUN | 0.204408 | 0.635499 | 0.643163 | 0.001609 | 0.001703 | 0.001499 |
| mp_replace_front.test | RUN | 0.245109 | 1.817497 | 0.943738 | 0.001610 | 0.001657 | 0.001594 |
| mp_replace_front_2.test | RUN | 0.019028 | 0.043578 | 0.064089 | 0.000605 | 0.000764 | 0.001423 |
| mp_replace_second.test | RUN | 0.233494 | 1.177538 | 0.885908 | 0.001616 | 0.001604 | 0.001569 |
| mp_replace_second_2.test | RUN | 0.018818 | 0.044773 | 0.063227 | 0.000692 | 0.000720 | 0.001623 |
| mp_replace_third.test | RUN | 0.221086 | 0.968806 | 0.811540 | 0.001628 | 0.001436 | 0.001665 |
| mp_replace_third_2.test | RUN | 0.018642 | 0.044410 | 0.063219 | 0.000623 | 0.000628 | 0.001567 |
| mp_apply_q.test | RUN | 0.254143 | 2.249058 | 1.068099 | 0.001653 | 0.001719 | 0.001559 |
| mp_apply_q_sf.test | RUN | 0.201997 | 0.663125 | 0.660672 | 0.001798 | 0.001680 | 0.001507 |
| mp_is_list.test | RUN | 0.207457 | 0.776025 | 0.664220 | 0.001528 | 0.001735 | 0.001729 |
| mp_list_c.test | RUN | 0.216339 | 0.940165 | 0.760170 | 0.001405 | 0.001593 | 0.001530 |
| mp_transform_front.test | RUN | 0.232321 | 1.834565 | 0.933929 | 0.001669 | 0.001721 | 0.001602 |
| mp_transform_front_2.test | RUN | 0.018479 | 0.042519 | 0.059782 | 0.000591 | 0.000572 | 0.001603 |
| mp_transform_second.test | RUN | 0.224713 | 1.577224 | 0.850058 | 0.001397 | 0.001731 | 0.001356 |
| mp_transform_second_2.test | RUN | 0.018333 | 0.043916 | 0.063344 | 0.000610 | 0.000745 | 0.001395 |
| mp_transform_third.test | RUN | 0.215112 | 1.188832 | 0.761670 | 0.001462 | 0.001708 | 0.001606 |
| mp_transform_third_2.test | RUN | 0.018153 | 0.044410 | 0.062780 | 0.000589 | 0.000639 | 0.001507 |
| mp_list_v.test | RUN | 0.018590 | 0.045140 | 0.063771 | 0.000614 | 0.000754 | 0.001395 |
| mp_rename_v.test | RUN | 0.019035 | 0.044308 | 0.062342 | 0.000734 | 0.000744 | 0.001405 |
| mp_is_value_list.test | RUN | 0.192550 | 0.487609 | 0.649808 | 0.001643 | 0.001582 | 0.001599 |
| mp_transform.test | RUN | 0.507622 | 3.813892 | 1.940584 | 0.001710 | 0.001506 | 0.001585 |
| mp_transform_2.test | RUN | 0.193477 | 0.435301 | 0.614491 | 0.001614 | 0.001680 | 0.001330 |
| mp_transform_q.test | RUN | 0.497095 | 3.652231 | 1.889128 | 0.001632 | 0.001734 | 0.001557 |
| mp_transform_q_2.test | RUN | 0.485873 | 1.171027 | 2.456890 | 0.001683 | 0.001632 | 0.001608 |
| mp_transform_sf.test | RUN | 0.210613 | 0.665317 | 0.700389 | 0.001378 | 0.001676 | 0.001504 |
| mp_transform_if.test | RUN | 0.254993 | 1.827415 | 1.054032 | 0.001645 | 0.001624 | 0.001619 |
| mp_transform_if_q.test | RUN | 0.258803 | 1.855718 | 1.041961 | 0.001516 | 0.001606 | 0.001168 |
| mp_filter.test | RUN | 0.232336 | 1.103257 | 0.803696 | 0.001482 | 0.001684 | 0.001367 |
| mp_fill.test | RUN | 0.216295 | 0.829696 | 0.765792 | 0.001621 | 0.001664 | 0.001605 |
| mp_fill_2.test | RUN | 0.033380 | 0.067308 | 0.107993 | 0.000701 | 0.000617 | 0.001558 |
| mp_count.test | RUN | 0.434839 | 1.985167 | 1.202200 | 0.001412 | 0.001423 | 0.001557 |
| mp_count_if.test | RUN | 0.434747 | 2.030709 | 1.379385 | 0.001396 | 0.001488 | 0.001393 |
| mp_count_if_q.test | RUN | 0.212878 | 1.310421 | 0.750604 | 0.001714 | 0.001545 | 0.001680 |
| mp_contains.test | RUN | 0.215084 | 0.793658 | 0.706765 | 0.001660 | 0.001582 | 0.001747 |
| mp_starts_with.test | RUN | 0.216771 | 0.789783 | 0.740386 | 0.001475 | 0.001684 | 0.001449 |
| mp_starts_with_sf.test | RUN | 0.211519 | 0.669624 | 0.705115 | 0.001451 | 0.001467 | 0.001344 |
| mp_repeat.test | RUN | 0.286820 | 3.236234 | 1.318817 | 0.001624 | 0.001639 | 0.001632 |
| mp_repeat_2.test | RUN | 0.034236 | 0.069540 | 0.109422 | 0.000710 | 0.000753 | 0.001564 |
| mp_repeat_3.test | RUN | 0.271090 | 0.442844 | 0.712402 | 0.001464 | 0.001557 | 0.001328 |
| mp_product.test | RUN | 0.244854 | 1.968450 | 0.993895 | 0.001430 | 0.001699 | 0.001603 |
| mp_drop.test | RUN | 0.263588 | 2.454583 | 1.120256 | 0.001505 | 0.001656 | 0.001562 |
| mp_drop_2.test | RUN | 0.033116 | 0.070749 | 0.106541 | 0.000590 | 0.000736 | 0.001486 |
| mp_iota.test | RUN | 0.252611 | 2.068652 | 0.986248 | 0.001705 | 0.001500 | 0.001593 |
| mp_iota_2.test | RUN | 0.268545 | 2.520856 | 1.099613 | 0.001465 | 0.001745 | 0.001566 |
| mp_at.test | RUN | 0.226686 | 1.078220 | 0.818094 | 0.001494 | 0.001559 | 0.001562 |
| mp_at_2.test | RUN | 0.034345 | 0.069496 | 0.108966 | 0.000610 | 0.000718 | 0.001532 |
| mp_at_sf.test | RUN | 0.213066 | 0.679734 | 0.700573 | 0.001500 | 0.001721 | 0.001444 |
| mp_take.test | RUN | 0.349119 | 3.218726 | 1.338218 | 0.001698 | 0.001805 | 0.001574 |
| mp_take_2.test | RUN | 0.033894 | 0.068742 | 0.109466 | 0.000731 | 0.000670 | 0.001527 |
| mp_slice.test | RUN | 0.447811 | 3.266982 | 1.688083 | 0.001667 | 0.001668 | 0.001460 |
| mp_slice_2.test | RUN | 0.032718 | 0.069668 | 0.109213 | 0.000765 | 0.000715 | 0.001572 |
| mp_replace.test | RUN | 0.254057 | 1.671582 | 1.101726 | 0.001439 | 0.001711 | 0.001614 |
| mp_replace_if.test | RUN | 0.243692 | 1.467129 | 1.018758 | 0.001587 | 0.001656 | 0.001548 |
| mp_replace_if_q.test | RUN | 0.244135 | 1.465789 | 1.017923 | 0.001641 | 0.001673 | 0.001618 |
| mp_copy_if.test | RUN | 0.251711 | 2.056229 | 0.973619 | 0.001708 | 0.001658 | 0.001642 |
| mp_copy_if_q.test | RUN | 0.250392 | 2.047273 | 0.966828 | 0.001442 | 0.001589 | 0.001616 |
| mp_remove.test | RUN | 0.245518 | 1.390773 | 0.983260 | 0.001485 | 0.001669 | 0.001432 |
| mp_remove_if.test | RUN | 0.257943 | 2.171921 | 1.002885 | 0.001573 | 0.001674 | 0.001638 |
| mp_remove_if_q.test | RUN | 0.259102 | 2.180296 | 1.010880 | 0.001672 | 0.001581 | 0.001617 |
| mp_partition.test | RUN | 0.259786 | 2.034911 | 1.090219 | 0.001516 | 0.001651 | 0.001518 |
| mp_partition_q.test | RUN | 0.261933 | 2.060164 | 1.094360 | 0.001643 | 0.001750 | 0.001361 |
| mp_sort.test | RUN | 0.242316 | 1.450979 | 0.947663 | 0.001664 | 0.001682 | 0.001672 |
| mp_sort_q.test | RUN | 0.241709 | 1.466903 | 0.957001 | 0.001651 | 0.001573 | 0.001632 |
| mp_find.test | RUN | 0.236225 | 1.584975 | 0.837767 | 0.001523 | 0.001647 | 0.001394 |
| mp_find_if.test | RUN | 0.231966 | 1.444488 | 0.800407 | 0.001598 | 0.001628 | 0.001615 |
| mp_find_if_q.test | RUN | 0.248484 | 1.617153 | 0.971286 | 0.001586 | 0.001676 | 0.001665 |
| mp_reverse.test | RUN | 0.499263 | 4.288136 | 1.860894 | 0.001659 | 0.001704 | 0.001658 |
| mp_fold.test | RUN | 0.863794 | 3.317365 | 4.685199 | 0.001805 | 0.001718 | 0.001518 |
| mp_fold_q.test | RUN | 0.240503 | 1.441073 | 0.906751 | 0.001606 | 0.001610 | 0.001557 |
| mp_fold_q_sf.test | RUN | 0.218490 | 0.675142 | 0.745697 | 0.001418 | 0.001474 | 0.001550 |
| mp_reverse_fold.test | RUN | 0.436941 | 3.186155 | 1.314057 | 0.001629 | 0.001567 | 0.001553 |
| mp_reverse_fold_q.test | RUN | 0.247754 | 1.781237 | 0.982527 | 0.001640 | 0.001698 | 0.001612 |
| mp_unique.test | RUN | 0.246060 | 1.577778 | 0.965529 | 0.001484 | 0.001680 | 0.001616 |
| mp_unique_if.test | RUN | 0.472470 | 3.340429 | 1.527126 | 0.001638 | 0.001631 | 0.001573 |
| mp_unique_if_q.test | RUN | 0.407122 | 3.280103 | 1.213871 | 0.001458 | 0.001674 | 0.001560 |
| mp_all_of.test | RUN | 0.596132 | 1.855800 | 1.682719 | 0.001640 | 0.001620 | 0.001484 |
| mp_all_of_q.test | RUN | 0.206231 | 0.796304 | 0.715332 | 0.001647 | 0.001688 | 0.001537 |
| mp_any_of.test | RUN | 0.591027 | 1.886315 | 1.679787 | 0.001701 | 0.001663 | 0.001571 |
| mp_any_of_q.test | RUN | 0.212541 | 0.766782 | 0.745855 | 0.001680 | 0.001682 | 0.001603 |
| mp_none_of.test | RUN | 0.587251 | 1.886851 | 1.693992 | 0.001620 | 0.001570 | 0.001560 |
| mp_none_of_q.test | RUN | 0.210234 | 0.756879 | 0.686511 | 0.001576 | 0.001569 | 0.001166 |
| mp_replace_at.test | RUN | 0.254665 | 1.620036 | 1.031161 | 0.001673 | 0.001699 | 0.001590 |
| mp_replace_at_c.test | RUN | 0.253862 | 1.619602 | 1.066313 | 0.001581 | 0.001488 | 0.001434 |
| mp_for_each.test | RUN | 0.255245 | 1.168075 | 1.172891 | 0.001429 | 0.001493 | 0.001601 |
| mp_insert.test | RUN | 0.414481 | 3.233545 | 1.523443 | 0.001566 | 0.001672 | 0.001692 |
| mp_insert_2.test | RUN | 0.033450 | 0.069707 | 0.106149 | 0.000674 | 0.000708 | 0.001476 |
| mp_erase.test | RUN | 0.464748 | 3.429872 | 1.789366 | 0.001534 | 0.001648 | 0.001595 |
| mp_erase_2.test | RUN | 0.033620 | 0.070485 | 0.107056 | 0.000763 | 0.000785 | 0.001598 |
| mp_with_index.test | RUN | 0.633732 | 7.074389 | 4.020777 | 0.002355 | 0.001842 | 0.001941 |
| mp_with_index_cx.test | RUN | 0.003268 | 0.020470 | 0.026743 | 0.000724 | 0.000739 | 0.001524 |
| mp_from_sequence.test | RUN | 0.256229 | 1.821210 | 1.000846 | 0.001481 | 0.001607 | 0.001616 |
| mp_from_sequence_2.test | RUN | 0.266615 | 2.154740 | 1.113749 | 0.001385 | 0.001672 | 0.001608 |
| mp_from_sequence_3.test | RUN | 0.224288 | 0.945262 | 0.796110 | 0.001492 | 0.001598 | 0.001573 |
| mp_min_element.test | RUN | 0.218037 | 0.870584 | 0.767690 | 0.001599 | 0.001742 | 0.001594 |
| mp_min_element_2.test | RUN | 0.032977 | 0.070206 | 0.110026 | 0.000590 | 0.000721 | 0.001473 |
| mp_min_element_q.test | RUN | 0.217771 | 0.859937 | 0.723591 | 0.001343 | 0.001571 | 0.001666 |
| mp_min_element_q_2.test | RUN | 0.033033 | 0.068604 | 0.107606 | 0.000711 | 0.000682 | 0.001526 |
| mp_max_element.test | RUN | 0.217987 | 0.856188 | 0.747253 | 0.001560 | 0.001770 | 0.001554 |
| mp_max_element_2.test | RUN | 0.034860 | 0.070066 | 0.106427 | 0.000656 | 0.000623 | 0.001606 |
| mp_max_element_q.test | RUN | 0.211989 | 0.866568 | 0.738737 | 0.001605 | 0.001688 | 0.001546 |
| mp_max_element_q_2.test | RUN | 0.028561 | 0.070653 | 0.106861 | 0.000616 | 0.000763 | 0.001523 |
| mp_nth_element.test | RUN | 0.243549 | 1.205832 | 0.921303 | 0.001616 | 0.001657 | 0.001502 |
| mp_nth_element_q.test | RUN | 0.235410 | 1.204982 | 0.893090 | 0.001665 | 0.001406 | 0.001600 |
| mp_back.test | RUN | 0.233976 | 0.989301 | 0.843011 | 0.001480 | 0.001398 | 0.001554 |
| mp_back_2.test | RUN | 0.033729 | 0.070555 | 0.109494 | 0.000706 | 0.000695 | 0.001609 |
| mp_pop_back.test | RUN | 0.686332 | 6.560099 | 1.763971 | 0.001684 | 0.001510 | 0.001363 |
| mp_pop_back_2.test | RUN | 0.033280 | 0.070320 | 0.105233 | 0.000738 | 0.000723 | 0.001484 |
| mp_flatten.test | RUN | 0.281252 | 2.325712 | 1.192016 | 0.001598 | 0.001689 | 0.001636 |
| mp_rotate_left.test | RUN | 0.276310 | 2.500547 | 1.214054 | 0.001456 | 0.001716 | 0.001534 |
| mp_rotate_right.test | RUN | 0.275910 | 2.529708 | 1.196709 | 0.001622 | 0.001691 | 0.001444 |
| mp_power_set.test | RUN | 0.265858 | 2.425125 | 1.182954 | 0.001593 | 0.001654 | 0.001536 |
| mp_partial_sum.test | RUN | 0.388124 | 3.244566 | 1.371385 | 0.001566 | 0.001628 | 0.001529 |
| mp_iterate.test | RUN | 0.245227 | 0.971740 | 0.942102 | 0.001509 | 0.001743 | 0.001352 |
| mp_pairwise_fold.test | RUN | 0.265035 | 2.210563 | 1.218990 | 0.001648 | 0.001418 | 0.001490 |
| mp_pairwise_fold_q.test | RUN | 0.217016 | 0.658639 | 0.707890 | 0.001631 | 0.001651 | 0.001653 |
| mp_sliding_fold.test | RUN | 0.560323 | 4.223875 | 2.243687 | 0.001650 | 0.001689 | 0.001494 |
| mp_sliding_fold_q.test | RUN | 0.566726 | 4.230615 | 2.278307 | 0.001559 | 0.001576 | 0.001603 |
| mp_intersperse.test | RUN | 0.258106 | 1.576756 | 1.063371 | 0.001743 | 0.001697 | 0.001589 |
| mp_split.test | RUN | 0.396799 | 3.050864 | 1.462795 | 0.001632 | 0.001703 | 0.001579 |
| mp_join.test | RUN | 0.281169 | 2.571109 | 1.329602 | 0.001555 | 0.001448 | 0.001614 |
| integral.test | RUN | 0.220383 | 1.149408 | 0.800550 | 0.001520 | 0.001604 | 0.001623 |
| mp_value.test | RUN | 0.014239 | 0.036908 | 0.051988 | 0.000711 | 0.000716 | 0.001566 |
| mp_identity.test | RUN | 0.209143 | 1.047979 | 0.774939 | 0.001640 | 0.001755 | 0.001548 |
| mp_inherit.test | RUN | 0.203634 | 0.759191 | 0.693527 | 0.001586 | 0.001474 | 0.001537 |
| mp_if.test | RUN | 0.204250 | 0.851940 | 0.705750 | 0.001672 | 0.001666 | 0.001593 |
| mp_if_sf.test | RUN | 0.197091 | 0.638527 | 0.649568 | 0.001675 | 0.001590 | 0.001650 |
| mp_eval_if.test | RUN | 0.206560 | 0.916576 | 0.732763 | 0.001567 | 0.001469 | 0.001556 |
| mp_eval_if_sf.test | RUN | 0.204661 | 0.642391 | 0.648063 | 0.001530 | 0.001653 | 0.001542 |
| mp_valid.test | RUN | 0.202070 | 0.665347 | 0.668001 | 0.001655 | 0.001630 | 0.001566 |
| mp_defer.test | RUN | 0.218453 | 1.103671 | 0.803085 | 0.001207 | 0.001686 | 0.001628 |
| mp_quote.test | RUN | 0.215980 | 1.124321 | 0.832285 | 0.001573 | 0.001676 | 0.001158 |
| mp_invoke_q.test | RUN | 0.233997 | 1.462317 | 0.876550 | 0.001643 | 0.001704 | 0.001312 |
| mp_invoke_q_sf.test | RUN | 0.200087 | 0.660035 | 0.662673 | 0.001533 | 0.001696 | 0.001565 |
| mp_quote_trait.test | RUN | 0.219087 | 1.219348 | 0.792690 | 0.001512 | 0.001686 | 0.001618 |
| mp_cond.test | RUN | 0.204136 | 0.754040 | 0.695971 | 0.001638 | 0.001563 | 0.001510 |
| mp_cond_sf.test | RUN | 0.200269 | 0.648223 | 0.652903 | 0.001625 | 0.001386 | 0.001411 |
| mp_not_fn.test | RUN | 0.197013 | 0.650644 | 0.649967 | 0.001577 | 0.001634 | 0.001524 |
| mp_eval_if_not.test | RUN | 0.208360 | 0.927312 | 0.727543 | 0.001624 | 0.001664 | 0.001619 |
| mp_eval_or.test | RUN | 0.195339 | 0.482531 | 0.675670 | 0.001642 | 0.001623 | 0.001427 |
| mp_compose.test | RUN | 0.222716 | 1.513912 | 0.873116 | 0.001751 | 0.001730 | 0.001613 |
| mp_valid_and_true.test | RUN | 0.202735 | 0.772421 | 0.700361 | 0.001447 | 0.001704 | 0.001616 |
| mp_compose_sf.test | COMPILE | 0.048601 | 0.092675 | 0.150221 | — | — | — |
| integer_sequence.test | RUN | 0.240910 | 1.471916 | 0.995814 | 0.001369 | 0.001705 | 0.001490 |
| tuple_for_each.test | RUN | 0.209221 | 0.563848 | 0.700377 | 0.001446 | 0.001635 | 0.001587 |
| tuple_for_each_cx.test | COMPILE | 0.037976 | 0.080543 | 0.121460 | — | — | — |
| tuple_apply.test | RUN | 0.207585 | 0.555853 | 0.748446 | 0.001614 | 0.001688 | 0.001326 |
| tuple_apply_cx.test | COMPILE | 0.054782 | 0.115100 | 0.169993 | — | — | — |
| construct_from_tuple.test | RUN | 0.209568 | 0.598175 | 0.709089 | 0.001566 | 0.001625 | 0.001569 |
| construct_from_tuple_cx.test | COMPILE | 0.057590 | 0.113987 | 0.165597 | — | — | — |
| tuple_transform.test | RUN | 0.324588 | 1.186909 | 1.403794 | 0.001649 | 0.001486 | 0.001568 |
| tuple_transform_2.test | RUN | 0.285567 | 0.884769 | 1.265163 | 0.001628 | 0.001483 | 0.001478 |
| tuple_transform_cx.test | COMPILE | 0.049321 | 0.107197 | 0.167196 | — | — | — |
| mp_set_contains.test | RUN | 0.206549 | 0.789236 | 0.710931 | 0.001562 | 0.001584 | 0.001570 |
| mp_set_push_back.test | RUN | 0.264034 | 2.396078 | 1.178757 | 0.001602 | 0.001558 | 0.001604 |
| mp_set_push_front.test | RUN | 0.373458 | 2.870094 | 1.389689 | 0.001646 | 0.001639 | 0.001572 |
| mp_is_set.test | RUN | 0.210600 | 0.785607 | 0.706906 | 0.001564 | 0.001694 | 0.001612 |
| mp_set_union.test | RUN | 0.261912 | 2.049136 | 1.158148 | 0.001447 | 0.001743 | 0.001586 |
| mp_set_union_sf.test | RUN | 0.200323 | 0.643936 | 0.650242 | 0.001629 | 0.001649 | 0.001629 |
| mp_set_difference.test | RUN | 0.235952 | 1.601757 | 0.970810 | 0.001671 | 0.001630 | 0.001566 |
| mp_set_difference_sf.test | RUN | 0.204655 | 0.630178 | 0.664101 | 0.001528 | 0.001698 | 0.001437 |
| mp_set_intersection.test | RUN | 0.239640 | 1.590238 | 0.956558 | 0.001487 | 0.001608 | 0.001501 |
| mp_set_intersection_sf.test | RUN | 0.198543 | 0.641495 | 0.676672 | 0.001409 | 0.001492 | 0.001481 |
| mp_all.test | RUN | 0.210697 | 0.776539 | 0.704989 | 0.001590 | 0.001588 | 0.001540 |
| mp_all_2.test | RUN | 0.603148 | 1.701048 | 1.669547 | 0.001725 | 0.001682 | 0.001560 |
| mp_and.test | RUN | 0.209206 | 0.786501 | 0.707759 | 0.001543 | 0.001783 | 0.001558 |
| mp_any.test | RUN | 0.211421 | 0.793626 | 0.732415 | 0.001499 | 0.001725 | 0.001604 |
| mp_any_2.test | RUN | 0.617777 | 1.684761 | 1.639237 | 0.001735 | 0.001715 | 0.001544 |
| mp_or.test | RUN | 0.207921 | 0.790401 | 0.733458 | 0.001544 | 0.001644 | 0.001536 |
| mp_same.test | RUN | 0.421895 | 1.322118 | 1.173869 | 0.001390 | 0.001450 | 0.001322 |
| mp_plus.test | RUN | 0.214531 | 0.930278 | 0.770061 | 0.001508 | 0.001603 | 0.001624 |
| mp_less.test | RUN | 0.204195 | 0.791662 | 0.698743 | 0.001725 | 0.001394 | 0.001632 |
| mp_min.test | RUN | 0.206376 | 0.711299 | 0.687762 | 0.001739 | 0.001673 | 0.001612 |
| mp_max.test | RUN | 0.209320 | 0.789286 | 0.722894 | 0.001450 | 0.001437 | 0.001411 |
| mp_similar.test | RUN | 0.205893 | 0.766241 | 0.701760 | 0.001398 | 0.001397 | 0.001641 |
| mp_map_find.test | RUN | 0.238390 | 1.424633 | 0.923456 | 0.001639 | 0.001549 | 0.001593 |
| mp_map_find_2.test | RUN | 0.227549 | 0.552443 | 0.793292 | 0.001487 | 0.001565 | 0.001548 |
| mp_map_find_3.test | RUN | 0.227060 | 0.558407 | 0.799788 | 0.001290 | 0.001396 | 0.001562 |
| mp_map_find_4.test | RUN | 0.210521 | 0.521505 | 0.737288 | 0.001510 | 0.001352 | 0.001575 |
| mp_map_contains.test | RUN | 0.211469 | 0.794737 | 0.731834 | 0.001672 | 0.001683 | 0.001588 |
| mp_map_insert.test | RUN | 0.279771 | 2.680625 | 1.293518 | 0.001730 | 0.001691 | 0.001518 |
| mp_map_replace.test | RUN | 0.397964 | 3.036081 | 1.495745 | 0.001641 | 0.001620 | 0.001462 |
| mp_map_erase.test | RUN | 0.275259 | 2.270000 | 1.250656 | 0.001586 | 0.001681 | 0.001507 |
| mp_map_update.test | RUN | 0.243292 | 1.475300 | 0.964821 | 0.001365 | 0.001625 | 0.001403 |
| mp_map_update_q.test | RUN | 0.243200 | 1.475243 | 0.950517 | 0.001522 | 0.001621 | 0.001574 |
| mp_map_keys.test | RUN | 0.240867 | 1.329638 | 0.942731 | 0.001385 | 0.001648 | 0.001489 |
| mp_is_map.test | RUN | 0.220532 | 0.801080 | 0.766981 | 0.001585 | 0.001160 | 0.001526 |
| mp_bind.test | RUN | 0.262754 | 2.380915 | 1.135465 | 0.001626 | 0.001507 | 0.001617 |
| mp_bind_q.test | RUN | 0.238021 | 1.468584 | 0.909397 | 0.001493 | 0.001684 | 0.001719 |
| mp_bind_front.test | RUN | 0.235004 | 1.630332 | 0.887992 | 0.001426 | 0.001593 | 0.001462 |
| mp_bind_back.test | RUN | 0.235142 | 1.647136 | 0.878260 | 0.001561 | 0.001679 | 0.001322 |
| mp_lambda.test | RUN | 0.566808 | 4.754422 | 2.348865 | 0.001622 | 0.001172 | 0.001410 |
| mpl.test | RUN | 0.488289 | 1.269926 | 1.898742 | 0.001656 | 0.001414 | 0.001585 |
| mpl_list.test | RUN | 0.270858 | 0.969278 | 0.871325 | 0.001582 | 0.001534 | 0.001576 |
| mpl_tuple.test | RUN | 0.272548 | 0.964211 | 0.869103 | 0.001590 | 0.001634 | 0.001307 |
| version.test | RUN | 0.134505 | 0.351002 | 0.448799 | 0.001382 | 0.001554 | 0.001511 |
| mp11_version.test | RUN | 0.167365 | 0.404154 | 0.530527 | 0.001477 | 0.001515 | 0.001468 |
| list_version.test | RUN | 0.145443 | 0.361816 | 0.459479 | 0.001639 | 0.001574 | 0.001747 |
| algorithm_version.test | RUN | 0.149567 | 0.379898 | 0.490111 | 0.001645 | 0.001486 | 0.001584 |
| integral_version.test | RUN | 0.137177 | 0.353061 | 0.444237 | 0.001675 | 0.001429 | 0.001385 |
| utility_version.test | RUN | 0.138704 | 0.354029 | 0.456445 | 0.001499 | 0.001638 | 0.001588 |
| function_version.test | RUN | 0.140217 | 0.354490 | 0.460845 | 0.001710 | 0.001621 | 0.001698 |
| map_version.test | RUN | 0.153613 | 0.380226 | 0.493191 | 0.001655 | 0.001514 | 0.001341 |
| set_version.test | RUN | 0.143747 | 0.361727 | 0.464042 | 0.001640 | 0.001609 | 0.001476 |
| bind_version.test | RUN | 0.152124 | 0.385203 | 0.498305 | 0.001492 | 0.001548 | 0.001661 |
| integer_sequence_version.test | RUN | 0.135259 | 0.355207 | 0.440653 | 0.001066 | 0.001622 | 0.001038 |
| tuple_version.test | RUN | 0.153056 | 0.381847 | 0.350851 | 0.001192 | 0.001677 | 0.001607 |
| mpl_version.test | RUN | 0.116605 | 0.273744 | 0.482327 | 0.001222 | 0.001184 | 0.001124 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 0.997×, 0.998× | 1.006× |
| clang | 1.101× | 1.103×, 1.099× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000922s | 0.000899s | 0.000943s | byte equality observed |
| bind_version.test | 10 | 0.000910s | 0.000883s | 0.000930s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000908s | 0.000892s | 0.000916s | byte equality observed |
| function_version.test | 10 | 0.000911s | 0.000888s | 0.000935s | byte equality observed |
| integer_sequence.test | 10 | 0.000900s | 0.000900s | 0.000882s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000903s | 0.000906s | 0.000893s | byte equality observed |
| integral.test | 10 | 0.000913s | 0.000941s | 0.000912s | byte equality observed |
| integral_version.test | 10 | 0.000925s | 0.000906s | 0.000916s | byte equality observed |
| list_version.test | 10 | 0.000925s | 0.000900s | 0.000918s | byte equality observed |
| map_version.test | 10 | 0.000919s | 0.000899s | 0.000916s | byte equality observed |
| mp11_version.test | 10 | 0.000910s | 0.000903s | 0.000931s | byte equality observed |
| mp_all.test | 10 | 0.000913s | 0.000915s | 0.000930s | byte equality observed |
| mp_all_2.test | 10 | 0.000916s | 0.000914s | 0.000907s | byte equality observed |
| mp_all_of.test | 10 | 0.000912s | 0.000915s | 0.000903s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000915s | 0.000948s | 0.000915s | byte equality observed |
| mp_and.test | 10 | 0.000908s | 0.000917s | 0.000915s | byte equality observed |
| mp_any.test | 10 | 0.000907s | 0.000914s | 0.000936s | byte equality observed |
| mp_any_2.test | 10 | 0.000914s | 0.000914s | 0.000997s | byte equality observed |
| mp_any_of.test | 10 | 0.000904s | 0.000926s | 0.000970s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000909s | 0.000928s | 0.001013s | byte equality observed |
| mp_append.test | 10 | 0.000913s | 0.000944s | 0.001015s | byte equality observed |
| mp_append_2.test | 10 | 0.000938s | 0.000927s | 0.000977s | byte equality observed |
| mp_append_3.test | 10 | 0.000429s | 0.000425s | 0.000982s | byte equality observed |
| mp_append_sf.test | 10 | 0.000921s | 0.000923s | 0.000982s | byte equality observed |
| mp_apply_q.test | 10 | 0.000905s | 0.000915s | 0.001017s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000906s | 0.000916s | 0.001003s | byte equality observed |
| mp_assign.test | 10 | 0.000921s | 0.000917s | 0.000997s | byte equality observed |
| mp_assign_2.test | 10 | 0.000426s | 0.000427s | 0.000964s | byte equality observed |
| mp_at.test | 10 | 0.000932s | 0.000912s | 0.000970s | byte equality observed |
| mp_at_2.test | 10 | 0.000428s | 0.000429s | 0.000966s | byte equality observed |
| mp_at_sf.test | 10 | 0.000923s | 0.000928s | 0.000967s | byte equality observed |
| mp_back.test | 10 | 0.000911s | 0.000922s | 0.000994s | byte equality observed |
| mp_back_2.test | 10 | 0.000430s | 0.000428s | 0.000973s | byte equality observed |
| mp_bind.test | 10 | 0.000945s | 0.000939s | 0.000976s | byte equality observed |
| mp_bind_back.test | 10 | 0.000960s | 0.000919s | 0.001019s | byte equality observed |
| mp_bind_front.test | 10 | 0.000950s | 0.000927s | 0.001018s | byte equality observed |
| mp_bind_q.test | 10 | 0.000969s | 0.000946s | 0.000988s | byte equality observed |
| mp_clear.test | 10 | 0.000987s | 0.000983s | 0.000997s | byte equality observed |
| mp_clear_2.test | 10 | 0.000447s | 0.000433s | 0.000963s | byte equality observed |
| mp_compose.test | 10 | 0.000985s | 0.000992s | 0.000998s | byte equality observed |
| mp_cond.test | 10 | 0.000993s | 0.000973s | 0.000995s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000991s | 0.000985s | 0.000996s | byte equality observed |
| mp_contains.test | 10 | 0.000950s | 0.000986s | 0.000997s | byte equality observed |
| mp_copy_if.test | 10 | 0.000961s | 0.000998s | 0.001011s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.001014s | 0.001017s | 0.000966s | byte equality observed |
| mp_count.test | 10 | 0.000987s | 0.000992s | 0.000951s | byte equality observed |
| mp_count_if.test | 10 | 0.000947s | 0.000945s | 0.000967s | byte equality observed |
| mp_count_if_q.test | 10 | 0.001007s | 0.000998s | 0.000966s | byte equality observed |
| mp_defer.test | 10 | 0.000961s | 0.000970s | 0.001046s | byte equality observed |
| mp_drop.test | 10 | 0.000988s | 0.000999s | 0.000992s | byte equality observed |
| mp_drop_2.test | 10 | 0.000434s | 0.000455s | 0.000986s | byte equality observed |
| mp_empty.test | 10 | 0.000980s | 0.001003s | 0.000931s | byte equality observed |
| mp_empty_2.test | 10 | 0.000439s | 0.000431s | 0.001003s | byte equality observed |
| mp_erase.test | 10 | 0.001005s | 0.000993s | 0.000996s | byte equality observed |
| mp_erase_2.test | 10 | 0.000435s | 0.000445s | 0.000985s | byte equality observed |
| mp_eval_if.test | 10 | 0.000966s | 0.001007s | 0.000959s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000985s | 0.000987s | 0.000987s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000984s | 0.000948s | 0.000978s | byte equality observed |
| mp_eval_or.test | 10 | 0.000981s | 0.000996s | 0.001046s | byte equality observed |
| mp_fill.test | 10 | 0.000988s | 0.001010s | 0.000980s | byte equality observed |
| mp_fill_2.test | 10 | 0.000447s | 0.000430s | 0.000941s | byte equality observed |
| mp_filter.test | 10 | 0.000953s | 0.000981s | 0.000969s | byte equality observed |
| mp_find.test | 10 | 0.000995s | 0.000986s | 0.000973s | byte equality observed |
| mp_find_if.test | 10 | 0.001007s | 0.000997s | 0.001006s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000953s | 0.000970s | 0.001004s | byte equality observed |
| mp_flatten.test | 10 | 0.000978s | 0.000982s | 0.000979s | byte equality observed |
| mp_fold.test | 10 | 0.000988s | 0.000993s | 0.001007s | byte equality observed |
| mp_fold_q.test | 10 | 0.000991s | 0.000956s | 0.000991s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000960s | 0.000999s | 0.001028s | byte equality observed |
| mp_for_each.test | 10 | 0.000969s | 0.000977s | 0.000984s | byte equality observed |
| mp_from_sequence.test | 10 | 0.001012s | 0.000998s | 0.000956s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000989s | 0.001019s | 0.001009s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000999s | 0.000975s | 0.000955s | byte equality observed |
| mp_front.test | 10 | 0.000964s | 0.000978s | 0.000968s | byte equality observed |
| mp_front_2.test | 10 | 0.000441s | 0.000446s | 0.001029s | byte equality observed |
| mp_identity.test | 10 | 0.000967s | 0.000946s | 0.000965s | byte equality observed |
| mp_if.test | 10 | 0.000985s | 0.001032s | 0.001016s | byte equality observed |
| mp_if_sf.test | 10 | 0.000983s | 0.000996s | 0.000993s | byte equality observed |
| mp_inherit.test | 10 | 0.000959s | 0.000961s | 0.000958s | byte equality observed |
| mp_insert.test | 10 | 0.000999s | 0.000974s | 0.001004s | byte equality observed |
| mp_insert_2.test | 10 | 0.000439s | 0.000448s | 0.000982s | byte equality observed |
| mp_intersperse.test | 10 | 0.000963s | 0.000993s | 0.001008s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000975s | 0.000987s | 0.001010s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000978s | 0.000993s | 0.000974s | byte equality observed |
| mp_iota.test | 10 | 0.000988s | 0.000940s | 0.001002s | byte equality observed |
| mp_iota_2.test | 10 | 0.000967s | 0.000974s | 0.000950s | byte equality observed |
| mp_is_list.test | 10 | 0.000971s | 0.000979s | 0.000997s | byte equality observed |
| mp_is_map.test | 10 | 0.000970s | 0.000980s | 0.000952s | byte equality observed |
| mp_is_set.test | 10 | 0.000987s | 0.000948s | 0.000987s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001015s | 0.000940s | 0.000972s | byte equality observed |
| mp_iterate.test | 10 | 0.000963s | 0.000968s | 0.001000s | byte equality observed |
| mp_join.test | 10 | 0.000957s | 0.000985s | 0.000968s | byte equality observed |
| mp_lambda.test | 10 | 0.001007s | 0.000987s | 0.000999s | byte equality observed |
| mp_less.test | 10 | 0.000946s | 0.001011s | 0.001005s | byte equality observed |
| mp_list_c.test | 10 | 0.000989s | 0.000970s | 0.000955s | byte equality observed |
| mp_list_v.test | 10 | 0.000442s | 0.000447s | 0.000939s | byte equality observed |
| mp_map_contains.test | 10 | 0.000963s | 0.001004s | 0.000955s | byte equality observed |
| mp_map_erase.test | 10 | 0.000937s | 0.000958s | 0.001004s | byte equality observed |
| mp_map_find.test | 10 | 0.000953s | 0.001031s | 0.000979s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000944s | 0.000990s | 0.000976s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000969s | 0.001016s | 0.000973s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000961s | 0.000950s | 0.000982s | byte equality observed |
| mp_map_insert.test | 10 | 0.000991s | 0.000971s | 0.000984s | byte equality observed |
| mp_map_keys.test | 10 | 0.000973s | 0.000962s | 0.000989s | byte equality observed |
| mp_map_replace.test | 10 | 0.001015s | 0.000962s | 0.000944s | byte equality observed |
| mp_map_update.test | 10 | 0.000997s | 0.000999s | 0.000963s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000972s | 0.000990s | 0.000965s | byte equality observed |
| mp_max.test | 10 | 0.000965s | 0.000975s | 0.001021s | byte equality observed |
| mp_max_element.test | 10 | 0.000977s | 0.000987s | 0.000962s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000443s | 0.000444s | 0.000979s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000979s | 0.001005s | 0.000997s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000452s | 0.000438s | 0.000983s | byte equality observed |
| mp_min.test | 10 | 0.000995s | 0.000970s | 0.000966s | byte equality observed |
| mp_min_element.test | 10 | 0.000980s | 0.001002s | 0.001000s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000442s | 0.000448s | 0.000958s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000996s | 0.000976s | 0.000944s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000439s | 0.000446s | 0.000975s | byte equality observed |
| mp_none_of.test | 10 | 0.000984s | 0.000986s | 0.000940s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000983s | 0.001009s | 0.000998s | byte equality observed |
| mp_not_fn.test | 10 | 0.000960s | 0.001001s | 0.000998s | byte equality observed |
| mp_nth_element.test | 10 | 0.000937s | 0.000987s | 0.000944s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000973s | 0.000979s | 0.000959s | byte equality observed |
| mp_or.test | 10 | 0.000953s | 0.001000s | 0.000971s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000969s | 0.000982s | 0.000954s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.001015s | 0.001020s | 0.000967s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000982s | 0.000981s | 0.000996s | byte equality observed |
| mp_partition.test | 10 | 0.001008s | 0.001000s | 0.000977s | byte equality observed |
| mp_partition_q.test | 10 | 0.000993s | 0.000991s | 0.000961s | byte equality observed |
| mp_plus.test | 10 | 0.000953s | 0.000969s | 0.000977s | byte equality observed |
| mp_pop_back.test | 10 | 0.001001s | 0.000985s | 0.000975s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000435s | 0.000417s | 0.001014s | byte equality observed |
| mp_pop_front.test | 10 | 0.000978s | 0.000988s | 0.000919s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000437s | 0.000439s | 0.001035s | byte equality observed |
| mp_power_set.test | 10 | 0.001003s | 0.000980s | 0.000975s | byte equality observed |
| mp_product.test | 10 | 0.000966s | 0.000964s | 0.001006s | byte equality observed |
| mp_push_back.test | 10 | 0.000968s | 0.000999s | 0.000977s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000453s | 0.000429s | 0.000966s | byte equality observed |
| mp_push_front.test | 10 | 0.000975s | 0.001016s | 0.000934s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000436s | 0.000445s | 0.001013s | byte equality observed |
| mp_quote.test | 10 | 0.000968s | 0.000997s | 0.000916s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000977s | 0.001003s | 0.000959s | byte equality observed |
| mp_remove.test | 10 | 0.000989s | 0.001008s | 0.000982s | byte equality observed |
| mp_remove_if.test | 10 | 0.001009s | 0.001002s | 0.000988s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000951s | 0.000976s | 0.000957s | byte equality observed |
| mp_rename.test | 10 | 0.000971s | 0.001001s | 0.001017s | byte equality observed |
| mp_rename_2.test | 10 | 0.000450s | 0.000449s | 0.000921s | byte equality observed |
| mp_rename_v.test | 10 | 0.000439s | 0.000443s | 0.000978s | byte equality observed |
| mp_repeat.test | 10 | 0.000986s | 0.001000s | 0.000980s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000443s | 0.000450s | 0.000934s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001004s | 0.000978s | 0.000940s | byte equality observed |
| mp_replace.test | 10 | 0.000963s | 0.001012s | 0.001006s | byte equality observed |
| mp_replace_at.test | 10 | 0.000978s | 0.000995s | 0.000964s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.001002s | 0.000984s | 0.000963s | byte equality observed |
| mp_replace_front.test | 10 | 0.000986s | 0.000967s | 0.000943s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000442s | 0.000426s | 0.000966s | byte equality observed |
| mp_replace_if.test | 10 | 0.000993s | 0.000939s | 0.000931s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.001010s | 0.000998s | 0.001026s | byte equality observed |
| mp_replace_second.test | 10 | 0.000977s | 0.000990s | 0.000958s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000445s | 0.000438s | 0.000971s | byte equality observed |
| mp_replace_third.test | 10 | 0.000983s | 0.000987s | 0.000956s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000436s | 0.000440s | 0.000957s | byte equality observed |
| mp_reverse.test | 10 | 0.000977s | 0.000982s | 0.000955s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001003s | 0.000994s | 0.000989s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000983s | 0.001010s | 0.000987s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000929s | 0.001010s | 0.000968s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000958s | 0.000981s | 0.000957s | byte equality observed |
| mp_same.test | 10 | 0.000957s | 0.001003s | 0.000977s | byte equality observed |
| mp_second.test | 10 | 0.000978s | 0.000947s | 0.000940s | byte equality observed |
| mp_second_2.test | 10 | 0.000440s | 0.000453s | 0.000969s | byte equality observed |
| mp_set_contains.test | 10 | 0.000986s | 0.000973s | 0.000984s | byte equality observed |
| mp_set_difference.test | 10 | 0.000962s | 0.001019s | 0.000990s | byte equality observed |
| mp_set_difference_sf.test | 8 | 0.001019s | 0.001015s | 0.000941s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000977s | 0.001017s | 0.001034s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000985s | 0.001031s | 0.000985s | byte equality observed |
| mp_set_push_back.test | 10 | 0.001017s | 0.000995s | 0.000956s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000981s | 0.000977s | 0.000949s | byte equality observed |
| mp_set_union.test | 10 | 0.000979s | 0.000996s | 0.000988s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000983s | 0.000967s | 0.001001s | byte equality observed |
| mp_similar.test | 10 | 0.000979s | 0.000986s | 0.000969s | byte equality observed |
| mp_size.test | 10 | 0.000969s | 0.000994s | 0.000959s | byte equality observed |
| mp_size_2.test | 10 | 0.000441s | 0.000446s | 0.000989s | byte equality observed |
| mp_slice.test | 10 | 0.000994s | 0.001007s | 0.000937s | byte equality observed |
| mp_slice_2.test | 10 | 0.000433s | 0.000436s | 0.001022s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000980s | 0.000980s | 0.000966s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001020s | 0.000970s | 0.000979s | byte equality observed |
| mp_sort.test | 10 | 0.001027s | 0.000964s | 0.000972s | byte equality observed |
| mp_sort_q.test | 10 | 0.000998s | 0.000980s | 0.000953s | byte equality observed |
| mp_split.test | 10 | 0.000994s | 0.000988s | 0.000969s | byte equality observed |
| mp_starts_with.test | 10 | 0.000970s | 0.000971s | 0.001028s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000979s | 0.000966s | 0.000950s | byte equality observed |
| mp_take.test | 10 | 0.000970s | 0.000987s | 0.000959s | byte equality observed |
| mp_take_2.test | 10 | 0.000438s | 0.000431s | 0.000962s | byte equality observed |
| mp_third.test | 10 | 0.000968s | 0.000969s | 0.000958s | byte equality observed |
| mp_third_2.test | 10 | 0.000450s | 0.000440s | 0.000951s | byte equality observed |
| mp_transform.test | 10 | 0.000984s | 0.000950s | 0.000976s | byte equality observed |
| mp_transform_2.test | 10 | 0.000951s | 0.000947s | 0.000975s | byte equality observed |
| mp_transform_front.test | 10 | 0.000964s | 0.000977s | 0.000947s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000451s | 0.000430s | 0.000941s | byte equality observed |
| mp_transform_if.test | 10 | 0.000991s | 0.000976s | 0.000956s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000944s | 0.000980s | 0.000972s | byte equality observed |
| mp_transform_q.test | 10 | 0.000976s | 0.000986s | 0.000954s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000968s | 0.001003s | 0.000966s | byte equality observed |
| mp_transform_second.test | 10 | 0.000972s | 0.001008s | 0.000954s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000449s | 0.000445s | 0.000943s | byte equality observed |
| mp_transform_sf.test | 10 | 0.001000s | 0.000987s | 0.000956s | byte equality observed |
| mp_transform_third.test | 10 | 0.001008s | 0.001022s | 0.000989s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000437s | 0.000433s | 0.000930s | byte equality observed |
| mp_unique.test | 10 | 0.000968s | 0.001019s | 0.000989s | byte equality observed |
| mp_unique_if.test | 10 | 0.000982s | 0.000959s | 0.000959s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000993s | 0.000995s | 0.000998s | byte equality observed |
| mp_valid.test | 10 | 0.000996s | 0.000981s | 0.000953s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000968s | 0.000982s | 0.000971s | byte equality observed |
| mp_value.test | 10 | 0.000437s | 0.000437s | 0.000948s | byte equality observed |
| mp_with_index.test | 10 | 0.001361s | 0.001283s | 0.001215s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000434s | 0.000416s | 0.000956s | byte equality observed |
| mpl.test | 10 | 0.000979s | 0.000965s | 0.000952s | byte equality observed |
| mpl_list.test | 10 | 0.000963s | 0.000995s | 0.000997s | byte equality observed |
| mpl_tuple.test | 10 | 0.000955s | 0.000965s | 0.001012s | byte equality observed |
| mpl_version.test | 10 | 0.000985s | 0.000940s | 0.000959s | byte equality observed |
| set_version.test | 10 | 0.000951s | 0.000996s | 0.000958s | byte equality observed |
| tuple_apply.test | 10 | 0.000953s | 0.000978s | 0.000955s | byte equality observed |
| tuple_for_each.test | 10 | 0.000984s | 0.000993s | 0.000936s | byte equality observed |
| tuple_transform.test | 10 | 0.000963s | 0.001035s | 0.001008s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000966s | 0.000963s | 0.001022s | byte equality observed |
| tuple_version.test | 10 | 0.000944s | 0.000983s | 0.000972s | byte equality observed |
| utility_version.test | 10 | 0.000968s | 0.000981s | 0.000976s | byte equality observed |
| version.test | 10 | 0.000999s | 0.000972s | 0.000996s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
