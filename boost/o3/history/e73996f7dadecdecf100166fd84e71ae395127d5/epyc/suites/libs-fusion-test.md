# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.357683 | 0.729041 | 1.057168 | 0.001635 | 0.001562 | 0.001420 |
| any.test | RUN | 0.345332 | 0.688801 | 1.025151 | 0.001712 | 0.001612 | 0.001585 |
| clear.test | RUN | 0.254430 | 0.638878 | 0.785002 | 0.001543 | 0.001613 | 0.001752 |
| copy.test | RUN | 0.216952 | 0.485711 | 0.647641 | 0.001594 | 0.001655 | 0.001501 |
| count.test | RUN | 0.244288 | 0.532320 | 0.732908 | 0.001622 | 0.001832 | 0.001578 |
| count_if.test | RUN | 0.234070 | 0.496179 | 0.672997 | 0.001563 | 0.001884 | 0.001574 |
| erase.test | RUN | 0.323986 | 0.882276 | 1.083694 | 0.001508 | 0.001805 | 0.001555 |
| erase_key.test | RUN | 0.312221 | 0.881380 | 1.031093 | 0.001805 | 0.001648 | 0.001558 |
| filter.test | RUN | 0.279701 | 0.751848 | 0.906892 | 0.001909 | 0.001896 | 0.001622 |
| filter_if.test | RUN | 0.315818 | 0.890789 | 1.105194 | 0.001662 | 0.001785 | 0.001699 |
| find.test | RUN | 0.271594 | 0.585727 | 0.809638 | 0.001512 | 0.001754 | 0.001611 |
| find_if.test | RUN | 0.260109 | 0.539586 | 0.782683 | 0.001822 | 0.001361 | 0.001616 |
| fold.test | RUN | 0.289523 | 0.684796 | 0.908746 | 0.001734 | 0.001878 | 0.001959 |
| for_each.test | RUN | 0.261428 | 0.631935 | 0.810354 | 0.001527 | 0.001905 | 0.001692 |
| insert.test | RUN | 0.368252 | 1.068479 | 1.289677 | 0.001567 | 0.002874 | 0.001637 |
| insert_range.test | RUN | 0.366069 | 1.087119 | 1.313075 | 0.001797 | 0.001465 | 0.001523 |
| iter_fold.test | RUN | 0.437519 | 1.120455 | 1.562349 | 0.001736 | 0.001834 | 0.001802 |
| move.test | RUN | 0.225080 | 0.550123 | 0.675851 | 0.001830 | 0.001770 | 0.001596 |
| none.test | RUN | 0.355959 | 0.710473 | 1.017678 | 0.001442 | 0.001756 | 0.001702 |
| pop_back.test | RUN | 0.345278 | 0.959625 | 1.175934 | 0.001832 | 0.001576 | 0.001718 |
| pop_front.test | RUN | 0.294452 | 0.778639 | 0.959416 | 0.001752 | 0.001780 | 0.001630 |
| push_back.test | RUN | 0.368341 | 1.105714 | 1.272951 | 0.001584 | 0.001798 | 0.001892 |
| push_front.test | RUN | 0.326828 | 0.925039 | 1.079466 | 0.001571 | 0.001994 | 0.001778 |
| remove.test | RUN | 0.353064 | 1.023552 | 1.288589 | 0.001593 | 0.001700 | 0.001754 |
| remove_if.test | RUN | 0.321818 | 0.869270 | 1.095565 | 0.001822 | 0.001823 | 0.001462 |
| replace.test | RUN | 0.309292 | 0.825117 | 0.990273 | 0.001383 | 0.001657 | 0.001774 |
| replace_if.test | RUN | 0.307376 | 0.802389 | 0.966385 | 0.001866 | 0.001772 | 0.001859 |
| reverse_fold.test | RUN | 0.480085 | 1.192791 | 1.741459 | 0.001833 | 0.001758 | 0.001712 |
| reverse_iter_fold.test | RUN | 0.492766 | 1.231630 | 1.803556 | 0.001597 | 0.001678 | 0.001720 |
| reverse.test | RUN | 0.301083 | 0.865828 | 0.997333 | 0.001718 | 0.001878 | 0.001351 |
| segmented_for_each.test | RUN | 0.532924 | 1.658345 | 2.060558 | 0.001699 | 0.001698 | 0.001559 |
| segmented_find.test | RUN | 0.336843 | 0.856732 | 1.168489 | 0.001182 | 0.001315 | 0.001528 |
| segmented_find_if.test | RUN | 0.334550 | 0.876788 | 1.181559 | 0.001690 | 0.001454 | 0.001390 |
| segmented_fold.test | RUN | 0.420104 | 1.153016 | 1.467640 | 0.001845 | 0.001872 | 0.001620 |
| transform.test | RUN | 0.329004 | 0.886130 | 1.079837 | 0.001879 | 0.001869 | 0.001784 |
| join.test | RUN | 0.248111 | 0.555356 | 0.748227 | 0.001816 | 0.001860 | 0.001767 |
| zip.test | RUN | 0.438673 | 1.034826 | 1.442981 | 0.001643 | 0.001895 | 0.001725 |
| zip2.test | RUN | 0.412521 | 1.009587 | 1.379342 | 0.001830 | 0.001510 | 0.001465 |
| zip_ignore.test | RUN | 0.314976 | 0.684137 | 0.938267 | 0.001725 | 0.001454 | 0.001687 |
| flatten.test | RUN | 0.288777 | 0.776173 | 0.930563 | 0.001571 | 0.001845 | 0.001797 |
| ticket-5490.test | COMPILE | 0.152564 | 0.333559 | 0.417779 | — | — | — |
| as_deque.test | RUN | 0.301461 | 0.724505 | 1.023163 | 0.001803 | 0.001755 | 0.001605 |
| as_list.test | RUN | 0.329430 | 0.879953 | 1.074236 | 0.001531 | 0.001570 | 0.001656 |
| as_map.test | RUN | 0.324605 | 0.833430 | 1.071626 | 0.001508 | 0.001427 | 0.001461 |
| as_map_assoc.test | RUN | 0.319515 | 0.827009 | 1.030431 | 0.001569 | 0.001943 | 0.001910 |
| as_set.test | RUN | 0.362641 | 1.003118 | 1.263004 | 0.001640 | 0.001590 | 0.001666 |
| as_vector.test | RUN | 0.329681 | 0.917870 | 1.082820 | 0.001598 | 0.001555 | 0.001709 |
| boost_tuple.test | RUN | 0.331510 | 0.893024 | 1.101978 | 0.001660 | 0.001618 | 0.001602 |
| boost_tuple_iterator.test | RUN | 0.228688 | 0.541481 | 0.677789 | 0.001560 | 0.001552 | 0.001744 |
| cons.test | RUN | 0.416785 | 1.023729 | 1.318988 | 0.001567 | 0.001782 | 0.001736 |
| convert_boost_tuple.test | RUN | 0.263687 | 0.768898 | 0.864085 | 0.001777 | 0.001794 | 0.001720 |
| convert_deque.test | RUN | 0.267294 | 0.767206 | 0.864312 | 0.001538 | 0.001502 | 0.001483 |
| convert_list.test | RUN | 0.263643 | 0.784573 | 0.875557 | 0.001741 | 0.001534 | 0.001734 |
| convert_std_pair.test | RUN | 0.271322 | 0.785974 | 0.891840 | 0.001941 | 0.001586 | 0.001551 |
| convert_std_tuple.test | RUN | 0.264080 | 0.751886 | 0.872681 | 0.001701 | 0.001696 | 0.001568 |
| convert_vector.test | RUN | 0.261876 | 0.763971 | 0.849657 | 0.001471 | 0.001503 | 0.001435 |
| filter_view.test | RUN | 0.320123 | 0.808321 | 1.028224 | 0.001382 | 0.001798 | 0.001797 |
| hash.test | RUN | 0.324934 | 0.731972 | 0.967860 | 0.001810 | 0.001758 | 0.001693 |
| io.test | RUN | 0.328190 | 1.024591 | 1.154800 | 0.001780 | 0.001942 | 0.001965 |
| iterator_range.test | RUN | 0.303122 | 0.762306 | 0.992962 | 0.001574 | 0.001745 | 0.001628 |
| joint_view.test | RUN | 0.408513 | 1.278549 | 1.399604 | 0.001905 | 0.001769 | 0.001732 |
| list_comparison.test | RUN | 0.234043 | 0.540694 | 0.705716 | 0.001964 | 0.001733 | 0.001627 |
| list_construction.test | RUN | 0.231148 | 0.531682 | 0.694637 | 0.001620 | 0.001488 | 0.001546 |
| list_copy.test | RUN | 0.338447 | 0.951816 | 1.152490 | 0.001790 | 0.001475 | 0.001606 |
| list_iterator.test | RUN | 0.225879 | 0.519881 | 0.649183 | 0.001781 | 0.001655 | 0.001708 |
| list_hash.test | RUN | 0.309941 | 1.013468 | 0.960314 | 0.001521 | 0.001740 | 0.001810 |
| list_make.test | RUN | 0.251561 | 0.595055 | 0.731011 | 0.001800 | 0.001658 | 0.001673 |
| list_misc.test | RUN | 0.310210 | 0.682170 | 0.908748 | 0.001550 | 0.001819 | 0.001712 |
| list_mutate.test | RUN | 0.218971 | 0.444231 | 0.607567 | 0.001658 | 0.001747 | 0.001723 |
| list_nest.test | RUN | 0.417187 | 1.290473 | 1.639815 | 0.001579 | 0.001547 | 0.001817 |
| list_tie.test | RUN | 0.229506 | 0.508402 | 0.714725 | 0.001564 | 0.001748 | 0.001795 |
| list_value_at.test | RUN | 0.218494 | 0.515499 | 0.634731 | 0.001603 | 0.001662 | 0.001621 |
| deque_comparison.test | RUN | 0.239939 | 0.534724 | 0.690335 | 0.001267 | 0.001655 | 0.001775 |
| deque_construction.test | RUN | 0.237026 | 0.515268 | 0.749151 | 0.001858 | 0.001867 | 0.001591 |
| deque_copy.test | RUN | 0.340246 | 0.868752 | 1.096558 | 0.001648 | 0.001495 | 0.001820 |
| deque_iterator.test | RUN | 0.232143 | 0.577147 | 0.677904 | 0.001722 | 0.001640 | 0.001752 |
| deque_hash.test | RUN | 0.311868 | 0.976131 | 0.945414 | 0.001683 | 0.001908 | 0.001688 |
| deque_is_constructible.test | COMPILE | 0.120060 | 0.247830 | 0.323701 | — | — | — |
| deque_make.test | RUN | 0.237416 | 0.544268 | 0.743424 | 0.001801 | 0.001740 | 0.001758 |
| deque_misc.test | RUN | 0.300963 | 0.696972 | 0.889924 | 0.001551 | 0.001796 | 0.001524 |
| deque_move.test | RUN | 0.237343 | 0.570657 | 0.656062 | 0.001527 | 0.001769 | 0.001729 |
| deque_mutate.test | RUN | 0.214668 | 0.429860 | 0.607698 | 0.001627 | 0.001705 | 0.001721 |
| deque_nest.test | RUN | 0.611164 | 2.084922 | 2.649629 | 0.001718 | 0.001810 | 0.001806 |
| deque_tie.test | RUN | 0.222479 | 0.497653 | 0.642653 | 0.001795 | 0.001681 | 0.001651 |
| deque_value_at.test | RUN | 0.216586 | 0.518928 | 0.642877 | 0.001487 | 0.001820 | 0.001437 |
| front_extended_deque.test | RUN | 0.310177 | 0.701719 | 0.986213 | 0.001705 | 0.001856 | 0.001741 |
| back_extended_deque.test | RUN | 0.309483 | 0.732712 | 0.938984 | 0.001695 | 0.001484 | 0.001692 |
| make_list.test | RUN | 0.245937 | 0.558244 | 0.721349 | 0.001556 | 0.001804 | 0.001646 |
| make_vector.test | RUN | 0.240341 | 0.563477 | 0.686500 | 0.001320 | 0.001794 | 0.001688 |
| map.test | RUN | 0.321116 | 0.871557 | 1.095606 | 0.001841 | 0.001539 | 0.001724 |
| map_comparison.test | RUN | 0.246427 | 0.579003 | 0.677324 | 0.001615 | 0.001678 | 0.001753 |
| map_construction.test | RUN | 0.239397 | 0.542819 | 0.732070 | 0.001356 | 0.001729 | 0.001672 |
| map_copy.test | RUN | 0.284904 | 0.672027 | 0.807090 | 0.001790 | 0.001749 | 0.001864 |
| map_misc.test | RUN | 0.298783 | 0.688442 | 0.899467 | 0.001746 | 0.001295 | 0.001710 |
| map_move.test | RUN | 0.240332 | 0.572420 | 0.725655 | 0.001424 | 0.001617 | 0.001565 |
| map_mutate.test | RUN | 0.218033 | 0.472479 | 0.600947 | 0.001529 | 0.001598 | 0.001372 |
| map_tie.test | RUN | 0.221412 | 0.457859 | 0.619702 | 0.001808 | 0.001706 | 0.001540 |
| nil.test | RUN | 0.154454 | 0.326338 | 0.420206 | 0.001794 | 0.001907 | 0.001701 |
| nview.test | RUN | 0.298410 | 0.666935 | 0.922490 | 0.001792 | 0.001856 | 0.001760 |
| reverse_view.test | RUN | 0.398189 | 1.113501 | 1.312537 | 0.001744 | 0.001838 | 0.001610 |
| segmented_iterator_range.test | RUN | 0.453473 | 1.325387 | 1.679970 | 0.001804 | 0.001879 | 0.001723 |
| set.test | RUN | 0.292548 | 0.745711 | 0.940481 | 0.001351 | 0.001748 | 0.001627 |
| single_view.test | RUN | 0.257633 | 0.685410 | 0.808315 | 0.001806 | 0.001619 | 0.001769 |
| std_pair.test | RUN | 0.340519 | 0.863122 | 1.078058 | 0.001706 | 0.001826 | 0.001651 |
| boost_array.test | RUN | 0.292330 | 0.597647 | 0.821037 | 0.001746 | 0.001798 | 0.001638 |
| array.test | RUN | 0.280972 | 0.614299 | 0.807559 | 0.001674 | 0.001723 | 0.001628 |
| std_array.test | RUN | 0.283009 | 0.616008 | 0.814196 | 0.001772 | 0.001677 | 0.001783 |
| tuple_comparison.test | RUN | 0.247884 | 0.570527 | 0.767034 | 0.001793 | 0.001849 | 0.001624 |
| tuple_construction.test | RUN | 0.258197 | 0.554882 | 0.774858 | 0.001730 | 0.001806 | 0.001673 |
| tuple_conversion.test | RUN | 0.544258 | 1.759308 | 2.460719 | 0.001434 | 0.001658 | 0.001566 |
| tuple_copy.test | RUN | 0.376913 | 1.034247 | 1.321451 | 0.001716 | 0.001705 | 0.001647 |
| tuple_element.test | RUN | 0.238746 | 0.528855 | 0.695363 | 0.001558 | 0.001872 | 0.001540 |
| tuple_make.test | RUN | 0.255898 | 0.620893 | 0.755470 | 0.001786 | 0.001857 | 0.001661 |
| tuple_misc.test | RUN | 0.318271 | 0.726727 | 0.996701 | 0.001706 | 0.001718 | 0.001340 |
| tuple_mutate.test | RUN | 0.228386 | 0.484773 | 0.667526 | 0.001957 | 0.001738 | 0.001774 |
| tuple_nest.test | RUN | 0.852962 | 3.614781 | 4.577852 | 0.001808 | 0.001935 | 0.001706 |
| tuple_hash.test | RUN | 0.326195 | 0.986889 | 1.044558 | 0.001769 | 0.001708 | 0.001578 |
| tuple_tie.test | RUN | 0.241606 | 0.560381 | 0.728893 | 0.001410 | 0.001745 | 0.001710 |
| tuple_traits__maybe_variadic.test | RUN | 0.254199 | 0.644890 | 0.774115 | 0.001555 | 0.001708 | 0.001399 |
| tuple_traits__no_variadic.test | RUN | 0.290695 | 0.656642 | 0.835972 | 0.001752 | 0.001915 | 0.001720 |
| transform_view.test | RUN | 0.375724 | 1.105534 | 1.303379 | 0.001442 | 0.001680 | 0.001793 |
| identity_view.test | RUN | 0.357901 | 1.033013 | 1.232675 | 0.001362 | 0.001542 | 0.001614 |
| vector_comparison.test | RUN | 0.240992 | 0.570834 | 0.701177 | 0.001736 | 0.001846 | 0.001609 |
| vector_construction.test | RUN | 0.240686 | 0.526965 | 0.748354 | 0.001726 | 0.001731 | 0.001704 |
| vector_conversion.test | RUN | 0.599098 | 2.321476 | 3.148811 | 0.001834 | 0.001725 | 0.001724 |
| vector_copy.test | RUN | 0.331426 | 1.009396 | 1.308918 | 0.001369 | 0.001754 | 0.001610 |
| vector_iterator.test | RUN | 0.221005 | 0.562454 | 0.666845 | 0.001588 | 0.001679 | 0.001659 |
| vector_make.test | RUN | 0.240349 | 0.575386 | 0.716887 | 0.001772 | 0.001811 | 0.001872 |
| vector_misc.test | RUN | 0.297978 | 0.689113 | 0.911353 | 0.001604 | 0.001646 | 0.001256 |
| vector_move.test | RUN | 0.235949 | 0.598607 | 0.721079 | 0.001495 | 0.001550 | 0.001918 |
| vector_mutate.test | RUN | 0.212524 | 0.475280 | 0.626480 | 0.001527 | 0.001451 | 0.001467 |
| vector_n.test | RUN | 0.260887 | 0.589235 | 0.852904 | 0.001834 | 0.001890 | 0.001733 |
| vector_nest.test | RUN | 0.871653 | 3.749339 | 4.618202 | 0.001726 | 0.001824 | 0.001692 |
| vector_hash.test | RUN | 0.302084 | 1.002039 | 0.951383 | 0.001545 | 0.001882 | 0.001695 |
| vector_tie.test | RUN | 0.223187 | 0.532709 | 0.699343 | 0.001643 | 0.001764 | 0.001824 |
| vector_traits__maybe_variadic.test | RUN | 0.247027 | 0.587661 | 0.683554 | 0.001672 | 0.001818 | 0.001787 |
| vector_traits__no_variadic.test | RUN | 0.250427 | 0.657193 | 0.776684 | 0.001595 | 0.001638 | 0.001546 |
| vector_value_at.test | RUN | 0.223370 | 0.472361 | 0.615036 | 0.001457 | 0.001704 | 0.001803 |
| zip_view.test | RUN | 0.431843 | 1.187378 | 1.591135 | 0.001681 | 0.001511 | 0.001795 |
| zip_view2.test | RUN | 0.358146 | 0.905966 | 1.230082 | 0.001567 | 0.001527 | 0.001541 |
| zip_view_ignore.test | RUN | 0.326914 | 0.871873 | 1.106547 | 0.001568 | 0.001828 | 0.001864 |
| repetitive_view.test | RUN | 0.557379 | 1.510057 | 2.161369 | 0.001746 | 0.001568 | 0.001750 |
| deduce_sequence.test | RUN | 0.273978 | 0.628303 | 0.841854 | 0.001664 | 0.001684 | 0.001551 |
| adapt_adt_named.test | RUN | 0.316685 | 0.907468 | 1.034567 | 0.001572 | 0.001876 | 0.001729 |
| adapt_adt_named_empty.test | RUN | 0.280147 | 0.719944 | 0.872055 | 0.001654 | 0.001751 | 0.001814 |
| adapt_adt.test | RUN | 0.365183 | 1.194380 | 1.286935 | 0.001525 | 0.001931 | 0.001862 |
| adapt_adt_empty.test | RUN | 0.280548 | 0.754487 | 0.889227 | 0.001526 | 0.001805 | 0.001849 |
| adapt_assoc_adt_named.test | RUN | 0.357449 | 0.933032 | 1.172297 | 0.001509 | 0.001800 | 0.001738 |
| adapt_assoc_adt_named_empty.test | RUN | 0.287336 | 0.716163 | 0.891298 | 0.001689 | 0.001825 | 0.001807 |
| adapt_assoc_adt.test | RUN | 0.361244 | 0.974733 | 1.206725 | 0.001568 | 0.001704 | 0.001600 |
| adapt_assoc_adt_empty.test | RUN | 0.281890 | 0.697883 | 0.887304 | 0.001634 | 0.001874 | 0.001565 |
| adapt_assoc_struct_named.test | RUN | 0.352619 | 0.922912 | 1.151342 | 0.001525 | 0.001848 | 0.001772 |
| adapt_assoc_struct_named_empty.test | RUN | 0.281936 | 0.710197 | 0.871483 | 0.001549 | 0.001873 | 0.001748 |
| adapt_assoc_struct.test | RUN | 0.335597 | 0.839265 | 1.080235 | 0.001822 | 0.001884 | 0.001822 |
| adapt_assoc_struct_empty.test | RUN | 0.287467 | 0.703775 | 0.876966 | 0.001629 | 0.001874 | 0.001718 |
| adapt_assoc_tpl_adt.test | RUN | 0.380504 | 0.998014 | 1.241508 | 0.001896 | 0.001708 | 0.001656 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.284574 | 0.716635 | 0.862568 | 0.001754 | 0.001819 | 0.001783 |
| adapt_assoc_tpl_struct.test | RUN | 0.312870 | 0.864422 | 1.032455 | 0.001660 | 0.001742 | 0.001679 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.283494 | 0.722233 | 0.855591 | 0.001534 | 0.001859 | 0.001456 |
| adapt_struct_named.test | RUN | 0.328342 | 0.852761 | 1.037175 | 0.001598 | 0.001839 | 0.001757 |
| adapt_struct_named_empty.test | RUN | 0.286756 | 0.699801 | 0.880029 | 0.001560 | 0.001496 | 0.001336 |
| adapt_struct.test | RUN | 0.342957 | 0.975737 | 1.147227 | 0.001670 | 0.003950 | 0.001745 |
| adapt_struct_empty.test | RUN | 0.282349 | 0.705155 | 0.885014 | 0.001449 | 0.001837 | 0.001762 |
| adapt_tpl_adt.test | RUN | 0.357131 | 1.192183 | 1.220947 | 0.001536 | 0.001717 | 0.001451 |
| adapt_tpl_adt_empty.test | RUN | 0.290495 | 0.740548 | 0.859052 | 0.001763 | 0.001660 | 0.001794 |
| adapt_tpl_struct.test | RUN | 0.296629 | 0.852473 | 0.977580 | 0.001786 | 0.001803 | 0.001620 |
| adapt_tpl_struct_empty.test | RUN | 0.286162 | 0.701964 | 0.865416 | 0.001614 | 0.001638 | 0.001365 |
| adt_attribute_proxy.test | RUN | 0.321306 | 0.726067 | 0.937102 | 0.001778 | 0.001798 | 0.001709 |
| define_struct.test | RUN | 0.392167 | 0.984068 | 1.225402 | 0.001872 | 0.001766 | 0.001806 |
| define_struct_empty.test | RUN | 0.341677 | 0.789500 | 1.014013 | 0.001920 | 0.001604 | 0.001662 |
| define_struct_move.test | RUN | 0.219997 | 0.456245 | 0.634300 | 0.001696 | 0.001677 | 0.001532 |
| define_struct_inline.test | RUN | 0.411429 | 1.147017 | 1.437146 | 0.001798 | 0.001546 | 0.001809 |
| define_struct_inline_empty.test | RUN | 0.342285 | 0.799945 | 1.019716 | 0.001493 | 0.001611 | 0.001863 |
| define_struct_inline_move.test | RUN | 0.232189 | 0.471354 | 0.645338 | 0.001739 | 0.001780 | 0.001920 |
| define_assoc_struct.test | RUN | 0.370517 | 0.919213 | 1.221040 | 0.001806 | 0.001828 | 0.001790 |
| define_assoc_struct_empty.test | RUN | 0.341246 | 0.785982 | 1.034863 | 0.001848 | 0.001824 | 0.001830 |
| define_assoc_struct_move.test | RUN | 0.224085 | 0.443344 | 0.626865 | 0.001751 | 0.001808 | 0.001942 |
| define_tpl_struct.test | RUN | 0.383491 | 0.939286 | 1.196429 | 0.001784 | 0.001516 | 0.001728 |
| define_tpl_struct_empty.test | RUN | 0.352831 | 0.796597 | 1.014361 | 0.001806 | 0.001753 | 0.001741 |
| define_tpl_struct_move.test | RUN | 0.221203 | 0.469403 | 0.628254 | 0.001481 | 0.001674 | 0.001792 |
| define_tpl_struct_inline.test | RUN | 0.396032 | 1.109204 | 1.321132 | 0.001687 | 0.001557 | 0.001744 |
| define_tpl_struct_inline_empty.test | RUN | 0.342927 | 0.785649 | 1.035729 | 0.001792 | 0.001759 | 0.001844 |
| define_tpl_struct_inline_move.test | RUN | 0.227183 | 0.491259 | 0.636943 | 0.001733 | 0.001681 | 0.001788 |
| define_assoc_tpl_struct.test | RUN | 0.379679 | 0.962424 | 1.144159 | 0.002102 | 0.001852 | 0.001758 |
| define_assoc_tpl_struct_empty.test | RUN | 0.349099 | 0.819780 | 1.009711 | 0.001572 | 0.001824 | 0.002742 |
| define_assoc_tpl_struct_move.test | RUN | 0.222110 | 0.450508 | 0.637278 | 0.001741 | 0.001731 | 0.001763 |
| std_tuple.test | RUN | 0.228606 | 0.519651 | 0.660292 | 0.001787 | 0.001662 | 0.001674 |
| std_tuple_iterator.test | RUN | 0.225613 | 0.545145 | 0.698620 | 0.001832 | 0.001517 | 0.001723 |
| ref_vector.test | RUN | 0.259643 | 0.565208 | 0.753520 | 0.001594 | 0.002354 | 0.001832 |
| flatten_view.test | RUN | 0.274499 | 0.675474 | 0.885313 | 0.001644 | 0.001729 | 0.001586 |
| github-159.test | COMPILE | 0.122614 | 0.250298 | 0.313300 | — | — | — |
| github-176.test | RUN | 0.259696 | 0.607751 | 0.741014 | 0.001756 | 0.001950 | 0.001744 |
| size.test | COMPILE | 0.218533 | 0.434737 | 0.600212 | — | — | — |
| fused.test | RUN | 0.304851 | 0.691037 | 0.887013 | 0.001596 | 0.001627 | 0.001736 |
| fused_function_object.test | RUN | 0.227793 | 0.541801 | 0.669926 | 0.001616 | 0.001447 | 0.001584 |
| fused_procedure.test | RUN | 0.291924 | 0.651450 | 0.831911 | 0.001746 | 0.001524 | 0.001638 |
| unfused.test | RUN | 0.238719 | 0.522137 | 0.649957 | 0.001639 | 0.001837 | 0.001536 |
| unfused_typed.test | RUN | 0.238388 | 0.532421 | 0.719082 | 0.001598 | 0.001718 | 0.001783 |
| make_fused.test | RUN | 0.305725 | 0.638521 | 0.870196 | 0.001824 | 0.001868 | 0.001385 |
| make_fused_function_object.test | RUN | 0.232416 | 0.495325 | 0.658364 | 0.001580 | 0.001666 | 0.001676 |
| make_fused_procedure.test | RUN | 0.301900 | 0.626452 | 0.828549 | 0.001877 | 0.001788 | 0.001533 |
| make_unfused.test | RUN | 0.239845 | 0.496635 | 0.649836 | 0.001804 | 0.001821 | 0.001783 |
| invoke.test | RUN | 0.558472 | 1.806053 | 2.305493 | 0.001733 | 0.001525 | 0.001619 |
| invoke_function_object.test | RUN | 0.295023 | 0.634374 | 0.871324 | 0.001859 | 0.001825 | 0.001728 |
| invoke_procedure.test | RUN | 0.455971 | 1.323319 | 1.779089 | 0.001533 | 0.001819 | 0.001773 |
| swap.test | RUN | 0.347455 | 0.857674 | 1.058186 | 0.001730 | 0.001813 | 0.001736 |
| is_sequence.test | COMPILE | 0.059712 | 0.121429 | 0.143503 | — | — | — |
| is_view.test | COMPILE | 0.058548 | 0.119671 | 0.139673 | — | — | — |
| pair_deque.test | COMPILE | 0.126238 | 0.272563 | 0.314795 | — | — | — |
| pair_list.test | COMPILE | 0.126891 | 0.256186 | 0.323757 | — | — | — |
| pair_map.test | COMPILE | 0.129102 | 0.265948 | 0.337250 | — | — | — |
| pair_set.test | COMPILE | 0.136592 | 0.264715 | 0.319419 | — | — | — |
| pair_vector.test | COMPILE | 0.127395 | 0.267715 | 0.310792 | — | — | — |
| pair_nest.test | COMPILE | 0.056584 | 0.107660 | 0.130175 | — | — | — |
| index_sequence.test | COMPILE | 0.046940 | 0.079109 | 0.099901 | — | — | — |
| and.test | COMPILE | 0.036000 | 0.061750 | 0.069114 | — | — | — |
| tag_of.test | COMPILE | 0.056779 | 0.118921 | 0.130045 | — | — | — |
| unused.test | COMPILE | 0.029533 | 0.074960 | 0.077488 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.054670 | 0.089049 | 0.117651 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.043566 | 0.101363 | 0.103529 | — | — | — |
| quick.test | RUN | 0.169076 | 0.375412 | 0.411450 | 0.000572 | 0.001254 | 0.001239 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.003×, 1.004× | 0.992× |
| clang | 1.000× | 1.006×, 0.995× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000998s | 0.001012s | 0.001010s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000985s | 0.001011s | 0.001025s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000993s | 0.000986s | 0.000998s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000997s | 0.001010s | 0.000989s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001006s | 0.000991s | 0.001021s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001023s | 0.001002s | 0.001005s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000999s | 0.000979s | 0.001008s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001015s | 0.001014s | 0.000994s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001003s | 0.001014s | 0.000977s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000980s | 0.000998s | 0.000990s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000988s | 0.000995s | 0.000996s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000985s | 0.001035s | 0.000984s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000989s | 0.000987s | 0.000992s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000993s | 0.000973s | 0.000987s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001009s | 0.001011s | 0.001006s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000981s | 0.001008s | 0.000984s | byte equality observed |
| adapt_struct.test | 10 | 0.000994s | 0.001024s | 0.000997s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001011s | 0.001002s | 0.000972s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001012s | 0.001004s | 0.000972s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000985s | 0.000987s | 0.000987s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001000s | 0.001004s | 0.001019s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000995s | 0.000998s | 0.000983s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001007s | 0.000997s | 0.000994s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001005s | 0.001005s | 0.000983s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000974s | 0.000999s | 0.000977s | byte equality observed |
| all.test | 10 | 0.000955s | 0.001025s | 0.000963s | byte equality observed |
| any.test | 10 | 0.000967s | 0.000985s | 0.000992s | byte equality observed |
| array.test | 10 | 0.000972s | 0.000996s | 0.000998s | byte equality observed |
| as_deque.test | 10 | 0.000978s | 0.000963s | 0.000997s | byte equality observed |
| as_list.test | 10 | 0.001027s | 0.001017s | 0.001038s | byte equality observed |
| as_map.test | 10 | 0.001005s | 0.001027s | 0.001001s | byte equality observed |
| as_map_assoc.test | 10 | 0.000991s | 0.001020s | 0.000984s | byte equality observed |
| as_set.test | 10 | 0.001016s | 0.001028s | 0.000991s | byte equality observed |
| as_vector.test | 10 | 0.001012s | 0.001022s | 0.001013s | byte equality observed |
| back_extended_deque.test | 10 | 0.000967s | 0.000987s | 0.000986s | byte equality observed |
| boost_array.test | 10 | 0.000985s | 0.000975s | 0.000984s | byte equality observed |
| boost_tuple.test | 10 | 0.000993s | 0.001015s | 0.001025s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000989s | 0.000982s | 0.000971s | byte equality observed |
| clear.test | 10 | 0.000982s | 0.000992s | 0.000998s | byte equality observed |
| cons.test | 10 | 0.001034s | 0.001007s | 0.001009s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000969s | 0.001006s | 0.000994s | byte equality observed |
| convert_deque.test | 10 | 0.000962s | 0.000977s | 0.000977s | byte equality observed |
| convert_list.test | 10 | 0.000999s | 0.000998s | 0.000997s | byte equality observed |
| convert_std_pair.test | 10 | 0.000966s | 0.000991s | 0.000986s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000985s | 0.000990s | 0.000973s | byte equality observed |
| convert_vector.test | 10 | 0.000966s | 0.000955s | 0.000980s | byte equality observed |
| copy.test | 10 | 0.000971s | 0.000967s | 0.000986s | byte equality observed |
| count.test | 10 | 0.000975s | 0.000969s | 0.000985s | byte equality observed |
| count_if.test | 10 | 0.000973s | 0.000999s | 0.000998s | byte equality observed |
| deduce_sequence.test | 10 | 0.000981s | 0.000970s | 0.000994s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001014s | 0.001001s | 0.000987s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001011s | 0.000998s | 0.001023s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000968s | 0.000968s | 0.000964s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001014s | 0.001003s | 0.001004s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001008s | 0.001036s | 0.001004s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000972s | 0.000992s | 0.000973s | byte equality observed |
| define_struct.test | 10 | 0.000996s | 0.001005s | 0.001007s | byte equality observed |
| define_struct_empty.test | 10 | 0.000998s | 0.001024s | 0.001004s | byte equality observed |
| define_struct_inline.test | 10 | 0.000985s | 0.001018s | 0.001015s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001003s | 0.001019s | 0.000992s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000960s | 0.000981s | 0.000965s | byte equality observed |
| define_struct_move.test | 10 | 0.000971s | 0.000987s | 0.000990s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001004s | 0.001014s | 0.000992s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001006s | 0.001017s | 0.000974s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001020s | 0.001007s | 0.000993s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001007s | 0.000993s | 0.000977s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000984s | 0.000977s | 0.000952s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001007s | 0.000942s | 0.000986s | byte equality observed |
| deque_comparison.test | 10 | 0.000979s | 0.000949s | 0.000967s | byte equality observed |
| deque_construction.test | 10 | 0.000990s | 0.000953s | 0.000989s | byte equality observed |
| deque_copy.test | 10 | 0.000977s | 0.000969s | 0.000993s | byte equality observed |
| deque_hash.test | 10 | 0.000990s | 0.000949s | 0.000992s | byte equality observed |
| deque_iterator.test | 10 | 0.000986s | 0.000951s | 0.000959s | byte equality observed |
| deque_make.test | 10 | 0.001016s | 0.000974s | 0.000998s | byte equality observed |
| deque_misc.test | 10 | 0.000994s | 0.000968s | 0.000966s | byte equality observed |
| deque_move.test | 10 | 0.001000s | 0.000996s | 0.000980s | byte equality observed |
| deque_mutate.test | 10 | 0.000980s | 0.000984s | 0.000961s | byte equality observed |
| deque_nest.test | 10 | 0.000967s | 0.000961s | 0.000959s | byte equality observed |
| deque_tie.test | 10 | 0.000955s | 0.001002s | 0.000979s | byte equality observed |
| deque_value_at.test | 10 | 0.000982s | 0.000996s | 0.000950s | byte equality observed |
| erase.test | 10 | 0.001003s | 0.001008s | 0.001026s | byte equality observed |
| erase_key.test | 10 | 0.001018s | 0.001009s | 0.001005s | byte equality observed |
| filter.test | 10 | 0.001006s | 0.001027s | 0.001006s | byte equality observed |
| filter_if.test | 10 | 0.001012s | 0.000996s | 0.001011s | byte equality observed |
| filter_view.test | 10 | 0.001015s | 0.000974s | 0.000982s | byte equality observed |
| find.test | 10 | 0.001022s | 0.000993s | 0.000996s | byte equality observed |
| find_if.test | 10 | 0.000990s | 0.001008s | 0.001011s | byte equality observed |
| flatten.test | 10 | 0.000980s | 0.000979s | 0.001019s | byte equality observed |
| flatten_view.test | 10 | 0.000967s | 0.000981s | 0.001011s | byte equality observed |
| fold.test | 10 | 0.000995s | 0.000993s | 0.000999s | byte equality observed |
| for_each.test | 10 | 0.000998s | 0.001016s | 0.001008s | byte equality observed |
| front_extended_deque.test | 10 | 0.000961s | 0.000968s | 0.000973s | byte equality observed |
| fused.test | 10 | 0.000983s | 0.000993s | 0.000990s | byte equality observed |
| fused_function_object.test | 10 | 0.000975s | 0.000964s | 0.000997s | byte equality observed |
| fused_procedure.test | 10 | 0.000966s | 0.000983s | 0.000974s | byte equality observed |
| github-176.test | 10 | 0.000979s | 0.000991s | 0.000957s | byte equality observed |
| hash.test | 10 | 0.000987s | 0.000975s | 0.000981s | byte equality observed |
| identity_view.test | 10 | 0.000996s | 0.001016s | 0.000992s | byte equality observed |
| insert.test | 10 | 0.001012s | 0.001034s | 0.001010s | byte equality observed |
| insert_range.test | 10 | 0.001011s | 0.001025s | 0.001014s | byte equality observed |
| invoke.test | 10 | 0.000987s | 0.000963s | 0.000974s | byte equality observed |
| invoke_function_object.test | 10 | 0.000982s | 0.000988s | 0.000972s | byte equality observed |
| invoke_procedure.test | 10 | 0.000993s | 0.000984s | 0.000986s | byte equality observed |
| io.test | 10 | 0.001139s | 0.001110s | 0.001142s | byte equality observed |
| iter_fold.test | 10 | 0.000997s | 0.001010s | 0.001053s | byte equality observed |
| iterator_range.test | 10 | 0.001030s | 0.001042s | 0.001014s | byte equality observed |
| join.test | 10 | 0.000985s | 0.000964s | 0.001002s | byte equality observed |
| joint_view.test | 10 | 0.001034s | 0.001049s | 0.001048s | byte equality observed |
| list_comparison.test | 10 | 0.000969s | 0.000980s | 0.000961s | byte equality observed |
| list_construction.test | 10 | 0.000980s | 0.000991s | 0.000967s | byte equality observed |
| list_copy.test | 10 | 0.000976s | 0.000965s | 0.000974s | byte equality observed |
| list_hash.test | 10 | 0.000974s | 0.000981s | 0.000967s | byte equality observed |
| list_iterator.test | 10 | 0.000961s | 0.000980s | 0.000972s | byte equality observed |
| list_make.test | 10 | 0.000969s | 0.000962s | 0.000955s | byte equality observed |
| list_misc.test | 10 | 0.000979s | 0.000994s | 0.001014s | byte equality observed |
| list_mutate.test | 10 | 0.000983s | 0.000990s | 0.000989s | byte equality observed |
| list_nest.test | 10 | 0.000972s | 0.000994s | 0.000979s | byte equality observed |
| list_tie.test | 10 | 0.000979s | 0.000946s | 0.000990s | byte equality observed |
| list_value_at.test | 10 | 0.000979s | 0.000943s | 0.000980s | byte equality observed |
| make_fused.test | 10 | 0.000995s | 0.000981s | 0.000988s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000977s | 0.000968s | 0.000972s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000973s | 0.001001s | 0.000941s | byte equality observed |
| make_list.test | 10 | 0.000986s | 0.000971s | 0.000949s | byte equality observed |
| make_unfused.test | 10 | 0.000967s | 0.000966s | 0.000954s | byte equality observed |
| make_vector.test | 10 | 0.000977s | 0.000996s | 0.000946s | byte equality observed |
| map.test | 10 | 0.001015s | 0.001026s | 0.001000s | byte equality observed |
| map_comparison.test | 10 | 0.000977s | 0.000968s | 0.001003s | byte equality observed |
| map_construction.test | 10 | 0.000990s | 0.001003s | 0.000978s | byte equality observed |
| map_copy.test | 10 | 0.001001s | 0.000984s | 0.000981s | byte equality observed |
| map_misc.test | 10 | 0.000992s | 0.000971s | 0.000982s | byte equality observed |
| map_move.test | 10 | 0.000997s | 0.001008s | 0.001002s | byte equality observed |
| map_mutate.test | 10 | 0.000980s | 0.000972s | 0.001029s | byte equality observed |
| map_tie.test | 10 | 0.000987s | 0.000978s | 0.000967s | byte equality observed |
| move.test | 10 | 0.000967s | 0.001019s | 0.000980s | byte equality observed |
| nil.test | 10 | 0.000997s | 0.000977s | 0.000996s | byte equality observed |
| none.test | 10 | 0.001015s | 0.000984s | 0.000964s | byte equality observed |
| nview.test | 10 | 0.000982s | 0.001018s | 0.000970s | byte equality observed |
| pop_back.test | 10 | 0.001005s | 0.001020s | 0.001003s | byte equality observed |
| pop_front.test | 10 | 0.000987s | 0.001012s | 0.000995s | byte equality observed |
| push_back.test | 10 | 0.001038s | 0.001025s | 0.000999s | byte equality observed |
| push_front.test | 10 | 0.001028s | 0.001019s | 0.001015s | byte equality observed |
| quick.test | 10 | 0.000466s | 0.000993s | 0.000933s | byte equality observed |
| ref_vector.test | 10 | 0.000998s | 0.000999s | 0.000973s | byte equality observed |
| remove.test | 10 | 0.001019s | 0.001032s | 0.001006s | byte equality observed |
| remove_if.test | 10 | 0.001009s | 0.001001s | 0.001031s | byte equality observed |
| repetitive_view.test | 10 | 0.000989s | 0.000982s | 0.000989s | byte equality observed |
| replace.test | 10 | 0.000997s | 0.001007s | 0.000991s | byte equality observed |
| replace_if.test | 10 | 0.001005s | 0.000996s | 0.001004s | byte equality observed |
| reverse.test | 10 | 0.001015s | 0.001017s | 0.000986s | byte equality observed |
| reverse_fold.test | 10 | 0.001006s | 0.000994s | 0.000992s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000992s | 0.000991s | 0.000985s | byte equality observed |
| reverse_view.test | 10 | 0.001005s | 0.001013s | 0.001020s | byte equality observed |
| segmented_find.test | 10 | 0.000962s | 0.000979s | 0.000972s | byte equality observed |
| segmented_find_if.test | 10 | 0.000987s | 0.000979s | 0.000978s | byte equality observed |
| segmented_fold.test | 10 | 0.000999s | 0.001000s | 0.001053s | byte equality observed |
| segmented_for_each.test | 10 | 0.001002s | 0.001015s | 0.001000s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001036s | 0.001022s | 0.001018s | byte equality observed |
| set.test | 10 | 0.001020s | 0.001019s | 0.000992s | byte equality observed |
| single_view.test | 10 | 0.001012s | 0.001008s | 0.001011s | byte equality observed |
| std_array.test | 10 | 0.000976s | 0.000958s | 0.000979s | byte equality observed |
| std_pair.test | 10 | 0.001002s | 0.001018s | 0.001030s | byte equality observed |
| std_tuple.test | 10 | 0.000975s | 0.000981s | 0.000980s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000979s | 0.001027s | 0.000955s | byte equality observed |
| swap.test | 10 | 0.000988s | 0.000976s | 0.000981s | byte equality observed |
| transform.test | 10 | 0.001001s | 0.001001s | 0.001024s | byte equality observed |
| transform_view.test | 10 | 0.001020s | 0.001020s | 0.001008s | byte equality observed |
| tuple_comparison.test | 10 | 0.000970s | 0.000959s | 0.000958s | byte equality observed |
| tuple_construction.test | 10 | 0.000973s | 0.001008s | 0.000967s | byte equality observed |
| tuple_conversion.test | 10 | 0.000983s | 0.000978s | 0.000952s | byte equality observed |
| tuple_copy.test | 10 | 0.000992s | 0.000965s | 0.000973s | byte equality observed |
| tuple_element.test | 10 | 0.001006s | 0.000972s | 0.001010s | byte equality observed |
| tuple_hash.test | 10 | 0.000991s | 0.000985s | 0.000983s | byte equality observed |
| tuple_make.test | 10 | 0.000985s | 0.001003s | 0.000987s | byte equality observed |
| tuple_misc.test | 10 | 0.000989s | 0.000969s | 0.000983s | byte equality observed |
| tuple_mutate.test | 10 | 0.000966s | 0.000952s | 0.000983s | byte equality observed |
| tuple_nest.test | 10 | 0.000976s | 0.001000s | 0.000992s | byte equality observed |
| tuple_tie.test | 10 | 0.000972s | 0.000971s | 0.000971s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000973s | 0.000963s | 0.001015s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000965s | 0.000981s | 0.000983s | byte equality observed |
| unfused.test | 10 | 0.000975s | 0.000972s | 0.001009s | byte equality observed |
| unfused_typed.test | 10 | 0.000977s | 0.000972s | 0.000981s | byte equality observed |
| vector_comparison.test | 10 | 0.000986s | 0.000958s | 0.000969s | byte equality observed |
| vector_construction.test | 10 | 0.000998s | 0.000976s | 0.000993s | byte equality observed |
| vector_conversion.test | 10 | 0.000976s | 0.000994s | 0.001002s | byte equality observed |
| vector_copy.test | 10 | 0.000979s | 0.000994s | 0.000999s | byte equality observed |
| vector_hash.test | 10 | 0.000975s | 0.000983s | 0.000957s | byte equality observed |
| vector_iterator.test | 10 | 0.000991s | 0.000954s | 0.000956s | byte equality observed |
| vector_make.test | 10 | 0.001005s | 0.000990s | 0.000978s | byte equality observed |
| vector_misc.test | 10 | 0.000999s | 0.000989s | 0.001004s | byte equality observed |
| vector_move.test | 10 | 0.001000s | 0.001000s | 0.000989s | byte equality observed |
| vector_mutate.test | 10 | 0.000974s | 0.000953s | 0.000945s | byte equality observed |
| vector_n.test | 10 | 0.001019s | 0.001009s | 0.000997s | byte equality observed |
| vector_nest.test | 10 | 0.000978s | 0.000979s | 0.000960s | byte equality observed |
| vector_tie.test | 10 | 0.000990s | 0.001000s | 0.000954s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000982s | 0.000995s | 0.000971s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000984s | 0.000993s | 0.000979s | byte equality observed |
| vector_value_at.test | 10 | 0.000994s | 0.000993s | 0.000984s | byte equality observed |
| zip.test | 10 | 0.000989s | 0.000967s | 0.000967s | byte equality observed |
| zip2.test | 10 | 0.000960s | 0.000965s | 0.000974s | byte equality observed |
| zip_ignore.test | 10 | 0.000981s | 0.000958s | 0.000979s | byte equality observed |
| zip_view.test | 10 | 0.001005s | 0.000949s | 0.000959s | byte equality observed |
| zip_view2.test | 10 | 0.001007s | 0.000989s | 0.000960s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000976s | 0.000984s | 0.000972s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
