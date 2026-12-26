# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.405257 | 0.887433 | 1.119075 | 0.001495 | 0.001498 | 0.001576 |
| any.test | RUN | 0.386926 | 0.835412 | 1.044158 | 0.001659 | 0.001419 | 0.001556 |
| clear.test | RUN | 0.286756 | 0.776777 | 0.870561 | 0.001628 | 0.001678 | 0.001762 |
| copy.test | RUN | 0.240778 | 0.574416 | 0.696016 | 0.001518 | 0.001813 | 0.001607 |
| count.test | RUN | 0.264352 | 0.634532 | 0.789576 | 0.001729 | 0.001740 | 0.001612 |
| count_if.test | RUN | 0.251276 | 0.592689 | 0.720345 | 0.001583 | 0.001830 | 0.001572 |
| erase.test | RUN | 0.362579 | 1.057995 | 1.181046 | 0.001652 | 0.001817 | 0.001618 |
| erase_key.test | RUN | 0.357096 | 1.055076 | 1.111812 | 0.001614 | 0.001662 | 0.001520 |
| filter.test | RUN | 0.319865 | 0.872256 | 1.008238 | 0.001842 | 0.001748 | 0.001692 |
| filter_if.test | RUN | 0.355132 | 1.034387 | 1.175308 | 0.001501 | 0.001756 | 0.001782 |
| find.test | RUN | 0.303251 | 0.701710 | 0.900603 | 0.001693 | 0.001655 | 0.001639 |
| find_if.test | RUN | 0.292173 | 0.659103 | 0.824226 | 0.001625 | 0.001563 | 0.001776 |
| fold.test | RUN | 0.317367 | 0.808993 | 1.013357 | 0.001681 | 0.001748 | 0.001638 |
| for_each.test | RUN | 0.286315 | 0.742016 | 0.872476 | 0.001706 | 0.001764 | 0.001696 |
| insert.test | RUN | 0.424730 | 1.303678 | 1.439768 | 0.001480 | 0.001648 | 0.001711 |
| insert_range.test | RUN | 0.423185 | 1.313439 | 1.443901 | 0.001550 | 0.001730 | 0.001747 |
| iter_fold.test | RUN | 0.469075 | 1.238222 | 1.695788 | 0.001828 | 0.001808 | 0.001655 |
| move.test | RUN | 0.246261 | 0.592063 | 0.741120 | 0.001653 | 0.001520 | 0.001644 |
| none.test | RUN | 0.390276 | 0.840368 | 1.090145 | 0.001540 | 0.001748 | 0.001530 |
| pop_back.test | RUN | 0.396145 | 1.146174 | 1.264448 | 0.001338 | 0.001892 | 0.001726 |
| pop_front.test | RUN | 0.333185 | 0.929474 | 1.036376 | 0.001804 | 0.001638 | 0.001670 |
| push_back.test | RUN | 0.403751 | 1.326143 | 1.395144 | 0.001700 | 0.001718 | 0.001550 |
| push_front.test | RUN | 0.367204 | 1.099641 | 1.193322 | 0.001608 | 0.001711 | 0.001718 |
| remove.test | RUN | 0.400557 | 1.241742 | 1.380806 | 0.001579 | 0.001497 | 0.001639 |
| remove_if.test | RUN | 0.357951 | 1.034771 | 1.171589 | 0.001764 | 0.001834 | 0.001655 |
| replace.test | RUN | 0.343324 | 1.018626 | 1.105594 | 0.001727 | 0.001712 | 0.001727 |
| replace_if.test | RUN | 0.344982 | 1.019362 | 1.090653 | 0.001828 | 0.001788 | 0.001770 |
| reverse_fold.test | RUN | 0.522782 | 1.373565 | 1.864580 | 0.001628 | 0.001863 | 0.001635 |
| reverse_iter_fold.test | RUN | 0.543976 | 1.419705 | 1.956321 | 0.001757 | 0.001319 | 0.001693 |
| reverse.test | RUN | 0.346048 | 1.041054 | 1.115767 | 0.001576 | 0.001820 | 0.001530 |
| segmented_for_each.test | RUN | 0.567606 | 1.967420 | 2.262249 | 0.001768 | 0.001709 | 0.001509 |
| segmented_find.test | RUN | 0.360053 | 1.017653 | 1.256828 | 0.001462 | 0.001517 | 0.001461 |
| segmented_find_if.test | RUN | 0.367614 | 1.031981 | 1.280010 | 0.001525 | 0.001550 | 0.001737 |
| segmented_fold.test | RUN | 0.439541 | 1.355539 | 1.615344 | 0.001700 | 0.001932 | 0.001737 |
| transform.test | RUN | 0.357511 | 1.102860 | 1.205749 | 0.001699 | 0.001801 | 0.001730 |
| join.test | RUN | 0.265713 | 0.659449 | 0.822783 | 0.001648 | 0.001707 | 0.001701 |
| zip.test | RUN | 0.448966 | 1.239081 | 1.569894 | 0.001646 | 0.001742 | 0.001663 |
| zip2.test | RUN | 0.445586 | 1.184448 | 1.485614 | 0.001615 | 0.001588 | 0.001772 |
| zip_ignore.test | RUN | 0.336660 | 0.843483 | 1.008954 | 0.001662 | 0.001618 | 0.001384 |
| flatten.test | RUN | 0.314036 | 0.911669 | 1.039080 | 0.001595 | 0.001804 | 0.001678 |
| ticket-5490.test | COMPILE | 0.169161 | 0.395799 | 0.465598 | — | — | — |
| as_deque.test | RUN | 0.321647 | 0.869397 | 1.090632 | 0.001701 | 0.001630 | 0.001591 |
| as_list.test | RUN | 0.367884 | 1.068108 | 1.177943 | 0.001878 | 0.001728 | 0.001571 |
| as_map.test | RUN | 0.373308 | 1.069695 | 1.180014 | 0.001542 | 0.001600 | 0.001568 |
| as_map_assoc.test | RUN | 0.348837 | 0.979771 | 1.106238 | 0.001573 | 0.001698 | 0.001658 |
| as_set.test | RUN | 0.415719 | 1.232314 | 1.393995 | 0.001736 | 0.001771 | 0.001642 |
| as_vector.test | RUN | 0.367108 | 1.091390 | 1.221870 | 0.001558 | 0.001481 | 0.001724 |
| boost_tuple.test | RUN | 0.388048 | 1.087036 | 1.219963 | 0.001647 | 0.001648 | 0.001682 |
| boost_tuple_iterator.test | RUN | 0.249893 | 0.635986 | 0.730286 | 0.001726 | 0.001736 | 0.001660 |
| cons.test | RUN | 0.470927 | 1.226948 | 1.411098 | 0.001604 | 0.001688 | 0.001674 |
| convert_boost_tuple.test | RUN | 0.295628 | 0.936710 | 0.928418 | 0.001380 | 0.001643 | 0.001710 |
| convert_deque.test | RUN | 0.306187 | 0.929382 | 0.923879 | 0.001715 | 0.001446 | 0.001228 |
| convert_list.test | RUN | 0.297955 | 0.947560 | 0.941139 | 0.001531 | 0.001314 | 0.001689 |
| convert_std_pair.test | RUN | 0.308810 | 0.939733 | 0.945840 | 0.001798 | 0.001689 | 0.001539 |
| convert_std_tuple.test | RUN | 0.300160 | 0.913711 | 0.922170 | 0.001446 | 0.001456 | 0.001165 |
| convert_vector.test | RUN | 0.296618 | 0.917388 | 0.936044 | 0.001622 | 0.001491 | 0.001716 |
| filter_view.test | RUN | 0.348406 | 0.961826 | 1.108740 | 0.001656 | 0.001571 | 0.001767 |
| hash.test | RUN | 0.355663 | 0.881564 | 1.061645 | 0.001740 | 0.001742 | 0.001717 |
| io.test | RUN | 0.389923 | 1.250717 | 1.280112 | 0.001724 | 0.001825 | 0.002022 |
| iterator_range.test | RUN | 0.338708 | 0.955502 | 1.052011 | 0.001616 | 0.001553 | 0.001595 |
| joint_view.test | RUN | 0.457299 | 1.545757 | 1.606876 | 0.001828 | 0.001852 | 0.001474 |
| list_comparison.test | RUN | 0.258054 | 0.651643 | 0.789198 | 0.001720 | 0.001556 | 0.001379 |
| list_construction.test | RUN | 0.250668 | 0.610419 | 0.542338 | 0.001727 | 0.001832 | 0.001614 |
| list_copy.test | RUN | 0.375018 | 1.124552 | 1.273729 | 0.001631 | 0.001652 | 0.001484 |
| list_iterator.test | RUN | 0.242068 | 0.624748 | 0.723246 | 0.001509 | 0.001630 | 0.001441 |
| list_hash.test | RUN | 0.341463 | 1.275837 | 1.061986 | 0.001703 | 0.001570 | 0.001674 |
| list_make.test | RUN | 0.270422 | 0.689535 | 0.812762 | 0.001892 | 0.001663 | 0.001514 |
| list_misc.test | RUN | 0.349220 | 0.821895 | 0.982983 | 0.001602 | 0.001802 | 0.001626 |
| list_mutate.test | RUN | 0.237609 | 0.527057 | 0.666167 | 0.001634 | 0.001620 | 0.001680 |
| list_nest.test | RUN | 0.462732 | 1.573604 | 1.805158 | 0.001629 | 0.001619 | 0.001574 |
| list_tie.test | RUN | 0.254752 | 0.623482 | 0.751518 | 0.001694 | 0.001798 | 0.001639 |
| list_value_at.test | RUN | 0.250656 | 0.589821 | 0.691574 | 0.001706 | 0.001628 | 0.001693 |
| deque_comparison.test | RUN | 0.249807 | 0.664728 | 0.754064 | 0.001478 | 0.001647 | 0.001523 |
| deque_construction.test | RUN | 0.255762 | 0.618926 | 0.762005 | 0.001709 | 0.001724 | 0.001638 |
| deque_copy.test | RUN | 0.362981 | 1.062072 | 1.191618 | 0.001499 | 0.001540 | 0.001460 |
| deque_iterator.test | RUN | 0.254113 | 0.652568 | 0.741752 | 0.001516 | 0.001653 | 0.001678 |
| deque_hash.test | RUN | 0.354860 | 1.244226 | 1.051489 | 0.001548 | 0.001622 | 0.001596 |
| deque_is_constructible.test | COMPILE | 0.131977 | 0.287576 | 0.339614 | — | — | — |
| deque_make.test | RUN | 0.262671 | 0.659986 | 0.790301 | 0.001564 | 0.001595 | 0.001674 |
| deque_misc.test | RUN | 0.333464 | 0.835381 | 0.953852 | 0.001482 | 0.001623 | 0.001478 |
| deque_move.test | RUN | 0.264921 | 0.654980 | 0.754113 | 0.001450 | 0.001956 | 0.001761 |
| deque_mutate.test | RUN | 0.235499 | 0.550038 | 0.666334 | 0.001517 | 0.001798 | 0.001605 |
| deque_nest.test | RUN | 0.685545 | 2.470624 | 2.861685 | 0.001726 | 0.001673 | 0.001796 |
| deque_tie.test | RUN | 0.244303 | 0.580541 | 0.704693 | 0.001594 | 0.001742 | 0.001535 |
| deque_value_at.test | RUN | 0.241106 | 0.577799 | 0.678329 | 0.001537 | 0.001618 | 0.001569 |
| front_extended_deque.test | RUN | 0.346984 | 0.863716 | 1.008421 | 0.001750 | 0.001705 | 0.001660 |
| back_extended_deque.test | RUN | 0.338229 | 0.839004 | 1.040592 | 0.001483 | 0.001656 | 0.001686 |
| make_list.test | RUN | 0.278007 | 0.683053 | 0.786798 | 0.001534 | 0.001648 | 0.001616 |
| make_vector.test | RUN | 0.263152 | 0.676396 | 0.772087 | 0.001721 | 0.001629 | 0.001727 |
| map.test | RUN | 0.383146 | 1.067299 | 1.151350 | 0.002231 | 0.001792 | 0.001534 |
| map_comparison.test | RUN | 0.263203 | 0.674305 | 0.765488 | 0.001558 | 0.001606 | 0.001608 |
| map_construction.test | RUN | 0.261314 | 0.644868 | 0.775502 | 0.001530 | 0.001639 | 0.001624 |
| map_copy.test | RUN | 0.314411 | 0.816207 | 0.940645 | 0.001687 | 0.001610 | 0.001664 |
| map_misc.test | RUN | 0.327344 | 0.832201 | 0.953557 | 0.001120 | 0.001677 | 0.001421 |
| map_move.test | RUN | 0.265998 | 0.689973 | 0.765718 | 0.001679 | 0.001193 | 0.001730 |
| map_mutate.test | RUN | 0.237398 | 0.566489 | 0.665900 | 0.001574 | 0.001553 | 0.001722 |
| map_tie.test | RUN | 0.242587 | 0.553249 | 0.672853 | 0.001712 | 0.001678 | 0.001684 |
| nil.test | RUN | 0.168294 | 0.377207 | 0.465003 | 0.001210 | 0.001718 | 0.001610 |
| nview.test | RUN | 0.326699 | 0.612040 | 0.989344 | 0.001688 | 0.001686 | 0.001746 |
| reverse_view.test | RUN | 0.440838 | 1.340743 | 1.454389 | 0.001889 | 0.001702 | 0.001490 |
| segmented_iterator_range.test | RUN | 0.489188 | 1.586539 | 1.852534 | 0.001742 | 0.001782 | 0.001759 |
| set.test | RUN | 0.317918 | 0.906437 | 1.036375 | 0.001535 | 0.001744 | 0.001714 |
| single_view.test | RUN | 0.300028 | 0.836217 | 0.933788 | 0.001788 | 0.001772 | 0.001724 |
| std_pair.test | RUN | 0.372998 | 1.073633 | 1.195484 | 0.001790 | 0.001724 | 0.001696 |
| boost_array.test | RUN | 0.309752 | 0.761543 | 0.885227 | 0.001584 | 0.001580 | 0.001671 |
| array.test | RUN | 0.304830 | 0.730124 | 0.881243 | 0.001810 | 0.001656 | 0.001784 |
| std_array.test | RUN | 0.309576 | 0.742532 | 0.861539 | 0.001740 | 0.001675 | 0.001579 |
| tuple_comparison.test | RUN | 0.272890 | 0.701604 | 0.823015 | 0.001660 | 0.001668 | 0.001577 |
| tuple_construction.test | RUN | 0.280756 | 0.699038 | 0.836549 | 0.001549 | 0.001584 | 0.001736 |
| tuple_conversion.test | RUN | 0.579394 | 2.104788 | 2.683034 | 0.001441 | 0.001583 | 0.001539 |
| tuple_copy.test | RUN | 0.402349 | 1.247630 | 1.417730 | 0.001671 | 0.001713 | 0.001756 |
| tuple_element.test | RUN | 0.257492 | 0.614944 | 0.738196 | 0.001558 | 0.001628 | 0.001819 |
| tuple_make.test | RUN | 0.280192 | 0.714214 | 0.816596 | 0.001617 | 0.001639 | 0.001591 |
| tuple_misc.test | RUN | 0.363763 | 0.884840 | 1.029340 | 0.001487 | 0.001781 | 0.001514 |
| tuple_mutate.test | RUN | 0.256943 | 0.576205 | 0.746786 | 0.001815 | 0.001699 | 0.001615 |
| tuple_nest.test | RUN | 0.964367 | 4.250441 | 5.007293 | 0.001640 | 0.001528 | 0.001841 |
| tuple_hash.test | RUN | 0.377843 | 1.249148 | 1.061511 | 0.001778 | 0.001432 | 0.001063 |
| tuple_tie.test | RUN | 0.265852 | 0.666112 | 0.770349 | 0.001844 | 0.001656 | 0.001570 |
| tuple_traits__maybe_variadic.test | RUN | 0.288903 | 0.799973 | 0.838302 | 0.001552 | 0.001576 | 0.001569 |
| tuple_traits__no_variadic.test | RUN | 0.322907 | 0.817948 | 0.903415 | 0.001749 | 0.001786 | 0.001585 |
| transform_view.test | RUN | 0.436749 | 1.374811 | 1.438275 | 0.001824 | 0.001698 | 0.001704 |
| identity_view.test | RUN | 0.419439 | 1.242878 | 1.358142 | 0.001777 | 0.001758 | 0.001872 |
| vector_comparison.test | RUN | 0.264012 | 0.670825 | 0.835827 | 0.001459 | 0.001646 | 0.001676 |
| vector_construction.test | RUN | 0.258021 | 0.618463 | 0.749702 | 0.001567 | 0.001747 | 0.001748 |
| vector_conversion.test | RUN | 0.687352 | 2.800407 | 3.401606 | 0.001740 | 0.001727 | 0.001280 |
| vector_copy.test | RUN | 0.385124 | 1.238576 | 1.380115 | 0.001550 | 0.001438 | 0.001764 |
| vector_iterator.test | RUN | 0.250063 | 0.648923 | 0.743913 | 0.001643 | 0.001584 | 0.001526 |
| vector_make.test | RUN | 0.265444 | 0.686049 | 0.790710 | 0.001708 | 0.001594 | 0.001755 |
| vector_misc.test | RUN | 0.332857 | 0.833269 | 1.004203 | 0.001613 | 0.001656 | 0.001624 |
| vector_move.test | RUN | 0.264235 | 0.716840 | 0.753423 | 0.001588 | 0.001464 | 0.001719 |
| vector_mutate.test | RUN | 0.232209 | 0.559492 | 0.660886 | 0.001583 | 0.001673 | 0.001588 |
| vector_n.test | RUN | 0.285811 | 0.711086 | 0.894848 | 0.001690 | 0.001810 | 0.001805 |
| vector_nest.test | RUN | 0.999590 | 4.488482 | 5.118284 | 0.001817 | 0.001585 | 0.001652 |
| vector_hash.test | RUN | 0.346105 | 1.243504 | 1.033343 | 0.001725 | 0.001628 | 0.001630 |
| vector_tie.test | RUN | 0.246625 | 0.595842 | 0.746321 | 0.001821 | 0.001750 | 0.001496 |
| vector_traits__maybe_variadic.test | RUN | 0.265447 | 0.736119 | 0.756295 | 0.001836 | 0.001732 | 0.001709 |
| vector_traits__no_variadic.test | RUN | 0.288735 | 0.761840 | 0.795817 | 0.001549 | 0.001699 | 0.001494 |
| vector_value_at.test | RUN | 0.242678 | 0.571617 | 0.712848 | 0.001547 | 0.001504 | 0.001434 |
| zip_view.test | RUN | 0.491921 | 1.357769 | 1.787793 | 0.001710 | 0.001486 | 0.001504 |
| zip_view2.test | RUN | 0.391797 | 1.092081 | 1.342993 | 0.001574 | 0.001728 | 0.001510 |
| zip_view_ignore.test | RUN | 0.367285 | 0.974987 | 1.207099 | 0.001492 | 0.001424 | 0.001609 |
| repetitive_view.test | RUN | 0.619370 | 1.785005 | 2.343567 | 0.001652 | 0.001671 | 0.001578 |
| deduce_sequence.test | RUN | 0.308758 | 0.767864 | 0.906620 | 0.001541 | 0.001596 | 0.001678 |
| adapt_adt_named.test | RUN | 0.357664 | 1.078336 | 1.142969 | 0.001592 | 0.001784 | 0.001708 |
| adapt_adt_named_empty.test | RUN | 0.316731 | 0.871662 | 0.975562 | 0.001615 | 0.001660 | 0.001862 |
| adapt_adt.test | RUN | 0.425701 | 1.429449 | 1.395771 | 0.001842 | 0.001825 | 0.001703 |
| adapt_adt_empty.test | RUN | 0.320267 | 0.866637 | 0.956758 | 0.001623 | 0.001778 | 0.001677 |
| adapt_assoc_adt_named.test | RUN | 0.409251 | 1.122308 | 1.266116 | 0.001549 | 0.001795 | 0.001768 |
| adapt_assoc_adt_named_empty.test | RUN | 0.327423 | 0.871281 | 0.958800 | 0.001670 | 0.001677 | 0.001680 |
| adapt_assoc_adt.test | RUN | 0.425372 | 1.162666 | 1.314836 | 0.001488 | 0.001631 | 0.001719 |
| adapt_assoc_adt_empty.test | RUN | 0.319795 | 0.854680 | 0.966022 | 0.001560 | 0.001646 | 0.001706 |
| adapt_assoc_struct_named.test | RUN | 0.402597 | 1.098408 | 1.225099 | 0.001510 | 0.001736 | 0.001616 |
| adapt_assoc_struct_named_empty.test | RUN | 0.324446 | 0.847045 | 0.967609 | 0.001568 | 0.001774 | 0.001708 |
| adapt_assoc_struct.test | RUN | 0.364613 | 1.036297 | 1.168529 | 0.001550 | 0.001767 | 0.001602 |
| adapt_assoc_struct_empty.test | RUN | 0.314947 | 0.865911 | 0.967658 | 0.001739 | 0.001812 | 0.001672 |
| adapt_assoc_tpl_adt.test | RUN | 0.428143 | 1.152610 | 1.375460 | 0.001674 | 0.001776 | 0.001683 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.324327 | 0.743864 | 0.963024 | 0.001652 | 0.001742 | 0.001770 |
| adapt_assoc_tpl_struct.test | RUN | 0.349446 | 1.017115 | 1.134972 | 0.001509 | 0.001760 | 0.001521 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.312493 | 0.861886 | 0.975813 | 0.001532 | 0.001762 | 0.001518 |
| adapt_struct_named.test | RUN | 0.360757 | 1.059881 | 1.154555 | 0.001640 | 0.001658 | 0.001730 |
| adapt_struct_named_empty.test | RUN | 0.316376 | 0.881080 | 0.967086 | 0.001536 | 0.001579 | 0.001666 |
| adapt_struct.test | RUN | 0.397776 | 1.192287 | 1.310689 | 0.001608 | 0.001614 | 0.001698 |
| adapt_struct_empty.test | RUN | 0.316020 | 0.853776 | 0.979937 | 0.001854 | 0.001777 | 0.001712 |
| adapt_tpl_adt.test | RUN | 0.408094 | 1.393655 | 1.360617 | 0.001618 | 0.001777 | 0.001676 |
| adapt_tpl_adt_empty.test | RUN | 0.315639 | 0.880674 | 0.974907 | 0.001776 | 0.001734 | 0.001592 |
| adapt_tpl_struct.test | RUN | 0.335283 | 0.935005 | 1.066738 | 0.001532 | 0.001559 | 0.001506 |
| adapt_tpl_struct_empty.test | RUN | 0.315242 | 0.871063 | 0.975622 | 0.001523 | 0.001860 | 0.001691 |
| adt_attribute_proxy.test | RUN | 0.365109 | 0.861623 | 1.040571 | 0.001675 | 0.001720 | 0.001763 |
| define_struct.test | RUN | 0.430770 | 1.188764 | 1.368131 | 0.001773 | 0.001750 | 0.001754 |
| define_struct_empty.test | RUN | 0.371792 | 0.971419 | 1.124153 | 0.001746 | 0.001590 | 0.001777 |
| define_struct_move.test | RUN | 0.240669 | 0.537682 | 0.661460 | 0.001776 | 0.001615 | 0.001557 |
| define_struct_inline.test | RUN | 0.458867 | 1.420516 | 1.523058 | 0.001496 | 0.001691 | 0.001706 |
| define_struct_inline_empty.test | RUN | 0.373326 | 0.966227 | 1.113378 | 0.001532 | 0.001654 | 0.001742 |
| define_struct_inline_move.test | RUN | 0.247563 | 0.564167 | 0.665617 | 0.001696 | 0.001563 | 0.001866 |
| define_assoc_struct.test | RUN | 0.416271 | 1.137407 | 1.291060 | 0.001710 | 0.001808 | 0.001724 |
| define_assoc_struct_empty.test | RUN | 0.385055 | 0.965815 | 1.137988 | 0.001682 | 0.001675 | 0.001599 |
| define_assoc_struct_move.test | RUN | 0.244130 | 0.543277 | 0.640034 | 0.001687 | 0.001696 | 0.001666 |
| define_tpl_struct.test | RUN | 0.425170 | 1.147279 | 1.290301 | 0.001820 | 0.001719 | 0.001832 |
| define_tpl_struct_empty.test | RUN | 0.376887 | 0.990980 | 1.114106 | 0.001688 | 0.001792 | 0.001501 |
| define_tpl_struct_move.test | RUN | 0.243839 | 0.548687 | 0.667321 | 0.001576 | 0.001637 | 0.001412 |
| define_tpl_struct_inline.test | RUN | 0.434784 | 1.326148 | 1.414954 | 0.001865 | 0.001527 | 0.001743 |
| define_tpl_struct_inline_empty.test | RUN | 0.381752 | 0.978632 | 1.105426 | 0.001726 | 0.001635 | 0.001774 |
| define_tpl_struct_inline_move.test | RUN | 0.248857 | 0.560324 | 0.674385 | 0.001580 | 0.001690 | 0.001455 |
| define_assoc_tpl_struct.test | RUN | 0.417941 | 1.163070 | 1.311898 | 0.001818 | 0.001830 | 0.001629 |
| define_assoc_tpl_struct_empty.test | RUN | 0.384060 | 0.985164 | 1.119215 | 0.001584 | 0.001706 | 0.001486 |
| define_assoc_tpl_struct_move.test | RUN | 0.239727 | 0.559244 | 0.669568 | 0.001654 | 0.001522 | 0.001698 |
| std_tuple.test | RUN | 0.258298 | 0.620729 | 0.739162 | 0.001640 | 0.001585 | 0.001818 |
| std_tuple_iterator.test | RUN | 0.253623 | 0.642282 | 0.740827 | 0.001749 | 0.001576 | 0.001625 |
| ref_vector.test | RUN | 0.280926 | 0.573264 | 0.800627 | 0.001614 | 0.001475 | 0.001728 |
| flatten_view.test | RUN | 0.303820 | 0.662745 | 0.955133 | 0.001457 | 0.001712 | 0.001684 |
| github-159.test | COMPILE | 0.136377 | 0.300771 | 0.358259 | — | — | — |
| github-176.test | RUN | 0.282575 | 0.725944 | 0.812985 | 0.001742 | 0.001553 | 0.001712 |
| size.test | COMPILE | 0.236600 | 0.523315 | 0.623270 | — | — | — |
| fused.test | RUN | 0.331967 | 0.782847 | 0.938113 | 0.001510 | 0.001720 | 0.001699 |
| fused_function_object.test | RUN | 0.250406 | 0.586105 | 0.717218 | 0.001458 | 0.001456 | 0.001614 |
| fused_procedure.test | RUN | 0.326603 | 0.746152 | 0.897015 | 0.001709 | 0.001615 | 0.001750 |
| unfused.test | RUN | 0.239282 | 0.612130 | 0.729354 | 0.001732 | 0.001680 | 0.001610 |
| unfused_typed.test | RUN | 0.264702 | 0.649288 | 0.762054 | 0.001560 | 0.001548 | 0.001667 |
| make_fused.test | RUN | 0.333787 | 0.782320 | 0.951677 | 0.001536 | 0.001668 | 0.001528 |
| make_fused_function_object.test | RUN | 0.258899 | 0.594294 | 0.729764 | 0.001442 | 0.001484 | 0.001765 |
| make_fused_procedure.test | RUN | 0.327014 | 0.733218 | 0.888435 | 0.001715 | 0.001547 | 0.001663 |
| make_unfused.test | RUN | 0.253252 | 0.609578 | 0.731564 | 0.001710 | 0.001713 | 0.001624 |
| invoke.test | RUN | 0.622278 | 2.155979 | 2.485859 | 0.001658 | 0.001530 | 0.001594 |
| invoke_function_object.test | RUN | 0.312733 | 0.770114 | 0.941240 | 0.001796 | 0.001775 | 0.001692 |
| invoke_procedure.test | RUN | 0.511006 | 1.603630 | 1.816747 | 0.001580 | 0.001598 | 0.001745 |
| swap.test | RUN | 0.381443 | 0.988776 | 1.198096 | 0.001699 | 0.001759 | 0.001720 |
| is_sequence.test | COMPILE | 0.063618 | 0.140899 | 0.147526 | — | — | — |
| is_view.test | COMPILE | 0.063602 | 0.141519 | 0.146941 | — | — | — |
| pair_deque.test | COMPILE | 0.130712 | 0.314004 | 0.369534 | — | — | — |
| pair_list.test | COMPILE | 0.138181 | 0.307203 | 0.347460 | — | — | — |
| pair_map.test | COMPILE | 0.140582 | 0.300335 | 0.361372 | — | — | — |
| pair_set.test | COMPILE | 0.143143 | 0.313462 | 0.363018 | — | — | — |
| pair_vector.test | COMPILE | 0.139437 | 0.277221 | 0.354787 | — | — | — |
| pair_nest.test | COMPILE | 0.058233 | 0.128179 | 0.134937 | — | — | — |
| index_sequence.test | COMPILE | 0.048537 | 0.084700 | 0.101975 | — | — | — |
| and.test | COMPILE | 0.036373 | 0.067575 | 0.071941 | — | — | — |
| tag_of.test | COMPILE | 0.063386 | 0.130280 | 0.141536 | — | — | — |
| unused.test | COMPILE | 0.033415 | 0.084252 | 0.084494 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.060787 | 0.137514 | 0.138514 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.039714 | 0.125060 | 0.129758 | — | — | — |
| quick.test | RUN | 0.175803 | 0.404375 | 0.440822 | 0.000741 | 0.001217 | 0.001150 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.995×, 1.007× | 1.004× |
| clang | 0.998× | 1.000×, 0.996× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001069s | 0.001088s | 0.001063s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001072s | 0.001077s | 0.001073s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001062s | 0.001061s | 0.001055s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001060s | 0.001067s | 0.001059s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001068s | 0.001095s | 0.001046s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001066s | 0.001031s | 0.001073s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001050s | 0.001088s | 0.001066s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001047s | 0.001049s | 0.001074s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001070s | 0.001064s | 0.001093s | byte equality observed |
| adapt_assoc_struct_empty.test | 9 | 0.001053s | 0.001060s | 0.001051s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001057s | 0.001051s | 0.001092s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001059s | 0.001036s | 0.001068s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001053s | 0.001031s | 0.001061s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001061s | 0.001072s | 0.001048s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001072s | 0.001089s | 0.001090s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001045s | 0.001062s | 0.001032s | byte equality observed |
| adapt_struct.test | 10 | 0.001079s | 0.001081s | 0.001056s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001066s | 0.001063s | 0.001085s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001053s | 0.001075s | 0.001047s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001061s | 0.001092s | 0.001060s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001058s | 0.001069s | 0.001087s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001053s | 0.001087s | 0.001064s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001065s | 0.001062s | 0.001083s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001051s | 0.001074s | 0.001074s | byte equality observed |
| adt_attribute_proxy.test | 8 | 0.001027s | 0.001050s | 0.001026s | byte equality observed |
| all.test | 9 | 0.001069s | 0.001019s | 0.001049s | byte equality observed |
| any.test | 10 | 0.001046s | 0.001047s | 0.001026s | byte equality observed |
| array.test | 10 | 0.001070s | 0.001050s | 0.001035s | byte equality observed |
| as_deque.test | 10 | 0.001039s | 0.001041s | 0.001037s | byte equality observed |
| as_list.test | 10 | 0.001078s | 0.001097s | 0.001091s | byte equality observed |
| as_map.test | 10 | 0.001084s | 0.001102s | 0.001056s | byte equality observed |
| as_map_assoc.test | 10 | 0.001078s | 0.001052s | 0.001055s | byte equality observed |
| as_set.test | 10 | 0.001102s | 0.001077s | 0.001109s | byte equality observed |
| as_vector.test | 10 | 0.001090s | 0.001097s | 0.001091s | byte equality observed |
| back_extended_deque.test | 10 | 0.001048s | 0.001057s | 0.001072s | byte equality observed |
| boost_array.test | 10 | 0.001091s | 0.001087s | 0.001035s | byte equality observed |
| boost_tuple.test | 10 | 0.001068s | 0.001088s | 0.001095s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001053s | 0.001049s | 0.001044s | byte equality observed |
| clear.test | 10 | 0.001055s | 0.001090s | 0.001074s | byte equality observed |
| cons.test | 10 | 0.001090s | 0.001062s | 0.001106s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001057s | 0.001058s | 0.001055s | byte equality observed |
| convert_deque.test | 10 | 0.001059s | 0.001039s | 0.001046s | byte equality observed |
| convert_list.test | 10 | 0.001078s | 0.001078s | 0.001086s | byte equality observed |
| convert_std_pair.test | 10 | 0.001044s | 0.001074s | 0.001065s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001055s | 0.001042s | 0.001063s | byte equality observed |
| convert_vector.test | 10 | 0.001062s | 0.001088s | 0.001077s | byte equality observed |
| copy.test | 10 | 0.001039s | 0.001081s | 0.001068s | byte equality observed |
| count.test | 10 | 0.001038s | 0.001039s | 0.001036s | byte equality observed |
| count_if.test | 10 | 0.001071s | 0.001067s | 0.001054s | byte equality observed |
| deduce_sequence.test | 10 | 0.001049s | 0.001028s | 0.001080s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001054s | 0.001053s | 0.001060s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001056s | 0.001069s | 0.001096s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001048s | 0.001033s | 0.001046s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001078s | 0.001087s | 0.001081s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001064s | 0.001051s | 0.001087s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001016s | 0.001051s | 0.001035s | byte equality observed |
| define_struct.test | 10 | 0.001073s | 0.001047s | 0.001064s | byte equality observed |
| define_struct_empty.test | 10 | 0.001042s | 0.001074s | 0.001059s | byte equality observed |
| define_struct_inline.test | 10 | 0.001052s | 0.001091s | 0.001060s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001041s | 0.001059s | 0.001043s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001025s | 0.001015s | 0.001050s | byte equality observed |
| define_struct_move.test | 10 | 0.001043s | 0.001054s | 0.001064s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001080s | 0.001045s | 0.001069s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001060s | 0.001074s | 0.001065s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001059s | 0.001064s | 0.001061s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001077s | 0.001033s | 0.001068s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001046s | 0.001028s | 0.001016s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001033s | 0.001012s | 0.001053s | byte equality observed |
| deque_comparison.test | 10 | 0.001067s | 0.001017s | 0.001057s | byte equality observed |
| deque_construction.test | 10 | 0.001048s | 0.001020s | 0.001075s | byte equality observed |
| deque_copy.test | 10 | 0.001042s | 0.001064s | 0.001055s | byte equality observed |
| deque_hash.test | 10 | 0.001082s | 0.001022s | 0.001051s | byte equality observed |
| deque_iterator.test | 10 | 0.001051s | 0.001051s | 0.001064s | byte equality observed |
| deque_make.test | 10 | 0.001045s | 0.001056s | 0.001040s | byte equality observed |
| deque_misc.test | 10 | 0.001045s | 0.001074s | 0.001043s | byte equality observed |
| deque_move.test | 10 | 0.001055s | 0.001065s | 0.001035s | byte equality observed |
| deque_mutate.test | 10 | 0.001038s | 0.001027s | 0.001046s | byte equality observed |
| deque_nest.test | 10 | 0.001050s | 0.001036s | 0.001060s | byte equality observed |
| deque_tie.test | 10 | 0.001029s | 0.001004s | 0.001051s | byte equality observed |
| deque_value_at.test | 10 | 0.001034s | 0.001072s | 0.001086s | byte equality observed |
| erase.test | 10 | 0.001069s | 0.001078s | 0.001056s | byte equality observed |
| erase_key.test | 10 | 0.001078s | 0.001077s | 0.001071s | byte equality observed |
| filter.test | 10 | 0.001077s | 0.001095s | 0.001042s | byte equality observed |
| filter_if.test | 10 | 0.001082s | 0.001073s | 0.001077s | byte equality observed |
| filter_view.test | 10 | 0.001063s | 0.001078s | 0.001050s | byte equality observed |
| find.test | 10 | 0.001069s | 0.001060s | 0.001054s | byte equality observed |
| find_if.test | 10 | 0.001071s | 0.001043s | 0.001038s | byte equality observed |
| flatten.test | 10 | 0.001059s | 0.001034s | 0.001030s | byte equality observed |
| flatten_view.test | 10 | 0.001064s | 0.001037s | 0.001032s | byte equality observed |
| fold.test | 10 | 0.001051s | 0.001094s | 0.001063s | byte equality observed |
| for_each.test | 10 | 0.001088s | 0.001060s | 0.001067s | byte equality observed |
| front_extended_deque.test | 10 | 0.001073s | 0.001036s | 0.001021s | byte equality observed |
| fused.test | 10 | 0.001076s | 0.001031s | 0.001016s | byte equality observed |
| fused_function_object.test | 10 | 0.001056s | 0.001031s | 0.001048s | byte equality observed |
| fused_procedure.test | 10 | 0.001042s | 0.001059s | 0.001031s | byte equality observed |
| github-176.test | 10 | 0.001043s | 0.001053s | 0.001034s | byte equality observed |
| hash.test | 10 | 0.001072s | 0.001030s | 0.001018s | byte equality observed |
| identity_view.test | 10 | 0.001074s | 0.001109s | 0.001074s | byte equality observed |
| insert.test | 10 | 0.001062s | 0.001096s | 0.001088s | byte equality observed |
| insert_range.test | 10 | 0.001102s | 0.001095s | 0.001077s | byte equality observed |
| invoke.test | 10 | 0.001053s | 0.001052s | 0.001061s | byte equality observed |
| invoke_function_object.test | 10 | 0.001028s | 0.001063s | 0.001024s | byte equality observed |
| invoke_procedure.test | 10 | 0.001041s | 0.001037s | 0.001042s | byte equality observed |
| io.test | 1 | 0.001299s | 0.001303s | 0.001269s | byte equality observed |
| iter_fold.test | 10 | 0.001083s | 0.001096s | 0.001055s | byte equality observed |
| iterator_range.test | 10 | 0.001106s | 0.001080s | 0.001079s | byte equality observed |
| join.test | 10 | 0.001044s | 0.001035s | 0.001012s | byte equality observed |
| joint_view.test | 10 | 0.001112s | 0.001121s | 0.001121s | byte equality observed |
| list_comparison.test | 10 | 0.001038s | 0.001057s | 0.001013s | byte equality observed |
| list_construction.test | 10 | 0.001025s | 0.001024s | 0.001033s | byte equality observed |
| list_copy.test | 10 | 0.001034s | 0.001061s | 0.001042s | byte equality observed |
| list_hash.test | 10 | 0.001063s | 0.001032s | 0.001030s | byte equality observed |
| list_iterator.test | 10 | 0.001034s | 0.001082s | 0.001035s | byte equality observed |
| list_make.test | 10 | 0.001030s | 0.001043s | 0.001034s | byte equality observed |
| list_misc.test | 10 | 0.001052s | 0.001037s | 0.001013s | byte equality observed |
| list_mutate.test | 10 | 0.001048s | 0.001021s | 0.001026s | byte equality observed |
| list_nest.test | 10 | 0.001045s | 0.001089s | 0.001044s | byte equality observed |
| list_tie.test | 10 | 0.001060s | 0.001034s | 0.001045s | byte equality observed |
| list_value_at.test | 10 | 0.001021s | 0.001012s | 0.001029s | byte equality observed |
| make_fused.test | 10 | 0.001066s | 0.001066s | 0.001027s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001077s | 0.001035s | 0.001032s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001049s | 0.001027s | 0.001030s | byte equality observed |
| make_list.test | 10 | 0.001063s | 0.001067s | 0.001087s | byte equality observed |
| make_unfused.test | 10 | 0.001080s | 0.001084s | 0.001039s | byte equality observed |
| make_vector.test | 10 | 0.001070s | 0.001043s | 0.001044s | byte equality observed |
| map.test | 10 | 0.001083s | 0.001058s | 0.001054s | byte equality observed |
| map_comparison.test | 10 | 0.001029s | 0.001028s | 0.001020s | byte equality observed |
| map_construction.test | 10 | 0.001023s | 0.001053s | 0.001057s | byte equality observed |
| map_copy.test | 10 | 0.001050s | 0.001037s | 0.001067s | byte equality observed |
| map_misc.test | 10 | 0.001055s | 0.001059s | 0.001044s | byte equality observed |
| map_move.test | 10 | 0.001057s | 0.001041s | 0.001070s | byte equality observed |
| map_mutate.test | 10 | 0.001031s | 0.001049s | 0.001019s | byte equality observed |
| map_tie.test | 10 | 0.001027s | 0.001042s | 0.001052s | byte equality observed |
| move.test | 10 | 0.001039s | 0.001029s | 0.001071s | byte equality observed |
| nil.test | 10 | 0.001039s | 0.001026s | 0.001049s | byte equality observed |
| none.test | 10 | 0.001042s | 0.001044s | 0.001071s | byte equality observed |
| nview.test | 10 | 0.001058s | 0.001058s | 0.001026s | byte equality observed |
| pop_back.test | 10 | 0.001086s | 0.001071s | 0.001062s | byte equality observed |
| pop_front.test | 10 | 0.001052s | 0.001060s | 0.001075s | byte equality observed |
| push_back.test | 10 | 0.001058s | 0.001097s | 0.001061s | byte equality observed |
| push_front.test | 10 | 0.001079s | 0.001075s | 0.001071s | byte equality observed |
| quick.test | 10 | 0.000487s | 0.001012s | 0.001018s | byte equality observed |
| ref_vector.test | 10 | 0.001049s | 0.001031s | 0.001032s | byte equality observed |
| remove.test | 10 | 0.001095s | 0.001068s | 0.001068s | byte equality observed |
| remove_if.test | 10 | 0.001085s | 0.001085s | 0.001063s | byte equality observed |
| repetitive_view.test | 10 | 0.001041s | 0.001029s | 0.001062s | byte equality observed |
| replace.test | 10 | 0.001073s | 0.001051s | 0.001073s | byte equality observed |
| replace_if.test | 10 | 0.001074s | 0.001062s | 0.001061s | byte equality observed |
| reverse.test | 10 | 0.001060s | 0.001061s | 0.001103s | byte equality observed |
| reverse_fold.test | 10 | 0.001063s | 0.001070s | 0.001052s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001032s | 0.001041s | 0.001040s | byte equality observed |
| reverse_view.test | 10 | 0.001085s | 0.001142s | 0.001057s | byte equality observed |
| segmented_find.test | 9 | 0.001039s | 0.001020s | 0.001022s | byte equality observed |
| segmented_find_if.test | 10 | 0.001036s | 0.001020s | 0.001025s | byte equality observed |
| segmented_fold.test | 10 | 0.001071s | 0.001094s | 0.001089s | byte equality observed |
| segmented_for_each.test | 10 | 0.001058s | 0.001056s | 0.001064s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001075s | 0.001065s | 0.001101s | byte equality observed |
| set.test | 10 | 0.001081s | 0.001061s | 0.001072s | byte equality observed |
| single_view.test | 10 | 0.001069s | 0.001077s | 0.001048s | byte equality observed |
| std_array.test | 10 | 0.001049s | 0.001058s | 0.001062s | byte equality observed |
| std_pair.test | 10 | 0.001092s | 0.001041s | 0.001098s | byte equality observed |
| std_tuple.test | 10 | 0.001037s | 0.001042s | 0.001039s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001045s | 0.001044s | 0.000999s | byte equality observed |
| swap.test | 10 | 0.001048s | 0.001072s | 0.001029s | byte equality observed |
| transform.test | 10 | 0.001055s | 0.001055s | 0.001046s | byte equality observed |
| transform_view.test | 10 | 0.001089s | 0.001067s | 0.001082s | byte equality observed |
| tuple_comparison.test | 10 | 0.001027s | 0.001021s | 0.001028s | byte equality observed |
| tuple_construction.test | 10 | 0.001052s | 0.001017s | 0.001020s | byte equality observed |
| tuple_conversion.test | 10 | 0.001039s | 0.001047s | 0.001062s | byte equality observed |
| tuple_copy.test | 10 | 0.001073s | 0.001042s | 0.001062s | byte equality observed |
| tuple_element.test | 10 | 0.001011s | 0.001049s | 0.001052s | byte equality observed |
| tuple_hash.test | 10 | 0.001058s | 0.001090s | 0.001072s | byte equality observed |
| tuple_make.test | 10 | 0.001030s | 0.001057s | 0.001037s | byte equality observed |
| tuple_misc.test | 10 | 0.001055s | 0.001037s | 0.001030s | byte equality observed |
| tuple_mutate.test | 10 | 0.001045s | 0.001029s | 0.001055s | byte equality observed |
| tuple_nest.test | 10 | 0.001049s | 0.001052s | 0.001032s | byte equality observed |
| tuple_tie.test | 10 | 0.001041s | 0.001063s | 0.001085s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001041s | 0.001007s | 0.001056s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001067s | 0.001014s | 0.001041s | byte equality observed |
| unfused.test | 10 | 0.001056s | 0.001035s | 0.001045s | byte equality observed |
| unfused_typed.test | 10 | 0.001049s | 0.001016s | 0.001054s | byte equality observed |
| vector_comparison.test | 10 | 0.001050s | 0.000992s | 0.001021s | byte equality observed |
| vector_construction.test | 10 | 0.001073s | 0.001047s | 0.001051s | byte equality observed |
| vector_conversion.test | 10 | 0.001046s | 0.001044s | 0.001063s | byte equality observed |
| vector_copy.test | 10 | 0.001043s | 0.001015s | 0.001067s | byte equality observed |
| vector_hash.test | 10 | 0.001036s | 0.001065s | 0.001039s | byte equality observed |
| vector_iterator.test | 10 | 0.001037s | 0.001040s | 0.001063s | byte equality observed |
| vector_make.test | 10 | 0.001046s | 0.001068s | 0.001052s | byte equality observed |
| vector_misc.test | 10 | 0.001057s | 0.001099s | 0.001041s | byte equality observed |
| vector_move.test | 10 | 0.001083s | 0.001067s | 0.001049s | byte equality observed |
| vector_mutate.test | 10 | 0.001049s | 0.001040s | 0.001050s | byte equality observed |
| vector_n.test | 10 | 0.001061s | 0.001045s | 0.001067s | byte equality observed |
| vector_nest.test | 10 | 0.001058s | 0.001022s | 0.001057s | byte equality observed |
| vector_tie.test | 10 | 0.001038s | 0.001034s | 0.001060s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001044s | 0.001045s | 0.001034s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001092s | 0.001026s | 0.001021s | byte equality observed |
| vector_value_at.test | 10 | 0.001049s | 0.001065s | 0.001030s | byte equality observed |
| zip.test | 10 | 0.001038s | 0.001054s | 0.001015s | byte equality observed |
| zip2.test | 10 | 0.001047s | 0.001052s | 0.001047s | byte equality observed |
| zip_ignore.test | 10 | 0.001065s | 0.001057s | 0.001018s | byte equality observed |
| zip_view.test | 10 | 0.001064s | 0.001022s | 0.001063s | byte equality observed |
| zip_view2.test | 10 | 0.001023s | 0.001016s | 0.001022s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001021s | 0.001031s | 0.001060s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
