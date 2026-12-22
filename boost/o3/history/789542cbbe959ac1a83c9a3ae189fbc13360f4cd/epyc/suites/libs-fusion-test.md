# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.362794 | 0.769494 | 1.045002 | 0.001817 | 0.001596 | 0.001668 |
| any.test | RUN | 0.359172 | 0.734758 | 0.988755 | 0.001576 | 0.001632 | 0.001763 |
| clear.test | RUN | 0.260632 | 0.662303 | 0.822212 | 0.001537 | 0.001727 | 0.001599 |
| copy.test | RUN | 0.220942 | 0.498195 | 0.661642 | 0.001670 | 0.001656 | 0.001767 |
| count.test | RUN | 0.246679 | 0.545656 | 0.724253 | 0.001694 | 0.001899 | 0.001605 |
| count_if.test | RUN | 0.234485 | 0.516655 | 0.669810 | 0.001646 | 0.001819 | 0.001670 |
| erase.test | RUN | 0.337089 | 0.912898 | 1.075537 | 0.001598 | 0.001981 | 0.001779 |
| erase_key.test | RUN | 0.315057 | 0.896424 | 1.024841 | 0.001802 | 0.001934 | 0.001546 |
| filter.test | RUN | 0.289691 | 0.758494 | 0.925100 | 0.001781 | 0.001980 | 0.001771 |
| filter_if.test | RUN | 0.323284 | 0.904144 | 1.093795 | 0.001603 | 0.001780 | 0.001881 |
| find.test | RUN | 0.285462 | 0.628020 | 0.810322 | 0.001565 | 0.001739 | 0.001721 |
| find_if.test | RUN | 0.262859 | 0.564414 | 0.801738 | 0.001792 | 0.001896 | 0.001796 |
| fold.test | RUN | 0.297479 | 0.707467 | 0.937389 | 0.002125 | 0.002012 | 0.001686 |
| for_each.test | RUN | 0.263755 | 0.639080 | 0.804093 | 0.001699 | 0.002011 | 0.001796 |
| insert.test | RUN | 0.386238 | 1.174115 | 1.296540 | 0.001665 | 0.001896 | 0.001579 |
| insert_range.test | RUN | 0.383540 | 1.198194 | 1.320019 | 0.001848 | 0.001828 | 0.001280 |
| iter_fold.test | RUN | 0.457801 | 1.152416 | 1.593317 | 0.001828 | 0.002032 | 0.001787 |
| move.test | RUN | 0.227681 | 0.538530 | 0.684409 | 0.001800 | 0.002014 | 0.001696 |
| none.test | RUN | 0.375846 | 0.747307 | 0.994828 | 0.001589 | 0.001904 | 0.001749 |
| pop_back.test | RUN | 0.352016 | 1.022558 | 1.192451 | 0.001858 | 0.001965 | 0.001735 |
| pop_front.test | RUN | 0.300789 | 0.804704 | 0.965140 | 0.001934 | 0.001873 | 0.001613 |
| push_back.test | RUN | 0.368323 | 1.185394 | 1.245122 | 0.001882 | 0.001777 | 0.001946 |
| push_front.test | RUN | 0.341935 | 0.952602 | 1.074561 | 0.001710 | 0.001916 | 0.001854 |
| remove.test | RUN | 0.374604 | 1.077363 | 1.279818 | 0.001528 | 0.001502 | 0.001730 |
| remove_if.test | RUN | 0.334566 | 0.920350 | 1.108763 | 0.001741 | 0.001818 | 0.001758 |
| replace.test | RUN | 0.320906 | 0.886500 | 1.002846 | 0.001830 | 0.001813 | 0.001601 |
| replace_if.test | RUN | 0.309896 | 0.880857 | 0.993488 | 0.001898 | 0.001836 | 0.001846 |
| reverse_fold.test | RUN | 0.487127 | 1.263744 | 1.750681 | 0.001880 | 0.001997 | 0.001515 |
| reverse_iter_fold.test | RUN | 0.514978 | 1.311474 | 1.846035 | 0.001874 | 0.001653 | 0.001590 |
| reverse.test | RUN | 0.321048 | 0.892884 | 1.027231 | 0.001835 | 0.001678 | 0.001641 |
| segmented_for_each.test | RUN | 0.523921 | 1.746445 | 2.115155 | 0.001940 | 0.001504 | 0.001526 |
| segmented_find.test | RUN | 0.327628 | 0.917848 | 1.190024 | 0.001639 | 0.001820 | 0.001589 |
| segmented_find_if.test | RUN | 0.336956 | 0.938486 | 1.173000 | 0.001816 | 0.001806 | 0.001811 |
| segmented_fold.test | RUN | 0.426003 | 1.231282 | 1.491700 | 0.001931 | 0.001902 | 0.001744 |
| transform.test | RUN | 0.331022 | 0.956912 | 1.074640 | 0.001646 | 0.002036 | 0.001760 |
| join.test | RUN | 0.244892 | 0.578703 | 0.762458 | 0.001684 | 0.001782 | 0.001796 |
| zip.test | RUN | 0.437136 | 1.133985 | 1.465457 | 0.001844 | 0.002068 | 0.001747 |
| zip2.test | RUN | 0.428606 | 1.076401 | 1.367750 | 0.001784 | 0.001848 | 0.001704 |
| zip_ignore.test | RUN | 0.321087 | 0.769711 | 0.940200 | 0.001660 | 0.001545 | 0.001856 |
| flatten.test | RUN | 0.297217 | 0.792486 | 0.952805 | 0.001549 | 0.001812 | 0.001800 |
| ticket-5490.test | COMPILE | 0.158259 | 0.352212 | 0.411734 | — | — | — |
| as_deque.test | RUN | 0.306937 | 0.767458 | 1.019655 | 0.001571 | 0.001701 | 0.001822 |
| as_list.test | RUN | 0.337004 | 0.932847 | 1.075394 | 0.001676 | 0.001912 | 0.001664 |
| as_map.test | RUN | 0.333960 | 0.931623 | 1.093454 | 0.001601 | 0.001917 | 0.001844 |
| as_map_assoc.test | RUN | 0.325225 | 0.880515 | 1.016458 | 0.001689 | 0.001743 | 0.001590 |
| as_set.test | RUN | 0.375538 | 1.059285 | 1.249665 | 0.001579 | 0.001603 | 0.001999 |
| as_vector.test | RUN | 0.335456 | 0.964713 | 1.127266 | 0.001746 | 0.001850 | 0.001433 |
| boost_tuple.test | RUN | 0.355949 | 0.968949 | 1.112664 | 0.001535 | 0.001848 | 0.001761 |
| boost_tuple_iterator.test | RUN | 0.232157 | 0.563911 | 0.686545 | 0.001568 | 0.001790 | 0.001817 |
| cons.test | RUN | 0.420254 | 1.037994 | 1.301836 | 0.001596 | 0.001605 | 0.001542 |
| convert_boost_tuple.test | RUN | 0.266155 | 0.811213 | 0.860578 | 0.001553 | 0.001594 | 0.001640 |
| convert_deque.test | RUN | 0.271674 | 0.795474 | 0.863211 | 0.001817 | 0.001843 | 0.001460 |
| convert_list.test | RUN | 0.268527 | 0.821047 | 0.876046 | 0.001560 | 0.001814 | 0.001657 |
| convert_std_pair.test | RUN | 0.279461 | 0.833066 | 0.889279 | 0.001830 | 0.001574 | 0.001559 |
| convert_std_tuple.test | RUN | 0.268601 | 0.818683 | 0.864575 | 0.001815 | 0.001734 | 0.001447 |
| convert_vector.test | RUN | 0.266558 | 0.823200 | 0.861068 | 0.001331 | 0.001614 | 0.001739 |
| filter_view.test | RUN | 0.321175 | 0.886019 | 1.024674 | 0.001532 | 0.001883 | 0.001874 |
| hash.test | RUN | 0.324734 | 0.751799 | 1.008768 | 0.001818 | 0.001904 | 0.001806 |
| io.test | RUN | 0.351140 | 1.067320 | 1.171946 | 0.001712 | 0.002044 | 0.001836 |
| iterator_range.test | RUN | 0.307901 | 0.808680 | 0.968787 | 0.001631 | 0.002026 | 0.002022 |
| joint_view.test | RUN | 0.409093 | 1.360558 | 1.445964 | 0.001955 | 0.001840 | 0.001872 |
| list_comparison.test | RUN | 0.236538 | 0.583918 | 0.699587 | 0.001843 | 0.001804 | 0.001690 |
| list_construction.test | RUN | 0.233999 | 0.529902 | 0.672001 | 0.001609 | 0.001565 | 0.001585 |
| list_copy.test | RUN | 0.346417 | 0.991373 | 1.170644 | 0.001648 | 0.001621 | 0.001657 |
| list_iterator.test | RUN | 0.232757 | 0.542510 | 0.687097 | 0.001548 | 0.001689 | 0.001576 |
| list_hash.test | RUN | 0.316722 | 1.035964 | 0.967459 | 0.001535 | 0.001889 | 0.001844 |
| list_make.test | RUN | 0.247488 | 0.611547 | 0.733122 | 0.001791 | 0.001784 | 0.001699 |
| list_misc.test | RUN | 0.311763 | 0.692549 | 0.910947 | 0.001559 | 0.002023 | 0.001880 |
| list_mutate.test | RUN | 0.220936 | 0.483353 | 0.596039 | 0.001830 | 0.001829 | 0.001844 |
| list_nest.test | RUN | 0.430263 | 1.362489 | 1.666625 | 0.001520 | 0.001757 | 0.001719 |
| list_tie.test | RUN | 0.232369 | 0.542917 | 0.699427 | 0.001635 | 0.001798 | 0.001912 |
| list_value_at.test | RUN | 0.224482 | 0.520143 | 0.664146 | 0.001752 | 0.001779 | 0.001883 |
| deque_comparison.test | RUN | 0.250585 | 0.592291 | 0.732991 | 0.001483 | 0.001510 | 0.001733 |
| deque_construction.test | RUN | 0.230885 | 0.538566 | 0.727267 | 0.001860 | 0.002050 | 0.001726 |
| deque_copy.test | RUN | 0.336965 | 0.925723 | 1.077625 | 0.001527 | 0.001802 | 0.001806 |
| deque_iterator.test | RUN | 0.233720 | 0.581739 | 0.700087 | 0.001645 | 0.001622 | 0.001857 |
| deque_hash.test | RUN | 0.328897 | 1.001058 | 0.983612 | 0.001777 | 0.002008 | 0.001812 |
| deque_is_constructible.test | COMPILE | 0.121558 | 0.265867 | 0.333118 | — | — | — |
| deque_make.test | RUN | 0.262012 | 0.562812 | 0.715664 | 0.001697 | 0.001948 | 0.001802 |
| deque_misc.test | RUN | 0.331166 | 0.699392 | 0.881861 | 0.001378 | 0.001778 | 0.001502 |
| deque_move.test | RUN | 0.265594 | 0.598515 | 0.699893 | 0.001742 | 0.001862 | 0.001620 |
| deque_mutate.test | RUN | 0.237781 | 0.483755 | 0.609307 | 0.001552 | 0.001768 | 0.001865 |
| deque_nest.test | RUN | 0.610685 | 2.201024 | 2.644927 | 0.001877 | 0.001721 | 0.001692 |
| deque_tie.test | RUN | 0.221546 | 0.497694 | 0.682253 | 0.001363 | 0.001530 | 0.001808 |
| deque_value_at.test | RUN | 0.227884 | 0.523066 | 0.637703 | 0.001646 | 0.001928 | 0.001549 |
| front_extended_deque.test | RUN | 0.307805 | 0.730851 | 0.939346 | 0.001782 | 0.002066 | 0.001734 |
| back_extended_deque.test | RUN | 0.320077 | 0.718999 | 0.982865 | 0.001590 | 0.003980 | 0.001849 |
| make_list.test | RUN | 0.242136 | 0.631873 | 0.727329 | 0.001870 | 0.001946 | 0.001858 |
| make_vector.test | RUN | 0.250117 | 0.516563 | 0.714476 | 0.001624 | 0.001616 | 0.001812 |
| map.test | RUN | 0.339719 | 0.937263 | 1.076689 | 0.001674 | 0.001840 | 0.001869 |
| map_comparison.test | RUN | 0.243696 | 0.570946 | 0.750501 | 0.001765 | 0.001626 | 0.001712 |
| map_construction.test | RUN | 0.237876 | 0.592180 | 0.703067 | 0.001893 | 0.001731 | 0.001491 |
| map_copy.test | RUN | 0.287772 | 0.701077 | 0.896935 | 0.001760 | 0.001779 | 0.001772 |
| map_misc.test | RUN | 0.306897 | 0.705485 | 0.882970 | 0.001570 | 0.001582 | 0.001564 |
| map_move.test | RUN | 0.243370 | 0.593734 | 0.698003 | 0.001507 | 0.001625 | 0.001402 |
| map_mutate.test | RUN | 0.218375 | 0.483247 | 0.625166 | 0.001543 | 0.001706 | 0.001395 |
| map_tie.test | RUN | 0.224676 | 0.488714 | 0.622164 | 0.001722 | 0.001627 | 0.001724 |
| nil.test | RUN | 0.153490 | 0.338477 | 0.445299 | 0.001816 | 0.001945 | 0.001770 |
| nview.test | RUN | 0.296677 | 0.722389 | 0.896205 | 0.001887 | 0.001962 | 0.001691 |
| reverse_view.test | RUN | 0.396297 | 1.178926 | 1.340754 | 0.001698 | 0.001930 | 0.001806 |
| segmented_iterator_range.test | RUN | 0.457749 | 1.410711 | 1.660398 | 0.001928 | 0.001850 | 0.001881 |
| set.test | RUN | 0.294453 | 0.816561 | 0.937724 | 0.001647 | 0.001610 | 0.001719 |
| single_view.test | RUN | 0.269140 | 0.721522 | 0.839338 | 0.001865 | 0.001853 | 0.001814 |
| std_pair.test | RUN | 0.330280 | 0.930473 | 1.102494 | 0.001778 | 0.001649 | 0.001816 |
| boost_array.test | RUN | 0.287363 | 0.621706 | 0.801224 | 0.001568 | 0.001704 | 0.001812 |
| array.test | RUN | 0.282809 | 0.662994 | 0.821262 | 0.001526 | 0.001710 | 0.001766 |
| std_array.test | RUN | 0.283459 | 0.638084 | 0.778413 | 0.001804 | 0.001762 | 0.001746 |
| tuple_comparison.test | RUN | 0.255545 | 0.600162 | 0.716312 | 0.001726 | 0.001646 | 0.001835 |
| tuple_construction.test | RUN | 0.259506 | 0.613632 | 0.768463 | 0.001453 | 0.001808 | 0.001690 |
| tuple_conversion.test | RUN | 0.541648 | 1.862159 | 2.449884 | 0.001610 | 0.001961 | 0.001640 |
| tuple_copy.test | RUN | 0.374069 | 1.094924 | 1.287192 | 0.001767 | 0.001633 | 0.001692 |
| tuple_element.test | RUN | 0.240951 | 0.537541 | 0.724845 | 0.001633 | 0.001894 | 0.001732 |
| tuple_make.test | RUN | 0.260698 | 0.633064 | 0.791205 | 0.001710 | 0.002016 | 0.001816 |
| tuple_misc.test | RUN | 0.324298 | 0.762566 | 0.991976 | 0.001618 | 0.001880 | 0.001812 |
| tuple_mutate.test | RUN | 0.232889 | 0.512241 | 0.665527 | 0.001792 | 0.002020 | 0.001554 |
| tuple_nest.test | RUN | 0.875943 | 3.821353 | 4.686156 | 0.001801 | 0.001732 | 0.001829 |
| tuple_hash.test | RUN | 0.341608 | 1.091460 | 0.997213 | 0.001814 | 0.001926 | 0.001363 |
| tuple_tie.test | RUN | 0.245462 | 0.557963 | 0.746190 | 0.001712 | 0.002019 | 0.001569 |
| tuple_traits__maybe_variadic.test | RUN | 0.263377 | 0.687830 | 0.814216 | 0.001816 | 0.001996 | 0.001642 |
| tuple_traits__no_variadic.test | RUN | 0.306390 | 0.720463 | 0.828486 | 0.001865 | 0.001992 | 0.001816 |
| transform_view.test | RUN | 0.408108 | 1.172865 | 1.304684 | 0.001758 | 0.001824 | 0.001932 |
| identity_view.test | RUN | 0.377169 | 1.058728 | 1.247645 | 0.001684 | 0.001936 | 0.003140 |
| vector_comparison.test | RUN | 0.244738 | 0.581391 | 0.726776 | 0.001503 | 0.001704 | 0.001785 |
| vector_construction.test | RUN | 0.238647 | 0.542075 | 0.691055 | 0.001794 | 0.001708 | 0.001901 |
| vector_conversion.test | RUN | 0.627179 | 2.406089 | 3.265493 | 0.001820 | 0.001819 | 0.001864 |
| vector_copy.test | RUN | 0.368495 | 1.033925 | 1.297537 | 0.001589 | 0.002009 | 0.001640 |
| vector_iterator.test | RUN | 0.230975 | 0.586660 | 0.659839 | 0.001897 | 0.001776 | 0.001857 |
| vector_make.test | RUN | 0.243418 | 0.587140 | 0.723192 | 0.001720 | 0.001758 | 0.001788 |
| vector_misc.test | RUN | 0.309736 | 0.798169 | 0.907459 | 0.001748 | 0.001673 | 0.001651 |
| vector_move.test | RUN | 0.243183 | 0.615406 | 0.714376 | 0.001580 | 0.001647 | 0.001857 |
| vector_mutate.test | RUN | 0.215023 | 0.500747 | 0.645872 | 0.001496 | 0.001526 | 0.001508 |
| vector_n.test | RUN | 0.263004 | 0.620511 | 0.835759 | 0.001936 | 0.001920 | 0.001794 |
| vector_nest.test | RUN | 0.874465 | 3.941336 | 4.713188 | 0.001664 | 0.001742 | 0.001835 |
| vector_hash.test | RUN | 0.315231 | 1.008698 | 0.995826 | 0.001808 | 0.001870 | 0.001918 |
| vector_tie.test | RUN | 0.227816 | 0.542444 | 0.678934 | 0.001779 | 0.001749 | 0.001887 |
| vector_traits__maybe_variadic.test | RUN | 0.257273 | 0.652511 | 0.710311 | 0.001897 | 0.001776 | 0.001871 |
| vector_traits__no_variadic.test | RUN | 0.264571 | 0.656985 | 0.794399 | 0.001721 | 0.001866 | 0.001561 |
| vector_value_at.test | RUN | 0.222369 | 0.506231 | 0.645615 | 0.001537 | 0.001860 | 0.001692 |
| zip_view.test | RUN | 0.461920 | 1.242654 | 1.675880 | 0.001720 | 0.001793 | 0.001522 |
| zip_view2.test | RUN | 0.380257 | 0.935271 | 1.235498 | 0.001866 | 0.001794 | 0.001416 |
| zip_view_ignore.test | RUN | 0.350617 | 0.856755 | 1.121926 | 0.001798 | 0.002006 | 0.001695 |
| repetitive_view.test | RUN | 0.597370 | 1.602624 | 2.147995 | 0.001660 | 0.001888 | 0.001580 |
| deduce_sequence.test | RUN | 0.288304 | 0.683836 | 0.863882 | 0.001738 | 0.001820 | 0.001856 |
| adapt_adt_named.test | RUN | 0.332143 | 0.940818 | 1.087701 | 0.001577 | 0.001792 | 0.001854 |
| adapt_adt_named_empty.test | RUN | 0.295569 | 0.743036 | 0.878029 | 0.001809 | 0.001902 | 0.001751 |
| adapt_adt.test | RUN | 0.375255 | 1.217833 | 1.299189 | 0.001535 | 0.001869 | 0.001852 |
| adapt_adt_empty.test | RUN | 0.288356 | 0.726276 | 0.873874 | 0.001801 | 0.002012 | 0.001783 |
| adapt_assoc_adt_named.test | RUN | 0.369269 | 0.968419 | 1.201592 | 0.001651 | 0.001964 | 0.001704 |
| adapt_assoc_adt_named_empty.test | RUN | 0.293240 | 0.749943 | 0.919350 | 0.001737 | 0.001458 | 0.001816 |
| adapt_assoc_adt.test | RUN | 0.378408 | 0.978128 | 1.244102 | 0.004603 | 0.001845 | 0.001501 |
| adapt_assoc_adt_empty.test | RUN | 0.295073 | 0.730438 | 0.909007 | 0.001838 | 0.001876 | 0.001713 |
| adapt_assoc_struct_named.test | RUN | 0.393116 | 0.971700 | 1.143329 | 0.001764 | 0.002656 | 0.001664 |
| adapt_assoc_struct_named_empty.test | RUN | 0.304788 | 0.757810 | 0.870593 | 0.001874 | 0.001786 | 0.001698 |
| adapt_assoc_struct.test | RUN | 0.347398 | 0.872678 | 1.073197 | 0.001857 | 0.001978 | 0.001422 |
| adapt_assoc_struct_empty.test | RUN | 0.290527 | 0.725096 | 0.902508 | 0.001971 | 0.001856 | 0.001587 |
| adapt_assoc_tpl_adt.test | RUN | 0.401877 | 1.048446 | 1.246622 | 0.001705 | 0.001972 | 0.001950 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.298905 | 0.756426 | 0.903719 | 0.001808 | 0.001886 | 0.001851 |
| adapt_assoc_tpl_struct.test | RUN | 0.318524 | 0.870392 | 1.047057 | 0.001599 | 0.001764 | 0.001569 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.286621 | 0.752474 | 0.905426 | 0.001462 | 0.002066 | 0.001482 |
| adapt_struct_named.test | RUN | 0.325874 | 0.905974 | 1.023330 | 0.001632 | 0.001835 | 0.001764 |
| adapt_struct_named_empty.test | RUN | 0.299614 | 0.732738 | 0.882440 | 0.001830 | 0.001620 | 0.001648 |
| adapt_struct.test | RUN | 0.366262 | 1.049126 | 1.194268 | 0.001766 | 0.001903 | 0.001859 |
| adapt_struct_empty.test | RUN | 0.287983 | 0.752680 | 0.884537 | 0.002022 | 0.001890 | 0.001771 |
| adapt_tpl_adt.test | RUN | 0.380303 | 1.178854 | 1.257001 | 0.001794 | 0.001612 | 0.001752 |
| adapt_tpl_adt_empty.test | RUN | 0.297625 | 0.761726 | 0.883916 | 0.001812 | 0.001845 | 0.001756 |
| adapt_tpl_struct.test | RUN | 0.315156 | 0.822831 | 0.943073 | 0.001780 | 0.001628 | 0.001828 |
| adapt_tpl_struct_empty.test | RUN | 0.288006 | 0.772175 | 0.898710 | 0.001706 | 0.001799 | 0.001840 |
| adt_attribute_proxy.test | RUN | 0.327257 | 0.734402 | 0.936187 | 0.001750 | 0.002012 | 0.001909 |
| define_struct.test | RUN | 0.396755 | 1.029376 | 1.208416 | 0.001903 | 0.002066 | 0.001848 |
| define_struct_empty.test | RUN | 0.344159 | 0.821933 | 0.989581 | 0.001845 | 0.001779 | 0.001776 |
| define_struct_move.test | RUN | 0.233355 | 0.479939 | 0.620144 | 0.001495 | 0.001881 | 0.001642 |
| define_struct_inline.test | RUN | 0.416914 | 1.222842 | 1.435533 | 0.001804 | 0.002026 | 0.001674 |
| define_struct_inline_empty.test | RUN | 0.343629 | 0.834264 | 1.051901 | 0.001552 | 0.001788 | 0.001854 |
| define_struct_inline_move.test | RUN | 0.227310 | 0.491234 | 0.634774 | 0.001618 | 0.001686 | 0.001909 |
| define_assoc_struct.test | RUN | 0.386977 | 0.972340 | 1.144158 | 0.001900 | 0.002412 | 0.001822 |
| define_assoc_struct_empty.test | RUN | 0.340445 | 0.881607 | 1.076510 | 0.001755 | 0.001836 | 0.001824 |
| define_assoc_struct_move.test | RUN | 0.220063 | 0.478667 | 0.628414 | 0.001844 | 0.001998 | 0.001752 |
| define_tpl_struct.test | RUN | 0.381919 | 1.035790 | 1.184143 | 0.001880 | 0.002000 | 0.001744 |
| define_tpl_struct_empty.test | RUN | 0.347190 | 0.844012 | 1.009723 | 0.001824 | 0.001826 | 0.001370 |
| define_tpl_struct_move.test | RUN | 0.222816 | 0.466691 | 0.612287 | 0.001860 | 0.001649 | 0.001411 |
| define_tpl_struct_inline.test | RUN | 0.405920 | 1.145494 | 1.293830 | 0.001786 | 0.001706 | 0.001814 |
| define_tpl_struct_inline_empty.test | RUN | 0.359165 | 0.823816 | 1.028155 | 0.001725 | 0.001938 | 0.001774 |
| define_tpl_struct_inline_move.test | RUN | 0.228529 | 0.508927 | 0.631499 | 0.001695 | 0.001825 | 0.001791 |
| define_assoc_tpl_struct.test | RUN | 0.379537 | 0.992284 | 1.198492 | 0.002006 | 0.001881 | 0.001804 |
| define_assoc_tpl_struct_empty.test | RUN | 0.344351 | 0.823708 | 1.030615 | 0.001607 | 0.001840 | 0.001812 |
| define_assoc_tpl_struct_move.test | RUN | 0.229889 | 0.483805 | 0.610752 | 0.001830 | 0.001560 | 0.001752 |
| std_tuple.test | RUN | 0.245856 | 0.534771 | 0.674713 | 0.001576 | 0.001706 | 0.001709 |
| std_tuple_iterator.test | RUN | 0.233920 | 0.570320 | 0.685215 | 0.001620 | 0.001979 | 0.001842 |
| ref_vector.test | RUN | 0.258734 | 0.592547 | 0.720879 | 0.001816 | 0.002033 | 0.001825 |
| flatten_view.test | RUN | 0.279700 | 0.744910 | 0.884994 | 0.001809 | 0.001971 | 0.001426 |
| github-159.test | COMPILE | 0.125482 | 0.258300 | 0.331462 | — | — | — |
| github-176.test | RUN | 0.262895 | 0.658307 | 0.728311 | 0.001856 | 0.001788 | 0.001309 |
| size.test | COMPILE | 0.224620 | 0.454650 | 0.592011 | — | — | — |
| fused.test | RUN | 0.306315 | 0.680624 | 0.876784 | 0.001599 | 0.001994 | 0.001840 |
| fused_function_object.test | RUN | 0.229766 | 0.496894 | 0.637442 | 0.001504 | 0.001667 | 0.001798 |
| fused_procedure.test | RUN | 0.307602 | 0.655126 | 0.875170 | 0.001750 | 0.001870 | 0.001935 |
| unfused.test | RUN | 0.246204 | 0.523093 | 0.713887 | 0.001790 | 0.001706 | 0.001864 |
| unfused_typed.test | RUN | 0.244848 | 0.570926 | 0.675559 | 0.001624 | 0.001904 | 0.001786 |
| make_fused.test | RUN | 0.310248 | 0.677426 | 0.854031 | 0.001856 | 0.001887 | 0.001671 |
| make_fused_function_object.test | RUN | 0.229893 | 0.525384 | 0.649023 | 0.001575 | 0.001720 | 0.001858 |
| make_fused_procedure.test | RUN | 0.294439 | 0.666687 | 0.839017 | 0.001862 | 0.001929 | 0.001856 |
| make_unfused.test | RUN | 0.236651 | 0.523074 | 0.670251 | 0.001886 | 0.001742 | 0.001814 |
| invoke.test | RUN | 0.597162 | 1.899966 | 2.369210 | 0.001570 | 0.001479 | 0.001820 |
| invoke_function_object.test | RUN | 0.289433 | 0.681158 | 0.830131 | 0.001783 | 0.001948 | 0.001737 |
| invoke_procedure.test | RUN | 0.473107 | 1.402207 | 1.771301 | 0.001600 | 0.001757 | 0.001856 |
| swap.test | RUN | 0.353586 | 0.842958 | 1.062817 | 0.001849 | 0.001932 | 0.001789 |
| is_sequence.test | COMPILE | 0.060270 | 0.124685 | 0.139667 | — | — | — |
| is_view.test | COMPILE | 0.061883 | 0.125569 | 0.143562 | — | — | — |
| pair_deque.test | COMPILE | 0.127547 | 0.261951 | 0.318754 | — | — | — |
| pair_list.test | COMPILE | 0.126522 | 0.265878 | 0.330364 | — | — | — |
| pair_map.test | COMPILE | 0.131808 | 0.276026 | 0.348410 | — | — | — |
| pair_set.test | COMPILE | 0.129984 | 0.280262 | 0.353066 | — | — | — |
| pair_vector.test | COMPILE | 0.128990 | 0.275862 | 0.319936 | — | — | — |
| pair_nest.test | COMPILE | 0.054602 | 0.115741 | 0.139864 | — | — | — |
| index_sequence.test | COMPILE | 0.047074 | 0.083665 | 0.096019 | — | — | — |
| and.test | COMPILE | 0.036523 | 0.064481 | 0.071976 | — | — | — |
| tag_of.test | COMPILE | 0.060240 | 0.120005 | 0.127266 | — | — | — |
| unused.test | COMPILE | 0.032897 | 0.079554 | 0.078797 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.060185 | 0.120592 | 0.114850 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.047286 | 0.113529 | 0.098431 | — | — | — |
| quick.test | RUN | 0.169068 | 0.386136 | 0.410518 | 0.000616 | 0.001368 | 0.001165 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 0.998×, 1.013× | 0.996× |
| clang | 0.997× | 1.004×, 0.991× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001020s | 0.001026s | 0.001040s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000997s | 0.001017s | 0.001024s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001043s | 0.001059s | 0.001011s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000998s | 0.001035s | 0.001011s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001008s | 0.001002s | 0.001018s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001003s | 0.000995s | 0.001012s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001032s | 0.001023s | 0.001072s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001030s | 0.001025s | 0.001036s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001034s | 0.001029s | 0.001007s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001008s | 0.001010s | 0.001001s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001024s | 0.000998s | 0.000992s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001014s | 0.000982s | 0.000976s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001024s | 0.000995s | 0.001017s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001013s | 0.001016s | 0.001033s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001041s | 0.001041s | 0.001031s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001011s | 0.001007s | 0.000985s | byte equality observed |
| adapt_struct.test | 10 | 0.001044s | 0.001030s | 0.001028s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001038s | 0.001020s | 0.001006s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001022s | 0.001018s | 0.001024s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001022s | 0.001023s | 0.001011s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001016s | 0.001025s | 0.001009s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001020s | 0.001000s | 0.000991s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001023s | 0.001020s | 0.001023s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001023s | 0.001010s | 0.001010s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001005s | 0.001013s | 0.000993s | byte equality observed |
| all.test | 10 | 0.000974s | 0.000986s | 0.001008s | byte equality observed |
| any.test | 10 | 0.000986s | 0.000997s | 0.001002s | byte equality observed |
| array.test | 10 | 0.000992s | 0.000983s | 0.000988s | byte equality observed |
| as_deque.test | 10 | 0.000982s | 0.000988s | 0.001019s | byte equality observed |
| as_list.test | 10 | 0.001027s | 0.001047s | 0.001022s | byte equality observed |
| as_map.test | 10 | 0.001029s | 0.001024s | 0.000999s | byte equality observed |
| as_map_assoc.test | 10 | 0.001013s | 0.001039s | 0.001008s | byte equality observed |
| as_set.test | 10 | 0.001026s | 0.001032s | 0.001025s | byte equality observed |
| as_vector.test | 10 | 0.001029s | 0.001092s | 0.001023s | byte equality observed |
| back_extended_deque.test | 10 | 0.000994s | 0.001018s | 0.000987s | byte equality observed |
| boost_array.test | 10 | 0.001001s | 0.000987s | 0.000972s | byte equality observed |
| boost_tuple.test | 10 | 0.001027s | 0.001042s | 0.001005s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000993s | 0.001001s | 0.000990s | byte equality observed |
| clear.test | 10 | 0.001025s | 0.001051s | 0.001035s | byte equality observed |
| cons.test | 10 | 0.001045s | 0.001056s | 0.001035s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001003s | 0.001019s | 0.001011s | byte equality observed |
| convert_deque.test | 10 | 0.001002s | 0.001000s | 0.001023s | byte equality observed |
| convert_list.test | 10 | 0.000996s | 0.001022s | 0.000991s | byte equality observed |
| convert_std_pair.test | 10 | 0.000984s | 0.001038s | 0.001029s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000975s | 0.001033s | 0.001035s | byte equality observed |
| convert_vector.test | 10 | 0.001009s | 0.001046s | 0.000987s | byte equality observed |
| copy.test | 10 | 0.001014s | 0.001047s | 0.000984s | byte equality observed |
| count.test | 10 | 0.001013s | 0.001015s | 0.000999s | byte equality observed |
| count_if.test | 10 | 0.000993s | 0.001009s | 0.000994s | byte equality observed |
| deduce_sequence.test | 10 | 0.000985s | 0.001051s | 0.000988s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001031s | 0.001052s | 0.001049s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001027s | 0.001023s | 0.001025s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001015s | 0.001001s | 0.000995s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001018s | 0.001018s | 0.001027s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001004s | 0.001033s | 0.001037s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000983s | 0.000994s | 0.000981s | byte equality observed |
| define_struct.test | 10 | 0.001027s | 0.001020s | 0.000999s | byte equality observed |
| define_struct_empty.test | 10 | 0.000996s | 0.001015s | 0.001014s | byte equality observed |
| define_struct_inline.test | 10 | 0.001014s | 0.001011s | 0.001020s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001018s | 0.001032s | 0.000987s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000988s | 0.000990s | 0.000983s | byte equality observed |
| define_struct_move.test | 10 | 0.001019s | 0.000987s | 0.001003s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001040s | 0.001021s | 0.001017s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001029s | 0.000990s | 0.001044s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001022s | 0.001021s | 0.001039s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001034s | 0.001006s | 0.001029s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000988s | 0.000991s | 0.000981s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000999s | 0.000989s | 0.000999s | byte equality observed |
| deque_comparison.test | 10 | 0.000989s | 0.000966s | 0.001024s | byte equality observed |
| deque_construction.test | 10 | 0.001015s | 0.000987s | 0.000990s | byte equality observed |
| deque_copy.test | 10 | 0.000988s | 0.000985s | 0.001032s | byte equality observed |
| deque_hash.test | 10 | 0.000996s | 0.001035s | 0.001026s | byte equality observed |
| deque_iterator.test | 10 | 0.000974s | 0.001001s | 0.000977s | byte equality observed |
| deque_make.test | 10 | 0.000982s | 0.001013s | 0.001011s | byte equality observed |
| deque_misc.test | 10 | 0.000982s | 0.000992s | 0.001009s | byte equality observed |
| deque_move.test | 10 | 0.001008s | 0.001031s | 0.001026s | byte equality observed |
| deque_mutate.test | 10 | 0.001004s | 0.000992s | 0.000975s | byte equality observed |
| deque_nest.test | 10 | 0.001004s | 0.000992s | 0.000981s | byte equality observed |
| deque_tie.test | 10 | 0.000984s | 0.000973s | 0.001002s | byte equality observed |
| deque_value_at.test | 10 | 0.000993s | 0.000991s | 0.001024s | byte equality observed |
| erase.test | 10 | 0.001009s | 0.001037s | 0.001020s | byte equality observed |
| erase_key.test | 10 | 0.001044s | 0.001031s | 0.000994s | byte equality observed |
| filter.test | 10 | 0.001012s | 0.000996s | 0.000994s | byte equality observed |
| filter_if.test | 10 | 0.001015s | 0.001014s | 0.001045s | byte equality observed |
| filter_view.test | 10 | 0.001011s | 0.001022s | 0.001043s | byte equality observed |
| find.test | 10 | 0.001027s | 0.001013s | 0.001014s | byte equality observed |
| find_if.test | 10 | 0.001006s | 0.000992s | 0.001031s | byte equality observed |
| flatten.test | 10 | 0.001031s | 0.001020s | 0.001020s | byte equality observed |
| flatten_view.test | 10 | 0.001022s | 0.001016s | 0.000995s | byte equality observed |
| fold.test | 10 | 0.001027s | 0.001002s | 0.001016s | byte equality observed |
| for_each.test | 10 | 0.001037s | 0.001013s | 0.001021s | byte equality observed |
| front_extended_deque.test | 10 | 0.000986s | 0.000978s | 0.000991s | byte equality observed |
| fused.test | 10 | 0.000994s | 0.000964s | 0.000990s | byte equality observed |
| fused_function_object.test | 10 | 0.001010s | 0.000994s | 0.000983s | byte equality observed |
| fused_procedure.test | 10 | 0.000987s | 0.000994s | 0.000988s | byte equality observed |
| github-176.test | 10 | 0.000973s | 0.001007s | 0.000971s | byte equality observed |
| hash.test | 10 | 0.000978s | 0.000994s | 0.001001s | byte equality observed |
| identity_view.test | 10 | 0.001025s | 0.001009s | 0.001067s | byte equality observed |
| insert.test | 10 | 0.001022s | 0.001012s | 0.001041s | byte equality observed |
| insert_range.test | 10 | 0.001040s | 0.001027s | 0.001025s | byte equality observed |
| invoke.test | 10 | 0.000991s | 0.000983s | 0.001023s | byte equality observed |
| invoke_function_object.test | 10 | 0.000995s | 0.001018s | 0.001014s | byte equality observed |
| invoke_procedure.test | 10 | 0.001023s | 0.000980s | 0.000971s | byte equality observed |
| io.test | 10 | 0.001127s | 0.001134s | 0.001160s | byte equality observed |
| iter_fold.test | 10 | 0.001008s | 0.001059s | 0.001037s | byte equality observed |
| iterator_range.test | 10 | 0.001031s | 0.001060s | 0.001050s | byte equality observed |
| join.test | 10 | 0.001003s | 0.001007s | 0.000995s | byte equality observed |
| joint_view.test | 10 | 0.001052s | 0.001040s | 0.001063s | byte equality observed |
| list_comparison.test | 10 | 0.000985s | 0.000996s | 0.001000s | byte equality observed |
| list_construction.test | 10 | 0.000979s | 0.000992s | 0.001006s | byte equality observed |
| list_copy.test | 10 | 0.000991s | 0.000994s | 0.000993s | byte equality observed |
| list_hash.test | 10 | 0.001002s | 0.001001s | 0.000998s | byte equality observed |
| list_iterator.test | 10 | 0.000995s | 0.000998s | 0.001007s | byte equality observed |
| list_make.test | 10 | 0.000986s | 0.000991s | 0.000985s | byte equality observed |
| list_misc.test | 10 | 0.000986s | 0.000995s | 0.000974s | byte equality observed |
| list_mutate.test | 10 | 0.001000s | 0.001013s | 0.000983s | byte equality observed |
| list_nest.test | 10 | 0.000986s | 0.001009s | 0.000986s | byte equality observed |
| list_tie.test | 10 | 0.000994s | 0.000988s | 0.001002s | byte equality observed |
| list_value_at.test | 10 | 0.000988s | 0.001015s | 0.000960s | byte equality observed |
| make_fused.test | 10 | 0.000983s | 0.000996s | 0.000978s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000992s | 0.000995s | 0.000957s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001007s | 0.001017s | 0.001006s | byte equality observed |
| make_list.test | 10 | 0.000998s | 0.001015s | 0.001007s | byte equality observed |
| make_unfused.test | 10 | 0.001019s | 0.001024s | 0.000986s | byte equality observed |
| make_vector.test | 10 | 0.001020s | 0.000972s | 0.000993s | byte equality observed |
| map.test | 10 | 0.001038s | 0.001050s | 0.001026s | byte equality observed |
| map_comparison.test | 10 | 0.000970s | 0.000984s | 0.000972s | byte equality observed |
| map_construction.test | 10 | 0.000978s | 0.001004s | 0.000996s | byte equality observed |
| map_copy.test | 10 | 0.001007s | 0.000970s | 0.000982s | byte equality observed |
| map_misc.test | 10 | 0.000994s | 0.001007s | 0.000991s | byte equality observed |
| map_move.test | 10 | 0.001025s | 0.001033s | 0.001028s | byte equality observed |
| map_mutate.test | 10 | 0.000981s | 0.000989s | 0.001019s | byte equality observed |
| map_tie.test | 10 | 0.001014s | 0.000989s | 0.000980s | byte equality observed |
| move.test | 10 | 0.000989s | 0.000982s | 0.000989s | byte equality observed |
| nil.test | 10 | 0.001004s | 0.000970s | 0.000981s | byte equality observed |
| none.test | 10 | 0.000991s | 0.000997s | 0.001006s | byte equality observed |
| nview.test | 10 | 0.001005s | 0.001017s | 0.000965s | byte equality observed |
| pop_back.test | 10 | 0.001048s | 0.001015s | 0.001002s | byte equality observed |
| pop_front.test | 10 | 0.001026s | 0.001023s | 0.001039s | byte equality observed |
| push_back.test | 10 | 0.001051s | 0.001028s | 0.001026s | byte equality observed |
| push_front.test | 10 | 0.001051s | 0.001001s | 0.001008s | byte equality observed |
| quick.test | 10 | 0.000476s | 0.000987s | 0.000955s | byte equality observed |
| ref_vector.test | 10 | 0.001003s | 0.000990s | 0.000984s | byte equality observed |
| remove.test | 10 | 0.001039s | 0.001044s | 0.001000s | byte equality observed |
| remove_if.test | 10 | 0.001029s | 0.001039s | 0.001033s | byte equality observed |
| repetitive_view.test | 10 | 0.000984s | 0.000975s | 0.000964s | byte equality observed |
| replace.test | 10 | 0.001007s | 0.001038s | 0.001005s | byte equality observed |
| replace_if.test | 10 | 0.001027s | 0.001035s | 0.001020s | byte equality observed |
| reverse.test | 10 | 0.001020s | 0.001068s | 0.001017s | byte equality observed |
| reverse_fold.test | 10 | 0.001004s | 0.001038s | 0.001003s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001016s | 0.001018s | 0.000983s | byte equality observed |
| reverse_view.test | 10 | 0.001052s | 0.001019s | 0.001019s | byte equality observed |
| segmented_find.test | 10 | 0.001040s | 0.000976s | 0.001027s | byte equality observed |
| segmented_find_if.test | 10 | 0.001005s | 0.001014s | 0.000988s | byte equality observed |
| segmented_fold.test | 10 | 0.001022s | 0.001054s | 0.001005s | byte equality observed |
| segmented_for_each.test | 10 | 0.001011s | 0.001019s | 0.001010s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001020s | 0.001008s | 0.001021s | byte equality observed |
| set.test | 10 | 0.001013s | 0.001021s | 0.001023s | byte equality observed |
| single_view.test | 10 | 0.001010s | 0.001036s | 0.001007s | byte equality observed |
| std_array.test | 10 | 0.000969s | 0.000987s | 0.000975s | byte equality observed |
| std_pair.test | 10 | 0.001051s | 0.001005s | 0.001034s | byte equality observed |
| std_tuple.test | 10 | 0.001014s | 0.001004s | 0.000977s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001005s | 0.000999s | 0.000976s | byte equality observed |
| swap.test | 10 | 0.000988s | 0.001032s | 0.001008s | byte equality observed |
| transform.test | 10 | 0.001016s | 0.001032s | 0.000989s | byte equality observed |
| transform_view.test | 10 | 0.001028s | 0.001035s | 0.001044s | byte equality observed |
| tuple_comparison.test | 10 | 0.000997s | 0.000987s | 0.001003s | byte equality observed |
| tuple_construction.test | 10 | 0.001000s | 0.001007s | 0.001016s | byte equality observed |
| tuple_conversion.test | 10 | 0.000987s | 0.000965s | 0.001013s | byte equality observed |
| tuple_copy.test | 10 | 0.001021s | 0.000992s | 0.000998s | byte equality observed |
| tuple_element.test | 10 | 0.001008s | 0.001001s | 0.001021s | byte equality observed |
| tuple_hash.test | 10 | 0.001019s | 0.000998s | 0.001016s | byte equality observed |
| tuple_make.test | 10 | 0.001021s | 0.000987s | 0.001017s | byte equality observed |
| tuple_misc.test | 9 | 0.001002s | 0.000974s | 0.001048s | byte equality observed |
| tuple_mutate.test | 10 | 0.001026s | 0.000991s | 0.001007s | byte equality observed |
| tuple_nest.test | 10 | 0.001006s | 0.000980s | 0.001009s | byte equality observed |
| tuple_tie.test | 10 | 0.000989s | 0.001001s | 0.000983s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001006s | 0.001013s | 0.001010s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000987s | 0.001006s | 0.001033s | byte equality observed |
| unfused.test | 10 | 0.001008s | 0.000983s | 0.000999s | byte equality observed |
| unfused_typed.test | 10 | 0.000998s | 0.001002s | 0.000996s | byte equality observed |
| vector_comparison.test | 10 | 0.000992s | 0.000984s | 0.001035s | byte equality observed |
| vector_construction.test | 10 | 0.001003s | 0.001001s | 0.000973s | byte equality observed |
| vector_conversion.test | 10 | 0.000998s | 0.001015s | 0.001012s | byte equality observed |
| vector_copy.test | 10 | 0.001009s | 0.001012s | 0.001005s | byte equality observed |
| vector_hash.test | 10 | 0.001013s | 0.001013s | 0.001005s | byte equality observed |
| vector_iterator.test | 10 | 0.000995s | 0.000981s | 0.001046s | byte equality observed |
| vector_make.test | 10 | 0.001008s | 0.001007s | 0.000992s | byte equality observed |
| vector_misc.test | 10 | 0.000983s | 0.000994s | 0.001013s | byte equality observed |
| vector_move.test | 10 | 0.001017s | 0.001008s | 0.001012s | byte equality observed |
| vector_mutate.test | 10 | 0.000983s | 0.000996s | 0.000983s | byte equality observed |
| vector_n.test | 10 | 0.001025s | 0.001018s | 0.001037s | byte equality observed |
| vector_nest.test | 10 | 0.000990s | 0.000995s | 0.000984s | byte equality observed |
| vector_tie.test | 10 | 0.001020s | 0.000996s | 0.000988s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001008s | 0.001009s | 0.000987s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001008s | 0.001006s | 0.001013s | byte equality observed |
| vector_value_at.test | 10 | 0.001013s | 0.001016s | 0.000988s | byte equality observed |
| zip.test | 10 | 0.001019s | 0.000994s | 0.000996s | byte equality observed |
| zip2.test | 10 | 0.001009s | 0.000987s | 0.000994s | byte equality observed |
| zip_ignore.test | 10 | 0.000985s | 0.000986s | 0.000974s | byte equality observed |
| zip_view.test | 10 | 0.001012s | 0.000988s | 0.000973s | byte equality observed |
| zip_view2.test | 10 | 0.000994s | 0.000994s | 0.000976s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000984s | 0.000986s | 0.000987s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
