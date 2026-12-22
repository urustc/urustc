# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.355818 | 0.722424 | 1.046280 | 0.001528 | 0.001441 | 0.001497 |
| any.test | RUN | 0.339916 | 0.690460 | 0.996592 | 0.001532 | 0.001601 | 0.001628 |
| clear.test | RUN | 0.251050 | 0.641316 | 0.771103 | 0.001602 | 0.001716 | 0.001658 |
| copy.test | RUN | 0.215443 | 0.484452 | 0.644922 | 0.001596 | 0.001608 | 0.001377 |
| count.test | RUN | 0.236808 | 0.533401 | 0.718858 | 0.001594 | 0.001699 | 0.001388 |
| count_if.test | RUN | 0.225470 | 0.500335 | 0.662927 | 0.001559 | 0.001648 | 0.001417 |
| erase.test | RUN | 0.313459 | 0.861864 | 1.076546 | 0.001632 | 0.001598 | 0.001330 |
| erase_key.test | RUN | 0.314633 | 0.852366 | 1.019208 | 0.001566 | 0.001590 | 0.001666 |
| filter.test | RUN | 0.279504 | 0.722743 | 0.905355 | 0.001746 | 0.001774 | 0.001718 |
| filter_if.test | RUN | 0.315243 | 0.858723 | 1.064012 | 0.001541 | 0.001608 | 0.001759 |
| find.test | RUN | 0.269388 | 0.588837 | 0.827183 | 0.001635 | 0.001631 | 0.001449 |
| find_if.test | RUN | 0.258942 | 0.543203 | 0.764739 | 0.001572 | 0.001715 | 0.001629 |
| fold.test | RUN | 0.285319 | 0.659212 | 0.912652 | 0.001848 | 0.001793 | 0.001597 |
| for_each.test | RUN | 0.252474 | 0.609843 | 0.800429 | 0.001383 | 0.001741 | 0.001713 |
| insert.test | RUN | 0.372994 | 1.085707 | 1.293838 | 0.001697 | 0.001766 | 0.001572 |
| insert_range.test | RUN | 0.367124 | 1.065132 | 1.309339 | 0.001548 | 0.001361 | 0.001564 |
| iter_fold.test | RUN | 0.435997 | 1.026602 | 1.519466 | 0.001728 | 0.001857 | 0.001772 |
| move.test | RUN | 0.218206 | 0.490136 | 0.666438 | 0.001724 | 0.001716 | 0.001291 |
| none.test | RUN | 0.364019 | 0.716359 | 1.025860 | 0.001317 | 0.001646 | 0.001675 |
| pop_back.test | RUN | 0.338554 | 0.925529 | 1.159603 | 0.001606 | 0.001604 | 0.001777 |
| pop_front.test | RUN | 0.296427 | 0.749154 | 0.930727 | 0.001828 | 0.001783 | 0.001627 |
| push_back.test | RUN | 0.383460 | 1.089634 | 1.262498 | 0.001746 | 0.001782 | 0.001794 |
| push_front.test | RUN | 0.346519 | 0.903904 | 1.067876 | 0.001806 | 0.001670 | 0.001724 |
| remove.test | RUN | 0.372961 | 1.003769 | 1.277746 | 0.001479 | 0.001604 | 0.001410 |
| remove_if.test | RUN | 0.314801 | 0.845877 | 1.068008 | 0.001760 | 0.001428 | 0.001485 |
| replace.test | RUN | 0.298095 | 0.827231 | 1.002029 | 0.001643 | 0.001820 | 0.001742 |
| replace_if.test | RUN | 0.298748 | 0.837799 | 0.977485 | 0.001820 | 0.001736 | 0.001780 |
| reverse_fold.test | RUN | 0.471252 | 1.162010 | 1.718258 | 0.001727 | 0.001544 | 0.001634 |
| reverse_iter_fold.test | RUN | 0.492201 | 1.212588 | 1.779148 | 0.001804 | 0.001678 | 0.001486 |
| reverse.test | RUN | 0.304922 | 0.838301 | 0.980858 | 0.001736 | 0.001827 | 0.001537 |
| segmented_for_each.test | RUN | 0.504263 | 1.613193 | 2.040493 | 0.001577 | 0.001789 | 0.001565 |
| segmented_find.test | RUN | 0.314589 | 0.842113 | 1.158376 | 0.001492 | 0.001754 | 0.001390 |
| segmented_find_if.test | RUN | 0.332873 | 0.872216 | 1.159091 | 0.001709 | 0.001731 | 0.001310 |
| segmented_fold.test | RUN | 0.403698 | 1.108269 | 1.479300 | 0.001779 | 0.001688 | 0.001670 |
| transform.test | RUN | 0.314634 | 0.894936 | 1.072778 | 0.001557 | 0.001689 | 0.001639 |
| join.test | RUN | 0.241499 | 0.568881 | 0.752775 | 0.001670 | 0.001722 | 0.001714 |
| zip.test | RUN | 0.395631 | 1.044758 | 1.423222 | 0.001745 | 0.001836 | 0.001818 |
| zip2.test | RUN | 0.399910 | 1.016309 | 1.379056 | 0.001632 | 0.001686 | 0.001393 |
| zip_ignore.test | RUN | 0.306645 | 0.673342 | 0.914438 | 0.001570 | 0.001679 | 0.001544 |
| flatten.test | RUN | 0.283779 | 0.757686 | 0.937685 | 0.001343 | 0.001785 | 0.001597 |
| ticket-5490.test | COMPILE | 0.150093 | 0.321754 | 0.412889 | — | — | — |
| as_deque.test | RUN | 0.287073 | 0.719503 | 0.994136 | 0.001526 | 0.001858 | 0.001696 |
| as_list.test | RUN | 0.325436 | 0.893151 | 1.074094 | 0.001542 | 0.001626 | 0.001388 |
| as_map.test | RUN | 0.325566 | 0.871809 | 1.072376 | 0.001302 | 0.001663 | 0.001736 |
| as_map_assoc.test | RUN | 0.314530 | 0.824209 | 0.990712 | 0.001584 | 0.001772 | 0.001764 |
| as_set.test | RUN | 0.356113 | 1.003741 | 1.265176 | 0.001495 | 0.001476 | 0.001517 |
| as_vector.test | RUN | 0.321172 | 0.897357 | 1.065530 | 0.001539 | 0.001594 | 0.001548 |
| boost_tuple.test | RUN | 0.327553 | 0.898647 | 1.089338 | 0.001540 | 0.001618 | 0.001309 |
| boost_tuple_iterator.test | RUN | 0.222480 | 0.544345 | 0.674424 | 0.001540 | 0.001646 | 0.001369 |
| cons.test | RUN | 0.409401 | 1.018026 | 1.296337 | 0.001552 | 0.001744 | 0.001746 |
| convert_boost_tuple.test | RUN | 0.257623 | 0.785668 | 0.854574 | 0.001609 | 0.001639 | 0.001516 |
| convert_deque.test | RUN | 0.264490 | 0.766677 | 0.843763 | 0.001486 | 0.001531 | 0.001584 |
| convert_list.test | RUN | 0.259475 | 0.795929 | 0.843585 | 0.001551 | 0.001511 | 0.001300 |
| convert_std_pair.test | RUN | 0.273808 | 0.768236 | 0.870517 | 0.001665 | 0.001594 | 0.001395 |
| convert_std_tuple.test | RUN | 0.261304 | 0.749381 | 0.819329 | 0.001508 | 0.001586 | 0.001743 |
| convert_vector.test | RUN | 0.257954 | 0.752599 | 0.845274 | 0.001574 | 0.001532 | 0.001416 |
| filter_view.test | RUN | 0.317105 | 0.795650 | 1.008123 | 0.001774 | 0.001676 | 0.001684 |
| hash.test | RUN | 0.313329 | 0.717438 | 0.986332 | 0.001669 | 0.001808 | 0.001541 |
| io.test | RUN | 0.337062 | 1.005489 | 1.145514 | 0.001405 | 0.002051 | 0.001956 |
| iterator_range.test | RUN | 0.302248 | 0.771785 | 0.946338 | 0.001664 | 0.001857 | 0.001685 |
| joint_view.test | RUN | 0.390797 | 1.252167 | 1.398749 | 0.001830 | 0.001618 | 0.001720 |
| list_comparison.test | RUN | 0.229939 | 0.525456 | 0.701094 | 0.001726 | 0.001764 | 0.001218 |
| list_construction.test | RUN | 0.227908 | 0.520930 | 0.685148 | 0.001573 | 0.001646 | 0.001129 |
| list_copy.test | RUN | 0.330599 | 0.947067 | 1.162302 | 0.001660 | 0.001592 | 0.001742 |
| list_iterator.test | RUN | 0.219246 | 0.547931 | 0.650288 | 0.001615 | 0.001495 | 0.001608 |
| list_hash.test | RUN | 0.307523 | 0.994740 | 0.966653 | 0.001472 | 0.001749 | 0.001690 |
| list_make.test | RUN | 0.242227 | 0.582766 | 0.745237 | 0.001767 | 0.001620 | 0.001602 |
| list_misc.test | RUN | 0.300019 | 0.672652 | 0.873114 | 0.001327 | 0.001807 | 0.001661 |
| list_mutate.test | RUN | 0.216896 | 0.454990 | 0.632458 | 0.001672 | 0.001625 | 0.001405 |
| list_nest.test | RUN | 0.400620 | 1.285233 | 1.616407 | 0.001507 | 0.001440 | 0.001426 |
| list_tie.test | RUN | 0.224316 | 0.511769 | 0.652992 | 0.001604 | 0.001787 | 0.001585 |
| list_value_at.test | RUN | 0.216490 | 0.496007 | 0.614205 | 0.001613 | 0.001628 | 0.001653 |
| deque_comparison.test | RUN | 0.222816 | 0.561598 | 0.729660 | 0.001469 | 0.001362 | 0.001429 |
| deque_construction.test | RUN | 0.233280 | 0.512097 | 0.679964 | 0.001753 | 0.001738 | 0.001652 |
| deque_copy.test | RUN | 0.326968 | 0.876863 | 1.074174 | 0.001370 | 0.001498 | 0.001583 |
| deque_iterator.test | RUN | 0.224269 | 0.545118 | 0.687613 | 0.001662 | 0.001628 | 0.001720 |
| deque_hash.test | RUN | 0.308429 | 0.963891 | 0.962329 | 0.001545 | 0.001738 | 0.001376 |
| deque_is_constructible.test | COMPILE | 0.119129 | 0.253401 | 0.316312 | — | — | — |
| deque_make.test | RUN | 0.231474 | 0.528712 | 0.698174 | 0.001605 | 0.001667 | 0.001713 |
| deque_misc.test | RUN | 0.295418 | 0.681198 | 0.871640 | 0.001516 | 0.001602 | 0.001514 |
| deque_move.test | RUN | 0.233278 | 0.562678 | 0.674277 | 0.001510 | 0.001748 | 0.001504 |
| deque_mutate.test | RUN | 0.208208 | 0.449942 | 0.605599 | 0.001773 | 0.001653 | 0.001518 |
| deque_nest.test | RUN | 0.599182 | 2.046744 | 2.585359 | 0.001809 | 0.001466 | 0.001582 |
| deque_tie.test | RUN | 0.226827 | 0.474317 | 0.644951 | 0.001624 | 0.001704 | 0.001560 |
| deque_value_at.test | RUN | 0.213062 | 0.492789 | 0.652081 | 0.001610 | 0.001748 | 0.001648 |
| front_extended_deque.test | RUN | 0.303383 | 0.697280 | 0.926184 | 0.001734 | 0.001738 | 0.001676 |
| back_extended_deque.test | RUN | 0.306367 | 0.692203 | 0.912278 | 0.001681 | 0.001622 | 0.001493 |
| make_list.test | RUN | 0.242855 | 0.606521 | 0.755086 | 0.001621 | 0.001634 | 0.001659 |
| make_vector.test | RUN | 0.242823 | 0.569765 | 0.692918 | 0.001567 | 0.001780 | 0.001639 |
| map.test | RUN | 0.331089 | 0.848263 | 1.028161 | 0.001776 | 0.001797 | 0.001678 |
| map_comparison.test | RUN | 0.234730 | 0.558702 | 0.711138 | 0.001582 | 0.001810 | 0.001618 |
| map_construction.test | RUN | 0.232835 | 0.537083 | 0.678799 | 0.001606 | 0.001496 | 0.001624 |
| map_copy.test | RUN | 0.281888 | 0.699318 | 0.848250 | 0.001646 | 0.001697 | 0.001760 |
| map_misc.test | RUN | 0.294817 | 0.676294 | 0.871336 | 0.001589 | 0.001691 | 0.001373 |
| map_move.test | RUN | 0.237533 | 0.569200 | 0.691280 | 0.001520 | 0.001496 | 0.001616 |
| map_mutate.test | RUN | 0.214333 | 0.472942 | 0.609438 | 0.001485 | 0.001624 | 0.001477 |
| map_tie.test | RUN | 0.219653 | 0.478102 | 0.624470 | 0.001624 | 0.001743 | 0.001620 |
| nil.test | RUN | 0.150781 | 0.326241 | 0.408807 | 0.001798 | 0.001721 | 0.001691 |
| nview.test | RUN | 0.290216 | 0.681680 | 0.920265 | 0.001671 | 0.001734 | 0.001701 |
| reverse_view.test | RUN | 0.394688 | 1.093021 | 1.291661 | 0.001746 | 0.001728 | 0.001723 |
| segmented_iterator_range.test | RUN | 0.454328 | 1.301970 | 1.610144 | 0.001772 | 0.001695 | 0.001788 |
| set.test | RUN | 0.290840 | 0.760576 | 0.925441 | 0.001477 | 0.001740 | 0.001718 |
| single_view.test | RUN | 0.265304 | 0.694791 | 0.807601 | 0.001757 | 0.001752 | 0.001501 |
| std_pair.test | RUN | 0.338526 | 0.871187 | 1.056776 | 0.001664 | 0.001637 | 0.001444 |
| boost_array.test | RUN | 0.281974 | 0.628417 | 0.797337 | 0.001702 | 0.001580 | 0.001638 |
| array.test | RUN | 0.279308 | 0.605236 | 0.776330 | 0.001538 | 0.001551 | 0.001658 |
| std_array.test | RUN | 0.279232 | 0.618146 | 0.798339 | 0.001704 | 0.001692 | 0.001626 |
| tuple_comparison.test | RUN | 0.246441 | 0.575829 | 0.731604 | 0.001750 | 0.001746 | 0.001586 |
| tuple_construction.test | RUN | 0.248266 | 0.581145 | 0.724143 | 0.001729 | 0.001619 | 0.001365 |
| tuple_conversion.test | RUN | 0.524162 | 1.751839 | 2.385643 | 0.001503 | 0.001802 | 0.001663 |
| tuple_copy.test | RUN | 0.355737 | 1.018050 | 1.286796 | 0.001674 | 0.001570 | 0.001521 |
| tuple_element.test | RUN | 0.234980 | 0.500193 | 0.679230 | 0.001565 | 0.001802 | 0.001532 |
| tuple_make.test | RUN | 0.252892 | 0.597960 | 0.743360 | 0.001678 | 0.001720 | 0.001144 |
| tuple_misc.test | RUN | 0.315834 | 0.732625 | 0.923331 | 0.001735 | 0.001813 | 0.001672 |
| tuple_mutate.test | RUN | 0.221697 | 0.480543 | 0.660325 | 0.001750 | 0.001660 | 0.001692 |
| tuple_nest.test | RUN | 0.826599 | 3.591766 | 4.529401 | 0.001515 | 0.001735 | 0.001531 |
| tuple_hash.test | RUN | 0.316863 | 0.994734 | 0.978830 | 0.001645 | 0.001758 | 0.001587 |
| tuple_tie.test | RUN | 0.234029 | 0.537765 | 0.745211 | 0.001628 | 0.001656 | 0.001623 |
| tuple_traits__maybe_variadic.test | RUN | 0.262608 | 0.677475 | 0.777562 | 0.001540 | 0.001793 | 0.001189 |
| tuple_traits__no_variadic.test | RUN | 0.277433 | 0.675533 | 0.818630 | 0.001601 | 0.001812 | 0.001661 |
| transform_view.test | RUN | 0.384270 | 1.107607 | 1.309741 | 0.001580 | 0.001485 | 0.001611 |
| identity_view.test | RUN | 0.361906 | 1.016991 | 1.203930 | 0.001592 | 0.001387 | 0.001648 |
| vector_comparison.test | RUN | 0.238901 | 0.571098 | 0.687463 | 0.001524 | 0.001396 | 0.001639 |
| vector_construction.test | RUN | 0.240203 | 0.513309 | 0.665469 | 0.001592 | 0.001689 | 0.001707 |
| vector_conversion.test | RUN | 0.617214 | 2.339093 | 3.131230 | 0.001764 | 0.001806 | 0.001680 |
| vector_copy.test | RUN | 0.338550 | 1.018413 | 1.272597 | 0.001614 | 0.001745 | 0.001331 |
| vector_iterator.test | RUN | 0.224760 | 0.535070 | 0.630146 | 0.001856 | 0.001789 | 0.001569 |
| vector_make.test | RUN | 0.248665 | 0.575163 | 0.693543 | 0.001591 | 0.001687 | 0.001559 |
| vector_misc.test | RUN | 0.294816 | 0.679681 | 0.866819 | 0.001303 | 0.001558 | 0.001407 |
| vector_move.test | RUN | 0.233430 | 0.603712 | 0.706306 | 0.001452 | 0.001664 | 0.001334 |
| vector_mutate.test | RUN | 0.210884 | 0.464118 | 0.598244 | 0.001557 | 0.001547 | 0.001454 |
| vector_n.test | RUN | 0.259489 | 0.580504 | 0.851968 | 0.001881 | 0.001750 | 0.001622 |
| vector_nest.test | RUN | 0.893498 | 3.568630 | 4.457731 | 0.001778 | 0.001743 | 0.001682 |
| vector_hash.test | RUN | 0.309732 | 0.986209 | 0.917155 | 0.001755 | 0.001591 | 0.001704 |
| vector_tie.test | RUN | 0.225568 | 0.523913 | 0.705924 | 0.001685 | 0.001805 | 0.001649 |
| vector_traits__maybe_variadic.test | RUN | 0.260841 | 0.571217 | 0.682798 | 0.001836 | 0.001754 | 0.001630 |
| vector_traits__no_variadic.test | RUN | 0.266562 | 0.614018 | 0.717921 | 0.001582 | 0.001738 | 0.001716 |
| vector_value_at.test | RUN | 0.223684 | 0.454971 | 0.669275 | 0.001471 | 0.001793 | 0.001569 |
| zip_view.test | RUN | 0.462527 | 1.136666 | 1.562191 | 0.001585 | 0.001812 | 0.001392 |
| zip_view2.test | RUN | 0.366547 | 0.950371 | 1.209764 | 0.001617 | 0.001622 | 0.001425 |
| zip_view_ignore.test | RUN | 0.338703 | 0.821609 | 1.106310 | 0.001503 | 0.001773 | 0.001379 |
| repetitive_view.test | RUN | 0.564377 | 1.490590 | 2.071077 | 0.001440 | 0.001822 | 0.001718 |
| deduce_sequence.test | RUN | 0.275524 | 0.634068 | 0.838031 | 0.001759 | 0.001746 | 0.001675 |
| adapt_adt_named.test | RUN | 0.323849 | 0.881841 | 1.036775 | 0.001657 | 0.001870 | 0.001663 |
| adapt_adt_named_empty.test | RUN | 0.287150 | 0.706779 | 0.847258 | 0.001580 | 0.001816 | 0.001756 |
| adapt_adt.test | RUN | 0.365867 | 1.145123 | 1.244838 | 0.001810 | 0.001769 | 0.001772 |
| adapt_adt_empty.test | RUN | 0.284121 | 0.697113 | 0.846949 | 0.001561 | 0.001699 | 0.001674 |
| adapt_assoc_adt_named.test | RUN | 0.370621 | 0.926956 | 1.141188 | 0.001778 | 0.001760 | 0.001458 |
| adapt_assoc_adt_named_empty.test | RUN | 0.285351 | 0.695779 | 0.873573 | 0.001726 | 0.001520 | 0.001609 |
| adapt_assoc_adt.test | RUN | 0.376422 | 0.958257 | 1.174123 | 0.001719 | 0.001814 | 0.001652 |
| adapt_assoc_adt_empty.test | RUN | 0.283546 | 0.696925 | 0.865801 | 0.001785 | 0.001734 | 0.001459 |
| adapt_assoc_struct_named.test | RUN | 0.353594 | 0.904194 | 1.105310 | 0.001628 | 0.001850 | 0.001790 |
| adapt_assoc_struct_named_empty.test | RUN | 0.290123 | 0.715490 | 0.874830 | 0.001413 | 0.001640 | 0.001750 |
| adapt_assoc_struct.test | RUN | 0.335897 | 0.861946 | 1.036176 | 0.001601 | 0.001636 | 0.001451 |
| adapt_assoc_struct_empty.test | RUN | 0.292874 | 0.686592 | 0.872810 | 0.001551 | 0.001834 | 0.001630 |
| adapt_assoc_tpl_adt.test | RUN | 0.384326 | 0.977892 | 1.204918 | 0.001633 | 0.001772 | 0.001624 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.283944 | 0.707111 | 0.875971 | 0.001518 | 0.001772 | 0.001490 |
| adapt_assoc_tpl_struct.test | RUN | 0.314376 | 0.823660 | 1.015726 | 0.001589 | 0.001528 | 0.001726 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.279741 | 0.708788 | 0.887852 | 0.001459 | 0.001677 | 0.001759 |
| adapt_struct_named.test | RUN | 0.315838 | 0.870270 | 0.995236 | 0.001670 | 0.001520 | 0.001379 |
| adapt_struct_named_empty.test | RUN | 0.283768 | 0.731154 | 0.852803 | 0.001590 | 0.001690 | 0.001707 |
| adapt_struct.test | RUN | 0.350517 | 0.972603 | 1.147415 | 0.001798 | 0.001900 | 0.001737 |
| adapt_struct_empty.test | RUN | 0.279255 | 0.714392 | 0.851837 | 0.001745 | 0.001711 | 0.001704 |
| adapt_tpl_adt.test | RUN | 0.363244 | 1.142840 | 1.209303 | 0.001496 | 0.001732 | 0.001511 |
| adapt_tpl_adt_empty.test | RUN | 0.285558 | 0.708780 | 0.860410 | 0.001594 | 0.001743 | 0.001758 |
| adapt_tpl_struct.test | RUN | 0.298516 | 0.803707 | 0.947579 | 0.001688 | 0.001756 | 0.001686 |
| adapt_tpl_struct_empty.test | RUN | 0.280548 | 0.694924 | 0.893793 | 0.001535 | 0.001800 | 0.001622 |
| adt_attribute_proxy.test | RUN | 0.312384 | 0.714280 | 0.921868 | 0.001658 | 0.001782 | 0.001717 |
| define_struct.test | RUN | 0.375241 | 0.958040 | 1.196283 | 0.001640 | 0.001694 | 0.001734 |
| define_struct_empty.test | RUN | 0.331261 | 0.799616 | 1.003462 | 0.001602 | 0.001696 | 0.001715 |
| define_struct_move.test | RUN | 0.216906 | 0.455995 | 0.615982 | 0.001728 | 0.001760 | 0.001767 |
| define_struct_inline.test | RUN | 0.402700 | 1.173911 | 1.345849 | 0.001656 | 0.001807 | 0.001703 |
| define_struct_inline_empty.test | RUN | 0.338155 | 0.777063 | 1.010713 | 0.001517 | 0.001619 | 0.001689 |
| define_struct_inline_move.test | RUN | 0.218636 | 0.482523 | 0.627872 | 0.001809 | 0.001509 | 0.001630 |
| define_assoc_struct.test | RUN | 0.372192 | 0.931502 | 1.169248 | 0.001566 | 0.001854 | 0.001701 |
| define_assoc_struct_empty.test | RUN | 0.340891 | 0.792542 | 1.014674 | 0.001688 | 0.001788 | 0.001596 |
| define_assoc_struct_move.test | RUN | 0.218553 | 0.437586 | 0.593977 | 0.001698 | 0.001806 | 0.001683 |
| define_tpl_struct.test | RUN | 0.368526 | 0.929191 | 1.146323 | 0.001808 | 0.001677 | 0.001503 |
| define_tpl_struct_empty.test | RUN | 0.342435 | 0.817134 | 1.006945 | 0.001682 | 0.001715 | 0.001666 |
| define_tpl_struct_move.test | RUN | 0.216490 | 0.452018 | 0.615248 | 0.001657 | 0.001554 | 0.001494 |
| define_tpl_struct_inline.test | RUN | 0.378319 | 1.078833 | 1.250848 | 0.001719 | 0.001405 | 0.001452 |
| define_tpl_struct_inline_empty.test | RUN | 0.335639 | 0.783506 | 0.981872 | 0.001615 | 0.001709 | 0.001719 |
| define_tpl_struct_inline_move.test | RUN | 0.223260 | 0.484014 | 0.635762 | 0.001492 | 0.001732 | 0.001562 |
| define_assoc_tpl_struct.test | RUN | 0.371015 | 0.947696 | 1.135286 | 0.001708 | 0.001810 | 0.001628 |
| define_assoc_tpl_struct_empty.test | RUN | 0.335447 | 0.791904 | 0.981371 | 0.001694 | 0.001712 | 0.001697 |
| define_assoc_tpl_struct_move.test | RUN | 0.213445 | 0.470039 | 0.615035 | 0.001552 | 0.001677 | 0.001671 |
| std_tuple.test | RUN | 0.229362 | 0.506255 | 0.666080 | 0.001602 | 0.001539 | 0.001692 |
| std_tuple_iterator.test | RUN | 0.224879 | 0.542110 | 0.671437 | 0.001674 | 0.001694 | 0.001596 |
| ref_vector.test | RUN | 0.254247 | 0.560845 | 0.690523 | 0.001643 | 0.001613 | 0.001737 |
| flatten_view.test | RUN | 0.266308 | 0.677364 | 0.854132 | 0.001477 | 0.001720 | 0.001673 |
| github-159.test | COMPILE | 0.121813 | 0.253189 | 0.314565 | — | — | — |
| github-176.test | RUN | 0.252255 | 0.608873 | 0.719656 | 0.001654 | 0.001659 | 0.001648 |
| size.test | COMPILE | 0.217102 | 0.435722 | 0.552686 | — | — | — |
| fused.test | RUN | 0.297267 | 0.641396 | 0.866983 | 0.001498 | 0.001778 | 0.001706 |
| fused_function_object.test | RUN | 0.224262 | 0.496665 | 0.626695 | 0.001626 | 0.001372 | 0.001601 |
| fused_procedure.test | RUN | 0.285093 | 0.604979 | 0.804837 | 0.001663 | 0.001617 | 0.001463 |
| unfused.test | RUN | 0.227570 | 0.512229 | 0.668795 | 0.001557 | 0.001789 | 0.001588 |
| unfused_typed.test | RUN | 0.232471 | 0.540097 | 0.692614 | 0.001508 | 0.001746 | 0.001666 |
| make_fused.test | RUN | 0.301514 | 0.646809 | 0.811481 | 0.001348 | 0.001596 | 0.001737 |
| make_fused_function_object.test | RUN | 0.226285 | 0.507381 | 0.650490 | 0.001514 | 0.001585 | 0.001429 |
| make_fused_procedure.test | RUN | 0.298333 | 0.614905 | 0.834449 | 0.001718 | 0.001780 | 0.001364 |
| make_unfused.test | RUN | 0.231108 | 0.503223 | 0.634947 | 0.001733 | 0.001799 | 0.001646 |
| invoke.test | RUN | 0.587032 | 1.768336 | 2.208831 | 0.001543 | 0.001663 | 0.001354 |
| invoke_function_object.test | RUN | 0.281311 | 0.647418 | 0.861434 | 0.001669 | 0.001804 | 0.001666 |
| invoke_procedure.test | RUN | 0.479851 | 1.343656 | 1.606070 | 0.001561 | 0.001746 | 0.001545 |
| swap.test | RUN | 0.339945 | 0.841581 | 1.091024 | 0.001690 | 0.001715 | 0.001668 |
| is_sequence.test | COMPILE | 0.058296 | 0.119356 | 0.137252 | — | — | — |
| is_view.test | COMPILE | 0.059022 | 0.124663 | 0.137605 | — | — | — |
| pair_deque.test | COMPILE | 0.124245 | 0.277372 | 0.346491 | — | — | — |
| pair_list.test | COMPILE | 0.123086 | 0.258301 | 0.315924 | — | — | — |
| pair_map.test | COMPILE | 0.123530 | 0.273428 | 0.329419 | — | — | — |
| pair_set.test | COMPILE | 0.129216 | 0.267734 | 0.314583 | — | — | — |
| pair_vector.test | COMPILE | 0.127429 | 0.265053 | 0.321405 | — | — | — |
| pair_nest.test | COMPILE | 0.052379 | 0.111949 | 0.129429 | — | — | — |
| index_sequence.test | COMPILE | 0.045825 | 0.076142 | 0.094532 | — | — | — |
| and.test | COMPILE | 0.034481 | 0.058990 | 0.067107 | — | — | — |
| tag_of.test | COMPILE | 0.058495 | 0.113067 | 0.126827 | — | — | — |
| unused.test | COMPILE | 0.031347 | 0.075247 | 0.074205 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.055654 | 0.091170 | 0.122809 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.038249 | 0.100501 | 0.084182 | — | — | — |
| quick.test | RUN | 0.160476 | 0.370471 | 0.421955 | 0.000513 | 0.001335 | 0.001168 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.003×, 1.003× | 1.000× |
| clang | 1.002× | 1.005×, 0.999× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001027s | 0.001024s | 0.001026s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001002s | 0.000993s | 0.000966s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001014s | 0.001009s | 0.000965s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001014s | 0.001008s | 0.000971s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001009s | 0.001014s | 0.000977s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001001s | 0.000998s | 0.000975s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001004s | 0.001013s | 0.000998s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000977s | 0.000976s | 0.000989s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000991s | 0.001004s | 0.000975s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000980s | 0.000986s | 0.000964s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000999s | 0.001005s | 0.000980s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000976s | 0.000982s | 0.000970s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001008s | 0.001015s | 0.000982s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000987s | 0.001003s | 0.000979s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001011s | 0.001019s | 0.001043s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000987s | 0.000993s | 0.001009s | byte equality observed |
| adapt_struct.test | 10 | 0.001000s | 0.001014s | 0.001013s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000996s | 0.001008s | 0.001011s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000993s | 0.001006s | 0.001004s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000990s | 0.001012s | 0.000982s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000981s | 0.000994s | 0.001010s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000989s | 0.001006s | 0.000995s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000990s | 0.001000s | 0.001013s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001001s | 0.001003s | 0.001015s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000987s | 0.000986s | 0.001004s | byte equality observed |
| all.test | 10 | 0.000972s | 0.000984s | 0.000997s | byte equality observed |
| any.test | 10 | 0.000973s | 0.000990s | 0.000972s | byte equality observed |
| array.test | 10 | 0.000980s | 0.000962s | 0.000974s | byte equality observed |
| as_deque.test | 10 | 0.000960s | 0.000961s | 0.000994s | byte equality observed |
| as_list.test | 10 | 0.001008s | 0.001028s | 0.001007s | byte equality observed |
| as_map.test | 10 | 0.001031s | 0.000999s | 0.001000s | byte equality observed |
| as_map_assoc.test | 10 | 0.001020s | 0.000982s | 0.000975s | byte equality observed |
| as_set.test | 10 | 0.001033s | 0.001007s | 0.001003s | byte equality observed |
| as_vector.test | 10 | 0.001001s | 0.001016s | 0.001012s | byte equality observed |
| back_extended_deque.test | 10 | 0.000965s | 0.000972s | 0.000997s | byte equality observed |
| boost_array.test | 10 | 0.000970s | 0.000989s | 0.000961s | byte equality observed |
| boost_tuple.test | 10 | 0.001003s | 0.001027s | 0.001010s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000983s | 0.000982s | 0.000975s | byte equality observed |
| clear.test | 10 | 0.001006s | 0.001002s | 0.000989s | byte equality observed |
| cons.test | 10 | 0.001022s | 0.001005s | 0.001025s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000978s | 0.000997s | 0.000968s | byte equality observed |
| convert_deque.test | 10 | 0.000997s | 0.000975s | 0.000993s | byte equality observed |
| convert_list.test | 10 | 0.001005s | 0.000990s | 0.000980s | byte equality observed |
| convert_std_pair.test | 10 | 0.001004s | 0.000996s | 0.000996s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000981s | 0.000980s | 0.000985s | byte equality observed |
| convert_vector.test | 10 | 0.000979s | 0.001017s | 0.001008s | byte equality observed |
| copy.test | 10 | 0.000990s | 0.000955s | 0.001001s | byte equality observed |
| count.test | 10 | 0.000974s | 0.001015s | 0.000958s | byte equality observed |
| count_if.test | 10 | 0.000996s | 0.000966s | 0.000985s | byte equality observed |
| deduce_sequence.test | 10 | 0.001017s | 0.000962s | 0.000949s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000989s | 0.000974s | 0.000994s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000994s | 0.000990s | 0.000998s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000960s | 0.000942s | 0.000971s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001001s | 0.001003s | 0.000987s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000989s | 0.001010s | 0.000985s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000968s | 0.000990s | 0.000963s | byte equality observed |
| define_struct.test | 10 | 0.001002s | 0.000997s | 0.001006s | byte equality observed |
| define_struct_empty.test | 10 | 0.000974s | 0.001007s | 0.000977s | byte equality observed |
| define_struct_inline.test | 10 | 0.001018s | 0.001020s | 0.001004s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000991s | 0.001018s | 0.000999s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000980s | 0.000983s | 0.000964s | byte equality observed |
| define_struct_move.test | 10 | 0.000975s | 0.000984s | 0.000987s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001002s | 0.001012s | 0.000990s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000991s | 0.000997s | 0.000996s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000995s | 0.001009s | 0.001014s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000994s | 0.000978s | 0.000998s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000960s | 0.000986s | 0.000962s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000972s | 0.000993s | 0.000976s | byte equality observed |
| deque_comparison.test | 10 | 0.000973s | 0.000985s | 0.001004s | byte equality observed |
| deque_construction.test | 10 | 0.000982s | 0.000989s | 0.000986s | byte equality observed |
| deque_copy.test | 10 | 0.000969s | 0.000995s | 0.000966s | byte equality observed |
| deque_hash.test | 10 | 0.000982s | 0.000993s | 0.000986s | byte equality observed |
| deque_iterator.test | 10 | 0.000983s | 0.000988s | 0.000988s | byte equality observed |
| deque_make.test | 10 | 0.000997s | 0.000985s | 0.000971s | byte equality observed |
| deque_misc.test | 10 | 0.000974s | 0.000978s | 0.000964s | byte equality observed |
| deque_move.test | 10 | 0.000998s | 0.001003s | 0.000981s | byte equality observed |
| deque_mutate.test | 10 | 0.000953s | 0.000950s | 0.000989s | byte equality observed |
| deque_nest.test | 10 | 0.000983s | 0.000989s | 0.000965s | byte equality observed |
| deque_tie.test | 10 | 0.000986s | 0.000951s | 0.000967s | byte equality observed |
| deque_value_at.test | 10 | 0.000971s | 0.000965s | 0.000967s | byte equality observed |
| erase.test | 10 | 0.000991s | 0.001007s | 0.000997s | byte equality observed |
| erase_key.test | 10 | 0.000994s | 0.001028s | 0.001003s | byte equality observed |
| filter.test | 10 | 0.000974s | 0.000999s | 0.000984s | byte equality observed |
| filter_if.test | 10 | 0.000999s | 0.001008s | 0.001018s | byte equality observed |
| filter_view.test | 10 | 0.000986s | 0.001014s | 0.000981s | byte equality observed |
| find.test | 10 | 0.000985s | 0.000992s | 0.000990s | byte equality observed |
| find_if.test | 10 | 0.000982s | 0.000991s | 0.001002s | byte equality observed |
| flatten.test | 10 | 0.000996s | 0.000962s | 0.000974s | byte equality observed |
| flatten_view.test | 10 | 0.000985s | 0.000956s | 0.000981s | byte equality observed |
| fold.test | 10 | 0.000995s | 0.000987s | 0.000986s | byte equality observed |
| for_each.test | 10 | 0.001013s | 0.000980s | 0.000989s | byte equality observed |
| front_extended_deque.test | 10 | 0.000964s | 0.000971s | 0.001000s | byte equality observed |
| fused.test | 10 | 0.000965s | 0.000992s | 0.000976s | byte equality observed |
| fused_function_object.test | 10 | 0.000988s | 0.000972s | 0.000981s | byte equality observed |
| fused_procedure.test | 10 | 0.000952s | 0.000986s | 0.000965s | byte equality observed |
| github-176.test | 10 | 0.000997s | 0.000959s | 0.000987s | byte equality observed |
| hash.test | 10 | 0.000972s | 0.000976s | 0.000968s | byte equality observed |
| identity_view.test | 10 | 0.001008s | 0.001016s | 0.000995s | byte equality observed |
| insert.test | 10 | 0.001013s | 0.000999s | 0.000995s | byte equality observed |
| insert_range.test | 10 | 0.001019s | 0.000998s | 0.001004s | byte equality observed |
| invoke.test | 10 | 0.000974s | 0.000957s | 0.000972s | byte equality observed |
| invoke_function_object.test | 10 | 0.000982s | 0.000968s | 0.000984s | byte equality observed |
| invoke_procedure.test | 10 | 0.000980s | 0.000985s | 0.000976s | byte equality observed |
| io.test | 10 | 0.001111s | 0.001085s | 0.001114s | byte equality observed |
| iter_fold.test | 10 | 0.000998s | 0.000966s | 0.000976s | byte equality observed |
| iterator_range.test | 10 | 0.001014s | 0.001003s | 0.001005s | byte equality observed |
| join.test | 10 | 0.000975s | 0.000986s | 0.000973s | byte equality observed |
| joint_view.test | 10 | 0.001029s | 0.001056s | 0.001028s | byte equality observed |
| list_comparison.test | 10 | 0.000954s | 0.000964s | 0.000968s | byte equality observed |
| list_construction.test | 10 | 0.000960s | 0.000972s | 0.001011s | byte equality observed |
| list_copy.test | 10 | 0.000967s | 0.001004s | 0.000991s | byte equality observed |
| list_hash.test | 10 | 0.000989s | 0.001001s | 0.000968s | byte equality observed |
| list_iterator.test | 10 | 0.000976s | 0.000969s | 0.000977s | byte equality observed |
| list_make.test | 10 | 0.000996s | 0.000989s | 0.000979s | byte equality observed |
| list_misc.test | 10 | 0.001005s | 0.000979s | 0.000980s | byte equality observed |
| list_mutate.test | 10 | 0.000972s | 0.000960s | 0.000981s | byte equality observed |
| list_nest.test | 10 | 0.000979s | 0.000989s | 0.000973s | byte equality observed |
| list_tie.test | 10 | 0.000976s | 0.000998s | 0.000994s | byte equality observed |
| list_value_at.test | 10 | 0.000964s | 0.000961s | 0.000952s | byte equality observed |
| make_fused.test | 10 | 0.000986s | 0.000986s | 0.000968s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000977s | 0.000984s | 0.000966s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000970s | 0.000953s | 0.000991s | byte equality observed |
| make_list.test | 10 | 0.000975s | 0.000969s | 0.000977s | byte equality observed |
| make_unfused.test | 10 | 0.000973s | 0.000986s | 0.000975s | byte equality observed |
| make_vector.test | 10 | 0.000986s | 0.000990s | 0.000958s | byte equality observed |
| map.test | 10 | 0.001006s | 0.001005s | 0.000997s | byte equality observed |
| map_comparison.test | 10 | 0.000981s | 0.000961s | 0.000973s | byte equality observed |
| map_construction.test | 10 | 0.000970s | 0.000968s | 0.000974s | byte equality observed |
| map_copy.test | 10 | 0.000983s | 0.001002s | 0.000969s | byte equality observed |
| map_misc.test | 10 | 0.000967s | 0.000984s | 0.000977s | byte equality observed |
| map_move.test | 10 | 0.000997s | 0.000978s | 0.000995s | byte equality observed |
| map_mutate.test | 10 | 0.000972s | 0.000977s | 0.000988s | byte equality observed |
| map_tie.test | 10 | 0.001012s | 0.000957s | 0.000960s | byte equality observed |
| move.test | 10 | 0.000967s | 0.000989s | 0.001016s | byte equality observed |
| nil.test | 10 | 0.000965s | 0.000953s | 0.000954s | byte equality observed |
| none.test | 10 | 0.000986s | 0.000948s | 0.000973s | byte equality observed |
| nview.test | 10 | 0.000995s | 0.000970s | 0.000982s | byte equality observed |
| pop_back.test | 10 | 0.001023s | 0.001013s | 0.001036s | byte equality observed |
| pop_front.test | 10 | 0.001017s | 0.001028s | 0.001001s | byte equality observed |
| push_back.test | 10 | 0.001030s | 0.001022s | 0.001020s | byte equality observed |
| push_front.test | 10 | 0.001028s | 0.001027s | 0.001013s | byte equality observed |
| quick.test | 10 | 0.000466s | 0.000951s | 0.000932s | byte equality observed |
| ref_vector.test | 10 | 0.000992s | 0.000986s | 0.000981s | byte equality observed |
| remove.test | 10 | 0.001021s | 0.001004s | 0.001005s | byte equality observed |
| remove_if.test | 10 | 0.001017s | 0.000999s | 0.001001s | byte equality observed |
| repetitive_view.test | 10 | 0.000958s | 0.000964s | 0.000996s | byte equality observed |
| replace.test | 10 | 0.000991s | 0.000994s | 0.000993s | byte equality observed |
| replace_if.test | 10 | 0.000997s | 0.000993s | 0.001005s | byte equality observed |
| reverse.test | 10 | 0.000994s | 0.001001s | 0.001003s | byte equality observed |
| reverse_fold.test | 10 | 0.000978s | 0.001005s | 0.001012s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000994s | 0.001011s | 0.001006s | byte equality observed |
| reverse_view.test | 10 | 0.001001s | 0.001025s | 0.001030s | byte equality observed |
| segmented_find.test | 10 | 0.000967s | 0.000987s | 0.000990s | byte equality observed |
| segmented_find_if.test | 10 | 0.001000s | 0.000960s | 0.000954s | byte equality observed |
| segmented_fold.test | 10 | 0.000974s | 0.001005s | 0.000980s | byte equality observed |
| segmented_for_each.test | 10 | 0.001009s | 0.000988s | 0.001013s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000995s | 0.001037s | 0.001023s | byte equality observed |
| set.test | 10 | 0.000997s | 0.001021s | 0.001004s | byte equality observed |
| single_view.test | 10 | 0.000998s | 0.000995s | 0.001024s | byte equality observed |
| std_array.test | 10 | 0.000980s | 0.000979s | 0.000977s | byte equality observed |
| std_pair.test | 10 | 0.001015s | 0.000999s | 0.000997s | byte equality observed |
| std_tuple.test | 10 | 0.000974s | 0.000998s | 0.000995s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000992s | 0.000999s | 0.001005s | byte equality observed |
| swap.test | 10 | 0.000994s | 0.000982s | 0.000989s | byte equality observed |
| transform.test | 10 | 0.000990s | 0.001007s | 0.001002s | byte equality observed |
| transform_view.test | 10 | 0.001028s | 0.001027s | 0.001024s | byte equality observed |
| tuple_comparison.test | 10 | 0.000973s | 0.001011s | 0.000974s | byte equality observed |
| tuple_construction.test | 10 | 0.000989s | 0.000959s | 0.000989s | byte equality observed |
| tuple_conversion.test | 10 | 0.000985s | 0.000992s | 0.000997s | byte equality observed |
| tuple_copy.test | 10 | 0.000982s | 0.000978s | 0.000984s | byte equality observed |
| tuple_element.test | 10 | 0.000974s | 0.000965s | 0.000993s | byte equality observed |
| tuple_hash.test | 10 | 0.000972s | 0.000987s | 0.000984s | byte equality observed |
| tuple_make.test | 10 | 0.000982s | 0.000975s | 0.000993s | byte equality observed |
| tuple_misc.test | 10 | 0.000974s | 0.000977s | 0.001010s | byte equality observed |
| tuple_mutate.test | 10 | 0.000961s | 0.000984s | 0.000957s | byte equality observed |
| tuple_nest.test | 10 | 0.000988s | 0.000962s | 0.000977s | byte equality observed |
| tuple_tie.test | 10 | 0.000957s | 0.000972s | 0.000973s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000954s | 0.000970s | 0.000981s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000959s | 0.000980s | 0.000992s | byte equality observed |
| unfused.test | 10 | 0.000971s | 0.000964s | 0.000961s | byte equality observed |
| unfused_typed.test | 10 | 0.000991s | 0.000994s | 0.000989s | byte equality observed |
| vector_comparison.test | 10 | 0.000977s | 0.000998s | 0.000972s | byte equality observed |
| vector_construction.test | 10 | 0.000978s | 0.000970s | 0.000993s | byte equality observed |
| vector_conversion.test | 10 | 0.000988s | 0.000992s | 0.001001s | byte equality observed |
| vector_copy.test | 10 | 0.001008s | 0.000984s | 0.000986s | byte equality observed |
| vector_hash.test | 10 | 0.000995s | 0.000997s | 0.000986s | byte equality observed |
| vector_iterator.test | 10 | 0.000981s | 0.000976s | 0.000962s | byte equality observed |
| vector_make.test | 10 | 0.000990s | 0.000994s | 0.000980s | byte equality observed |
| vector_misc.test | 10 | 0.000979s | 0.000987s | 0.000989s | byte equality observed |
| vector_move.test | 10 | 0.000988s | 0.000991s | 0.000988s | byte equality observed |
| vector_mutate.test | 10 | 0.000972s | 0.000988s | 0.000974s | byte equality observed |
| vector_n.test | 10 | 0.001007s | 0.001002s | 0.001005s | byte equality observed |
| vector_nest.test | 10 | 0.000964s | 0.000986s | 0.000986s | byte equality observed |
| vector_tie.test | 10 | 0.000967s | 0.000979s | 0.000950s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000981s | 0.000978s | 0.000957s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000979s | 0.000989s | 0.000980s | byte equality observed |
| vector_value_at.test | 10 | 0.000963s | 0.000978s | 0.000980s | byte equality observed |
| zip.test | 10 | 0.000960s | 0.000972s | 0.000968s | byte equality observed |
| zip2.test | 10 | 0.000958s | 0.000960s | 0.001027s | byte equality observed |
| zip_ignore.test | 10 | 0.000984s | 0.000994s | 0.001023s | byte equality observed |
| zip_view.test | 10 | 0.000985s | 0.000962s | 0.000963s | byte equality observed |
| zip_view2.test | 10 | 0.000978s | 0.000995s | 0.000985s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000961s | 0.000964s | 0.001001s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
