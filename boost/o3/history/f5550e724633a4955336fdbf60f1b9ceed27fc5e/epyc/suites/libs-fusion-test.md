# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.371808 | 0.738700 | 1.044865 | 0.001562 | 0.001414 | 0.001804 |
| any.test | RUN | 0.355810 | 0.718911 | 0.989075 | 0.001683 | 0.001760 | 0.001768 |
| clear.test | RUN | 0.259742 | 0.647324 | 0.798586 | 0.001510 | 0.001753 | 0.001746 |
| copy.test | RUN | 0.219166 | 0.483497 | 0.658211 | 0.001458 | 0.001771 | 0.001628 |
| count.test | RUN | 0.244565 | 0.537691 | 0.735172 | 0.001770 | 0.001666 | 0.001714 |
| count_if.test | RUN | 0.228995 | 0.500357 | 0.667464 | 0.001618 | 0.001744 | 0.001654 |
| erase.test | RUN | 0.329754 | 0.876297 | 1.081086 | 0.001773 | 0.001814 | 0.001431 |
| erase_key.test | RUN | 0.319505 | 0.878548 | 1.021741 | 0.001394 | 0.001506 | 0.001839 |
| filter.test | RUN | 0.283897 | 0.763715 | 0.937955 | 0.001760 | 0.001887 | 0.001820 |
| filter_if.test | RUN | 0.315214 | 0.890948 | 1.122521 | 0.001581 | 0.001551 | 0.001674 |
| find.test | RUN | 0.274835 | 0.595092 | 0.852097 | 0.001746 | 0.001512 | 0.001803 |
| find_if.test | RUN | 0.264903 | 0.562678 | 0.766174 | 0.001592 | 0.001677 | 0.001808 |
| fold.test | RUN | 0.298320 | 0.695167 | 0.953947 | 0.001673 | 0.001784 | 0.001767 |
| for_each.test | RUN | 0.260260 | 0.631102 | 0.820200 | 0.001808 | 0.001703 | 0.001902 |
| insert.test | RUN | 0.375644 | 1.084224 | 1.333734 | 0.001645 | 0.001764 | 0.001517 |
| insert_range.test | RUN | 0.377209 | 1.087311 | 1.340852 | 0.001840 | 0.001563 | 0.001661 |
| iter_fold.test | RUN | 0.451860 | 1.067742 | 1.605011 | 0.001866 | 0.001847 | 0.001796 |
| move.test | RUN | 0.226169 | 0.515377 | 0.696923 | 0.001761 | 0.001889 | 0.001487 |
| none.test | RUN | 0.366132 | 0.752881 | 1.064022 | 0.001517 | 0.001748 | 0.001643 |
| pop_back.test | RUN | 0.350933 | 0.965434 | 1.222753 | 0.001815 | 0.001563 | 0.001870 |
| pop_front.test | RUN | 0.298348 | 0.770980 | 0.972339 | 0.001832 | 0.001912 | 0.001534 |
| push_back.test | RUN | 0.374835 | 1.106348 | 1.343973 | 0.001830 | 0.001824 | 0.001763 |
| push_front.test | RUN | 0.337366 | 0.910356 | 1.077794 | 0.001768 | 0.001820 | 0.001804 |
| remove.test | RUN | 0.370531 | 1.042102 | 1.317450 | 0.001544 | 0.001752 | 0.001860 |
| remove_if.test | RUN | 0.329550 | 0.883301 | 1.103351 | 0.001773 | 0.001770 | 0.001573 |
| replace.test | RUN | 0.314549 | 0.861317 | 1.009323 | 0.001565 | 0.001894 | 0.001792 |
| replace_if.test | RUN | 0.311775 | 0.874572 | 0.996533 | 0.001790 | 0.001870 | 0.001599 |
| reverse_fold.test | RUN | 0.507490 | 1.184688 | 1.787563 | 0.001572 | 0.001832 | 0.001721 |
| reverse_iter_fold.test | RUN | 0.518397 | 1.258911 | 1.885246 | 0.001834 | 0.001848 | 0.001358 |
| reverse.test | RUN | 0.314626 | 0.897459 | 1.054508 | 0.001699 | 0.001907 | 0.001742 |
| segmented_for_each.test | RUN | 0.552387 | 1.662864 | 2.139769 | 0.001815 | 0.001631 | 0.001693 |
| segmented_find.test | RUN | 0.335121 | 0.879261 | 1.220001 | 0.001648 | 0.001825 | 0.001710 |
| segmented_find_if.test | RUN | 0.345699 | 0.914777 | 1.200107 | 0.001737 | 0.001741 | 0.001599 |
| segmented_fold.test | RUN | 0.438616 | 1.148906 | 1.560925 | 0.001806 | 0.001923 | 0.001769 |
| transform.test | RUN | 0.331655 | 0.955153 | 1.102434 | 0.001824 | 0.001882 | 0.001754 |
| join.test | RUN | 0.249454 | 0.560579 | 0.781395 | 0.001744 | 0.001699 | 0.001757 |
| zip.test | RUN | 0.421407 | 1.090370 | 1.498836 | 0.001785 | 0.001850 | 0.001800 |
| zip2.test | RUN | 0.423273 | 1.022056 | 1.433891 | 0.001641 | 0.001817 | 0.001784 |
| zip_ignore.test | RUN | 0.308455 | 0.690706 | 0.937723 | 0.001657 | 0.001539 | 0.001982 |
| flatten.test | RUN | 0.297505 | 0.779332 | 0.966587 | 0.001804 | 0.001719 | 0.001918 |
| ticket-5490.test | COMPILE | 0.157906 | 0.313193 | 0.408589 | — | — | — |
| as_deque.test | RUN | 0.301275 | 0.740207 | 1.047145 | 0.001681 | 0.001546 | 0.001722 |
| as_list.test | RUN | 0.336660 | 0.909183 | 1.098577 | 0.001727 | 0.001524 | 0.001584 |
| as_map.test | RUN | 0.330917 | 0.873573 | 1.102852 | 0.001530 | 0.001598 | 0.001728 |
| as_map_assoc.test | RUN | 0.325780 | 0.854496 | 1.043315 | 0.001586 | 0.001724 | 0.001851 |
| as_set.test | RUN | 0.374927 | 1.033191 | 1.260180 | 0.001741 | 0.001629 | 0.001589 |
| as_vector.test | RUN | 0.339724 | 0.943738 | 1.156177 | 0.001625 | 0.001526 | 0.001910 |
| boost_tuple.test | RUN | 0.337229 | 0.884460 | 1.137237 | 0.001526 | 0.001501 | 0.001548 |
| boost_tuple_iterator.test | RUN | 0.230762 | 0.536918 | 0.690499 | 0.001530 | 0.001774 | 0.001788 |
| cons.test | RUN | 0.423519 | 1.020322 | 1.313384 | 0.001651 | 0.001534 | 0.001372 |
| convert_boost_tuple.test | RUN | 0.268709 | 0.782981 | 0.870715 | 0.001703 | 0.001558 | 0.001825 |
| convert_deque.test | RUN | 0.271928 | 0.756687 | 0.874871 | 0.001260 | 0.001768 | 0.001602 |
| convert_list.test | RUN | 0.268180 | 0.777317 | 0.880420 | 0.001566 | 0.001613 | 0.001499 |
| convert_std_pair.test | RUN | 0.286015 | 0.773842 | 0.889916 | 0.001703 | 0.001712 | 0.001606 |
| convert_std_tuple.test | RUN | 0.270023 | 0.755306 | 0.884312 | 0.001299 | 0.001656 | 0.001460 |
| convert_vector.test | RUN | 0.271776 | 0.776017 | 0.888031 | 0.001545 | 0.001524 | 0.001374 |
| filter_view.test | RUN | 0.321300 | 0.818571 | 1.036970 | 0.001848 | 0.001600 | 0.001794 |
| hash.test | RUN | 0.331910 | 0.738932 | 0.974770 | 0.001459 | 0.001729 | 0.001798 |
| io.test | RUN | 0.340582 | 1.033334 | 1.189764 | 0.001602 | 0.001937 | 0.001962 |
| iterator_range.test | RUN | 0.305184 | 0.788462 | 1.018720 | 0.001700 | 0.001760 | 0.001544 |
| joint_view.test | RUN | 0.414552 | 1.298109 | 1.465473 | 0.001875 | 0.001616 | 0.001905 |
| list_comparison.test | RUN | 0.238182 | 0.509094 | 0.711096 | 0.001345 | 0.001820 | 0.001617 |
| list_construction.test | RUN | 0.230452 | 0.511571 | 0.699095 | 0.001757 | 0.001618 | 0.001609 |
| list_copy.test | RUN | 0.338831 | 0.973764 | 1.201163 | 0.001780 | 0.001723 | 0.001760 |
| list_iterator.test | RUN | 0.231779 | 0.518728 | 0.658181 | 0.001759 | 0.001496 | 0.001636 |
| list_hash.test | RUN | 0.318572 | 1.007961 | 0.986845 | 0.001606 | 0.001484 | 0.001888 |
| list_make.test | RUN | 0.251304 | 0.584123 | 0.742971 | 0.001884 | 0.001721 | 0.001846 |
| list_misc.test | RUN | 0.311312 | 0.691503 | 0.924023 | 0.001588 | 0.001784 | 0.001832 |
| list_mutate.test | RUN | 0.224152 | 0.445669 | 0.617389 | 0.001572 | 0.001797 | 0.001774 |
| list_nest.test | RUN | 0.423684 | 1.305424 | 1.676828 | 0.001487 | 0.001645 | 0.001734 |
| list_tie.test | RUN | 0.229840 | 0.526892 | 0.729793 | 0.001583 | 0.001788 | 0.001806 |
| list_value_at.test | RUN | 0.223900 | 0.515178 | 0.624589 | 0.001505 | 0.001725 | 0.001837 |
| deque_comparison.test | RUN | 0.243570 | 0.537805 | 0.711766 | 0.001533 | 0.001409 | 0.001889 |
| deque_construction.test | RUN | 0.233113 | 0.524195 | 0.732332 | 0.001631 | 0.001837 | 0.001809 |
| deque_copy.test | RUN | 0.330110 | 0.897904 | 1.176797 | 0.001581 | 0.001766 | 0.001674 |
| deque_iterator.test | RUN | 0.231804 | 0.575677 | 0.719813 | 0.001736 | 0.001496 | 0.001892 |
| deque_hash.test | RUN | 0.324306 | 0.971144 | 1.007044 | 0.001512 | 0.001862 | 0.001816 |
| deque_is_constructible.test | COMPILE | 0.125464 | 0.252456 | 0.344526 | — | — | — |
| deque_make.test | RUN | 0.242238 | 0.563576 | 0.750791 | 0.001696 | 0.001797 | 0.001759 |
| deque_misc.test | RUN | 0.305504 | 0.675030 | 0.897317 | 0.001546 | 0.001437 | 0.001779 |
| deque_move.test | RUN | 0.240709 | 0.584139 | 0.694693 | 0.001793 | 0.001778 | 0.001644 |
| deque_mutate.test | RUN | 0.219995 | 0.470412 | 0.649577 | 0.001666 | 0.001712 | 0.001961 |
| deque_nest.test | RUN | 0.630900 | 2.077675 | 2.804538 | 0.001739 | 0.001836 | 0.001916 |
| deque_tie.test | RUN | 0.222479 | 0.518007 | 0.671222 | 0.001608 | 0.001550 | 0.001662 |
| deque_value_at.test | RUN | 0.219103 | 0.460162 | 0.657364 | 0.001253 | 0.001798 | 0.001723 |
| front_extended_deque.test | RUN | 0.328324 | 0.716965 | 1.020896 | 0.001836 | 0.001858 | 0.001828 |
| back_extended_deque.test | RUN | 0.324087 | 0.712380 | 0.973030 | 0.001743 | 0.001716 | 0.001450 |
| make_list.test | RUN | 0.247905 | 0.583229 | 0.781711 | 0.001768 | 0.001890 | 0.001529 |
| make_vector.test | RUN | 0.246067 | 0.571256 | 0.784042 | 0.001626 | 0.001680 | 0.001812 |
| map.test | RUN | 0.338559 | 0.869119 | 1.063314 | 0.001776 | 0.001788 | 0.001772 |
| map_comparison.test | RUN | 0.245328 | 0.560088 | 0.764339 | 0.001770 | 0.001683 | 0.001768 |
| map_construction.test | RUN | 0.242061 | 0.550229 | 0.716237 | 0.001589 | 0.001782 | 0.001750 |
| map_copy.test | RUN | 0.284235 | 0.701299 | 0.880240 | 0.001722 | 0.001848 | 0.001683 |
| map_misc.test | RUN | 0.304514 | 0.702384 | 0.885846 | 0.001372 | 0.001772 | 0.001528 |
| map_move.test | RUN | 0.242901 | 0.584167 | 0.721398 | 0.001116 | 0.001512 | 0.001748 |
| map_mutate.test | RUN | 0.216383 | 0.485477 | 0.599658 | 0.001522 | 0.001793 | 0.001470 |
| map_tie.test | RUN | 0.223335 | 0.473073 | 0.619364 | 0.001772 | 0.001844 | 0.001389 |
| nil.test | RUN | 0.142054 | 0.338763 | 0.425200 | 0.001753 | 0.001860 | 0.001430 |
| nview.test | RUN | 0.298683 | 0.680021 | 0.918417 | 0.001683 | 0.001886 | 0.001756 |
| reverse_view.test | RUN | 0.396134 | 1.134929 | 1.316584 | 0.001832 | 0.001732 | 0.001734 |
| segmented_iterator_range.test | RUN | 0.453550 | 1.372536 | 1.706677 | 0.001783 | 0.001549 | 0.001742 |
| set.test | RUN | 0.301406 | 0.747556 | 0.963973 | 0.001519 | 0.001656 | 0.001702 |
| single_view.test | RUN | 0.270110 | 0.725705 | 0.810274 | 0.001842 | 0.001707 | 0.001770 |
| std_pair.test | RUN | 0.334792 | 0.889491 | 1.080705 | 0.001624 | 0.001870 | 0.001776 |
| boost_array.test | RUN | 0.284547 | 0.636581 | 0.826599 | 0.001754 | 0.001609 | 0.001513 |
| array.test | RUN | 0.280438 | 0.600661 | 0.826854 | 0.001445 | 0.001862 | 0.001472 |
| std_array.test | RUN | 0.277237 | 0.613639 | 0.811989 | 0.001798 | 0.001528 | 0.001767 |
| tuple_comparison.test | RUN | 0.250791 | 0.577192 | 0.762813 | 0.001752 | 0.001759 | 0.001742 |
| tuple_construction.test | RUN | 0.255932 | 0.574991 | 0.774172 | 0.001820 | 0.001792 | 0.001800 |
| tuple_conversion.test | RUN | 0.525072 | 1.789046 | 2.493394 | 0.001597 | 0.001723 | 0.001156 |
| tuple_copy.test | RUN | 0.354515 | 1.031674 | 1.347080 | 0.001757 | 0.001805 | 0.001820 |
| tuple_element.test | RUN | 0.245070 | 0.541498 | 0.701087 | 0.001636 | 0.001816 | 0.001674 |
| tuple_make.test | RUN | 0.261797 | 0.614630 | 0.761507 | 0.001831 | 0.001742 | 0.001884 |
| tuple_misc.test | RUN | 0.318211 | 0.755621 | 0.957545 | 0.001728 | 0.001863 | 0.001515 |
| tuple_mutate.test | RUN | 0.228783 | 0.499902 | 0.705943 | 0.002173 | 0.001658 | 0.001519 |
| tuple_nest.test | RUN | 0.865662 | 3.650137 | 4.710442 | 0.001723 | 0.001915 | 0.001835 |
| tuple_hash.test | RUN | 0.332933 | 0.953376 | 1.056874 | 0.001788 | 0.001766 | 0.001730 |
| tuple_tie.test | RUN | 0.241790 | 0.575220 | 0.736844 | 0.001694 | 0.001896 | 0.001599 |
| tuple_traits__maybe_variadic.test | RUN | 0.269727 | 0.654683 | 0.781242 | 0.001688 | 0.001802 | 0.001712 |
| tuple_traits__no_variadic.test | RUN | 0.297336 | 0.671293 | 0.819225 | 0.001754 | 0.001856 | 0.001758 |
| transform_view.test | RUN | 0.397267 | 1.142641 | 1.338589 | 0.001786 | 0.001627 | 0.001837 |
| identity_view.test | RUN | 0.369955 | 1.063735 | 1.261147 | 0.001622 | 0.001853 | 0.001816 |
| vector_comparison.test | RUN | 0.231923 | 0.602977 | 0.716474 | 0.001463 | 0.001707 | 0.001696 |
| vector_construction.test | RUN | 0.235971 | 0.543774 | 0.675870 | 0.001743 | 0.001747 | 0.001777 |
| vector_conversion.test | RUN | 0.606449 | 2.373594 | 3.306498 | 0.001739 | 0.001814 | 0.001750 |
| vector_copy.test | RUN | 0.344016 | 0.997063 | 1.284595 | 0.001764 | 0.001795 | 0.001596 |
| vector_iterator.test | RUN | 0.227053 | 0.577725 | 0.651848 | 0.001786 | 0.001723 | 0.001509 |
| vector_make.test | RUN | 0.248466 | 0.568079 | 0.756432 | 0.001489 | 0.001566 | 0.001774 |
| vector_misc.test | RUN | 0.307345 | 0.742486 | 0.866121 | 0.001670 | 0.001554 | 0.001460 |
| vector_move.test | RUN | 0.241251 | 0.584826 | 0.704357 | 0.001503 | 0.001832 | 0.001624 |
| vector_mutate.test | RUN | 0.216083 | 0.473448 | 0.660664 | 0.001558 | 0.001688 | 0.001675 |
| vector_n.test | RUN | 0.263579 | 0.604071 | 0.800238 | 0.001979 | 0.001862 | 0.001713 |
| vector_nest.test | RUN | 0.901100 | 3.732080 | 4.607982 | 0.001753 | 0.001860 | 0.001750 |
| vector_hash.test | RUN | 0.320544 | 1.001791 | 0.949718 | 0.001832 | 0.001852 | 0.001572 |
| vector_tie.test | RUN | 0.230114 | 0.542714 | 0.706812 | 0.001763 | 0.001795 | 0.001708 |
| vector_traits__maybe_variadic.test | RUN | 0.248471 | 0.595242 | 0.688683 | 0.001827 | 0.001819 | 0.001669 |
| vector_traits__no_variadic.test | RUN | 0.266180 | 0.646367 | 0.727611 | 0.001558 | 0.001706 | 0.001774 |
| vector_value_at.test | RUN | 0.223173 | 0.481298 | 0.681223 | 0.001562 | 0.001812 | 0.001790 |
| zip_view.test | RUN | 0.476243 | 1.137136 | 1.641801 | 0.001726 | 0.001792 | 0.001654 |
| zip_view2.test | RUN | 0.384444 | 0.970248 | 1.240434 | 0.001487 | 0.001813 | 0.001608 |
| zip_view_ignore.test | RUN | 0.350618 | 0.839750 | 1.120039 | 0.001804 | 0.001697 | 0.001691 |
| repetitive_view.test | RUN | 0.569877 | 1.540183 | 2.127141 | 0.001632 | 0.001752 | 0.001718 |
| deduce_sequence.test | RUN | 0.283363 | 0.650469 | 0.842886 | 0.001628 | 0.001611 | 0.001840 |
| adapt_adt_named.test | RUN | 0.326987 | 0.876522 | 1.058461 | 0.001610 | 0.001865 | 0.001770 |
| adapt_adt_named_empty.test | RUN | 0.294282 | 0.675165 | 0.853474 | 0.001552 | 0.001939 | 0.001632 |
| adapt_adt.test | RUN | 0.369763 | 1.174832 | 1.246867 | 0.001812 | 0.001874 | 0.001704 |
| adapt_adt_empty.test | RUN | 0.282552 | 0.702695 | 0.855229 | 0.001708 | 0.001829 | 0.001569 |
| adapt_assoc_adt_named.test | RUN | 0.366083 | 0.932269 | 1.147034 | 0.001521 | 0.001731 | 0.001412 |
| adapt_assoc_adt_named_empty.test | RUN | 0.293870 | 0.709562 | 0.855163 | 0.001668 | 0.001865 | 0.001542 |
| adapt_assoc_adt.test | RUN | 0.383190 | 0.999696 | 1.212195 | 0.001502 | 0.001872 | 0.001781 |
| adapt_assoc_adt_empty.test | RUN | 0.294880 | 0.736247 | 0.867673 | 0.001694 | 0.001864 | 0.001703 |
| adapt_assoc_struct_named.test | RUN | 0.369805 | 0.895962 | 1.152703 | 0.001514 | 0.001532 | 0.001843 |
| adapt_assoc_struct_named_empty.test | RUN | 0.288216 | 0.711237 | 0.854376 | 0.001782 | 0.001754 | 0.001813 |
| adapt_assoc_struct.test | RUN | 0.323618 | 0.875382 | 1.064137 | 0.001563 | 0.001359 | 0.001696 |
| adapt_assoc_struct_empty.test | RUN | 0.281651 | 0.735769 | 0.870322 | 0.001635 | 0.001507 | 0.001708 |
| adapt_assoc_tpl_adt.test | RUN | 0.392551 | 1.000220 | 1.200791 | 0.001807 | 0.001708 | 0.001502 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.290258 | 0.730780 | 0.867119 | 0.001815 | 0.001866 | 0.001736 |
| adapt_assoc_tpl_struct.test | RUN | 0.319971 | 0.843512 | 1.025272 | 0.001816 | 0.001701 | 0.001836 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.288344 | 0.727763 | 0.894281 | 0.001492 | 0.001574 | 0.001510 |
| adapt_struct_named.test | RUN | 0.323869 | 0.888670 | 1.052937 | 0.001724 | 0.001764 | 0.001729 |
| adapt_struct_named_empty.test | RUN | 0.291523 | 0.748223 | 0.914735 | 0.001507 | 0.001584 | 0.001728 |
| adapt_struct.test | RUN | 0.362530 | 1.003483 | 1.178954 | 0.001611 | 0.001748 | 0.001592 |
| adapt_struct_empty.test | RUN | 0.293340 | 0.734163 | 0.906568 | 0.001780 | 0.001615 | 0.001641 |
| adapt_tpl_adt.test | RUN | 0.367310 | 1.141960 | 1.204313 | 0.001518 | 0.001743 | 0.001740 |
| adapt_tpl_adt_empty.test | RUN | 0.290420 | 0.733705 | 0.890174 | 0.001622 | 0.001785 | 0.001783 |
| adapt_tpl_struct.test | RUN | 0.307449 | 0.792596 | 0.975050 | 0.001526 | 0.001720 | 0.001676 |
| adapt_tpl_struct_empty.test | RUN | 0.290379 | 0.744175 | 0.872981 | 0.001562 | 0.001890 | 0.001610 |
| adt_attribute_proxy.test | RUN | 0.320655 | 0.710446 | 0.936702 | 0.001720 | 0.001746 | 0.001648 |
| define_struct.test | RUN | 0.385225 | 0.982578 | 1.206939 | 0.001822 | 0.001656 | 0.001602 |
| define_struct_empty.test | RUN | 0.335015 | 0.794884 | 0.998924 | 0.001766 | 0.001542 | 0.001684 |
| define_struct_move.test | RUN | 0.221490 | 0.484433 | 0.616411 | 0.001731 | 0.001592 | 0.001722 |
| define_struct_inline.test | RUN | 0.413738 | 1.195017 | 1.369633 | 0.001754 | 0.001714 | 0.001864 |
| define_struct_inline_empty.test | RUN | 0.338321 | 0.829532 | 1.017718 | 0.001624 | 0.001788 | 0.001604 |
| define_struct_inline_move.test | RUN | 0.229345 | 0.443584 | 0.637595 | 0.001586 | 0.001790 | 0.001710 |
| define_assoc_struct.test | RUN | 0.381648 | 0.930545 | 1.170964 | 0.001844 | 0.001896 | 0.001781 |
| define_assoc_struct_empty.test | RUN | 0.336244 | 0.795860 | 1.007881 | 0.001754 | 0.001727 | 0.001801 |
| define_assoc_struct_move.test | RUN | 0.221753 | 0.454965 | 0.602885 | 0.001696 | 0.001805 | 0.001840 |
| define_tpl_struct.test | RUN | 0.367810 | 0.949803 | 1.166500 | 0.001738 | 0.001666 | 0.001656 |
| define_tpl_struct_empty.test | RUN | 0.342938 | 0.833905 | 1.002389 | 0.001744 | 0.001804 | 0.001688 |
| define_tpl_struct_move.test | RUN | 0.228872 | 0.450828 | 0.622673 | 0.001794 | 0.001733 | 0.001217 |
| define_tpl_struct_inline.test | RUN | 0.394760 | 1.084993 | 1.239582 | 0.001646 | 0.001693 | 0.001679 |
| define_tpl_struct_inline_empty.test | RUN | 0.346769 | 0.806315 | 0.995813 | 0.001507 | 0.001626 | 0.001543 |
| define_tpl_struct_inline_move.test | RUN | 0.229533 | 0.469982 | 0.623995 | 0.001788 | 0.001696 | 0.001661 |
| define_assoc_tpl_struct.test | RUN | 0.381347 | 0.950572 | 1.160869 | 0.001568 | 0.001801 | 0.001647 |
| define_assoc_tpl_struct_empty.test | RUN | 0.343671 | 0.820710 | 0.994877 | 0.001764 | 0.001716 | 0.001623 |
| define_assoc_tpl_struct_move.test | RUN | 0.220272 | 0.471801 | 0.623817 | 0.001530 | 0.001676 | 0.001696 |
| std_tuple.test | RUN | 0.234861 | 0.532065 | 0.645467 | 0.001360 | 0.001533 | 0.001583 |
| std_tuple_iterator.test | RUN | 0.232033 | 0.554049 | 0.674707 | 0.001572 | 0.001807 | 0.001681 |
| ref_vector.test | RUN | 0.258619 | 0.569061 | 0.706816 | 0.001709 | 0.001738 | 0.001819 |
| flatten_view.test | RUN | 0.273364 | 0.682088 | 0.870980 | 0.001669 | 0.001878 | 0.001503 |
| github-159.test | COMPILE | 0.126607 | 0.258832 | 0.322143 | — | — | — |
| github-176.test | RUN | 0.255894 | 0.624566 | 0.725799 | 0.001725 | 0.001849 | 0.001625 |
| size.test | COMPILE | 0.218688 | 0.426954 | 0.575979 | — | — | — |
| fused.test | RUN | 0.300635 | 0.673568 | 0.873108 | 0.001611 | 0.001729 | 0.001400 |
| fused_function_object.test | RUN | 0.227036 | 0.497504 | 0.619542 | 0.001476 | 0.001609 | 0.001612 |
| fused_procedure.test | RUN | 0.295980 | 0.637106 | 0.857207 | 0.001719 | 0.001741 | 0.001620 |
| unfused.test | RUN | 0.229892 | 0.509688 | 0.696843 | 0.001760 | 0.001715 | 0.001534 |
| unfused_typed.test | RUN | 0.237568 | 0.559241 | 0.702931 | 0.001776 | 0.001813 | 0.001737 |
| make_fused.test | RUN | 0.296752 | 0.644571 | 0.859433 | 0.001800 | 0.001840 | 0.001736 |
| make_fused_function_object.test | RUN | 0.229917 | 0.499979 | 0.659024 | 0.001587 | 0.001604 | 0.001572 |
| make_fused_procedure.test | RUN | 0.293102 | 0.641391 | 0.820082 | 0.001762 | 0.001812 | 0.001714 |
| make_unfused.test | RUN | 0.232289 | 0.503307 | 0.646936 | 0.001805 | 0.001860 | 0.001534 |
| invoke.test | RUN | 0.577559 | 1.837545 | 2.255519 | 0.001656 | 0.001594 | 0.001440 |
| invoke_function_object.test | RUN | 0.283487 | 0.645952 | 0.833928 | 0.001798 | 0.001816 | 0.001680 |
| invoke_procedure.test | RUN | 0.455504 | 1.352517 | 1.733668 | 0.001448 | 0.001833 | 0.001543 |
| swap.test | RUN | 0.356255 | 0.854020 | 1.025992 | 0.001739 | 0.001672 | 0.001573 |
| is_sequence.test | COMPILE | 0.060599 | 0.122168 | 0.138289 | — | — | — |
| is_view.test | COMPILE | 0.059757 | 0.121724 | 0.139769 | — | — | — |
| pair_deque.test | COMPILE | 0.126411 | 0.274755 | 0.314026 | — | — | — |
| pair_list.test | COMPILE | 0.124273 | 0.258804 | 0.317594 | — | — | — |
| pair_map.test | COMPILE | 0.132578 | 0.268341 | 0.333000 | — | — | — |
| pair_set.test | COMPILE | 0.131741 | 0.272750 | 0.334799 | — | — | — |
| pair_vector.test | COMPILE | 0.127296 | 0.267547 | 0.326551 | — | — | — |
| pair_nest.test | COMPILE | 0.054482 | 0.108030 | 0.123523 | — | — | — |
| index_sequence.test | COMPILE | 0.046080 | 0.075414 | 0.091577 | — | — | — |
| and.test | COMPILE | 0.036427 | 0.059675 | 0.067182 | — | — | — |
| tag_of.test | COMPILE | 0.058919 | 0.115997 | 0.125751 | — | — | — |
| unused.test | COMPILE | 0.034179 | 0.073927 | 0.077417 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.055779 | 0.103102 | 0.105955 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.043897 | 0.101609 | 0.109553 | — | — | — |
| quick.test | RUN | 0.166350 | 0.360176 | 0.404641 | 0.000588 | 0.001308 | 0.001214 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.011×, 0.990× | 0.993× |
| clang | 1.003× | 1.005×, 1.002× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001014s | 0.001015s | 0.001033s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001002s | 0.001005s | 0.001009s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001049s | 0.000998s | 0.001003s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000994s | 0.001017s | 0.001002s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001001s | 0.001016s | 0.001020s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001013s | 0.001013s | 0.001022s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001002s | 0.001018s | 0.001036s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001015s | 0.001004s | 0.001013s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000991s | 0.001013s | 0.001021s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000996s | 0.000992s | 0.001005s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001004s | 0.001024s | 0.001028s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000996s | 0.000994s | 0.001028s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000996s | 0.000997s | 0.001044s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001009s | 0.000987s | 0.001029s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001002s | 0.000997s | 0.001016s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001004s | 0.000990s | 0.000995s | byte equality observed |
| adapt_struct.test | 10 | 0.001009s | 0.001029s | 0.001010s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000994s | 0.001010s | 0.001003s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000993s | 0.001005s | 0.001015s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001012s | 0.001009s | 0.001000s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001014s | 0.001014s | 0.001012s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001003s | 0.001084s | 0.001011s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001018s | 0.001038s | 0.001029s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000993s | 0.001009s | 0.001002s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000986s | 0.001016s | 0.000989s | byte equality observed |
| all.test | 10 | 0.000991s | 0.001003s | 0.000961s | byte equality observed |
| any.test | 10 | 0.001002s | 0.000988s | 0.000978s | byte equality observed |
| array.test | 10 | 0.000987s | 0.000976s | 0.000988s | byte equality observed |
| as_deque.test | 10 | 0.000991s | 0.000982s | 0.000964s | byte equality observed |
| as_list.test | 10 | 0.001025s | 0.001043s | 0.001036s | byte equality observed |
| as_map.test | 10 | 0.001047s | 0.001025s | 0.001037s | byte equality observed |
| as_map_assoc.test | 10 | 0.000995s | 0.001041s | 0.001011s | byte equality observed |
| as_set.test | 10 | 0.001035s | 0.001041s | 0.001035s | byte equality observed |
| as_vector.test | 10 | 0.001026s | 0.001031s | 0.001022s | byte equality observed |
| back_extended_deque.test | 10 | 0.000982s | 0.000989s | 0.000994s | byte equality observed |
| boost_array.test | 10 | 0.000978s | 0.001002s | 0.000981s | byte equality observed |
| boost_tuple.test | 10 | 0.001031s | 0.001022s | 0.001002s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000974s | 0.000983s | 0.000985s | byte equality observed |
| clear.test | 10 | 0.000994s | 0.000997s | 0.001012s | byte equality observed |
| cons.test | 10 | 0.001028s | 0.001030s | 0.001014s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000992s | 0.001028s | 0.000998s | byte equality observed |
| convert_deque.test | 10 | 0.001005s | 0.001020s | 0.000989s | byte equality observed |
| convert_list.test | 10 | 0.001005s | 0.000999s | 0.001017s | byte equality observed |
| convert_std_pair.test | 10 | 0.000997s | 0.001008s | 0.000986s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000996s | 0.001010s | 0.000999s | byte equality observed |
| convert_vector.test | 10 | 0.001019s | 0.001000s | 0.000973s | byte equality observed |
| copy.test | 10 | 0.000987s | 0.000998s | 0.000989s | byte equality observed |
| count.test | 10 | 0.000999s | 0.001008s | 0.000950s | byte equality observed |
| count_if.test | 10 | 0.001031s | 0.000987s | 0.001001s | byte equality observed |
| deduce_sequence.test | 10 | 0.000989s | 0.001005s | 0.001017s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001021s | 0.001010s | 0.001012s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001008s | 0.001012s | 0.001023s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000988s | 0.000992s | 0.000987s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001017s | 0.001022s | 0.001012s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001009s | 0.001011s | 0.000992s | byte equality observed |
| define_assoc_tpl_struct_move.test | 9 | 0.000977s | 0.000987s | 0.000978s | byte equality observed |
| define_struct.test | 10 | 0.001011s | 0.001002s | 0.000991s | byte equality observed |
| define_struct_empty.test | 10 | 0.001015s | 0.001014s | 0.000993s | byte equality observed |
| define_struct_inline.test | 10 | 0.001018s | 0.001008s | 0.001022s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001020s | 0.000983s | 0.000999s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000977s | 0.000977s | 0.000986s | byte equality observed |
| define_struct_move.test | 10 | 0.000990s | 0.000974s | 0.001001s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000999s | 0.001010s | 0.000991s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001030s | 0.001019s | 0.001011s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001039s | 0.001018s | 0.001006s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001022s | 0.000991s | 0.001009s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000981s | 0.000998s | 0.000994s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000985s | 0.001002s | 0.000989s | byte equality observed |
| deque_comparison.test | 10 | 0.001012s | 0.000985s | 0.001019s | byte equality observed |
| deque_construction.test | 10 | 0.001018s | 0.000978s | 0.000969s | byte equality observed |
| deque_copy.test | 10 | 0.000997s | 0.000963s | 0.000996s | byte equality observed |
| deque_hash.test | 10 | 0.000996s | 0.000974s | 0.000993s | byte equality observed |
| deque_iterator.test | 10 | 0.000997s | 0.000987s | 0.000970s | byte equality observed |
| deque_make.test | 10 | 0.001007s | 0.000993s | 0.000973s | byte equality observed |
| deque_misc.test | 10 | 0.001004s | 0.001004s | 0.000996s | byte equality observed |
| deque_move.test | 10 | 0.000994s | 0.001021s | 0.000994s | byte equality observed |
| deque_mutate.test | 10 | 0.000999s | 0.000975s | 0.000973s | byte equality observed |
| deque_nest.test | 10 | 0.001007s | 0.001022s | 0.000979s | byte equality observed |
| deque_tie.test | 10 | 0.000996s | 0.001007s | 0.001006s | byte equality observed |
| deque_value_at.test | 10 | 0.001005s | 0.000977s | 0.000974s | byte equality observed |
| erase.test | 10 | 0.001007s | 0.001034s | 0.001038s | byte equality observed |
| erase_key.test | 10 | 0.001041s | 0.001036s | 0.001017s | byte equality observed |
| filter.test | 10 | 0.001015s | 0.001013s | 0.001005s | byte equality observed |
| filter_if.test | 10 | 0.001009s | 0.001037s | 0.001011s | byte equality observed |
| filter_view.test | 10 | 0.001025s | 0.000997s | 0.001027s | byte equality observed |
| find.test | 10 | 0.001019s | 0.000997s | 0.001013s | byte equality observed |
| find_if.test | 10 | 0.000990s | 0.000993s | 0.001002s | byte equality observed |
| flatten.test | 10 | 0.000994s | 0.000998s | 0.000983s | byte equality observed |
| flatten_view.test | 10 | 0.000993s | 0.000987s | 0.001001s | byte equality observed |
| fold.test | 10 | 0.001008s | 0.000992s | 0.001031s | byte equality observed |
| for_each.test | 10 | 0.001018s | 0.001010s | 0.001018s | byte equality observed |
| front_extended_deque.test | 10 | 0.000998s | 0.000973s | 0.000984s | byte equality observed |
| fused.test | 10 | 0.001013s | 0.000974s | 0.000965s | byte equality observed |
| fused_function_object.test | 10 | 0.000970s | 0.000999s | 0.000981s | byte equality observed |
| fused_procedure.test | 10 | 0.000963s | 0.001010s | 0.000985s | byte equality observed |
| github-176.test | 10 | 0.000977s | 0.000971s | 0.000999s | byte equality observed |
| hash.test | 10 | 0.000991s | 0.000992s | 0.000979s | byte equality observed |
| identity_view.test | 10 | 0.001008s | 0.001007s | 0.001024s | byte equality observed |
| insert.test | 10 | 0.001022s | 0.001014s | 0.001032s | byte equality observed |
| insert_range.test | 10 | 0.001016s | 0.001022s | 0.001026s | byte equality observed |
| invoke.test | 10 | 0.000973s | 0.000988s | 0.000981s | byte equality observed |
| invoke_function_object.test | 10 | 0.000983s | 0.000991s | 0.000998s | byte equality observed |
| invoke_procedure.test | 10 | 0.000990s | 0.001009s | 0.000982s | byte equality observed |
| io.test | 10 | 0.001116s | 0.001114s | 0.001125s | byte equality observed |
| iter_fold.test | 10 | 0.000990s | 0.001002s | 0.000994s | byte equality observed |
| iterator_range.test | 10 | 0.001017s | 0.001010s | 0.001029s | byte equality observed |
| join.test | 10 | 0.000985s | 0.000990s | 0.000977s | byte equality observed |
| joint_view.test | 10 | 0.001048s | 0.001042s | 0.001040s | byte equality observed |
| list_comparison.test | 10 | 0.000977s | 0.000987s | 0.000983s | byte equality observed |
| list_construction.test | 10 | 0.000994s | 0.000976s | 0.000964s | byte equality observed |
| list_copy.test | 10 | 0.000994s | 0.001025s | 0.000946s | byte equality observed |
| list_hash.test | 10 | 0.001011s | 0.001014s | 0.000972s | byte equality observed |
| list_iterator.test | 10 | 0.001012s | 0.000994s | 0.000982s | byte equality observed |
| list_make.test | 10 | 0.001002s | 0.001011s | 0.000975s | byte equality observed |
| list_misc.test | 10 | 0.000990s | 0.001033s | 0.001007s | byte equality observed |
| list_mutate.test | 10 | 0.000993s | 0.000993s | 0.000998s | byte equality observed |
| list_nest.test | 10 | 0.000984s | 0.001003s | 0.000987s | byte equality observed |
| list_tie.test | 10 | 0.000973s | 0.001018s | 0.000976s | byte equality observed |
| list_value_at.test | 10 | 0.001002s | 0.000986s | 0.000996s | byte equality observed |
| make_fused.test | 10 | 0.000995s | 0.000967s | 0.000964s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000981s | 0.000973s | 0.000962s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000998s | 0.001001s | 0.000970s | byte equality observed |
| make_list.test | 10 | 0.001002s | 0.000983s | 0.000983s | byte equality observed |
| make_unfused.test | 10 | 0.000978s | 0.001013s | 0.000960s | byte equality observed |
| make_vector.test | 10 | 0.000995s | 0.000993s | 0.000986s | byte equality observed |
| map.test | 10 | 0.001011s | 0.001000s | 0.001019s | byte equality observed |
| map_comparison.test | 10 | 0.000979s | 0.000995s | 0.000986s | byte equality observed |
| map_construction.test | 10 | 0.000990s | 0.001003s | 0.000994s | byte equality observed |
| map_copy.test | 10 | 0.000989s | 0.001026s | 0.001014s | byte equality observed |
| map_misc.test | 10 | 0.000979s | 0.001002s | 0.001029s | byte equality observed |
| map_move.test | 10 | 0.001018s | 0.000999s | 0.000993s | byte equality observed |
| map_mutate.test | 10 | 0.000981s | 0.000982s | 0.000993s | byte equality observed |
| map_tie.test | 10 | 0.000981s | 0.001015s | 0.001008s | byte equality observed |
| move.test | 10 | 0.000982s | 0.000978s | 0.000985s | byte equality observed |
| nil.test | 10 | 0.000990s | 0.000963s | 0.001007s | byte equality observed |
| none.test | 10 | 0.000974s | 0.000999s | 0.001002s | byte equality observed |
| nview.test | 10 | 0.000994s | 0.000997s | 0.001000s | byte equality observed |
| pop_back.test | 10 | 0.001038s | 0.001011s | 0.001014s | byte equality observed |
| pop_front.test | 10 | 0.001044s | 0.001000s | 0.001032s | byte equality observed |
| push_back.test | 10 | 0.001018s | 0.001017s | 0.001008s | byte equality observed |
| push_front.test | 10 | 0.001038s | 0.000997s | 0.001026s | byte equality observed |
| quick.test | 10 | 0.000469s | 0.000971s | 0.000960s | byte equality observed |
| ref_vector.test | 10 | 0.000995s | 0.001003s | 0.000994s | byte equality observed |
| remove.test | 10 | 0.001026s | 0.001028s | 0.001025s | byte equality observed |
| remove_if.test | 10 | 0.001007s | 0.001015s | 0.001018s | byte equality observed |
| repetitive_view.test | 10 | 0.000989s | 0.000988s | 0.000985s | byte equality observed |
| replace.test | 10 | 0.001014s | 0.001019s | 0.001006s | byte equality observed |
| replace_if.test | 10 | 0.001039s | 0.001040s | 0.000996s | byte equality observed |
| reverse.test | 10 | 0.001017s | 0.001052s | 0.000993s | byte equality observed |
| reverse_fold.test | 10 | 0.001011s | 0.001020s | 0.001018s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001005s | 0.001001s | 0.001002s | byte equality observed |
| reverse_view.test | 10 | 0.001014s | 0.001025s | 0.000994s | byte equality observed |
| segmented_find.test | 10 | 0.000989s | 0.001008s | 0.001015s | byte equality observed |
| segmented_find_if.test | 10 | 0.000975s | 0.000966s | 0.000984s | byte equality observed |
| segmented_fold.test | 10 | 0.001022s | 0.001010s | 0.001005s | byte equality observed |
| segmented_for_each.test | 10 | 0.001023s | 0.001008s | 0.001016s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001037s | 0.001040s | 0.001005s | byte equality observed |
| set.test | 10 | 0.001016s | 0.001025s | 0.000999s | byte equality observed |
| single_view.test | 10 | 0.001021s | 0.001017s | 0.001013s | byte equality observed |
| std_array.test | 10 | 0.000996s | 0.000990s | 0.000995s | byte equality observed |
| std_pair.test | 10 | 0.001012s | 0.001011s | 0.001015s | byte equality observed |
| std_tuple.test | 10 | 0.000980s | 0.000969s | 0.000986s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000985s | 0.000993s | 0.001027s | byte equality observed |
| swap.test | 10 | 0.000976s | 0.001013s | 0.001011s | byte equality observed |
| transform.test | 10 | 0.001004s | 0.001004s | 0.001009s | byte equality observed |
| transform_view.test | 10 | 0.001018s | 0.001036s | 0.001050s | byte equality observed |
| tuple_comparison.test | 10 | 0.000985s | 0.000983s | 0.000990s | byte equality observed |
| tuple_construction.test | 10 | 0.000988s | 0.000975s | 0.000998s | byte equality observed |
| tuple_conversion.test | 10 | 0.000996s | 0.000996s | 0.001010s | byte equality observed |
| tuple_copy.test | 10 | 0.001007s | 0.001009s | 0.001017s | byte equality observed |
| tuple_element.test | 10 | 0.000984s | 0.000980s | 0.001003s | byte equality observed |
| tuple_hash.test | 10 | 0.001006s | 0.001019s | 0.000986s | byte equality observed |
| tuple_make.test | 10 | 0.000984s | 0.001004s | 0.000986s | byte equality observed |
| tuple_misc.test | 10 | 0.001006s | 0.000996s | 0.000981s | byte equality observed |
| tuple_mutate.test | 10 | 0.000991s | 0.000988s | 0.000984s | byte equality observed |
| tuple_nest.test | 10 | 0.001001s | 0.000971s | 0.000975s | byte equality observed |
| tuple_tie.test | 10 | 0.001001s | 0.001026s | 0.001005s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000995s | 0.001010s | 0.000962s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000986s | 0.001006s | 0.000975s | byte equality observed |
| unfused.test | 10 | 0.000981s | 0.000987s | 0.000970s | byte equality observed |
| unfused_typed.test | 10 | 0.000998s | 0.000992s | 0.000981s | byte equality observed |
| vector_comparison.test | 10 | 0.000975s | 0.001002s | 0.000979s | byte equality observed |
| vector_construction.test | 10 | 0.000984s | 0.000988s | 0.001020s | byte equality observed |
| vector_conversion.test | 10 | 0.000982s | 0.000991s | 0.001035s | byte equality observed |
| vector_copy.test | 10 | 0.001007s | 0.000985s | 0.000974s | byte equality observed |
| vector_hash.test | 10 | 0.001012s | 0.000991s | 0.000992s | byte equality observed |
| vector_iterator.test | 10 | 0.000968s | 0.000996s | 0.000976s | byte equality observed |
| vector_make.test | 10 | 0.000992s | 0.001000s | 0.000985s | byte equality observed |
| vector_misc.test | 10 | 0.000976s | 0.001005s | 0.000977s | byte equality observed |
| vector_move.test | 10 | 0.001008s | 0.001022s | 0.000991s | byte equality observed |
| vector_mutate.test | 10 | 0.000972s | 0.000996s | 0.000992s | byte equality observed |
| vector_n.test | 10 | 0.001013s | 0.001008s | 0.001017s | byte equality observed |
| vector_nest.test | 10 | 0.000987s | 0.000995s | 0.000989s | byte equality observed |
| vector_tie.test | 10 | 0.000982s | 0.000994s | 0.000973s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000974s | 0.000965s | 0.001012s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000982s | 0.000982s | 0.000999s | byte equality observed |
| vector_value_at.test | 10 | 0.000969s | 0.001030s | 0.000982s | byte equality observed |
| zip.test | 10 | 0.000977s | 0.001024s | 0.000973s | byte equality observed |
| zip2.test | 10 | 0.000978s | 0.000990s | 0.000983s | byte equality observed |
| zip_ignore.test | 10 | 0.000989s | 0.000995s | 0.000983s | byte equality observed |
| zip_view.test | 9 | 0.000988s | 0.001000s | 0.000983s | byte equality observed |
| zip_view2.test | 10 | 0.000988s | 0.000967s | 0.001012s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000973s | 0.000978s | 0.000984s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
