# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.037608 | 0.069313 | 0.110599 | — | — | — |
| complex_h.test | COMPILE | 0.152855 | 0.309679 | 0.506129 | — | — | — |
| mp_size.test | RUN | 0.178747 | 0.949558 | 0.626501 | 0.001673 | 0.001649 | 0.001458 |
| mp_size_2.test | RUN | 0.015659 | 0.035232 | 0.052942 | 0.000733 | 0.000713 | 0.001394 |
| mp_empty.test | RUN | 0.170752 | 0.569732 | 0.528496 | 0.001492 | 0.001754 | 0.001462 |
| mp_empty_2.test | RUN | 0.015626 | 0.037056 | 0.054871 | 0.000619 | 0.000725 | 0.001603 |
| mp_assign.test | RUN | 0.185372 | 1.232952 | 0.697352 | 0.001569 | 0.001744 | 0.001546 |
| mp_assign_2.test | RUN | 0.015736 | 0.037770 | 0.058706 | 0.000685 | 0.000749 | 0.001297 |
| mp_clear.test | RUN | 0.168507 | 0.520868 | 0.559725 | 0.001735 | 0.001501 | 0.001630 |
| mp_clear_2.test | RUN | 0.016769 | 0.037113 | 0.059285 | 0.000660 | 0.000621 | 0.001650 |
| mp_front.test | RUN | 0.176418 | 0.837126 | 0.652716 | 0.001684 | 0.001756 | 0.001690 |
| mp_front_2.test | RUN | 0.015754 | 0.034133 | 0.055499 | 0.000622 | 0.000537 | 0.001620 |
| mp_pop_front.test | RUN | 0.180783 | 0.877431 | 0.634218 | 0.001626 | 0.001363 | 0.001612 |
| mp_pop_front_2.test | RUN | 0.016373 | 0.034606 | 0.048168 | 0.000594 | 0.000633 | 0.001629 |
| mp_second.test | RUN | 0.177310 | 0.570376 | 0.573916 | 0.001519 | 0.001655 | 0.001734 |
| mp_second_2.test | RUN | 0.015904 | 0.036839 | 0.059775 | 0.000582 | 0.000719 | 0.001711 |
| mp_third.test | RUN | 0.168398 | 0.518169 | 0.558353 | 0.001470 | 0.001738 | 0.001475 |
| mp_third_2.test | RUN | 0.016637 | 0.036926 | 0.059608 | 0.000759 | 0.000570 | 0.001370 |
| mp_push_front.test | RUN | 0.225007 | 1.851153 | 1.014129 | 0.001846 | 0.001624 | 0.001619 |
| mp_push_front_2.test | RUN | 0.015985 | 0.036763 | 0.058848 | 0.000746 | 0.000698 | 0.001516 |
| mp_push_back.test | RUN | 0.217700 | 1.854340 | 0.951238 | 0.001477 | 0.001492 | 0.001583 |
| mp_push_back_2.test | RUN | 0.015946 | 0.036030 | 0.057066 | 0.000748 | 0.000700 | 0.001684 |
| mp_rename.test | RUN | 0.211973 | 1.701166 | 0.893644 | 0.001688 | 0.001640 | 0.001686 |
| mp_rename_2.test | RUN | 0.015028 | 0.037069 | 0.055172 | 0.000581 | 0.000747 | 0.001658 |
| mp_append.test | RUN | 0.217789 | 1.927620 | 0.918839 | 0.001790 | 0.001624 | 0.001712 |
| mp_append_2.test | RUN | 0.461028 | 4.319307 | 1.243063 | 0.001581 | 0.001724 | 0.001694 |
| mp_append_3.test | RUN | 0.015906 | 0.036699 | 0.059341 | 0.000709 | 0.000705 | 0.001597 |
| mp_append_sf.test | RUN | 0.161725 | 0.495277 | 0.567196 | 0.001495 | 0.001610 | 0.001674 |
| mp_replace_front.test | RUN | 0.206189 | 1.363308 | 0.746987 | 0.001553 | 0.001732 | 0.001721 |
| mp_replace_front_2.test | RUN | 0.015439 | 0.035977 | 0.059283 | 0.000715 | 0.000663 | 0.001676 |
| mp_replace_second.test | RUN | 0.193260 | 0.895412 | 0.724824 | 0.001620 | 0.001532 | 0.001714 |
| mp_replace_second_2.test | RUN | 0.015499 | 0.037110 | 0.050626 | 0.000572 | 0.000749 | 0.001327 |
| mp_replace_third.test | RUN | 0.189637 | 0.732193 | 0.674585 | 0.001545 | 0.001669 | 0.001710 |
| mp_replace_third_2.test | RUN | 0.015231 | 0.035588 | 0.057738 | 0.000558 | 0.000652 | 0.001681 |
| mp_apply_q.test | RUN | 0.205209 | 1.686197 | 0.861989 | 0.001636 | 0.001643 | 0.001610 |
| mp_apply_q_sf.test | RUN | 0.168411 | 0.512919 | 0.538000 | 0.001636 | 0.001744 | 0.001702 |
| mp_is_list.test | RUN | 0.169979 | 0.592355 | 0.568816 | 0.001526 | 0.001780 | 0.001458 |
| mp_list_c.test | RUN | 0.181760 | 0.714745 | 0.655554 | 0.001582 | 0.001640 | 0.001589 |
| mp_transform_front.test | RUN | 0.198731 | 1.375339 | 0.773879 | 0.001672 | 0.001512 | 0.001513 |
| mp_transform_front_2.test | RUN | 0.016400 | 0.035161 | 0.047197 | 0.000601 | 0.000704 | 0.001358 |
| mp_transform_second.test | RUN | 0.194893 | 1.193435 | 0.664846 | 0.001462 | 0.001802 | 0.001514 |
| mp_transform_second_2.test | RUN | 0.016487 | 0.035654 | 0.059383 | 0.000555 | 0.000728 | 0.001529 |
| mp_transform_third.test | RUN | 0.181380 | 0.910486 | 0.605857 | 0.001458 | 0.001612 | 0.001696 |
| mp_transform_third_2.test | RUN | 0.016498 | 0.034605 | 0.060050 | 0.000693 | 0.000693 | 0.001630 |
| mp_list_v.test | RUN | 0.016090 | 0.035734 | 0.051171 | 0.000713 | 0.000598 | 0.001262 |
| mp_rename_v.test | RUN | 0.016916 | 0.036185 | 0.057226 | 0.000594 | 0.000749 | 0.001446 |
| mp_is_value_list.test | RUN | 0.166162 | 0.368538 | 0.547942 | 0.001669 | 0.001697 | 0.001529 |
| mp_transform.test | RUN | 0.372037 | 2.891072 | 1.575651 | 0.001650 | 0.001693 | 0.001691 |
| mp_transform_2.test | RUN | 0.162343 | 0.335956 | 0.488985 | 0.001610 | 0.001795 | 0.001523 |
| mp_transform_q.test | RUN | 0.356746 | 2.732199 | 1.536912 | 0.001594 | 0.001697 | 0.001609 |
| mp_transform_q_2.test | RUN | 0.400446 | 0.906463 | 2.000214 | 0.001712 | 0.001632 | 0.001326 |
| mp_transform_sf.test | RUN | 0.178108 | 0.509717 | 0.586427 | 0.001695 | 0.001645 | 0.001659 |
| mp_transform_if.test | RUN | 0.216030 | 1.382889 | 0.854666 | 0.001704 | 0.001349 | 0.001620 |
| mp_transform_if_q.test | RUN | 0.206107 | 1.371261 | 0.865854 | 0.001425 | 0.001508 | 0.001454 |
| mp_filter.test | RUN | 0.190143 | 0.823692 | 0.666545 | 0.001499 | 0.001872 | 0.001576 |
| mp_fill.test | RUN | 0.183542 | 0.630824 | 0.590596 | 0.001580 | 0.001780 | 0.001609 |
| mp_fill_2.test | RUN | 0.027441 | 0.055268 | 0.094673 | 0.000745 | 0.000678 | 0.001676 |
| mp_count.test | RUN | 0.354733 | 1.480247 | 1.009687 | 0.001478 | 0.001395 | 0.001531 |
| mp_count_if.test | RUN | 0.361208 | 1.501859 | 1.118323 | 0.001582 | 0.001511 | 0.001631 |
| mp_count_if_q.test | RUN | 0.187939 | 0.994211 | 0.598258 | 0.001532 | 0.001634 | 0.001586 |
| mp_contains.test | RUN | 0.176248 | 0.609707 | 0.562447 | 0.001628 | 0.001605 | 0.001526 |
| mp_starts_with.test | RUN | 0.175768 | 0.604264 | 0.565218 | 0.001498 | 0.001542 | 0.001682 |
| mp_starts_with_sf.test | RUN | 0.176022 | 0.514596 | 0.591293 | 0.001602 | 0.001817 | 0.001668 |
| mp_repeat.test | RUN | 0.251509 | 2.449241 | 1.124097 | 0.001752 | 0.001750 | 0.001483 |
| mp_repeat_2.test | RUN | 0.028718 | 0.059821 | 0.094188 | 0.000701 | 0.000747 | 0.001561 |
| mp_repeat_3.test | RUN | 0.222030 | 0.334766 | 0.529264 | 0.001486 | 0.001836 | 0.001647 |
| mp_product.test | RUN | 0.200237 | 1.498456 | 0.814038 | 0.001479 | 0.001662 | 0.001727 |
| mp_drop.test | RUN | 0.217696 | 1.862350 | 0.866436 | 0.001581 | 0.001668 | 0.001556 |
| mp_drop_2.test | RUN | 0.028986 | 0.055522 | 0.101142 | 0.000581 | 0.000744 | 0.001402 |
| mp_iota.test | RUN | 0.211327 | 1.566113 | 0.814418 | 0.001684 | 0.001648 | 0.001520 |
| mp_iota_2.test | RUN | 0.221659 | 1.888882 | 0.871222 | 0.001473 | 0.001752 | 0.001607 |
| mp_at.test | RUN | 0.188596 | 0.829362 | 0.679802 | 0.001496 | 0.001646 | 0.001207 |
| mp_at_2.test | RUN | 0.028292 | 0.054636 | 0.097079 | 0.000665 | 0.000650 | 0.001563 |
| mp_at_sf.test | RUN | 0.173451 | 0.515969 | 0.564317 | 0.001572 | 0.001548 | 0.001592 |
| mp_take.test | RUN | 0.282230 | 2.435918 | 1.075835 | 0.001542 | 0.001518 | 0.001615 |
| mp_take_2.test | RUN | 0.027795 | 0.055168 | 0.099946 | 0.000627 | 0.000730 | 0.001142 |
| mp_slice.test | RUN | 0.327438 | 2.470121 | 1.351868 | 0.001638 | 0.001734 | 0.001781 |
| mp_slice_2.test | RUN | 0.028579 | 0.057670 | 0.100735 | 0.000647 | 0.000773 | 0.001715 |
| mp_replace.test | RUN | 0.217151 | 1.274200 | 0.877960 | 0.001792 | 0.001615 | 0.001711 |
| mp_replace_if.test | RUN | 0.206548 | 1.105765 | 0.829561 | 0.001628 | 0.001860 | 0.001585 |
| mp_replace_if_q.test | RUN | 0.207708 | 1.130401 | 0.795055 | 0.001604 | 0.001842 | 0.001726 |
| mp_copy_if.test | RUN | 0.211007 | 1.566093 | 0.784738 | 0.001564 | 0.001631 | 0.001505 |
| mp_copy_if_q.test | RUN | 0.212560 | 1.549705 | 0.775841 | 0.001762 | 0.001766 | 0.001421 |
| mp_remove.test | RUN | 0.197672 | 1.051212 | 0.822974 | 0.001672 | 0.001822 | 0.001648 |
| mp_remove_if.test | RUN | 0.215410 | 1.658519 | 0.845050 | 0.001488 | 0.001835 | 0.001706 |
| mp_remove_if_q.test | RUN | 0.216702 | 1.637986 | 0.836794 | 0.001628 | 0.001512 | 0.001644 |
| mp_partition.test | RUN | 0.217741 | 1.515582 | 0.882982 | 0.001830 | 0.001756 | 0.001705 |
| mp_partition_q.test | RUN | 0.218378 | 1.541626 | 0.898940 | 0.001468 | 0.001842 | 0.001646 |
| mp_sort.test | RUN | 0.198091 | 1.115239 | 0.776652 | 0.001522 | 0.001776 | 0.001686 |
| mp_sort_q.test | RUN | 0.202684 | 1.119416 | 0.779361 | 0.001684 | 0.001570 | 0.001480 |
| mp_find.test | RUN | 0.188138 | 1.206920 | 0.676194 | 0.001790 | 0.001640 | 0.001611 |
| mp_find_if.test | RUN | 0.193652 | 1.103545 | 0.663179 | 0.001792 | 0.001835 | 0.001710 |
| mp_find_if_q.test | RUN | 0.212638 | 1.238025 | 0.816104 | 0.001598 | 0.001834 | 0.001672 |
| mp_reverse.test | RUN | 0.373056 | 3.234716 | 1.507233 | 0.001531 | 0.001774 | 0.001773 |
| mp_fold.test | RUN | 0.678416 | 2.513196 | 3.800742 | 0.001768 | 0.001757 | 0.001774 |
| mp_fold_q.test | RUN | 0.193556 | 1.111470 | 0.772839 | 0.001596 | 0.001742 | 0.001739 |
| mp_fold_q_sf.test | RUN | 0.181833 | 0.537966 | 0.601864 | 0.001479 | 0.001656 | 0.001716 |
| mp_reverse_fold.test | RUN | 0.324386 | 2.424201 | 1.076618 | 0.001512 | 0.001655 | 0.001607 |
| mp_reverse_fold_q.test | RUN | 0.203817 | 1.326240 | 0.799060 | 0.001754 | 0.001814 | 0.001638 |
| mp_unique.test | RUN | 0.203598 | 1.221092 | 0.778202 | 0.001554 | 0.001756 | 0.001725 |
| mp_unique_if.test | RUN | 0.354637 | 2.525513 | 1.195438 | 0.001613 | 0.001761 | 0.001620 |
| mp_unique_if_q.test | RUN | 0.307792 | 2.463273 | 1.009450 | 0.001542 | 0.001570 | 0.001527 |
| mp_all_of.test | RUN | 0.507942 | 1.379418 | 1.322475 | 0.001682 | 0.001752 | 0.001661 |
| mp_all_of_q.test | RUN | 0.174859 | 0.610882 | 0.623625 | 0.001694 | 0.001752 | 0.001604 |
| mp_any_of.test | RUN | 0.515437 | 1.447851 | 1.347479 | 0.001629 | 0.001857 | 0.001640 |
| mp_any_of_q.test | RUN | 0.174738 | 0.595327 | 0.593997 | 0.001744 | 0.001797 | 0.001712 |
| mp_none_of.test | RUN | 0.500262 | 1.440068 | 1.323948 | 0.001621 | 0.001770 | 0.001590 |
| mp_none_of_q.test | RUN | 0.183094 | 0.597469 | 0.545223 | 0.001636 | 0.001644 | 0.001684 |
| mp_replace_at.test | RUN | 0.216015 | 1.240235 | 0.798355 | 0.001669 | 0.001754 | 0.001492 |
| mp_replace_at_c.test | RUN | 0.207795 | 1.242528 | 0.904709 | 0.001568 | 0.001823 | 0.001598 |
| mp_for_each.test | RUN | 0.207464 | 0.853285 | 1.001140 | 0.001380 | 0.001586 | 0.001715 |
| mp_insert.test | RUN | 0.306998 | 2.462590 | 1.264042 | 0.001713 | 0.001893 | 0.001718 |
| mp_insert_2.test | RUN | 0.028971 | 0.054260 | 0.097276 | 0.000708 | 0.000632 | 0.001612 |
| mp_erase.test | RUN | 0.338039 | 2.628306 | 1.508097 | 0.001652 | 0.001948 | 0.001784 |
| mp_erase_2.test | RUN | 0.028486 | 0.058675 | 0.084380 | 0.000659 | 0.000787 | 0.001688 |
| mp_with_index.test | RUN | 0.462843 | 5.387629 | 3.144631 | 0.002170 | 0.002191 | 0.001552 |
| mp_with_index_cx.test | RUN | 0.002956 | 0.018894 | 0.026459 | 0.000703 | 0.000796 | 0.001662 |
| mp_from_sequence.test | RUN | 0.209835 | 1.424194 | 0.833447 | 0.001700 | 0.001778 | 0.001698 |
| mp_from_sequence_2.test | RUN | 0.218551 | 1.655672 | 0.924924 | 0.001607 | 0.001798 | 0.001740 |
| mp_from_sequence_3.test | RUN | 0.192150 | 0.728360 | 0.678315 | 0.001547 | 0.001751 | 0.001456 |
| mp_min_element.test | RUN | 0.189996 | 0.634779 | 0.592319 | 0.001676 | 0.001589 | 0.001622 |
| mp_min_element_2.test | RUN | 0.028227 | 0.057112 | 0.098555 | 0.000597 | 0.000652 | 0.001432 |
| mp_min_element_q.test | RUN | 0.180509 | 0.669920 | 0.607377 | 0.001572 | 0.001671 | 0.001644 |
| mp_min_element_q_2.test | RUN | 0.028736 | 0.059206 | 0.086607 | 0.000678 | 0.000799 | 0.001730 |
| mp_max_element.test | RUN | 0.183841 | 0.656646 | 0.574528 | 0.001772 | 0.001815 | 0.001703 |
| mp_max_element_2.test | RUN | 0.029100 | 0.057861 | 0.098167 | 0.000729 | 0.000769 | 0.001635 |
| mp_max_element_q.test | RUN | 0.184451 | 0.678569 | 0.620242 | 0.001705 | 0.001792 | 0.001735 |
| mp_max_element_q_2.test | RUN | 0.028677 | 0.055913 | 0.078818 | 0.000721 | 0.000723 | 0.001530 |
| mp_nth_element.test | RUN | 0.201279 | 0.929741 | 0.746605 | 0.001698 | 0.001640 | 0.001355 |
| mp_nth_element_q.test | RUN | 0.203319 | 0.935398 | 0.764289 | 0.001600 | 0.001624 | 0.001396 |
| mp_back.test | RUN | 0.194180 | 0.731020 | 0.716881 | 0.001591 | 0.001613 | 0.001566 |
| mp_back_2.test | RUN | 0.028510 | 0.056907 | 0.092867 | 0.000557 | 0.000821 | 0.001592 |
| mp_pop_back.test | RUN | 0.506667 | 4.996794 | 1.437199 | 0.001506 | 0.001648 | 0.001741 |
| mp_pop_back_2.test | RUN | 0.028250 | 0.056512 | 0.100156 | 0.000768 | 0.000818 | 0.001372 |
| mp_flatten.test | RUN | 0.228823 | 1.761641 | 1.017213 | 0.001730 | 0.001804 | 0.001364 |
| mp_rotate_left.test | RUN | 0.227291 | 1.901604 | 0.982017 | 0.001588 | 0.001729 | 0.001458 |
| mp_rotate_right.test | RUN | 0.231026 | 1.916766 | 0.995688 | 0.001679 | 0.001619 | 0.001745 |
| mp_power_set.test | RUN | 0.227022 | 1.828652 | 0.980644 | 0.001701 | 0.001767 | 0.001479 |
| mp_partial_sum.test | RUN | 0.288551 | 2.430511 | 1.114639 | 0.001600 | 0.001803 | 0.001622 |
| mp_iterate.test | RUN | 0.203019 | 0.746134 | 0.790778 | 0.001580 | 0.001742 | 0.001630 |
| mp_pairwise_fold.test | RUN | 0.223696 | 1.690889 | 1.004133 | 0.001477 | 0.001812 | 0.001664 |
| mp_pairwise_fold_q.test | RUN | 0.180333 | 0.499778 | 0.589419 | 0.001614 | 0.001626 | 0.001781 |
| mp_sliding_fold.test | RUN | 0.403571 | 3.217112 | 1.802024 | 0.001784 | 0.001787 | 0.001717 |
| mp_sliding_fold_q.test | RUN | 0.416010 | 3.217175 | 1.846488 | 0.001598 | 0.001700 | 0.001483 |
| mp_intersperse.test | RUN | 0.215375 | 1.224214 | 0.885800 | 0.001640 | 0.001724 | 0.001628 |
| mp_split.test | RUN | 0.301480 | 2.320935 | 1.205481 | 0.001719 | 0.001699 | 0.001672 |
| mp_join.test | RUN | 0.227321 | 1.941019 | 1.039949 | 0.001744 | 0.001883 | 0.001691 |
| integral.test | RUN | 0.184573 | 0.877183 | 0.626747 | 0.001584 | 0.001778 | 0.001759 |
| mp_value.test | RUN | 0.012417 | 0.031148 | 0.049245 | 0.000666 | 0.000629 | 0.001651 |
| mp_identity.test | RUN | 0.176649 | 0.787800 | 0.614905 | 0.001526 | 0.001704 | 0.001712 |
| mp_inherit.test | RUN | 0.169636 | 0.571831 | 0.571125 | 0.001591 | 0.001714 | 0.001603 |
| mp_if.test | RUN | 0.172916 | 0.671485 | 0.574557 | 0.001798 | 0.001492 | 0.001587 |
| mp_if_sf.test | RUN | 0.167343 | 0.494996 | 0.527710 | 0.001576 | 0.001696 | 0.001682 |
| mp_eval_if.test | RUN | 0.172531 | 0.702806 | 0.595671 | 0.001574 | 0.001732 | 0.001708 |
| mp_eval_if_sf.test | RUN | 0.164496 | 0.503027 | 0.536758 | 0.001650 | 0.001490 | 0.001500 |
| mp_valid.test | RUN | 0.166383 | 0.500674 | 0.535601 | 0.001715 | 0.001688 | 0.001710 |
| mp_defer.test | RUN | 0.178280 | 0.801717 | 0.687102 | 0.001702 | 0.001866 | 0.001673 |
| mp_quote.test | RUN | 0.182774 | 0.861077 | 0.682870 | 0.001774 | 0.001745 | 0.001800 |
| mp_invoke_q.test | RUN | 0.194087 | 1.114397 | 0.758654 | 0.001616 | 0.001836 | 0.001396 |
| mp_invoke_q_sf.test | RUN | 0.164460 | 0.495377 | 0.572546 | 0.001509 | 0.001859 | 0.001610 |
| mp_quote_trait.test | RUN | 0.178353 | 0.931250 | 0.666261 | 0.001483 | 0.001582 | 0.001504 |
| mp_cond.test | RUN | 0.169088 | 0.597878 | 0.588713 | 0.001573 | 0.001572 | 0.001585 |
| mp_cond_sf.test | RUN | 0.163441 | 0.514479 | 0.575110 | 0.001460 | 0.001886 | 0.001693 |
| mp_not_fn.test | RUN | 0.170931 | 0.499763 | 0.567011 | 0.001526 | 0.001766 | 0.001672 |
| mp_eval_if_not.test | RUN | 0.183280 | 0.706820 | 0.592968 | 0.001698 | 0.001650 | 0.001808 |
| mp_eval_or.test | RUN | 0.168453 | 0.376202 | 0.547704 | 0.001505 | 0.001652 | 0.001760 |
| mp_compose.test | RUN | 0.188118 | 1.142490 | 0.724262 | 0.001606 | 0.001558 | 0.001658 |
| mp_valid_and_true.test | RUN | 0.171658 | 0.592134 | 0.575711 | 0.001470 | 0.001758 | 0.001714 |
| mp_compose_sf.test | COMPILE | 0.041891 | 0.074548 | 0.137068 | — | — | — |
| integer_sequence.test | RUN | 0.202132 | 1.118501 | 0.806764 | 0.001468 | 0.001671 | 0.001739 |
| tuple_for_each.test | RUN | 0.172942 | 0.429011 | 0.573987 | 0.001592 | 0.001700 | 0.001586 |
| tuple_for_each_cx.test | COMPILE | 0.032576 | 0.064213 | 0.110739 | — | — | — |
| tuple_apply.test | RUN | 0.172093 | 0.424638 | 0.616208 | 0.001526 | 0.001473 | 0.001403 |
| tuple_apply_cx.test | COMPILE | 0.046748 | 0.090815 | 0.149151 | — | — | — |
| construct_from_tuple.test | RUN | 0.172814 | 0.463065 | 0.569779 | 0.001670 | 0.001691 | 0.001622 |
| construct_from_tuple_cx.test | COMPILE | 0.044699 | 0.090866 | 0.128523 | — | — | — |
| tuple_transform.test | RUN | 0.266029 | 0.930459 | 1.200985 | 0.001802 | 0.001369 | 0.001477 |
| tuple_transform_2.test | RUN | 0.243900 | 0.705825 | 1.091876 | 0.001798 | 0.001570 | 0.001643 |
| tuple_transform_cx.test | COMPILE | 0.040312 | 0.082454 | 0.135473 | — | — | — |
| mp_set_contains.test | RUN | 0.180178 | 0.599228 | 0.608403 | 0.001594 | 0.001487 | 0.001638 |
| mp_set_push_back.test | RUN | 0.222749 | 1.827871 | 0.968509 | 0.001760 | 0.001748 | 0.001706 |
| mp_set_push_front.test | RUN | 0.284768 | 2.182123 | 1.109560 | 0.001571 | 0.001842 | 0.001424 |
| mp_is_set.test | RUN | 0.173480 | 0.605783 | 0.616559 | 0.001604 | 0.001845 | 0.001618 |
| mp_set_union.test | RUN | 0.214772 | 1.542302 | 0.919134 | 0.001563 | 0.001892 | 0.001591 |
| mp_set_union_sf.test | RUN | 0.172076 | 0.489790 | 0.574893 | 0.001690 | 0.001698 | 0.001474 |
| mp_set_difference.test | RUN | 0.202323 | 1.232349 | 0.793334 | 0.001666 | 0.001812 | 0.001642 |
| mp_set_difference_sf.test | RUN | 0.173610 | 0.484265 | 0.548818 | 0.001299 | 0.001624 | 0.001262 |
| mp_set_intersection.test | RUN | 0.200675 | 1.204960 | 0.767758 | 0.001720 | 0.001639 | 0.001715 |
| mp_set_intersection_sf.test | RUN | 0.171339 | 0.483923 | 0.556247 | 0.001685 | 0.001742 | 0.001745 |
| mp_all.test | RUN | 0.171032 | 0.600313 | 0.592310 | 0.001650 | 0.001527 | 0.001449 |
| mp_all_2.test | RUN | 0.530514 | 1.287808 | 1.315732 | 0.001704 | 0.001778 | 0.001524 |
| mp_and.test | RUN | 0.174810 | 0.602634 | 0.582114 | 0.001699 | 0.001728 | 0.001717 |
| mp_any.test | RUN | 0.168295 | 0.592548 | 0.570243 | 0.001552 | 0.001690 | 0.001796 |
| mp_any_2.test | RUN | 0.524987 | 1.260314 | 1.250992 | 0.001390 | 0.001721 | 0.001708 |
| mp_or.test | RUN | 0.179388 | 0.606675 | 0.583044 | 0.001687 | 0.001734 | 0.001692 |
| mp_same.test | RUN | 0.343711 | 0.981728 | 0.911367 | 0.001738 | 0.001345 | 0.001312 |
| mp_plus.test | RUN | 0.181074 | 0.683836 | 0.647692 | 0.001278 | 0.001627 | 0.001639 |
| mp_less.test | RUN | 0.171490 | 0.598843 | 0.577500 | 0.001686 | 0.001782 | 0.001622 |
| mp_min.test | RUN | 0.170570 | 0.555622 | 0.590589 | 0.001416 | 0.001775 | 0.001494 |
| mp_max.test | RUN | 0.172654 | 0.606109 | 0.605344 | 0.001347 | 0.001327 | 0.001370 |
| mp_similar.test | RUN | 0.169746 | 0.589748 | 0.599108 | 0.001287 | 0.001718 | 0.001658 |
| mp_map_find.test | RUN | 0.198047 | 1.085455 | 0.768800 | 0.001880 | 0.001430 | 0.001626 |
| mp_map_find_2.test | RUN | 0.185830 | 0.443472 | 0.676016 | 0.001300 | 0.001620 | 0.001388 |
| mp_map_find_3.test | RUN | 0.184426 | 0.422484 | 0.676239 | 0.001653 | 0.001552 | 0.001364 |
| mp_map_find_4.test | RUN | 0.175997 | 0.405542 | 0.596287 | 0.001420 | 0.001669 | 0.001697 |
| mp_map_contains.test | RUN | 0.181599 | 0.604231 | 0.612977 | 0.001747 | 0.001866 | 0.001628 |
| mp_map_insert.test | RUN | 0.233111 | 2.036940 | 1.066552 | 0.001768 | 0.001776 | 0.001490 |
| mp_map_replace.test | RUN | 0.303289 | 2.283268 | 1.226912 | 0.001552 | 0.001795 | 0.001248 |
| mp_map_erase.test | RUN | 0.228703 | 1.713627 | 1.007334 | 0.001304 | 0.001759 | 0.001558 |
| mp_map_update.test | RUN | 0.206033 | 1.126951 | 0.804807 | 0.001660 | 0.001680 | 0.001428 |
| mp_map_update_q.test | RUN | 0.200587 | 1.139540 | 0.793021 | 0.001538 | 0.001673 | 0.001540 |
| mp_map_keys.test | RUN | 0.197558 | 1.004662 | 0.782021 | 0.001668 | 0.001831 | 0.001554 |
| mp_is_map.test | RUN | 0.183160 | 0.612259 | 0.647481 | 0.001646 | 0.001598 | 0.001253 |
| mp_bind.test | RUN | 0.222325 | 1.799495 | 0.907956 | 0.001672 | 0.001518 | 0.001696 |
| mp_bind_q.test | RUN | 0.198023 | 1.121439 | 0.755743 | 0.001651 | 0.001847 | 0.001418 |
| mp_bind_front.test | RUN | 0.196738 | 1.226997 | 0.740401 | 0.001579 | 0.001657 | 0.001552 |
| mp_bind_back.test | RUN | 0.198717 | 1.220811 | 0.720733 | 0.001740 | 0.001580 | 0.001394 |
| mp_lambda.test | RUN | 0.424440 | 3.699232 | 1.864071 | 0.001393 | 0.001272 | 0.001703 |
| mpl.test | RUN | 0.379135 | 0.996859 | 1.507514 | 0.001627 | 0.001749 | 0.001316 |
| mpl_list.test | RUN | 0.218151 | 0.735811 | 0.741000 | 0.001650 | 0.001487 | 0.001681 |
| mpl_tuple.test | RUN | 0.223849 | 0.745857 | 0.733465 | 0.001630 | 0.001630 | 0.001526 |
| version.test | RUN | 0.113550 | 0.269222 | 0.383158 | 0.001787 | 0.001527 | 0.001768 |
| mp11_version.test | RUN | 0.137024 | 0.318097 | 0.406616 | 0.001460 | 0.001521 | 0.001647 |
| list_version.test | RUN | 0.118825 | 0.279834 | 0.366817 | 0.001562 | 0.001765 | 0.001703 |
| algorithm_version.test | RUN | 0.129905 | 0.296590 | 0.422103 | 0.001673 | 0.001570 | 0.001522 |
| integral_version.test | RUN | 0.114524 | 0.277403 | 0.384905 | 0.001518 | 0.001591 | 0.001389 |
| utility_version.test | RUN | 0.118234 | 0.283864 | 0.352131 | 0.001504 | 0.001749 | 0.001342 |
| function_version.test | RUN | 0.121690 | 0.280979 | 0.363294 | 0.001591 | 0.001506 | 0.001719 |
| map_version.test | RUN | 0.131213 | 0.298513 | 0.427825 | 0.001656 | 0.001510 | 0.001481 |
| set_version.test | RUN | 0.120939 | 0.287139 | 0.360586 | 0.001641 | 0.001764 | 0.001738 |
| bind_version.test | RUN | 0.131681 | 0.295187 | 0.428346 | 0.001514 | 0.001713 | 0.001396 |
| integer_sequence_version.test | RUN | 0.115070 | 0.274128 | 0.353505 | 0.001540 | 0.001638 | 0.001825 |
| tuple_version.test | RUN | 0.129859 | 0.302358 | 0.286183 | 0.001350 | 0.001829 | 0.001304 |
| mpl_version.test | RUN | 0.101147 | 0.237340 | 0.321098 | 0.001268 | 0.001309 | 0.001180 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.005×, 1.004× | 0.999× |
| clang | 1.088× | 1.095×, 1.081× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000944s | 0.000932s | 0.000984s | byte equality observed |
| bind_version.test | 10 | 0.000930s | 0.000931s | 0.000965s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000936s | 0.000934s | 0.000978s | byte equality observed |
| function_version.test | 10 | 0.000930s | 0.000936s | 0.000991s | byte equality observed |
| integer_sequence.test | 10 | 0.000926s | 0.000947s | 0.000960s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000929s | 0.000935s | 0.000998s | byte equality observed |
| integral.test | 10 | 0.000925s | 0.000942s | 0.000956s | byte equality observed |
| integral_version.test | 10 | 0.000927s | 0.000931s | 0.000983s | byte equality observed |
| list_version.test | 10 | 0.000957s | 0.000943s | 0.000961s | byte equality observed |
| map_version.test | 10 | 0.000975s | 0.000940s | 0.000956s | byte equality observed |
| mp11_version.test | 10 | 0.000967s | 0.000937s | 0.000989s | byte equality observed |
| mp_all.test | 10 | 0.000986s | 0.000958s | 0.000992s | byte equality observed |
| mp_all_2.test | 10 | 0.000972s | 0.000949s | 0.000954s | byte equality observed |
| mp_all_of.test | 10 | 0.000987s | 0.000953s | 0.000962s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000986s | 0.000965s | 0.000975s | byte equality observed |
| mp_and.test | 10 | 0.000983s | 0.001005s | 0.000970s | byte equality observed |
| mp_any.test | 10 | 0.000966s | 0.001020s | 0.000962s | byte equality observed |
| mp_any_2.test | 10 | 0.000969s | 0.000969s | 0.000986s | byte equality observed |
| mp_any_of.test | 10 | 0.000988s | 0.000982s | 0.000964s | byte equality observed |
| mp_any_of_q.test | 10 | 0.001010s | 0.000969s | 0.000979s | byte equality observed |
| mp_append.test | 10 | 0.000976s | 0.001003s | 0.000994s | byte equality observed |
| mp_append_2.test | 10 | 0.000999s | 0.001001s | 0.000973s | byte equality observed |
| mp_append_3.test | 10 | 0.000464s | 0.000472s | 0.000943s | byte equality observed |
| mp_append_sf.test | 10 | 0.000958s | 0.001009s | 0.000967s | byte equality observed |
| mp_apply_q.test | 10 | 0.000970s | 0.000991s | 0.001006s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000975s | 0.000978s | 0.000962s | byte equality observed |
| mp_assign.test | 10 | 0.000969s | 0.000988s | 0.000977s | byte equality observed |
| mp_assign_2.test | 10 | 0.000470s | 0.000465s | 0.000943s | byte equality observed |
| mp_at.test | 10 | 0.000999s | 0.001005s | 0.000987s | byte equality observed |
| mp_at_2.test | 10 | 0.000459s | 0.000466s | 0.000945s | byte equality observed |
| mp_at_sf.test | 10 | 0.000969s | 0.000988s | 0.000962s | byte equality observed |
| mp_back.test | 10 | 0.000976s | 0.000976s | 0.000947s | byte equality observed |
| mp_back_2.test | 10 | 0.000466s | 0.000461s | 0.000985s | byte equality observed |
| mp_bind.test | 10 | 0.000986s | 0.001000s | 0.000958s | byte equality observed |
| mp_bind_back.test | 10 | 0.000967s | 0.000991s | 0.000956s | byte equality observed |
| mp_bind_front.test | 10 | 0.000985s | 0.000984s | 0.000962s | byte equality observed |
| mp_bind_q.test | 10 | 0.000970s | 0.000985s | 0.000959s | byte equality observed |
| mp_clear.test | 10 | 0.001001s | 0.000980s | 0.000973s | byte equality observed |
| mp_clear_2.test | 10 | 0.000464s | 0.000461s | 0.000964s | byte equality observed |
| mp_compose.test | 10 | 0.000960s | 0.000963s | 0.000984s | byte equality observed |
| mp_cond.test | 10 | 0.000981s | 0.000968s | 0.000956s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000990s | 0.000971s | 0.000974s | byte equality observed |
| mp_contains.test | 10 | 0.000975s | 0.001017s | 0.000987s | byte equality observed |
| mp_copy_if.test | 10 | 0.000989s | 0.000987s | 0.000996s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000968s | 0.000968s | 0.000984s | byte equality observed |
| mp_count.test | 10 | 0.000975s | 0.000990s | 0.000963s | byte equality observed |
| mp_count_if.test | 10 | 0.000961s | 0.000980s | 0.000986s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000950s | 0.000992s | 0.000987s | byte equality observed |
| mp_defer.test | 10 | 0.000962s | 0.000998s | 0.001014s | byte equality observed |
| mp_drop.test | 10 | 0.000985s | 0.000995s | 0.000978s | byte equality observed |
| mp_drop_2.test | 10 | 0.000466s | 0.000464s | 0.000967s | byte equality observed |
| mp_empty.test | 10 | 0.000970s | 0.001021s | 0.000984s | byte equality observed |
| mp_empty_2.test | 10 | 0.000465s | 0.000458s | 0.000944s | byte equality observed |
| mp_erase.test | 10 | 0.001009s | 0.001012s | 0.000989s | byte equality observed |
| mp_erase_2.test | 10 | 0.000465s | 0.000460s | 0.000947s | byte equality observed |
| mp_eval_if.test | 10 | 0.000980s | 0.001011s | 0.000991s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000967s | 0.000975s | 0.000961s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000987s | 0.000972s | 0.000976s | byte equality observed |
| mp_eval_or.test | 10 | 0.000973s | 0.000985s | 0.000997s | byte equality observed |
| mp_fill.test | 10 | 0.000982s | 0.000997s | 0.000977s | byte equality observed |
| mp_fill_2.test | 10 | 0.000460s | 0.000462s | 0.000975s | byte equality observed |
| mp_filter.test | 10 | 0.000981s | 0.000975s | 0.000982s | byte equality observed |
| mp_find.test | 10 | 0.000971s | 0.000990s | 0.000970s | byte equality observed |
| mp_find_if.test | 10 | 0.000991s | 0.000971s | 0.000984s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000983s | 0.000997s | 0.000963s | byte equality observed |
| mp_flatten.test | 10 | 0.000985s | 0.000999s | 0.001001s | byte equality observed |
| mp_fold.test | 10 | 0.001011s | 0.000988s | 0.000969s | byte equality observed |
| mp_fold_q.test | 10 | 0.000975s | 0.000959s | 0.001009s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000967s | 0.000999s | 0.000966s | byte equality observed |
| mp_for_each.test | 10 | 0.000997s | 0.000987s | 0.000962s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000973s | 0.000986s | 0.000988s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000972s | 0.001017s | 0.000991s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000975s | 0.000991s | 0.000966s | byte equality observed |
| mp_front.test | 10 | 0.000983s | 0.000996s | 0.000962s | byte equality observed |
| mp_front_2.test | 10 | 0.000461s | 0.000461s | 0.000961s | byte equality observed |
| mp_identity.test | 10 | 0.000982s | 0.000975s | 0.000979s | byte equality observed |
| mp_if.test | 10 | 0.000992s | 0.001016s | 0.000968s | byte equality observed |
| mp_if_sf.test | 10 | 0.000980s | 0.000979s | 0.000977s | byte equality observed |
| mp_inherit.test | 10 | 0.000984s | 0.000990s | 0.000968s | byte equality observed |
| mp_insert.test | 10 | 0.001003s | 0.000981s | 0.000993s | byte equality observed |
| mp_insert_2.test | 10 | 0.000460s | 0.000459s | 0.000947s | byte equality observed |
| mp_intersperse.test | 10 | 0.000960s | 0.000988s | 0.000972s | byte equality observed |
| mp_invoke_q.test | 10 | 0.001007s | 0.000966s | 0.000958s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000977s | 0.000974s | 0.000970s | byte equality observed |
| mp_iota.test | 10 | 0.000963s | 0.000968s | 0.000968s | byte equality observed |
| mp_iota_2.test | 10 | 0.000975s | 0.000991s | 0.000983s | byte equality observed |
| mp_is_list.test | 10 | 0.000989s | 0.001014s | 0.000996s | byte equality observed |
| mp_is_map.test | 10 | 0.000961s | 0.000978s | 0.001001s | byte equality observed |
| mp_is_set.test | 10 | 0.000975s | 0.000983s | 0.000967s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000952s | 0.000962s | 0.000985s | byte equality observed |
| mp_iterate.test | 10 | 0.000974s | 0.000976s | 0.000966s | byte equality observed |
| mp_join.test | 10 | 0.000991s | 0.000998s | 0.000952s | byte equality observed |
| mp_lambda.test | 10 | 0.000986s | 0.000979s | 0.000941s | byte equality observed |
| mp_less.test | 10 | 0.000990s | 0.000980s | 0.000943s | byte equality observed |
| mp_list_c.test | 10 | 0.000981s | 0.001002s | 0.000977s | byte equality observed |
| mp_list_v.test | 10 | 0.000468s | 0.000458s | 0.000951s | byte equality observed |
| mp_map_contains.test | 10 | 0.000987s | 0.000975s | 0.000961s | byte equality observed |
| mp_map_erase.test | 10 | 0.000991s | 0.001033s | 0.000975s | byte equality observed |
| mp_map_find.test | 10 | 0.000981s | 0.001006s | 0.000978s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000972s | 0.000992s | 0.000974s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000979s | 0.000965s | 0.000970s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000952s | 0.000985s | 0.000984s | byte equality observed |
| mp_map_insert.test | 10 | 0.000975s | 0.000973s | 0.000979s | byte equality observed |
| mp_map_keys.test | 10 | 0.000971s | 0.000976s | 0.000954s | byte equality observed |
| mp_map_replace.test | 10 | 0.001007s | 0.000966s | 0.000985s | byte equality observed |
| mp_map_update.test | 10 | 0.000966s | 0.000953s | 0.000963s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000982s | 0.000988s | 0.000969s | byte equality observed |
| mp_max.test | 10 | 0.000979s | 0.001007s | 0.000967s | byte equality observed |
| mp_max_element.test | 10 | 0.000988s | 0.000995s | 0.000966s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000458s | 0.000461s | 0.000955s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000975s | 0.000991s | 0.000982s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000463s | 0.000466s | 0.000923s | byte equality observed |
| mp_min.test | 10 | 0.000965s | 0.000953s | 0.000974s | byte equality observed |
| mp_min_element.test | 10 | 0.000974s | 0.000986s | 0.000960s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000461s | 0.000465s | 0.000962s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000987s | 0.000974s | 0.000962s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000471s | 0.000463s | 0.000970s | byte equality observed |
| mp_none_of.test | 10 | 0.000952s | 0.000987s | 0.000975s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000970s | 0.000986s | 0.000977s | byte equality observed |
| mp_not_fn.test | 10 | 0.000972s | 0.000951s | 0.000967s | byte equality observed |
| mp_nth_element.test | 10 | 0.000960s | 0.000948s | 0.000968s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000961s | 0.000975s | 0.000948s | byte equality observed |
| mp_or.test | 10 | 0.000957s | 0.000955s | 0.000964s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000982s | 0.000965s | 0.000980s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000972s | 0.000973s | 0.000969s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000984s | 0.000993s | 0.000980s | byte equality observed |
| mp_partition.test | 10 | 0.000992s | 0.000967s | 0.000975s | byte equality observed |
| mp_partition_q.test | 10 | 0.000994s | 0.000974s | 0.000964s | byte equality observed |
| mp_plus.test | 10 | 0.000960s | 0.000989s | 0.000973s | byte equality observed |
| mp_pop_back.test | 10 | 0.001024s | 0.001001s | 0.000968s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000467s | 0.000468s | 0.000971s | byte equality observed |
| mp_pop_front.test | 10 | 0.000986s | 0.000988s | 0.000958s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000463s | 0.000466s | 0.000986s | byte equality observed |
| mp_power_set.test | 10 | 0.000967s | 0.000967s | 0.000975s | byte equality observed |
| mp_product.test | 10 | 0.000974s | 0.001006s | 0.000972s | byte equality observed |
| mp_push_back.test | 10 | 0.000973s | 0.000995s | 0.001002s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000461s | 0.000456s | 0.000954s | byte equality observed |
| mp_push_front.test | 10 | 0.000980s | 0.000986s | 0.000971s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000469s | 0.000459s | 0.000975s | byte equality observed |
| mp_quote.test | 10 | 0.000975s | 0.001023s | 0.000977s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000967s | 0.000974s | 0.000973s | byte equality observed |
| mp_remove.test | 10 | 0.000962s | 0.000993s | 0.000959s | byte equality observed |
| mp_remove_if.test | 10 | 0.000979s | 0.000994s | 0.000980s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000975s | 0.000985s | 0.000983s | byte equality observed |
| mp_rename.test | 10 | 0.000980s | 0.000972s | 0.000983s | byte equality observed |
| mp_rename_2.test | 10 | 0.000467s | 0.000467s | 0.000962s | byte equality observed |
| mp_rename_v.test | 10 | 0.000464s | 0.000465s | 0.000976s | byte equality observed |
| mp_repeat.test | 10 | 0.001012s | 0.001017s | 0.000970s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000460s | 0.000461s | 0.000961s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000966s | 0.000966s | 0.000999s | byte equality observed |
| mp_replace.test | 10 | 0.000948s | 0.000981s | 0.000966s | byte equality observed |
| mp_replace_at.test | 10 | 0.000959s | 0.000992s | 0.000994s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000959s | 0.001000s | 0.001024s | byte equality observed |
| mp_replace_front.test | 10 | 0.000986s | 0.000988s | 0.000964s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000459s | 0.000466s | 0.000991s | byte equality observed |
| mp_replace_if.test | 10 | 0.000964s | 0.000981s | 0.000994s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000967s | 0.000995s | 0.000966s | byte equality observed |
| mp_replace_second.test | 10 | 0.000997s | 0.001003s | 0.000967s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000461s | 0.000458s | 0.000958s | byte equality observed |
| mp_replace_third.test | 10 | 0.000990s | 0.000983s | 0.000971s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000460s | 0.000468s | 0.000943s | byte equality observed |
| mp_reverse.test | 10 | 0.000974s | 0.000994s | 0.000986s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001014s | 0.000974s | 0.000960s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000977s | 0.001036s | 0.000967s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000968s | 0.000990s | 0.000969s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000965s | 0.000975s | 0.000967s | byte equality observed |
| mp_same.test | 10 | 0.000971s | 0.000982s | 0.000965s | byte equality observed |
| mp_second.test | 10 | 0.000976s | 0.000987s | 0.000996s | byte equality observed |
| mp_second_2.test | 10 | 0.000457s | 0.000464s | 0.000937s | byte equality observed |
| mp_set_contains.test | 10 | 0.000972s | 0.001003s | 0.000971s | byte equality observed |
| mp_set_difference.test | 10 | 0.000952s | 0.000970s | 0.000966s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000971s | 0.000968s | 0.000990s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000966s | 0.001032s | 0.001023s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000977s | 0.000979s | 0.000991s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000961s | 0.000964s | 0.000989s | byte equality observed |
| mp_set_push_front.test | 10 | 0.001002s | 0.001016s | 0.000989s | byte equality observed |
| mp_set_union.test | 10 | 0.000962s | 0.000973s | 0.000999s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000973s | 0.000951s | 0.000967s | byte equality observed |
| mp_similar.test | 10 | 0.000969s | 0.000975s | 0.000987s | byte equality observed |
| mp_size.test | 10 | 0.000990s | 0.001018s | 0.000966s | byte equality observed |
| mp_size_2.test | 10 | 0.000458s | 0.000465s | 0.000942s | byte equality observed |
| mp_slice.test | 10 | 0.000997s | 0.001012s | 0.000970s | byte equality observed |
| mp_slice_2.test | 10 | 0.000466s | 0.000468s | 0.000964s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000979s | 0.000970s | 0.000997s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000969s | 0.000976s | 0.001010s | byte equality observed |
| mp_sort.test | 10 | 0.000962s | 0.000977s | 0.000983s | byte equality observed |
| mp_sort_q.test | 10 | 0.000968s | 0.000956s | 0.001014s | byte equality observed |
| mp_split.test | 10 | 0.000988s | 0.000968s | 0.000985s | byte equality observed |
| mp_starts_with.test | 10 | 0.000981s | 0.000981s | 0.000969s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000967s | 0.000967s | 0.000993s | byte equality observed |
| mp_take.test | 10 | 0.001005s | 0.000985s | 0.000995s | byte equality observed |
| mp_take_2.test | 10 | 0.000460s | 0.000474s | 0.000949s | byte equality observed |
| mp_third.test | 10 | 0.000989s | 0.001005s | 0.000985s | byte equality observed |
| mp_third_2.test | 10 | 0.000463s | 0.000453s | 0.000952s | byte equality observed |
| mp_transform.test | 10 | 0.000978s | 0.000998s | 0.000974s | byte equality observed |
| mp_transform_2.test | 10 | 0.000952s | 0.000936s | 0.000964s | byte equality observed |
| mp_transform_front.test | 10 | 0.000983s | 0.001000s | 0.000983s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000463s | 0.000463s | 0.000955s | byte equality observed |
| mp_transform_if.test | 10 | 0.000986s | 0.001011s | 0.000980s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000970s | 0.000984s | 0.000998s | byte equality observed |
| mp_transform_q.test | 10 | 0.000997s | 0.000994s | 0.000979s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000975s | 0.001003s | 0.000995s | byte equality observed |
| mp_transform_second.test | 10 | 0.000978s | 0.000993s | 0.000991s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000469s | 0.000465s | 0.000967s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000980s | 0.000970s | 0.000960s | byte equality observed |
| mp_transform_third.test | 10 | 0.000971s | 0.000966s | 0.000969s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000465s | 0.000459s | 0.000957s | byte equality observed |
| mp_unique.test | 10 | 0.000969s | 0.000994s | 0.000991s | byte equality observed |
| mp_unique_if.test | 10 | 0.000971s | 0.000999s | 0.000984s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000988s | 0.001018s | 0.000989s | byte equality observed |
| mp_valid.test | 10 | 0.000968s | 0.000973s | 0.001000s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000987s | 0.000978s | 0.000970s | byte equality observed |
| mp_value.test | 10 | 0.000465s | 0.000464s | 0.000964s | byte equality observed |
| mp_with_index.test | 10 | 0.001321s | 0.001295s | 0.001228s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000456s | 0.000452s | 0.000974s | byte equality observed |
| mpl.test | 10 | 0.000988s | 0.000986s | 0.000977s | byte equality observed |
| mpl_list.test | 10 | 0.000964s | 0.000992s | 0.000958s | byte equality observed |
| mpl_tuple.test | 10 | 0.000979s | 0.000994s | 0.000966s | byte equality observed |
| mpl_version.test | 10 | 0.000971s | 0.000990s | 0.000980s | byte equality observed |
| set_version.test | 10 | 0.000990s | 0.000960s | 0.000965s | byte equality observed |
| tuple_apply.test | 10 | 0.000994s | 0.000965s | 0.000969s | byte equality observed |
| tuple_for_each.test | 10 | 0.000974s | 0.000978s | 0.000964s | byte equality observed |
| tuple_transform.test | 10 | 0.000975s | 0.000973s | 0.000972s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000986s | 0.000985s | 0.001007s | byte equality observed |
| tuple_version.test | 10 | 0.000980s | 0.000961s | 0.000974s | byte equality observed |
| utility_version.test | 10 | 0.000994s | 0.000964s | 0.000987s | byte equality observed |
| version.test | 10 | 0.000973s | 0.000968s | 0.000987s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
