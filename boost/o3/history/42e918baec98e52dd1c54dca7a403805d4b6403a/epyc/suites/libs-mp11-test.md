# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.037241 | 0.071789 | 0.114125 | — | — | — |
| complex_h.test | COMPILE | 0.149522 | 0.302584 | 0.495792 | — | — | — |
| mp_size.test | RUN | 0.176973 | 0.953342 | 0.618350 | 0.001611 | 0.001593 | 0.001592 |
| mp_size_2.test | RUN | 0.015322 | 0.035051 | 0.052476 | 0.000770 | 0.000787 | 0.001405 |
| mp_empty.test | RUN | 0.160623 | 0.613387 | 0.534571 | 0.001728 | 0.001759 | 0.001220 |
| mp_empty_2.test | RUN | 0.016230 | 0.037618 | 0.058120 | 0.000534 | 0.000752 | 0.001632 |
| mp_assign.test | RUN | 0.194091 | 1.233938 | 0.752970 | 0.001540 | 0.001694 | 0.001437 |
| mp_assign_2.test | RUN | 0.015984 | 0.038155 | 0.056611 | 0.000623 | 0.000792 | 0.001316 |
| mp_clear.test | RUN | 0.165903 | 0.558458 | 0.584603 | 0.001768 | 0.001608 | 0.001483 |
| mp_clear_2.test | RUN | 0.016119 | 0.034875 | 0.049400 | 0.000609 | 0.000725 | 0.001596 |
| mp_front.test | RUN | 0.174573 | 0.855326 | 0.602811 | 0.001594 | 0.001734 | 0.001658 |
| mp_front_2.test | RUN | 0.015370 | 0.036556 | 0.057595 | 0.000620 | 0.000682 | 0.001648 |
| mp_pop_front.test | RUN | 0.179330 | 0.898249 | 0.629331 | 0.001472 | 0.001579 | 0.001653 |
| mp_pop_front_2.test | RUN | 0.016044 | 0.036906 | 0.052029 | 0.000614 | 0.000616 | 0.001658 |
| mp_second.test | RUN | 0.171917 | 0.567185 | 0.561648 | 0.001475 | 0.001587 | 0.001628 |
| mp_second_2.test | RUN | 0.016174 | 0.037855 | 0.057837 | 0.000631 | 0.000753 | 0.001676 |
| mp_third.test | RUN | 0.168694 | 0.530843 | 0.555435 | 0.001660 | 0.001680 | 0.001501 |
| mp_third_2.test | RUN | 0.015611 | 0.037878 | 0.055678 | 0.000622 | 0.000617 | 0.001372 |
| mp_push_front.test | RUN | 0.221930 | 1.877359 | 1.029304 | 0.001494 | 0.001822 | 0.001455 |
| mp_push_front_2.test | RUN | 0.015320 | 0.036703 | 0.058131 | 0.000615 | 0.000678 | 0.001352 |
| mp_push_back.test | RUN | 0.215260 | 1.882886 | 1.023123 | 0.001616 | 0.001581 | 0.001336 |
| mp_push_back_2.test | RUN | 0.016835 | 0.038555 | 0.053104 | 0.000579 | 0.000789 | 0.001591 |
| mp_rename.test | RUN | 0.209966 | 1.734397 | 0.833817 | 0.001501 | 0.001672 | 0.001659 |
| mp_rename_2.test | RUN | 0.016374 | 0.037659 | 0.058860 | 0.000748 | 0.000749 | 0.001594 |
| mp_append.test | RUN | 0.214319 | 1.964462 | 0.922255 | 0.001446 | 0.001722 | 0.001534 |
| mp_append_2.test | RUN | 0.485260 | 4.365062 | 1.257558 | 0.001700 | 0.001598 | 0.001699 |
| mp_append_3.test | RUN | 0.015600 | 0.035697 | 0.055923 | 0.000598 | 0.000721 | 0.001618 |
| mp_append_sf.test | RUN | 0.175235 | 0.489353 | 0.539059 | 0.001648 | 0.001710 | 0.001519 |
| mp_replace_front.test | RUN | 0.199708 | 1.399839 | 0.815595 | 0.001389 | 0.001748 | 0.001449 |
| mp_replace_front_2.test | RUN | 0.016046 | 0.036147 | 0.052822 | 0.000716 | 0.000768 | 0.001584 |
| mp_replace_second.test | RUN | 0.192291 | 0.901087 | 0.682752 | 0.001577 | 0.001426 | 0.001485 |
| mp_replace_second_2.test | RUN | 0.016114 | 0.038019 | 0.057383 | 0.000538 | 0.000744 | 0.001524 |
| mp_replace_third.test | RUN | 0.180294 | 0.758463 | 0.637546 | 0.001722 | 0.001753 | 0.001673 |
| mp_replace_third_2.test | RUN | 0.014975 | 0.036217 | 0.057597 | 0.000617 | 0.000656 | 0.001628 |
| mp_apply_q.test | RUN | 0.209279 | 1.719951 | 0.857212 | 0.001707 | 0.001711 | 0.001400 |
| mp_apply_q_sf.test | RUN | 0.167290 | 0.523687 | 0.524344 | 0.001807 | 0.001750 | 0.001572 |
| mp_is_list.test | RUN | 0.172324 | 0.595861 | 0.584986 | 0.001586 | 0.001736 | 0.001431 |
| mp_list_c.test | RUN | 0.174699 | 0.727435 | 0.619956 | 0.001508 | 0.001709 | 0.001618 |
| mp_transform_front.test | RUN | 0.183105 | 1.374796 | 0.799997 | 0.001477 | 0.001871 | 0.001366 |
| mp_transform_front_2.test | RUN | 0.016552 | 0.036938 | 0.052282 | 0.000614 | 0.000782 | 0.001561 |
| mp_transform_second.test | RUN | 0.184996 | 1.222561 | 0.710397 | 0.001450 | 0.001553 | 0.001609 |
| mp_transform_second_2.test | RUN | 0.015028 | 0.035971 | 0.052393 | 0.000735 | 0.000723 | 0.001471 |
| mp_transform_third.test | RUN | 0.179120 | 0.910637 | 0.596727 | 0.001562 | 0.001330 | 0.001513 |
| mp_transform_third_2.test | RUN | 0.015270 | 0.036033 | 0.057425 | 0.000637 | 0.000636 | 0.001522 |
| mp_list_v.test | RUN | 0.014763 | 0.036281 | 0.052279 | 0.000689 | 0.000755 | 0.001612 |
| mp_rename_v.test | RUN | 0.016080 | 0.036218 | 0.055545 | 0.000586 | 0.000710 | 0.001682 |
| mp_is_value_list.test | RUN | 0.164449 | 0.381643 | 0.517952 | 0.001768 | 0.001308 | 0.001676 |
| mp_transform.test | RUN | 0.405259 | 2.933168 | 1.551109 | 0.001437 | 0.001613 | 0.001443 |
| mp_transform_2.test | RUN | 0.161402 | 0.336393 | 0.490008 | 0.001682 | 0.001779 | 0.001602 |
| mp_transform_q.test | RUN | 0.381838 | 2.775447 | 1.577507 | 0.001622 | 0.001766 | 0.001662 |
| mp_transform_q_2.test | RUN | 0.401790 | 0.899566 | 2.009204 | 0.001815 | 0.001678 | 0.001574 |
| mp_transform_sf.test | RUN | 0.171733 | 0.523830 | 0.588115 | 0.001638 | 0.001720 | 0.001384 |
| mp_transform_if.test | RUN | 0.209382 | 1.392923 | 0.840601 | 0.001529 | 0.001515 | 0.001611 |
| mp_transform_if_q.test | RUN | 0.218233 | 1.406470 | 0.868059 | 0.001574 | 0.001680 | 0.001439 |
| mp_filter.test | RUN | 0.190615 | 0.832799 | 0.669149 | 0.001604 | 0.001644 | 0.001398 |
| mp_fill.test | RUN | 0.184491 | 0.631515 | 0.646343 | 0.001573 | 0.001628 | 0.001715 |
| mp_fill_2.test | RUN | 0.028356 | 0.058537 | 0.087652 | 0.000654 | 0.000739 | 0.001583 |
| mp_count.test | RUN | 0.351463 | 1.520114 | 0.985976 | 0.001570 | 0.001733 | 0.001545 |
| mp_count_if.test | RUN | 0.357961 | 1.542983 | 1.089568 | 0.001643 | 0.001721 | 0.001630 |
| mp_count_if_q.test | RUN | 0.188230 | 0.994711 | 0.654081 | 0.001161 | 0.001652 | 0.001586 |
| mp_contains.test | RUN | 0.179259 | 0.622906 | 0.578800 | 0.001455 | 0.001653 | 0.001645 |
| mp_starts_with.test | RUN | 0.182777 | 0.621984 | 0.576751 | 0.001519 | 0.001876 | 0.001644 |
| mp_starts_with_sf.test | RUN | 0.175698 | 0.534520 | 0.563789 | 0.001506 | 0.001700 | 0.001718 |
| mp_repeat.test | RUN | 0.237284 | 2.484012 | 1.087044 | 0.001590 | 0.001880 | 0.001522 |
| mp_repeat_2.test | RUN | 0.028782 | 0.058493 | 0.097200 | 0.000688 | 0.000779 | 0.001638 |
| mp_repeat_3.test | RUN | 0.220858 | 0.342825 | 0.571976 | 0.001634 | 0.001855 | 0.001538 |
| mp_product.test | RUN | 0.202412 | 1.519967 | 0.791610 | 0.001570 | 0.001760 | 0.001279 |
| mp_drop.test | RUN | 0.212739 | 1.882366 | 0.901914 | 0.001579 | 0.001615 | 0.001636 |
| mp_drop_2.test | RUN | 0.028156 | 0.059310 | 0.089621 | 0.000623 | 0.000789 | 0.001556 |
| mp_iota.test | RUN | 0.210044 | 1.601221 | 0.838409 | 0.001632 | 0.001538 | 0.001672 |
| mp_iota_2.test | RUN | 0.222808 | 1.894436 | 0.923377 | 0.001586 | 0.001802 | 0.001565 |
| mp_at.test | RUN | 0.188164 | 0.839319 | 0.616819 | 0.001529 | 0.001549 | 0.001558 |
| mp_at_2.test | RUN | 0.028294 | 0.054138 | 0.094870 | 0.000790 | 0.000634 | 0.001674 |
| mp_at_sf.test | RUN | 0.179040 | 0.525770 | 0.549911 | 0.001543 | 0.001320 | 0.001632 |
| mp_take.test | RUN | 0.278911 | 2.475890 | 1.091716 | 0.001710 | 0.001346 | 0.001615 |
| mp_take_2.test | RUN | 0.027798 | 0.057047 | 0.097002 | 0.000632 | 0.000785 | 0.001186 |
| mp_slice.test | RUN | 0.354520 | 2.526554 | 1.389872 | 0.001717 | 0.001761 | 0.001648 |
| mp_slice_2.test | RUN | 0.029352 | 0.057368 | 0.085245 | 0.000602 | 0.000623 | 0.001615 |
| mp_replace.test | RUN | 0.213761 | 1.287304 | 0.884171 | 0.001595 | 0.001482 | 0.001528 |
| mp_replace_if.test | RUN | 0.211375 | 1.124629 | 0.830478 | 0.001703 | 0.001493 | 0.001646 |
| mp_replace_if_q.test | RUN | 0.203060 | 1.128270 | 0.809516 | 0.001495 | 0.001732 | 0.001657 |
| mp_copy_if.test | RUN | 0.209198 | 1.583083 | 0.794649 | 0.001733 | 0.001622 | 0.001494 |
| mp_copy_if_q.test | RUN | 0.211905 | 1.566074 | 0.800034 | 0.001700 | 0.001881 | 0.001682 |
| mp_remove.test | RUN | 0.203677 | 1.065713 | 0.791877 | 0.001532 | 0.001812 | 0.001608 |
| mp_remove_if.test | RUN | 0.213234 | 1.677100 | 0.832285 | 0.001476 | 0.001789 | 0.001694 |
| mp_remove_if_q.test | RUN | 0.220485 | 1.649819 | 0.846646 | 0.001520 | 0.001704 | 0.001592 |
| mp_partition.test | RUN | 0.215611 | 1.560854 | 0.895976 | 0.001581 | 0.001811 | 0.001639 |
| mp_partition_q.test | RUN | 0.220753 | 1.565393 | 0.888799 | 0.001700 | 0.001837 | 0.001630 |
| mp_sort.test | RUN | 0.208413 | 1.129721 | 0.780198 | 0.001411 | 0.001728 | 0.001639 |
| mp_sort_q.test | RUN | 0.200228 | 1.126565 | 0.787893 | 0.001631 | 0.001824 | 0.001256 |
| mp_find.test | RUN | 0.199555 | 1.210538 | 0.709213 | 0.001549 | 0.001441 | 0.001661 |
| mp_find_if.test | RUN | 0.188006 | 1.113782 | 0.623327 | 0.001766 | 0.001794 | 0.001529 |
| mp_find_if_q.test | RUN | 0.215944 | 1.249166 | 0.804252 | 0.001552 | 0.001760 | 0.001501 |
| mp_reverse.test | RUN | 0.404765 | 3.295526 | 1.487950 | 0.001725 | 0.001688 | 0.001672 |
| mp_fold.test | RUN | 0.700447 | 2.567035 | 3.762265 | 0.001776 | 0.001781 | 0.001635 |
| mp_fold_q.test | RUN | 0.200292 | 1.128734 | 0.767968 | 0.001314 | 0.001816 | 0.001551 |
| mp_fold_q_sf.test | RUN | 0.181290 | 0.555013 | 0.601793 | 0.001493 | 0.001860 | 0.001497 |
| mp_reverse_fold.test | RUN | 0.354909 | 2.474728 | 1.065964 | 0.001716 | 0.001833 | 0.001510 |
| mp_reverse_fold_q.test | RUN | 0.206034 | 1.338131 | 0.810317 | 0.001520 | 0.001652 | 0.001448 |
| mp_unique.test | RUN | 0.201073 | 1.232755 | 0.788795 | 0.001541 | 0.001764 | 0.001416 |
| mp_unique_if.test | RUN | 0.380710 | 2.555216 | 1.215178 | 0.001477 | 0.001686 | 0.001710 |
| mp_unique_if_q.test | RUN | 0.333258 | 2.508681 | 0.982347 | 0.001572 | 0.001700 | 0.001612 |
| mp_all_of.test | RUN | 0.493461 | 1.396675 | 1.324339 | 0.001733 | 0.001812 | 0.001651 |
| mp_all_of_q.test | RUN | 0.171710 | 0.615213 | 0.592960 | 0.001623 | 0.001770 | 0.001714 |
| mp_any_of.test | RUN | 0.492482 | 1.455801 | 1.274904 | 0.001570 | 0.001674 | 0.001568 |
| mp_any_of_q.test | RUN | 0.179907 | 0.623043 | 0.598878 | 0.001662 | 0.001768 | 0.001544 |
| mp_none_of.test | RUN | 0.507319 | 1.448123 | 1.262572 | 0.001643 | 0.001778 | 0.001674 |
| mp_none_of_q.test | RUN | 0.173118 | 0.623413 | 0.598005 | 0.001569 | 0.001879 | 0.001727 |
| mp_replace_at.test | RUN | 0.205507 | 1.240655 | 0.890364 | 0.001780 | 0.001903 | 0.001726 |
| mp_replace_at_c.test | RUN | 0.209205 | 1.202876 | 0.858788 | 0.001564 | 0.001868 | 0.001343 |
| mp_for_each.test | RUN | 0.215646 | 0.919135 | 0.966675 | 0.001614 | 0.001660 | 0.001652 |
| mp_insert.test | RUN | 0.345455 | 2.493705 | 1.257203 | 0.001774 | 0.001734 | 0.001686 |
| mp_insert_2.test | RUN | 0.027499 | 0.057509 | 0.095021 | 0.000583 | 0.000660 | 0.001719 |
| mp_erase.test | RUN | 0.364819 | 2.639623 | 1.456358 | 0.001810 | 0.001766 | 0.001670 |
| mp_erase_2.test | RUN | 0.027497 | 0.058265 | 0.084764 | 0.000735 | 0.000830 | 0.001678 |
| mp_with_index.test | RUN | 0.509508 | 5.460227 | 3.155346 | 0.002122 | 0.002220 | 0.001993 |
| mp_with_index_cx.test | RUN | 0.003054 | 0.017848 | 0.026570 | 0.000656 | 0.000769 | 0.001525 |
| mp_from_sequence.test | RUN | 0.213526 | 1.420673 | 0.886890 | 0.001566 | 0.001797 | 0.001586 |
| mp_from_sequence_2.test | RUN | 0.217257 | 1.678982 | 0.897210 | 0.001524 | 0.001760 | 0.001628 |
| mp_from_sequence_3.test | RUN | 0.188128 | 0.733076 | 0.661399 | 0.001628 | 0.001858 | 0.001621 |
| mp_min_element.test | RUN | 0.178643 | 0.660973 | 0.621979 | 0.001532 | 0.001844 | 0.001408 |
| mp_min_element_2.test | RUN | 0.028756 | 0.057542 | 0.093493 | 0.000695 | 0.000790 | 0.001606 |
| mp_min_element_q.test | RUN | 0.188869 | 0.660720 | 0.609919 | 0.001637 | 0.001573 | 0.001692 |
| mp_min_element_q_2.test | RUN | 0.029684 | 0.058624 | 0.081421 | 0.000719 | 0.000716 | 0.001696 |
| mp_max_element.test | RUN | 0.181051 | 0.665047 | 0.590707 | 0.001672 | 0.001828 | 0.001362 |
| mp_max_element_2.test | RUN | 0.028122 | 0.057609 | 0.096616 | 0.000606 | 0.000768 | 0.001411 |
| mp_max_element_q.test | RUN | 0.183078 | 0.678524 | 0.605356 | 0.001728 | 0.001765 | 0.001710 |
| mp_max_element_q_2.test | RUN | 0.028408 | 0.057431 | 0.095667 | 0.000566 | 0.000762 | 0.001508 |
| mp_nth_element.test | RUN | 0.201689 | 0.931751 | 0.760899 | 0.001623 | 0.001833 | 0.001345 |
| mp_nth_element_q.test | RUN | 0.203239 | 0.937503 | 0.718434 | 0.001466 | 0.001678 | 0.001603 |
| mp_back.test | RUN | 0.193931 | 0.779842 | 0.718739 | 0.001569 | 0.001795 | 0.001752 |
| mp_back_2.test | RUN | 0.029145 | 0.057560 | 0.093622 | 0.000663 | 0.000756 | 0.001616 |
| mp_pop_back.test | RUN | 0.531982 | 5.075911 | 1.430874 | 0.001621 | 0.001761 | 0.001710 |
| mp_pop_back_2.test | RUN | 0.027766 | 0.058888 | 0.087875 | 0.000758 | 0.000650 | 0.001682 |
| mp_flatten.test | RUN | 0.236132 | 1.803668 | 1.015773 | 0.001638 | 0.001751 | 0.001693 |
| mp_rotate_left.test | RUN | 0.224653 | 1.944100 | 0.974176 | 0.001259 | 0.001412 | 0.001249 |
| mp_rotate_right.test | RUN | 0.227101 | 1.950241 | 0.987286 | 0.001603 | 0.001796 | 0.001667 |
| mp_power_set.test | RUN | 0.220874 | 1.857116 | 0.964661 | 0.001691 | 0.001804 | 0.001513 |
| mp_partial_sum.test | RUN | 0.306484 | 2.464621 | 1.104316 | 0.001756 | 0.001647 | 0.001565 |
| mp_iterate.test | RUN | 0.196574 | 0.756980 | 0.782582 | 0.001692 | 0.001750 | 0.001395 |
| mp_pairwise_fold.test | RUN | 0.229112 | 1.711557 | 0.995095 | 0.001591 | 0.001806 | 0.001481 |
| mp_pairwise_fold_q.test | RUN | 0.176554 | 0.511816 | 0.609903 | 0.001675 | 0.001717 | 0.001780 |
| mp_sliding_fold.test | RUN | 0.458294 | 3.273100 | 1.838090 | 0.001596 | 0.001724 | 0.001542 |
| mp_sliding_fold_q.test | RUN | 0.451724 | 3.258368 | 1.852490 | 0.001506 | 0.001778 | 0.001642 |
| mp_intersperse.test | RUN | 0.215178 | 1.241036 | 0.900887 | 0.001736 | 0.001823 | 0.001704 |
| mp_split.test | RUN | 0.328551 | 2.355179 | 1.181504 | 0.001600 | 0.001794 | 0.001647 |
| mp_join.test | RUN | 0.236761 | 1.972019 | 1.068584 | 0.001589 | 0.001854 | 0.001661 |
| integral.test | RUN | 0.183962 | 0.882635 | 0.640831 | 0.001678 | 0.001815 | 0.001580 |
| mp_value.test | RUN | 0.012195 | 0.031247 | 0.046998 | 0.000729 | 0.000622 | 0.001728 |
| mp_identity.test | RUN | 0.175960 | 0.801343 | 0.611388 | 0.001644 | 0.001568 | 0.001657 |
| mp_inherit.test | RUN | 0.173507 | 0.579737 | 0.584909 | 0.001713 | 0.001770 | 0.001660 |
| mp_if.test | RUN | 0.175365 | 0.671639 | 0.583326 | 0.001474 | 0.001654 | 0.001628 |
| mp_if_sf.test | RUN | 0.165311 | 0.496773 | 0.537085 | 0.001633 | 0.001525 | 0.001730 |
| mp_eval_if.test | RUN | 0.176317 | 0.716756 | 0.601269 | 0.001619 | 0.001722 | 0.001664 |
| mp_eval_if_sf.test | RUN | 0.167994 | 0.508747 | 0.535077 | 0.001712 | 0.001502 | 0.001697 |
| mp_valid.test | RUN | 0.174549 | 0.512690 | 0.552880 | 0.001515 | 0.001689 | 0.001671 |
| mp_defer.test | RUN | 0.181549 | 0.854397 | 0.656966 | 0.001672 | 0.001860 | 0.001710 |
| mp_quote.test | RUN | 0.183304 | 0.860612 | 0.675927 | 0.001558 | 0.001424 | 0.001742 |
| mp_invoke_q.test | RUN | 0.196678 | 1.123754 | 0.740481 | 0.001646 | 0.001736 | 0.001597 |
| mp_invoke_q_sf.test | RUN | 0.163022 | 0.515235 | 0.560747 | 0.001498 | 0.001809 | 0.001680 |
| mp_quote_trait.test | RUN | 0.179793 | 0.937899 | 0.631286 | 0.001794 | 0.001453 | 0.001693 |
| mp_cond.test | RUN | 0.171697 | 0.580096 | 0.559759 | 0.001664 | 0.001742 | 0.001682 |
| mp_cond_sf.test | RUN | 0.162863 | 0.525716 | 0.543216 | 0.001645 | 0.001750 | 0.001698 |
| mp_not_fn.test | RUN | 0.167387 | 0.506293 | 0.554487 | 0.001478 | 0.001845 | 0.001646 |
| mp_eval_if_not.test | RUN | 0.178182 | 0.709904 | 0.636836 | 0.001736 | 0.001869 | 0.001441 |
| mp_eval_or.test | RUN | 0.166564 | 0.393538 | 0.566889 | 0.001487 | 0.001784 | 0.001742 |
| mp_compose.test | RUN | 0.186795 | 1.147679 | 0.737683 | 0.001564 | 0.001613 | 0.001680 |
| mp_valid_and_true.test | RUN | 0.173468 | 0.602455 | 0.602840 | 0.001562 | 0.001732 | 0.001594 |
| mp_compose_sf.test | COMPILE | 0.039580 | 0.074153 | 0.126735 | — | — | — |
| integer_sequence.test | RUN | 0.204155 | 1.149573 | 0.818751 | 0.001300 | 0.001613 | 0.001543 |
| tuple_for_each.test | RUN | 0.177960 | 0.445431 | 0.632023 | 0.001474 | 0.001614 | 0.001560 |
| tuple_for_each_cx.test | COMPILE | 0.032869 | 0.064826 | 0.095679 | — | — | — |
| tuple_apply.test | RUN | 0.176630 | 0.433295 | 0.610729 | 0.001716 | 0.001589 | 0.001589 |
| tuple_apply_cx.test | COMPILE | 0.046504 | 0.091816 | 0.151804 | — | — | — |
| construct_from_tuple.test | RUN | 0.174043 | 0.471219 | 0.592844 | 0.001774 | 0.001802 | 0.001526 |
| construct_from_tuple_cx.test | COMPILE | 0.046837 | 0.086732 | 0.129281 | — | — | — |
| tuple_transform.test | RUN | 0.271667 | 0.936798 | 1.163433 | 0.001579 | 0.001820 | 0.001471 |
| tuple_transform_2.test | RUN | 0.237476 | 0.716717 | 1.072942 | 0.001655 | 0.001648 | 0.001578 |
| tuple_transform_cx.test | COMPILE | 0.041167 | 0.084069 | 0.130513 | — | — | — |
| mp_set_contains.test | RUN | 0.172053 | 0.609490 | 0.586141 | 0.001579 | 0.001743 | 0.001685 |
| mp_set_push_back.test | RUN | 0.226244 | 1.857268 | 0.947872 | 0.001719 | 0.001807 | 0.001635 |
| mp_set_push_front.test | RUN | 0.303864 | 2.213519 | 1.103432 | 0.001671 | 0.001549 | 0.001586 |
| mp_is_set.test | RUN | 0.175529 | 0.619667 | 0.614646 | 0.001650 | 0.001762 | 0.001611 |
| mp_set_union.test | RUN | 0.224678 | 1.567166 | 0.924246 | 0.001498 | 0.001868 | 0.001590 |
| mp_set_union_sf.test | RUN | 0.168077 | 0.507485 | 0.565954 | 0.001736 | 0.001745 | 0.001472 |
| mp_set_difference.test | RUN | 0.202070 | 1.239743 | 0.788399 | 0.001526 | 0.001809 | 0.001429 |
| mp_set_difference_sf.test | RUN | 0.173878 | 0.496756 | 0.554658 | 0.001530 | 0.001778 | 0.001490 |
| mp_set_intersection.test | RUN | 0.197873 | 1.223964 | 0.775735 | 0.001569 | 0.001715 | 0.001616 |
| mp_set_intersection_sf.test | RUN | 0.173161 | 0.499348 | 0.555776 | 0.001527 | 0.001553 | 0.001353 |
| mp_all.test | RUN | 0.174224 | 0.609836 | 0.572899 | 0.001545 | 0.001727 | 0.001577 |
| mp_all_2.test | RUN | 0.500389 | 1.318087 | 1.318194 | 0.001748 | 0.001758 | 0.001552 |
| mp_and.test | RUN | 0.170558 | 0.570601 | 0.583544 | 0.001648 | 0.001706 | 0.001587 |
| mp_any.test | RUN | 0.176269 | 0.610650 | 0.594402 | 0.001523 | 0.001706 | 0.001690 |
| mp_any_2.test | RUN | 0.498567 | 1.316572 | 1.261066 | 0.001510 | 0.001856 | 0.001546 |
| mp_or.test | RUN | 0.172376 | 0.615396 | 0.603409 | 0.001701 | 0.001722 | 0.001595 |
| mp_same.test | RUN | 0.333230 | 1.021758 | 0.949428 | 0.001604 | 0.001399 | 0.001437 |
| mp_plus.test | RUN | 0.183366 | 0.720986 | 0.607873 | 0.001502 | 0.001802 | 0.001566 |
| mp_less.test | RUN | 0.173840 | 0.605800 | 0.535451 | 0.001600 | 0.001813 | 0.001540 |
| mp_min.test | RUN | 0.173360 | 0.549005 | 0.565871 | 0.001514 | 0.001794 | 0.001552 |
| mp_max.test | RUN | 0.176080 | 0.601930 | 0.571796 | 0.001483 | 0.001431 | 0.001387 |
| mp_similar.test | RUN | 0.175277 | 0.600459 | 0.577965 | 0.001570 | 0.001730 | 0.001603 |
| mp_map_find.test | RUN | 0.199226 | 1.109561 | 0.736469 | 0.001710 | 0.001693 | 0.001633 |
| mp_map_find_2.test | RUN | 0.187673 | 0.435704 | 0.674838 | 0.001718 | 0.001790 | 0.001232 |
| mp_map_find_3.test | RUN | 0.189710 | 0.437441 | 0.673584 | 0.001498 | 0.001382 | 0.001361 |
| mp_map_find_4.test | RUN | 0.178257 | 0.403708 | 0.586835 | 0.001527 | 0.001532 | 0.001617 |
| mp_map_contains.test | RUN | 0.184393 | 0.621402 | 0.602033 | 0.001752 | 0.001852 | 0.001623 |
| mp_map_insert.test | RUN | 0.235863 | 2.088463 | 1.069550 | 0.001570 | 0.001808 | 0.001508 |
| mp_map_replace.test | RUN | 0.321774 | 2.331889 | 1.229831 | 0.001640 | 0.001875 | 0.001305 |
| mp_map_erase.test | RUN | 0.230286 | 1.784553 | 1.006838 | 0.001620 | 0.001632 | 0.001423 |
| mp_map_update.test | RUN | 0.207215 | 1.163937 | 0.804593 | 0.001508 | 0.001774 | 0.001361 |
| mp_map_update_q.test | RUN | 0.204073 | 1.152633 | 0.791004 | 0.001615 | 0.001600 | 0.001517 |
| mp_map_keys.test | RUN | 0.198996 | 1.000443 | 0.775311 | 0.001546 | 0.001700 | 0.001480 |
| mp_is_map.test | RUN | 0.188503 | 0.622091 | 0.644038 | 0.001704 | 0.001678 | 0.001523 |
| mp_bind.test | RUN | 0.218633 | 1.832792 | 0.919923 | 0.001606 | 0.001797 | 0.001702 |
| mp_bind_q.test | RUN | 0.201777 | 1.147588 | 0.769907 | 0.001599 | 0.001537 | 0.001426 |
| mp_bind_front.test | RUN | 0.197013 | 1.249286 | 0.720318 | 0.001568 | 0.001753 | 0.001350 |
| mp_bind_back.test | RUN | 0.197012 | 1.259595 | 0.752288 | 0.001601 | 0.001879 | 0.001552 |
| mp_lambda.test | RUN | 0.464113 | 3.732270 | 1.898744 | 0.001670 | 0.001301 | 0.001587 |
| mpl.test | RUN | 0.402566 | 0.981851 | 1.529228 | 0.001705 | 0.001316 | 0.001344 |
| mpl_list.test | RUN | 0.223398 | 0.753138 | 0.732788 | 0.001463 | 0.001507 | 0.001573 |
| mpl_tuple.test | RUN | 0.232467 | 0.762621 | 0.731385 | 0.001696 | 0.001820 | 0.001642 |
| version.test | RUN | 0.115183 | 0.275184 | 0.377603 | 0.001548 | 0.001835 | 0.001385 |
| mp11_version.test | RUN | 0.137333 | 0.316209 | 0.442719 | 0.001456 | 0.001485 | 0.001507 |
| list_version.test | RUN | 0.116000 | 0.288192 | 0.391666 | 0.001714 | 0.001565 | 0.001398 |
| algorithm_version.test | RUN | 0.126578 | 0.310257 | 0.416966 | 0.001746 | 0.001717 | 0.001611 |
| integral_version.test | RUN | 0.112355 | 0.275983 | 0.384711 | 0.001667 | 0.001696 | 0.001415 |
| utility_version.test | RUN | 0.114967 | 0.280892 | 0.390342 | 0.001489 | 0.001530 | 0.001405 |
| function_version.test | RUN | 0.115175 | 0.286636 | 0.387781 | 0.001592 | 0.001714 | 0.001458 |
| map_version.test | RUN | 0.128061 | 0.300756 | 0.405199 | 0.001631 | 0.001717 | 0.001500 |
| set_version.test | RUN | 0.120566 | 0.288808 | 0.399617 | 0.001496 | 0.001644 | 0.001554 |
| bind_version.test | RUN | 0.132234 | 0.295221 | 0.423260 | 0.001535 | 0.001780 | 0.001511 |
| integer_sequence_version.test | RUN | 0.114813 | 0.277113 | 0.311115 | 0.001256 | 0.001633 | 0.001321 |
| tuple_version.test | RUN | 0.129240 | 0.300064 | 0.348979 | 0.001330 | 0.001395 | 0.001212 |
| mpl_version.test | RUN | 0.100551 | 0.228331 | 0.351321 | 0.001258 | 0.001378 | 0.001222 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.001×, 1.011× | 0.985× |
| clang | 1.086× | 1.091×, 1.082× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000935s | 0.000939s | 0.000932s | byte equality observed |
| bind_version.test | 10 | 0.000928s | 0.000944s | 0.000934s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000941s | 0.000942s | 0.000954s | byte equality observed |
| function_version.test | 10 | 0.000934s | 0.000952s | 0.000943s | byte equality observed |
| integer_sequence.test | 10 | 0.000946s | 0.000987s | 0.000946s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000935s | 0.000952s | 0.000974s | byte equality observed |
| integral.test | 10 | 0.000933s | 0.000960s | 0.000965s | byte equality observed |
| integral_version.test | 10 | 0.000934s | 0.000947s | 0.000970s | byte equality observed |
| list_version.test | 10 | 0.000933s | 0.000969s | 0.000974s | byte equality observed |
| map_version.test | 10 | 0.000942s | 0.000948s | 0.000969s | byte equality observed |
| mp11_version.test | 10 | 0.000973s | 0.000945s | 0.000973s | byte equality observed |
| mp_all.test | 10 | 0.000956s | 0.000972s | 0.001007s | byte equality observed |
| mp_all_2.test | 10 | 0.000958s | 0.000971s | 0.000995s | byte equality observed |
| mp_all_of.test | 10 | 0.000969s | 0.001013s | 0.000991s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000960s | 0.000977s | 0.000996s | byte equality observed |
| mp_and.test | 10 | 0.000994s | 0.000987s | 0.000989s | byte equality observed |
| mp_any.test | 10 | 0.000974s | 0.000982s | 0.001005s | byte equality observed |
| mp_any_2.test | 10 | 0.000995s | 0.000958s | 0.000981s | byte equality observed |
| mp_any_of.test | 10 | 0.000981s | 0.001008s | 0.000988s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000993s | 0.000986s | 0.000986s | byte equality observed |
| mp_append.test | 10 | 0.000967s | 0.000999s | 0.001007s | byte equality observed |
| mp_append_2.test | 10 | 0.000995s | 0.001036s | 0.000977s | byte equality observed |
| mp_append_3.test | 10 | 0.000460s | 0.000469s | 0.000955s | byte equality observed |
| mp_append_sf.test | 10 | 0.000979s | 0.000980s | 0.000984s | byte equality observed |
| mp_apply_q.test | 10 | 0.001013s | 0.001005s | 0.001014s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000986s | 0.001012s | 0.001019s | byte equality observed |
| mp_assign.test | 10 | 0.000982s | 0.000989s | 0.001001s | byte equality observed |
| mp_assign_2.test | 10 | 0.000469s | 0.000466s | 0.000970s | byte equality observed |
| mp_at.test | 10 | 0.000993s | 0.001003s | 0.000985s | byte equality observed |
| mp_at_2.test | 10 | 0.000468s | 0.000481s | 0.000958s | byte equality observed |
| mp_at_sf.test | 10 | 0.000974s | 0.000977s | 0.000978s | byte equality observed |
| mp_back.test | 10 | 0.000985s | 0.000985s | 0.000977s | byte equality observed |
| mp_back_2.test | 10 | 0.000468s | 0.000463s | 0.000939s | byte equality observed |
| mp_bind.test | 10 | 0.000991s | 0.000985s | 0.000975s | byte equality observed |
| mp_bind_back.test | 10 | 0.000961s | 0.001031s | 0.000978s | byte equality observed |
| mp_bind_front.test | 10 | 0.000965s | 0.000971s | 0.000978s | byte equality observed |
| mp_bind_q.test | 10 | 0.000979s | 0.001000s | 0.000964s | byte equality observed |
| mp_clear.test | 10 | 0.001002s | 0.000996s | 0.000985s | byte equality observed |
| mp_clear_2.test | 10 | 0.000462s | 0.000465s | 0.000965s | byte equality observed |
| mp_compose.test | 10 | 0.000977s | 0.000971s | 0.000988s | byte equality observed |
| mp_cond.test | 10 | 0.000980s | 0.000982s | 0.000986s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000965s | 0.001004s | 0.000997s | byte equality observed |
| mp_contains.test | 10 | 0.000972s | 0.000990s | 0.000993s | byte equality observed |
| mp_copy_if.test | 10 | 0.000965s | 0.000985s | 0.000974s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000955s | 0.000982s | 0.001013s | byte equality observed |
| mp_count.test | 10 | 0.000966s | 0.000984s | 0.000990s | byte equality observed |
| mp_count_if.test | 10 | 0.000961s | 0.001033s | 0.000972s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000997s | 0.001018s | 0.000990s | byte equality observed |
| mp_defer.test | 10 | 0.000990s | 0.001008s | 0.001008s | byte equality observed |
| mp_drop.test | 10 | 0.000998s | 0.000995s | 0.000970s | byte equality observed |
| mp_drop_2.test | 10 | 0.000466s | 0.000465s | 0.000970s | byte equality observed |
| mp_empty.test | 10 | 0.001000s | 0.000999s | 0.000969s | byte equality observed |
| mp_empty_2.test | 10 | 0.000470s | 0.000468s | 0.000946s | byte equality observed |
| mp_erase.test | 10 | 0.001003s | 0.001016s | 0.000991s | byte equality observed |
| mp_erase_2.test | 10 | 0.000466s | 0.000470s | 0.000943s | byte equality observed |
| mp_eval_if.test | 10 | 0.000972s | 0.001007s | 0.000971s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000948s | 0.000996s | 0.000980s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000975s | 0.000973s | 0.000977s | byte equality observed |
| mp_eval_or.test | 10 | 0.000982s | 0.000974s | 0.000974s | byte equality observed |
| mp_fill.test | 10 | 0.001005s | 0.001013s | 0.000980s | byte equality observed |
| mp_fill_2.test | 10 | 0.000466s | 0.000468s | 0.000977s | byte equality observed |
| mp_filter.test | 10 | 0.000990s | 0.001033s | 0.001010s | byte equality observed |
| mp_find.test | 10 | 0.000991s | 0.001009s | 0.000983s | byte equality observed |
| mp_find_if.test | 10 | 0.000984s | 0.001031s | 0.000987s | byte equality observed |
| mp_find_if_q.test | 10 | 0.001008s | 0.000979s | 0.000973s | byte equality observed |
| mp_flatten.test | 10 | 0.000984s | 0.001013s | 0.000997s | byte equality observed |
| mp_fold.test | 10 | 0.001002s | 0.000992s | 0.000978s | byte equality observed |
| mp_fold_q.test | 10 | 0.000971s | 0.000983s | 0.000946s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000990s | 0.000989s | 0.000985s | byte equality observed |
| mp_for_each.test | 10 | 0.000983s | 0.000967s | 0.001002s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000981s | 0.001018s | 0.000967s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000992s | 0.001010s | 0.000970s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000967s | 0.000981s | 0.000982s | byte equality observed |
| mp_front.test | 10 | 0.000981s | 0.000991s | 0.000974s | byte equality observed |
| mp_front_2.test | 10 | 0.000471s | 0.000473s | 0.000984s | byte equality observed |
| mp_identity.test | 10 | 0.000966s | 0.000977s | 0.000977s | byte equality observed |
| mp_if.test | 10 | 0.000991s | 0.001001s | 0.000970s | byte equality observed |
| mp_if_sf.test | 10 | 0.000992s | 0.000974s | 0.000988s | byte equality observed |
| mp_inherit.test | 10 | 0.000979s | 0.000999s | 0.000987s | byte equality observed |
| mp_insert.test | 10 | 0.001031s | 0.001018s | 0.000982s | byte equality observed |
| mp_insert_2.test | 10 | 0.000464s | 0.000473s | 0.000945s | byte equality observed |
| mp_intersperse.test | 10 | 0.000989s | 0.001013s | 0.000980s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000985s | 0.000980s | 0.001023s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000987s | 0.000974s | 0.000976s | byte equality observed |
| mp_iota.test | 10 | 0.000955s | 0.000991s | 0.000975s | byte equality observed |
| mp_iota_2.test | 10 | 0.000976s | 0.000989s | 0.000993s | byte equality observed |
| mp_is_list.test | 10 | 0.000985s | 0.000962s | 0.000994s | byte equality observed |
| mp_is_map.test | 10 | 0.000975s | 0.000969s | 0.000999s | byte equality observed |
| mp_is_set.test | 10 | 0.000959s | 0.000977s | 0.001019s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000985s | 0.000958s | 0.001005s | byte equality observed |
| mp_iterate.test | 10 | 0.000971s | 0.000977s | 0.001001s | byte equality observed |
| mp_join.test | 10 | 0.000972s | 0.001002s | 0.000994s | byte equality observed |
| mp_lambda.test | 10 | 0.001010s | 0.001027s | 0.000971s | byte equality observed |
| mp_less.test | 10 | 0.000990s | 0.000978s | 0.001010s | byte equality observed |
| mp_list_c.test | 10 | 0.000990s | 0.001019s | 0.000982s | byte equality observed |
| mp_list_v.test | 10 | 0.000461s | 0.000461s | 0.000960s | byte equality observed |
| mp_map_contains.test | 10 | 0.000999s | 0.001028s | 0.000974s | byte equality observed |
| mp_map_erase.test | 10 | 0.000996s | 0.001007s | 0.000990s | byte equality observed |
| mp_map_find.test | 10 | 0.001007s | 0.001002s | 0.000993s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000976s | 0.001004s | 0.001009s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000972s | 0.000978s | 0.000975s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000960s | 0.000988s | 0.000981s | byte equality observed |
| mp_map_insert.test | 10 | 0.000977s | 0.001009s | 0.001003s | byte equality observed |
| mp_map_keys.test | 10 | 0.000996s | 0.000989s | 0.000989s | byte equality observed |
| mp_map_replace.test | 10 | 0.000992s | 0.000982s | 0.000984s | byte equality observed |
| mp_map_update.test | 10 | 0.000978s | 0.001022s | 0.000984s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000992s | 0.001011s | 0.000980s | byte equality observed |
| mp_max.test | 10 | 0.000973s | 0.001007s | 0.000995s | byte equality observed |
| mp_max_element.test | 10 | 0.000978s | 0.001002s | 0.000984s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000470s | 0.000460s | 0.000967s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000995s | 0.001006s | 0.000972s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000467s | 0.000465s | 0.000961s | byte equality observed |
| mp_min.test | 10 | 0.000984s | 0.000985s | 0.000969s | byte equality observed |
| mp_min_element.test | 10 | 0.000994s | 0.000990s | 0.000954s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000468s | 0.000473s | 0.000943s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000995s | 0.001001s | 0.000972s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000464s | 0.000458s | 0.000965s | byte equality observed |
| mp_none_of.test | 10 | 0.000971s | 0.000970s | 0.000970s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000982s | 0.000967s | 0.000978s | byte equality observed |
| mp_not_fn.test | 10 | 0.000968s | 0.000972s | 0.000993s | byte equality observed |
| mp_nth_element.test | 10 | 0.000984s | 0.000973s | 0.000972s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000955s | 0.000978s | 0.000945s | byte equality observed |
| mp_or.test | 10 | 0.000973s | 0.000988s | 0.000954s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000967s | 0.000974s | 0.000994s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000968s | 0.000977s | 0.000958s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000989s | 0.000990s | 0.000982s | byte equality observed |
| mp_partition.test | 10 | 0.000962s | 0.001003s | 0.001033s | byte equality observed |
| mp_partition_q.test | 10 | 0.000974s | 0.001000s | 0.001014s | byte equality observed |
| mp_plus.test | 10 | 0.000975s | 0.000999s | 0.000988s | byte equality observed |
| mp_pop_back.test | 10 | 0.001007s | 0.001001s | 0.000950s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000462s | 0.000462s | 0.000959s | byte equality observed |
| mp_pop_front.test | 10 | 0.000981s | 0.000997s | 0.000969s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000460s | 0.000472s | 0.000944s | byte equality observed |
| mp_power_set.test | 10 | 0.000981s | 0.001006s | 0.000962s | byte equality observed |
| mp_product.test | 10 | 0.000987s | 0.000980s | 0.000965s | byte equality observed |
| mp_push_back.test | 10 | 0.000983s | 0.001000s | 0.000972s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000460s | 0.000453s | 0.000943s | byte equality observed |
| mp_push_front.test | 10 | 0.000974s | 0.001004s | 0.000967s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000462s | 0.000463s | 0.000948s | byte equality observed |
| mp_quote.test | 10 | 0.000971s | 0.000990s | 0.000970s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000968s | 0.000981s | 0.000969s | byte equality observed |
| mp_remove.test | 10 | 0.000968s | 0.000983s | 0.000961s | byte equality observed |
| mp_remove_if.test | 10 | 0.000987s | 0.000999s | 0.000986s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000972s | 0.000984s | 0.000969s | byte equality observed |
| mp_rename.test | 10 | 0.001011s | 0.001014s | 0.000962s | byte equality observed |
| mp_rename_2.test | 10 | 0.000480s | 0.000481s | 0.000932s | byte equality observed |
| mp_rename_v.test | 10 | 0.000471s | 0.000475s | 0.000982s | byte equality observed |
| mp_repeat.test | 10 | 0.000992s | 0.000997s | 0.000964s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000466s | 0.000472s | 0.000951s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000971s | 0.000975s | 0.000950s | byte equality observed |
| mp_replace.test | 10 | 0.000977s | 0.001015s | 0.000960s | byte equality observed |
| mp_replace_at.test | 10 | 0.000996s | 0.000994s | 0.000991s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000974s | 0.000981s | 0.000964s | byte equality observed |
| mp_replace_front.test | 10 | 0.000978s | 0.000994s | 0.000958s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000468s | 0.000475s | 0.000962s | byte equality observed |
| mp_replace_if.test | 10 | 0.000977s | 0.000988s | 0.000990s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000991s | 0.000990s | 0.000993s | byte equality observed |
| mp_replace_second.test | 10 | 0.000983s | 0.000990s | 0.000972s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000462s | 0.000461s | 0.000966s | byte equality observed |
| mp_replace_third.test | 10 | 0.000980s | 0.000994s | 0.000979s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000462s | 0.000466s | 0.000948s | byte equality observed |
| mp_reverse.test | 10 | 0.001023s | 0.000985s | 0.000960s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000993s | 0.001005s | 0.000965s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000980s | 0.000987s | 0.000988s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000993s | 0.000998s | 0.000967s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000976s | 0.001029s | 0.001007s | byte equality observed |
| mp_same.test | 10 | 0.000979s | 0.000983s | 0.000983s | byte equality observed |
| mp_second.test | 10 | 0.000996s | 0.000996s | 0.000966s | byte equality observed |
| mp_second_2.test | 10 | 0.000463s | 0.000471s | 0.000960s | byte equality observed |
| mp_set_contains.test | 10 | 0.000974s | 0.000968s | 0.000988s | byte equality observed |
| mp_set_difference.test | 10 | 0.000997s | 0.000980s | 0.000971s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000977s | 0.000967s | 0.000971s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000974s | 0.000970s | 0.000963s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000985s | 0.000968s | 0.000982s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000976s | 0.000975s | 0.000994s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001000s | 0.001008s | 0.000968s | byte equality observed |
| mp_set_union.test | 10 | 0.000971s | 0.000974s | 0.000978s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000971s | 0.000986s | 0.000984s | byte equality observed |
| mp_similar.test | 10 | 0.000959s | 0.000958s | 0.001008s | byte equality observed |
| mp_size.test | 10 | 0.000984s | 0.000999s | 0.000963s | byte equality observed |
| mp_size_2.test | 10 | 0.000461s | 0.000464s | 0.000978s | byte equality observed |
| mp_slice.test | 10 | 0.001008s | 0.001017s | 0.000979s | byte equality observed |
| mp_slice_2.test | 10 | 0.000461s | 0.000466s | 0.000965s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.001006s | 0.001007s | 0.001002s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000999s | 0.001006s | 0.000978s | byte equality observed |
| mp_sort.test | 10 | 0.000956s | 0.001017s | 0.000955s | byte equality observed |
| mp_sort_q.test | 10 | 0.000956s | 0.001029s | 0.000977s | byte equality observed |
| mp_split.test | 10 | 0.001000s | 0.000986s | 0.000981s | byte equality observed |
| mp_starts_with.test | 10 | 0.000968s | 0.001006s | 0.000971s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000978s | 0.000990s | 0.000991s | byte equality observed |
| mp_take.test | 10 | 0.001008s | 0.001006s | 0.000986s | byte equality observed |
| mp_take_2.test | 10 | 0.000469s | 0.000466s | 0.000966s | byte equality observed |
| mp_third.test | 10 | 0.000992s | 0.001004s | 0.000963s | byte equality observed |
| mp_third_2.test | 10 | 0.000463s | 0.000464s | 0.000979s | byte equality observed |
| mp_transform.test | 10 | 0.000994s | 0.000993s | 0.000962s | byte equality observed |
| mp_transform_2.test | 10 | 0.000962s | 0.000936s | 0.000973s | byte equality observed |
| mp_transform_front.test | 10 | 0.000978s | 0.001006s | 0.000951s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000462s | 0.000472s | 0.000962s | byte equality observed |
| mp_transform_if.test | 10 | 0.000969s | 0.000997s | 0.000956s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000979s | 0.000984s | 0.000983s | byte equality observed |
| mp_transform_q.test | 10 | 0.001005s | 0.000975s | 0.001009s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000975s | 0.000978s | 0.000971s | byte equality observed |
| mp_transform_second.test | 10 | 0.000978s | 0.001012s | 0.000979s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000463s | 0.000472s | 0.000960s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000983s | 0.000971s | 0.000963s | byte equality observed |
| mp_transform_third.test | 10 | 0.000980s | 0.001019s | 0.000977s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000472s | 0.000467s | 0.000951s | byte equality observed |
| mp_unique.test | 10 | 0.000978s | 0.000981s | 0.000972s | byte equality observed |
| mp_unique_if.test | 10 | 0.001008s | 0.000984s | 0.000973s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000988s | 0.000983s | 0.000975s | byte equality observed |
| mp_valid.test | 10 | 0.000959s | 0.000966s | 0.000999s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000990s | 0.000995s | 0.001006s | byte equality observed |
| mp_value.test | 10 | 0.000465s | 0.000475s | 0.000944s | byte equality observed |
| mp_with_index.test | 10 | 0.001356s | 0.001307s | 0.001244s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000467s | 0.000454s | 0.000952s | byte equality observed |
| mpl.test | 10 | 0.000981s | 0.000975s | 0.000983s | byte equality observed |
| mpl_list.test | 10 | 0.000968s | 0.000987s | 0.000996s | byte equality observed |
| mpl_tuple.test | 10 | 0.000976s | 0.000983s | 0.001014s | byte equality observed |
| mpl_version.test | 10 | 0.000970s | 0.000964s | 0.000969s | byte equality observed |
| set_version.test | 10 | 0.000989s | 0.000987s | 0.001000s | byte equality observed |
| tuple_apply.test | 10 | 0.000987s | 0.000989s | 0.000984s | byte equality observed |
| tuple_for_each.test | 10 | 0.000991s | 0.000962s | 0.000972s | byte equality observed |
| tuple_transform.test | 10 | 0.000972s | 0.000957s | 0.000966s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000977s | 0.000970s | 0.000970s | byte equality observed |
| tuple_version.test | 10 | 0.000986s | 0.000976s | 0.000948s | byte equality observed |
| utility_version.test | 10 | 0.000974s | 0.001002s | 0.000962s | byte equality observed |
| version.test | 10 | 0.001011s | 0.000975s | 0.000959s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
