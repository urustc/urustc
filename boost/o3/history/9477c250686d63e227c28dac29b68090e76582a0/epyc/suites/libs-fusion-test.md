# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.365486 | 0.732669 | 1.033894 | 0.001478 | 0.001524 | 0.001566 |
| any.test | RUN | 0.348233 | 0.692835 | 0.963803 | 0.001710 | 0.001576 | 0.001561 |
| clear.test | RUN | 0.258579 | 0.632971 | 0.803285 | 0.001522 | 0.001768 | 0.001692 |
| copy.test | RUN | 0.219318 | 0.483791 | 0.649258 | 0.001563 | 0.001514 | 0.001568 |
| count.test | RUN | 0.238464 | 0.528360 | 0.733434 | 0.001757 | 0.001808 | 0.001586 |
| count_if.test | RUN | 0.227076 | 0.486904 | 0.670499 | 0.001616 | 0.001667 | 0.001666 |
| erase.test | RUN | 0.323831 | 0.853633 | 1.079177 | 0.001592 | 0.001857 | 0.001567 |
| erase_key.test | RUN | 0.315872 | 0.859535 | 1.022404 | 0.001580 | 0.001656 | 0.001286 |
| filter.test | RUN | 0.283796 | 0.708131 | 0.907935 | 0.001878 | 0.001795 | 0.001742 |
| filter_if.test | RUN | 0.317425 | 0.839230 | 1.068017 | 0.001624 | 0.001860 | 0.001759 |
| find.test | RUN | 0.280801 | 0.595615 | 0.838407 | 0.001424 | 0.001559 | 0.001380 |
| find_if.test | RUN | 0.260126 | 0.558361 | 0.774001 | 0.001783 | 0.001516 | 0.001660 |
| fold.test | RUN | 0.279724 | 0.676578 | 0.914662 | 0.001817 | 0.001829 | 0.001674 |
| for_each.test | RUN | 0.254505 | 0.624541 | 0.807389 | 0.001682 | 0.001674 | 0.001714 |
| insert.test | RUN | 0.362108 | 1.072515 | 1.303445 | 0.001748 | 0.001718 | 0.001658 |
| insert_range.test | RUN | 0.361472 | 1.080419 | 1.309161 | 0.001578 | 0.001649 | 0.001432 |
| iter_fold.test | RUN | 0.426543 | 1.021415 | 1.538296 | 0.001794 | 0.001935 | 0.001732 |
| move.test | RUN | 0.218657 | 0.497841 | 0.673148 | 0.001684 | 0.001676 | 0.001712 |
| none.test | RUN | 0.353555 | 0.721848 | 1.033610 | 0.001322 | 0.001742 | 0.001400 |
| pop_back.test | RUN | 0.341921 | 0.937449 | 1.159374 | 0.001573 | 0.001632 | 0.001616 |
| pop_front.test | RUN | 0.283819 | 0.754704 | 0.924815 | 0.001776 | 0.001725 | 0.001619 |
| push_back.test | RUN | 0.350601 | 1.074201 | 1.270863 | 0.001681 | 0.001884 | 0.001676 |
| push_front.test | RUN | 0.322405 | 0.897035 | 1.063320 | 0.001586 | 0.001782 | 0.001764 |
| remove.test | RUN | 0.351607 | 1.025762 | 1.262526 | 0.001479 | 0.001776 | 0.001684 |
| remove_if.test | RUN | 0.319925 | 0.842949 | 1.097335 | 0.001718 | 0.001618 | 0.001686 |
| replace.test | RUN | 0.299193 | 0.828751 | 0.997505 | 0.001779 | 0.001897 | 0.001671 |
| replace_if.test | RUN | 0.306674 | 0.815486 | 0.981636 | 0.001833 | 0.001793 | 0.001810 |
| reverse_fold.test | RUN | 0.460567 | 1.182136 | 1.713590 | 0.001601 | 0.001702 | 0.001465 |
| reverse_iter_fold.test | RUN | 0.487404 | 1.195716 | 1.778505 | 0.001728 | 0.001598 | 0.001716 |
| reverse.test | RUN | 0.309484 | 0.834388 | 1.007285 | 0.001500 | 0.001791 | 0.001361 |
| segmented_for_each.test | RUN | 0.518490 | 1.604254 | 2.049960 | 0.001502 | 0.001674 | 0.001694 |
| segmented_find.test | RUN | 0.319749 | 0.849723 | 1.167955 | 0.001578 | 0.001652 | 0.001330 |
| segmented_find_if.test | RUN | 0.325025 | 0.874478 | 1.171684 | 0.001631 | 0.001679 | 0.001648 |
| segmented_fold.test | RUN | 0.408387 | 1.130622 | 1.464314 | 0.001708 | 0.001842 | 0.001678 |
| transform.test | RUN | 0.319126 | 0.878398 | 1.079002 | 0.001637 | 0.001736 | 0.001763 |
| join.test | RUN | 0.238686 | 0.543068 | 0.730647 | 0.001706 | 0.001793 | 0.001714 |
| zip.test | RUN | 0.420941 | 1.048331 | 1.441195 | 0.001520 | 0.001804 | 0.001773 |
| zip2.test | RUN | 0.404314 | 0.991226 | 1.384025 | 0.001723 | 0.001682 | 0.001320 |
| zip_ignore.test | RUN | 0.317733 | 0.686781 | 0.900602 | 0.001531 | 0.001620 | 0.001290 |
| flatten.test | RUN | 0.285450 | 0.765843 | 0.941453 | 0.001420 | 0.001769 | 0.001630 |
| ticket-5490.test | COMPILE | 0.154912 | 0.345719 | 0.431930 | — | — | — |
| as_deque.test | RUN | 0.290831 | 0.727861 | 1.006898 | 0.001604 | 0.001766 | 0.001608 |
| as_list.test | RUN | 0.330609 | 0.880553 | 1.062790 | 0.001554 | 0.001788 | 0.001571 |
| as_map.test | RUN | 0.324495 | 0.881632 | 1.073392 | 0.001486 | 0.001686 | 0.001620 |
| as_map_assoc.test | RUN | 0.317235 | 0.808949 | 1.026769 | 0.001516 | 0.001677 | 0.001636 |
| as_set.test | RUN | 0.367527 | 1.014779 | 1.254716 | 0.001798 | 0.001506 | 0.001646 |
| as_vector.test | RUN | 0.322942 | 0.896577 | 1.115293 | 0.001555 | 0.001722 | 0.001578 |
| boost_tuple.test | RUN | 0.338175 | 0.902943 | 1.046527 | 0.001570 | 0.001660 | 0.001555 |
| boost_tuple_iterator.test | RUN | 0.226242 | 0.546247 | 0.669746 | 0.001559 | 0.001567 | 0.001668 |
| cons.test | RUN | 0.413470 | 1.003222 | 1.311799 | 0.001405 | 0.001638 | 0.001636 |
| convert_boost_tuple.test | RUN | 0.258697 | 0.769762 | 0.852753 | 0.001347 | 0.001774 | 0.001668 |
| convert_deque.test | RUN | 0.261903 | 0.750761 | 0.853102 | 0.001516 | 0.001600 | 0.001378 |
| convert_list.test | RUN | 0.262605 | 0.779994 | 0.845337 | 0.001520 | 0.001608 | 0.001564 |
| convert_std_pair.test | RUN | 0.274618 | 0.769560 | 0.866684 | 0.001586 | 0.001761 | 0.001625 |
| convert_std_tuple.test | RUN | 0.257523 | 0.754206 | 0.824358 | 0.001572 | 0.001484 | 0.001312 |
| convert_vector.test | RUN | 0.270851 | 0.759893 | 0.849574 | 0.001555 | 0.001711 | 0.001536 |
| filter_view.test | RUN | 0.315317 | 0.805260 | 1.009558 | 0.001542 | 0.001546 | 0.001690 |
| hash.test | RUN | 0.310940 | 0.728805 | 0.966397 | 0.001742 | 0.001720 | 0.001434 |
| io.test | RUN | 0.332774 | 1.008111 | 1.145147 | 0.001704 | 0.001960 | 0.001926 |
| iterator_range.test | RUN | 0.296887 | 0.784806 | 0.958132 | 0.001542 | 0.001672 | 0.001477 |
| joint_view.test | RUN | 0.397366 | 1.281417 | 1.437479 | 0.001721 | 0.001724 | 0.001544 |
| list_comparison.test | RUN | 0.228581 | 0.532604 | 0.710836 | 0.001766 | 0.001667 | 0.001374 |
| list_construction.test | RUN | 0.223899 | 0.523461 | 0.694632 | 0.001586 | 0.001714 | 0.001492 |
| list_copy.test | RUN | 0.333652 | 0.937313 | 1.170981 | 0.001586 | 0.001674 | 0.001626 |
| list_iterator.test | RUN | 0.221771 | 0.504363 | 0.676708 | 0.001429 | 0.001458 | 0.001693 |
| list_hash.test | RUN | 0.304200 | 1.016789 | 0.912541 | 0.001539 | 0.001303 | 0.001651 |
| list_make.test | RUN | 0.238837 | 0.572524 | 0.748561 | 0.001629 | 0.001626 | 0.001736 |
| list_misc.test | RUN | 0.301559 | 0.652918 | 0.879551 | 0.001582 | 0.001816 | 0.001544 |
| list_mutate.test | RUN | 0.211540 | 0.452885 | 0.600501 | 0.001730 | 0.001851 | 0.001590 |
| list_nest.test | RUN | 0.407348 | 1.291393 | 1.630060 | 0.001583 | 0.001808 | 0.001514 |
| list_tie.test | RUN | 0.227198 | 0.513270 | 0.644058 | 0.001801 | 0.001756 | 0.001658 |
| list_value_at.test | RUN | 0.218794 | 0.505768 | 0.619378 | 0.001711 | 0.001768 | 0.001657 |
| deque_comparison.test | RUN | 0.228650 | 0.533615 | 0.738390 | 0.001446 | 0.001658 | 0.001667 |
| deque_construction.test | RUN | 0.227131 | 0.512688 | 0.687938 | 0.001796 | 0.001813 | 0.001303 |
| deque_copy.test | RUN | 0.317599 | 0.882662 | 1.096331 | 0.001526 | 0.001617 | 0.001741 |
| deque_iterator.test | RUN | 0.226580 | 0.545359 | 0.700343 | 0.001285 | 0.001479 | 0.001693 |
| deque_hash.test | RUN | 0.309083 | 0.999580 | 0.980289 | 0.001518 | 0.001659 | 0.001536 |
| deque_is_constructible.test | COMPILE | 0.120988 | 0.240308 | 0.308353 | — | — | — |
| deque_make.test | RUN | 0.231191 | 0.536634 | 0.723877 | 0.001608 | 0.001735 | 0.001522 |
| deque_misc.test | RUN | 0.295553 | 0.659905 | 0.860783 | 0.001509 | 0.001801 | 0.001336 |
| deque_move.test | RUN | 0.233883 | 0.558887 | 0.699261 | 0.001574 | 0.001313 | 0.001576 |
| deque_mutate.test | RUN | 0.216575 | 0.453071 | 0.606856 | 0.001539 | 0.001794 | 0.001544 |
| deque_nest.test | RUN | 0.590757 | 2.038671 | 2.622847 | 0.001714 | 0.001615 | 0.001306 |
| deque_tie.test | RUN | 0.215681 | 0.488955 | 0.643041 | 0.001750 | 0.001503 | 0.001368 |
| deque_value_at.test | RUN | 0.217948 | 0.480451 | 0.629489 | 0.001520 | 0.001622 | 0.001460 |
| front_extended_deque.test | RUN | 0.315501 | 0.699819 | 0.971123 | 0.001836 | 0.001758 | 0.001557 |
| back_extended_deque.test | RUN | 0.307922 | 0.726694 | 0.930812 | 0.001422 | 0.001832 | 0.001573 |
| make_list.test | RUN | 0.245987 | 0.581753 | 0.748974 | 0.001586 | 0.001601 | 0.001571 |
| make_vector.test | RUN | 0.238376 | 0.555007 | 0.769264 | 0.002020 | 0.001445 | 0.001546 |
| map.test | RUN | 0.332542 | 0.883489 | 1.012267 | 0.001808 | 0.001767 | 0.001502 |
| map_comparison.test | RUN | 0.231991 | 0.563490 | 0.700394 | 0.001538 | 0.001711 | 0.001665 |
| map_construction.test | RUN | 0.231371 | 0.519245 | 0.682565 | 0.001538 | 0.001680 | 0.001540 |
| map_copy.test | RUN | 0.279425 | 0.663897 | 0.859611 | 0.001727 | 0.001784 | 0.001925 |
| map_misc.test | RUN | 0.300561 | 0.681335 | 0.888548 | 0.001213 | 0.001746 | 0.001625 |
| map_move.test | RUN | 0.233524 | 0.557500 | 0.717555 | 0.001535 | 0.001659 | 0.001326 |
| map_mutate.test | RUN | 0.208757 | 0.468007 | 0.634846 | 0.001594 | 0.001685 | 0.001424 |
| map_tie.test | RUN | 0.222592 | 0.460211 | 0.634430 | 0.001774 | 0.001718 | 0.001694 |
| nil.test | RUN | 0.151223 | 0.324176 | 0.442544 | 0.001798 | 0.001774 | 0.001709 |
| nview.test | RUN | 0.289793 | 0.673583 | 0.894835 | 0.001414 | 0.001927 | 0.001702 |
| reverse_view.test | RUN | 0.385076 | 1.086653 | 1.297484 | 0.001752 | 0.001676 | 0.001648 |
| segmented_iterator_range.test | RUN | 0.452953 | 1.287970 | 1.644301 | 0.001788 | 0.001674 | 0.001540 |
| set.test | RUN | 0.296373 | 0.753023 | 0.911582 | 0.001537 | 0.001810 | 0.001834 |
| single_view.test | RUN | 0.263228 | 0.672840 | 0.863559 | 0.001729 | 0.001562 | 0.001690 |
| std_pair.test | RUN | 0.335969 | 0.865355 | 1.048089 | 0.001731 | 0.001823 | 0.001488 |
| boost_array.test | RUN | 0.272249 | 0.594242 | 0.799507 | 0.001690 | 0.001842 | 0.001442 |
| array.test | RUN | 0.278721 | 0.618603 | 0.785000 | 0.001638 | 0.001529 | 0.001538 |
| std_array.test | RUN | 0.270110 | 0.625658 | 0.806295 | 0.001742 | 0.001641 | 0.001677 |
| tuple_comparison.test | RUN | 0.247097 | 0.572710 | 0.736486 | 0.001600 | 0.001613 | 0.001773 |
| tuple_construction.test | RUN | 0.248371 | 0.580210 | 0.737380 | 0.001712 | 0.001685 | 0.001591 |
| tuple_conversion.test | RUN | 0.500768 | 1.738962 | 2.378904 | 0.001468 | 0.001546 | 0.001333 |
| tuple_copy.test | RUN | 0.360606 | 1.019673 | 1.277407 | 0.001678 | 0.001786 | 0.001335 |
| tuple_element.test | RUN | 0.238173 | 0.498028 | 0.714404 | 0.001363 | 0.001786 | 0.001716 |
| tuple_make.test | RUN | 0.255518 | 0.588240 | 0.778776 | 0.001631 | 0.001674 | 0.001528 |
| tuple_misc.test | RUN | 0.317938 | 0.729664 | 0.954903 | 0.001711 | 0.001866 | 0.001596 |
| tuple_mutate.test | RUN | 0.220992 | 0.491158 | 0.704315 | 0.001590 | 0.001564 | 0.001505 |
| tuple_nest.test | RUN | 0.824731 | 3.575675 | 4.543763 | 0.001514 | 0.001676 | 0.001683 |
| tuple_hash.test | RUN | 0.317729 | 0.990513 | 1.035726 | 0.001756 | 0.001646 | 0.001488 |
| tuple_tie.test | RUN | 0.235569 | 0.541487 | 0.701033 | 0.001581 | 0.001518 | 0.001726 |
| tuple_traits__maybe_variadic.test | RUN | 0.265798 | 0.684534 | 0.752914 | 0.001726 | 0.001760 | 0.001432 |
| tuple_traits__no_variadic.test | RUN | 0.286780 | 0.664573 | 0.811086 | 0.001672 | 0.001839 | 0.001716 |
| transform_view.test | RUN | 0.383156 | 1.093649 | 1.290904 | 0.001558 | 0.001197 | 0.001701 |
| identity_view.test | RUN | 0.362059 | 1.001129 | 1.229104 | 0.001759 | 0.001814 | 0.001567 |
| vector_comparison.test | RUN | 0.226650 | 0.558460 | 0.698480 | 0.001332 | 0.001578 | 0.001719 |
| vector_construction.test | RUN | 0.230859 | 0.514633 | 0.686643 | 0.001559 | 0.001774 | 0.001738 |
| vector_conversion.test | RUN | 0.597614 | 2.309322 | 3.075402 | 0.001788 | 0.001806 | 0.001690 |
| vector_copy.test | RUN | 0.347449 | 1.019594 | 1.264292 | 0.001522 | 0.001790 | 0.001682 |
| vector_iterator.test | RUN | 0.233432 | 0.541030 | 0.709462 | 0.001788 | 0.001784 | 0.001628 |
| vector_make.test | RUN | 0.243571 | 0.570171 | 0.695300 | 0.001419 | 0.001701 | 0.001770 |
| vector_misc.test | RUN | 0.294860 | 0.728131 | 0.875608 | 0.001580 | 0.001601 | 0.001463 |
| vector_move.test | RUN | 0.235391 | 0.566191 | 0.706371 | 0.001738 | 0.001569 | 0.001794 |
| vector_mutate.test | RUN | 0.213575 | 0.475835 | 0.604512 | 0.001395 | 0.001527 | 0.001667 |
| vector_n.test | RUN | 0.264395 | 0.589300 | 0.808684 | 0.001800 | 0.001749 | 0.001732 |
| vector_nest.test | RUN | 0.849991 | 3.699767 | 4.522955 | 0.001630 | 0.001586 | 0.001705 |
| vector_hash.test | RUN | 0.310135 | 0.993347 | 0.996854 | 0.001567 | 0.001736 | 0.001743 |
| vector_tie.test | RUN | 0.221172 | 0.530397 | 0.653650 | 0.001758 | 0.001760 | 0.001526 |
| vector_traits__maybe_variadic.test | RUN | 0.239384 | 0.585865 | 0.678778 | 0.001850 | 0.001746 | 0.001702 |
| vector_traits__no_variadic.test | RUN | 0.263385 | 0.637420 | 0.781295 | 0.001608 | 0.001720 | 0.001670 |
| vector_value_at.test | RUN | 0.221876 | 0.486313 | 0.613338 | 0.001291 | 0.001598 | 0.001786 |
| zip_view.test | RUN | 0.434991 | 1.156671 | 1.573832 | 0.001586 | 0.001823 | 0.001338 |
| zip_view2.test | RUN | 0.357126 | 0.869954 | 1.218038 | 0.001559 | 0.001418 | 0.001625 |
| zip_view_ignore.test | RUN | 0.342556 | 0.803883 | 1.107307 | 0.001668 | 0.001489 | 0.001252 |
| repetitive_view.test | RUN | 0.578624 | 1.494025 | 2.111737 | 0.001761 | 0.001874 | 0.001594 |
| deduce_sequence.test | RUN | 0.282990 | 0.625768 | 0.843237 | 0.001632 | 0.001794 | 0.001542 |
| adapt_adt_named.test | RUN | 0.323953 | 0.886941 | 1.028965 | 0.001495 | 0.001681 | 0.001712 |
| adapt_adt_named_empty.test | RUN | 0.282532 | 0.703711 | 0.884388 | 0.001569 | 0.001680 | 0.001365 |
| adapt_adt.test | RUN | 0.362698 | 1.175367 | 1.215517 | 0.001533 | 0.001852 | 0.001674 |
| adapt_adt_empty.test | RUN | 0.278266 | 0.693011 | 0.881671 | 0.001714 | 0.001718 | 0.001657 |
| adapt_assoc_adt_named.test | RUN | 0.364527 | 0.910941 | 1.138015 | 0.001560 | 0.001919 | 0.001657 |
| adapt_assoc_adt_named_empty.test | RUN | 0.284510 | 0.695041 | 0.844183 | 0.001761 | 0.001810 | 0.001758 |
| adapt_assoc_adt.test | RUN | 0.360918 | 0.949616 | 1.175218 | 0.001477 | 0.001721 | 0.001748 |
| adapt_assoc_adt_empty.test | RUN | 0.271615 | 0.703218 | 0.850417 | 0.001753 | 0.001576 | 0.001735 |
| adapt_assoc_struct_named.test | RUN | 0.354387 | 0.903323 | 1.105822 | 0.001733 | 0.001532 | 0.001453 |
| adapt_assoc_struct_named_empty.test | RUN | 0.282007 | 0.697734 | 0.869742 | 0.001356 | 0.001653 | 0.001628 |
| adapt_assoc_struct.test | RUN | 0.320544 | 0.860621 | 1.035188 | 0.001754 | 0.001698 | 0.001446 |
| adapt_assoc_struct_empty.test | RUN | 0.278361 | 0.722505 | 0.876961 | 0.001424 | 0.001661 | 0.001403 |
| adapt_assoc_tpl_adt.test | RUN | 0.373553 | 0.979798 | 1.202103 | 0.001704 | 0.001705 | 0.001596 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.281199 | 0.713210 | 0.879275 | 0.001580 | 0.001756 | 0.001698 |
| adapt_assoc_tpl_struct.test | RUN | 0.307441 | 0.833398 | 1.018561 | 0.001465 | 0.001484 | 0.001643 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.283831 | 0.730319 | 0.885573 | 0.001852 | 0.001647 | 0.001508 |
| adapt_struct_named.test | RUN | 0.321267 | 0.846959 | 1.006636 | 0.001772 | 0.001811 | 0.001542 |
| adapt_struct_named_empty.test | RUN | 0.283755 | 0.704106 | 0.868259 | 0.001586 | 0.001734 | 0.001325 |
| adapt_struct.test | RUN | 0.352123 | 1.010322 | 1.134270 | 0.001823 | 0.001740 | 0.001809 |
| adapt_struct_empty.test | RUN | 0.278596 | 0.732450 | 0.868527 | 0.001705 | 0.001767 | 0.001547 |
| adapt_tpl_adt.test | RUN | 0.369169 | 1.119899 | 1.163893 | 0.001478 | 0.001743 | 0.001409 |
| adapt_tpl_adt_empty.test | RUN | 0.284973 | 0.729078 | 0.866757 | 0.001527 | 0.001766 | 0.001695 |
| adapt_tpl_struct.test | RUN | 0.299293 | 0.779308 | 0.970512 | 0.001673 | 0.001601 | 0.001332 |
| adapt_tpl_struct_empty.test | RUN | 0.292282 | 0.734339 | 0.878470 | 0.001527 | 0.001731 | 0.001522 |
| adt_attribute_proxy.test | RUN | 0.316743 | 0.684734 | 0.917176 | 0.001704 | 0.001800 | 0.001690 |
| define_struct.test | RUN | 0.378436 | 0.963574 | 1.200468 | 0.001822 | 0.001672 | 0.001702 |
| define_struct_empty.test | RUN | 0.334089 | 0.799908 | 0.973648 | 0.001669 | 0.001505 | 0.001757 |
| define_struct_move.test | RUN | 0.220053 | 0.473506 | 0.607085 | 0.001609 | 0.001654 | 0.001684 |
| define_struct_inline.test | RUN | 0.405364 | 1.170725 | 1.373739 | 0.001699 | 0.001794 | 0.001716 |
| define_struct_inline_empty.test | RUN | 0.329641 | 0.782522 | 0.978707 | 0.001732 | 0.001630 | 0.001670 |
| define_struct_inline_move.test | RUN | 0.220891 | 0.479412 | 0.616621 | 0.001500 | 0.001794 | 0.001504 |
| define_assoc_struct.test | RUN | 0.374757 | 0.931648 | 1.155643 | 0.001763 | 0.001702 | 0.001786 |
| define_assoc_struct_empty.test | RUN | 0.337644 | 0.794625 | 1.016993 | 0.001612 | 0.001769 | 0.001728 |
| define_assoc_struct_move.test | RUN | 0.213834 | 0.468291 | 0.620039 | 0.001598 | 0.001552 | 0.001698 |
| define_tpl_struct.test | RUN | 0.365656 | 0.967124 | 1.122210 | 0.001639 | 0.001652 | 0.001408 |
| define_tpl_struct_empty.test | RUN | 0.339894 | 0.854641 | 1.014525 | 0.001710 | 0.001528 | 0.001694 |
| define_tpl_struct_move.test | RUN | 0.216929 | 0.468414 | 0.621509 | 0.001562 | 0.001862 | 0.001506 |
| define_tpl_struct_inline.test | RUN | 0.385797 | 1.098906 | 1.278505 | 0.001539 | 0.001717 | 0.001621 |
| define_tpl_struct_inline_empty.test | RUN | 0.336676 | 0.799874 | 1.001558 | 0.001463 | 0.001790 | 0.001674 |
| define_tpl_struct_inline_move.test | RUN | 0.224594 | 0.467153 | 0.630831 | 0.001753 | 0.001797 | 0.001720 |
| define_assoc_tpl_struct.test | RUN | 0.381682 | 0.941646 | 1.153258 | 0.001782 | 0.001856 | 0.001785 |
| define_assoc_tpl_struct_empty.test | RUN | 0.333942 | 0.804052 | 0.988871 | 0.001689 | 0.001538 | 0.001577 |
| define_assoc_tpl_struct_move.test | RUN | 0.220110 | 0.462332 | 0.634558 | 0.001730 | 0.001649 | 0.001718 |
| std_tuple.test | RUN | 0.220030 | 0.525453 | 0.665341 | 0.001350 | 0.001620 | 0.001412 |
| std_tuple_iterator.test | RUN | 0.223214 | 0.541390 | 0.684389 | 0.001591 | 0.001767 | 0.001647 |
| ref_vector.test | RUN | 0.257639 | 0.559678 | 0.698341 | 0.001710 | 0.001697 | 0.001653 |
| flatten_view.test | RUN | 0.271621 | 0.675015 | 0.885713 | 0.001741 | 0.001798 | 0.001545 |
| github-159.test | COMPILE | 0.121429 | 0.255743 | 0.299811 | — | — | — |
| github-176.test | RUN | 0.247641 | 0.598220 | 0.715867 | 0.001684 | 0.001833 | 0.001654 |
| size.test | COMPILE | 0.214287 | 0.435127 | 0.584584 | — | — | — |
| fused.test | RUN | 0.294537 | 0.665147 | 0.858556 | 0.001662 | 0.001824 | 0.001660 |
| fused_function_object.test | RUN | 0.222790 | 0.489694 | 0.651701 | 0.001589 | 0.001774 | 0.001734 |
| fused_procedure.test | RUN | 0.286552 | 0.622340 | 0.823236 | 0.001484 | 0.001620 | 0.001513 |
| unfused.test | RUN | 0.232616 | 0.503638 | 0.659345 | 0.001718 | 0.001722 | 0.001514 |
| unfused_typed.test | RUN | 0.231073 | 0.536448 | 0.682761 | 0.001677 | 0.001852 | 0.001592 |
| make_fused.test | RUN | 0.301734 | 0.659540 | 0.858878 | 0.001674 | 0.001608 | 0.001399 |
| make_fused_function_object.test | RUN | 0.225403 | 0.488977 | 0.668507 | 0.001443 | 0.001622 | 0.001165 |
| make_fused_procedure.test | RUN | 0.298190 | 0.634059 | 0.817902 | 0.001745 | 0.001720 | 0.001634 |
| make_unfused.test | RUN | 0.225699 | 0.497918 | 0.664431 | 0.001586 | 0.001792 | 0.001704 |
| invoke.test | RUN | 0.573054 | 1.806985 | 2.203905 | 0.001588 | 0.001534 | 0.001868 |
| invoke_function_object.test | RUN | 0.275942 | 0.619092 | 0.872590 | 0.001693 | 0.001853 | 0.001685 |
| invoke_procedure.test | RUN | 0.466977 | 1.318827 | 1.655518 | 0.001646 | 0.001870 | 0.001694 |
| swap.test | RUN | 0.333557 | 0.836149 | 1.101640 | 0.001519 | 0.001785 | 0.001682 |
| is_sequence.test | COMPILE | 0.059117 | 0.122246 | 0.141116 | — | — | — |
| is_view.test | COMPILE | 0.056642 | 0.117051 | 0.140102 | — | — | — |
| pair_deque.test | COMPILE | 0.124193 | 0.268209 | 0.338462 | — | — | — |
| pair_list.test | COMPILE | 0.121387 | 0.261035 | 0.310546 | — | — | — |
| pair_map.test | COMPILE | 0.126505 | 0.264246 | 0.333186 | — | — | — |
| pair_set.test | COMPILE | 0.128627 | 0.271927 | 0.326370 | — | — | — |
| pair_vector.test | COMPILE | 0.126255 | 0.262286 | 0.336194 | — | — | — |
| pair_nest.test | COMPILE | 0.054228 | 0.108041 | 0.137494 | — | — | — |
| index_sequence.test | COMPILE | 0.045067 | 0.077950 | 0.109386 | — | — | — |
| and.test | COMPILE | 0.034758 | 0.058562 | 0.071102 | — | — | — |
| tag_of.test | COMPILE | 0.057472 | 0.111559 | 0.132706 | — | — | — |
| unused.test | COMPILE | 0.031251 | 0.073973 | 0.079950 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.053346 | 0.102611 | 0.129481 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.049686 | 0.089324 | 0.100272 | — | — | — |
| quick.test | RUN | 0.163746 | 0.357241 | 0.401658 | 0.000560 | 0.001259 | 0.001143 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.990×, 1.013× | 1.001× |
| clang | 0.997× | 0.990×, 1.003× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001022s | 0.001023s | 0.001022s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001016s | 0.000990s | 0.001012s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001000s | 0.000986s | 0.001003s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001009s | 0.000996s | 0.001008s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001009s | 0.001004s | 0.000997s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000994s | 0.000988s | 0.000986s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001007s | 0.000994s | 0.000985s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000999s | 0.001013s | 0.000966s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001015s | 0.000989s | 0.000999s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000998s | 0.000975s | 0.000995s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001013s | 0.000984s | 0.000980s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001014s | 0.000992s | 0.001000s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001001s | 0.001006s | 0.000979s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001014s | 0.001012s | 0.000972s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001016s | 0.001033s | 0.000999s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000985s | 0.001021s | 0.000973s | byte equality observed |
| adapt_struct.test | 10 | 0.001032s | 0.001005s | 0.000988s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000989s | 0.000979s | 0.000990s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001021s | 0.000972s | 0.000980s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000990s | 0.000970s | 0.000990s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001031s | 0.000982s | 0.000995s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001005s | 0.000965s | 0.000971s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000986s | 0.000996s | 0.000972s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000994s | 0.000978s | 0.000979s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000984s | 0.001008s | 0.000990s | byte equality observed |
| all.test | 10 | 0.001031s | 0.000990s | 0.000975s | byte equality observed |
| any.test | 10 | 0.000994s | 0.000971s | 0.000982s | byte equality observed |
| array.test | 10 | 0.001005s | 0.001004s | 0.001028s | byte equality observed |
| as_deque.test | 10 | 0.000979s | 0.000984s | 0.000974s | byte equality observed |
| as_list.test | 10 | 0.001013s | 0.001000s | 0.001010s | byte equality observed |
| as_map.test | 10 | 0.001011s | 0.001005s | 0.000977s | byte equality observed |
| as_map_assoc.test | 10 | 0.001005s | 0.001010s | 0.000993s | byte equality observed |
| as_set.test | 10 | 0.000992s | 0.001038s | 0.000998s | byte equality observed |
| as_vector.test | 10 | 0.001002s | 0.001048s | 0.001022s | byte equality observed |
| back_extended_deque.test | 10 | 0.000965s | 0.000975s | 0.000988s | byte equality observed |
| boost_array.test | 10 | 0.000969s | 0.000985s | 0.000975s | byte equality observed |
| boost_tuple.test | 10 | 0.001011s | 0.001043s | 0.001019s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000993s | 0.000966s | 0.000993s | byte equality observed |
| clear.test | 10 | 0.001022s | 0.001020s | 0.000981s | byte equality observed |
| cons.test | 10 | 0.001014s | 0.001015s | 0.001006s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000967s | 0.000983s | 0.000988s | byte equality observed |
| convert_deque.test | 10 | 0.000978s | 0.001014s | 0.000989s | byte equality observed |
| convert_list.test | 10 | 0.000986s | 0.001001s | 0.000980s | byte equality observed |
| convert_std_pair.test | 10 | 0.000982s | 0.000995s | 0.000985s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000966s | 0.000987s | 0.000985s | byte equality observed |
| convert_vector.test | 10 | 0.000975s | 0.000992s | 0.000971s | byte equality observed |
| copy.test | 10 | 0.000992s | 0.000981s | 0.000979s | byte equality observed |
| count.test | 10 | 0.000976s | 0.000999s | 0.000992s | byte equality observed |
| count_if.test | 10 | 0.000955s | 0.000997s | 0.000978s | byte equality observed |
| deduce_sequence.test | 10 | 0.000986s | 0.000990s | 0.000957s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001020s | 0.001021s | 0.001000s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001000s | 0.001001s | 0.000996s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000967s | 0.000968s | 0.000971s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001004s | 0.000991s | 0.001008s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000997s | 0.001000s | 0.001008s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000992s | 0.000997s | 0.000986s | byte equality observed |
| define_struct.test | 10 | 0.000996s | 0.001009s | 0.001001s | byte equality observed |
| define_struct_empty.test | 10 | 0.000977s | 0.001034s | 0.000995s | byte equality observed |
| define_struct_inline.test | 10 | 0.001013s | 0.001023s | 0.001012s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001018s | 0.001013s | 0.000981s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000976s | 0.000969s | 0.000962s | byte equality observed |
| define_struct_move.test | 10 | 0.000982s | 0.000989s | 0.000967s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001012s | 0.001013s | 0.000986s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001012s | 0.000993s | 0.000963s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001001s | 0.000988s | 0.000981s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000991s | 0.000985s | 0.000999s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000971s | 0.000976s | 0.001000s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000958s | 0.000983s | 0.001021s | byte equality observed |
| deque_comparison.test | 10 | 0.000973s | 0.000959s | 0.000993s | byte equality observed |
| deque_construction.test | 10 | 0.000976s | 0.000980s | 0.001012s | byte equality observed |
| deque_copy.test | 10 | 0.001001s | 0.000987s | 0.000976s | byte equality observed |
| deque_hash.test | 10 | 0.000994s | 0.000999s | 0.000995s | byte equality observed |
| deque_iterator.test | 10 | 0.000977s | 0.000966s | 0.000993s | byte equality observed |
| deque_make.test | 10 | 0.001007s | 0.001008s | 0.000970s | byte equality observed |
| deque_misc.test | 10 | 0.000991s | 0.000997s | 0.000950s | byte equality observed |
| deque_move.test | 10 | 0.001001s | 0.000999s | 0.000997s | byte equality observed |
| deque_mutate.test | 10 | 0.000969s | 0.000977s | 0.000968s | byte equality observed |
| deque_nest.test | 10 | 0.001000s | 0.000991s | 0.000981s | byte equality observed |
| deque_tie.test | 10 | 0.000981s | 0.000977s | 0.001009s | byte equality observed |
| deque_value_at.test | 10 | 0.000985s | 0.001031s | 0.000985s | byte equality observed |
| erase.test | 10 | 0.001016s | 0.000994s | 0.000984s | byte equality observed |
| erase_key.test | 10 | 0.001023s | 0.001007s | 0.001020s | byte equality observed |
| filter.test | 10 | 0.001017s | 0.000993s | 0.000999s | byte equality observed |
| filter_if.test | 10 | 0.001022s | 0.001003s | 0.000982s | byte equality observed |
| filter_view.test | 10 | 0.000992s | 0.001004s | 0.000990s | byte equality observed |
| find.test | 10 | 0.000990s | 0.001025s | 0.001004s | byte equality observed |
| find_if.test | 10 | 0.000999s | 0.001017s | 0.000994s | byte equality observed |
| flatten.test | 10 | 0.001014s | 0.000995s | 0.000977s | byte equality observed |
| flatten_view.test | 10 | 0.001008s | 0.000997s | 0.000981s | byte equality observed |
| fold.test | 10 | 0.000996s | 0.001013s | 0.000986s | byte equality observed |
| for_each.test | 10 | 0.001019s | 0.001033s | 0.000983s | byte equality observed |
| front_extended_deque.test | 10 | 0.000960s | 0.000970s | 0.000972s | byte equality observed |
| fused.test | 10 | 0.000958s | 0.000982s | 0.000957s | byte equality observed |
| fused_function_object.test | 10 | 0.000950s | 0.000955s | 0.000942s | byte equality observed |
| fused_procedure.test | 10 | 0.000970s | 0.000969s | 0.000937s | byte equality observed |
| github-176.test | 10 | 0.000966s | 0.000994s | 0.000975s | byte equality observed |
| hash.test | 10 | 0.000967s | 0.001025s | 0.000967s | byte equality observed |
| identity_view.test | 10 | 0.000997s | 0.001035s | 0.001014s | byte equality observed |
| insert.test | 10 | 0.000997s | 0.001007s | 0.001026s | byte equality observed |
| insert_range.test | 10 | 0.001013s | 0.001019s | 0.001004s | byte equality observed |
| invoke.test | 10 | 0.000980s | 0.000990s | 0.000965s | byte equality observed |
| invoke_function_object.test | 10 | 0.000975s | 0.001003s | 0.001000s | byte equality observed |
| invoke_procedure.test | 10 | 0.000974s | 0.000981s | 0.000993s | byte equality observed |
| io.test | 10 | 0.001119s | 0.001121s | 0.001115s | byte equality observed |
| iter_fold.test | 10 | 0.000987s | 0.001001s | 0.001006s | byte equality observed |
| iterator_range.test | 10 | 0.001013s | 0.001015s | 0.001008s | byte equality observed |
| join.test | 10 | 0.000964s | 0.000993s | 0.000987s | byte equality observed |
| joint_view.test | 10 | 0.001045s | 0.001035s | 0.001040s | byte equality observed |
| list_comparison.test | 10 | 0.000980s | 0.000982s | 0.000979s | byte equality observed |
| list_construction.test | 10 | 0.000989s | 0.000968s | 0.000973s | byte equality observed |
| list_copy.test | 10 | 0.000995s | 0.001014s | 0.000971s | byte equality observed |
| list_hash.test | 10 | 0.000994s | 0.001026s | 0.000964s | byte equality observed |
| list_iterator.test | 10 | 0.000981s | 0.001031s | 0.000967s | byte equality observed |
| list_make.test | 10 | 0.000993s | 0.000983s | 0.000951s | byte equality observed |
| list_misc.test | 10 | 0.000982s | 0.000987s | 0.000941s | byte equality observed |
| list_mutate.test | 10 | 0.000980s | 0.000992s | 0.000943s | byte equality observed |
| list_nest.test | 10 | 0.000979s | 0.000971s | 0.000946s | byte equality observed |
| list_tie.test | 10 | 0.000962s | 0.000964s | 0.000967s | byte equality observed |
| list_value_at.test | 10 | 0.000991s | 0.000978s | 0.000982s | byte equality observed |
| make_fused.test | 10 | 0.001007s | 0.000984s | 0.000979s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000978s | 0.000996s | 0.000962s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000970s | 0.000992s | 0.000945s | byte equality observed |
| make_list.test | 10 | 0.000975s | 0.000995s | 0.000961s | byte equality observed |
| make_unfused.test | 10 | 0.000974s | 0.001006s | 0.000973s | byte equality observed |
| make_vector.test | 10 | 0.000994s | 0.000980s | 0.000976s | byte equality observed |
| map.test | 10 | 0.001016s | 0.001030s | 0.001013s | byte equality observed |
| map_comparison.test | 10 | 0.000970s | 0.000962s | 0.000977s | byte equality observed |
| map_construction.test | 10 | 0.000991s | 0.000997s | 0.000965s | byte equality observed |
| map_copy.test | 10 | 0.001002s | 0.001006s | 0.001007s | byte equality observed |
| map_misc.test | 10 | 0.000978s | 0.000981s | 0.000977s | byte equality observed |
| map_move.test | 10 | 0.000996s | 0.000992s | 0.001007s | byte equality observed |
| map_mutate.test | 10 | 0.000979s | 0.000974s | 0.001015s | byte equality observed |
| map_tie.test | 10 | 0.000973s | 0.000999s | 0.000964s | byte equality observed |
| move.test | 10 | 0.000991s | 0.000961s | 0.000970s | byte equality observed |
| nil.test | 10 | 0.000973s | 0.000977s | 0.000977s | byte equality observed |
| none.test | 10 | 0.000978s | 0.000963s | 0.000968s | byte equality observed |
| nview.test | 10 | 0.000982s | 0.000997s | 0.000956s | byte equality observed |
| pop_back.test | 10 | 0.001013s | 0.001023s | 0.001013s | byte equality observed |
| pop_front.test | 10 | 0.001009s | 0.001005s | 0.000997s | byte equality observed |
| push_back.test | 10 | 0.001006s | 0.001012s | 0.001000s | byte equality observed |
| push_front.test | 10 | 0.000995s | 0.001023s | 0.000995s | byte equality observed |
| quick.test | 10 | 0.000466s | 0.000942s | 0.000958s | byte equality observed |
| ref_vector.test | 10 | 0.001000s | 0.000984s | 0.000998s | byte equality observed |
| remove.test | 10 | 0.001001s | 0.001021s | 0.001012s | byte equality observed |
| remove_if.test | 10 | 0.001012s | 0.001007s | 0.000996s | byte equality observed |
| repetitive_view.test | 10 | 0.000958s | 0.000987s | 0.000984s | byte equality observed |
| replace.test | 10 | 0.001017s | 0.000990s | 0.001002s | byte equality observed |
| replace_if.test | 10 | 0.001007s | 0.000994s | 0.000985s | byte equality observed |
| reverse.test | 10 | 0.000997s | 0.001032s | 0.000993s | byte equality observed |
| reverse_fold.test | 10 | 0.000984s | 0.001000s | 0.000994s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000980s | 0.001000s | 0.001007s | byte equality observed |
| reverse_view.test | 10 | 0.000992s | 0.001049s | 0.001007s | byte equality observed |
| segmented_find.test | 10 | 0.000979s | 0.000992s | 0.000967s | byte equality observed |
| segmented_find_if.test | 10 | 0.000995s | 0.001002s | 0.000973s | byte equality observed |
| segmented_fold.test | 10 | 0.001016s | 0.001033s | 0.001020s | byte equality observed |
| segmented_for_each.test | 10 | 0.001014s | 0.001005s | 0.001027s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001009s | 0.001027s | 0.000990s | byte equality observed |
| set.test | 10 | 0.001015s | 0.001009s | 0.000989s | byte equality observed |
| single_view.test | 10 | 0.000999s | 0.001013s | 0.000989s | byte equality observed |
| std_array.test | 10 | 0.000968s | 0.000957s | 0.000959s | byte equality observed |
| std_pair.test | 10 | 0.001011s | 0.001019s | 0.000997s | byte equality observed |
| std_tuple.test | 10 | 0.000976s | 0.000994s | 0.000999s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000982s | 0.000987s | 0.000996s | byte equality observed |
| swap.test | 10 | 0.000991s | 0.000993s | 0.000972s | byte equality observed |
| transform.test | 10 | 0.001004s | 0.001002s | 0.000988s | byte equality observed |
| transform_view.test | 10 | 0.001030s | 0.001026s | 0.001004s | byte equality observed |
| tuple_comparison.test | 10 | 0.001006s | 0.000970s | 0.000982s | byte equality observed |
| tuple_construction.test | 10 | 0.000989s | 0.000970s | 0.000956s | byte equality observed |
| tuple_conversion.test | 10 | 0.000963s | 0.000973s | 0.000937s | byte equality observed |
| tuple_copy.test | 10 | 0.000997s | 0.001014s | 0.000934s | byte equality observed |
| tuple_element.test | 10 | 0.000980s | 0.000965s | 0.000952s | byte equality observed |
| tuple_hash.test | 10 | 0.001010s | 0.000990s | 0.000946s | byte equality observed |
| tuple_make.test | 10 | 0.001002s | 0.001018s | 0.000984s | byte equality observed |
| tuple_misc.test | 10 | 0.001004s | 0.000986s | 0.000958s | byte equality observed |
| tuple_mutate.test | 10 | 0.000987s | 0.001011s | 0.000986s | byte equality observed |
| tuple_nest.test | 10 | 0.000992s | 0.001008s | 0.000990s | byte equality observed |
| tuple_tie.test | 10 | 0.000996s | 0.000990s | 0.000974s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000993s | 0.000992s | 0.000985s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000985s | 0.000987s | 0.001000s | byte equality observed |
| unfused.test | 10 | 0.000976s | 0.000985s | 0.000995s | byte equality observed |
| unfused_typed.test | 10 | 0.000973s | 0.001016s | 0.000968s | byte equality observed |
| vector_comparison.test | 10 | 0.000981s | 0.000978s | 0.000958s | byte equality observed |
| vector_construction.test | 10 | 0.000990s | 0.000970s | 0.000938s | byte equality observed |
| vector_conversion.test | 10 | 0.000999s | 0.000962s | 0.000961s | byte equality observed |
| vector_copy.test | 10 | 0.000996s | 0.000979s | 0.000951s | byte equality observed |
| vector_hash.test | 10 | 0.000993s | 0.001003s | 0.000951s | byte equality observed |
| vector_iterator.test | 10 | 0.000976s | 0.000973s | 0.000975s | byte equality observed |
| vector_make.test | 10 | 0.000987s | 0.001002s | 0.000993s | byte equality observed |
| vector_misc.test | 10 | 0.000976s | 0.000982s | 0.000959s | byte equality observed |
| vector_move.test | 10 | 0.001003s | 0.001008s | 0.000993s | byte equality observed |
| vector_mutate.test | 10 | 0.000983s | 0.000979s | 0.000967s | byte equality observed |
| vector_n.test | 10 | 0.001019s | 0.001027s | 0.001010s | byte equality observed |
| vector_nest.test | 10 | 0.000975s | 0.000973s | 0.000968s | byte equality observed |
| vector_tie.test | 10 | 0.000988s | 0.000965s | 0.001020s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000997s | 0.000964s | 0.000989s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000976s | 0.001030s | 0.001007s | byte equality observed |
| vector_value_at.test | 10 | 0.001007s | 0.000928s | 0.001005s | byte equality observed |
| zip.test | 10 | 0.000985s | 0.000963s | 0.000978s | byte equality observed |
| zip2.test | 10 | 0.001009s | 0.000982s | 0.000972s | byte equality observed |
| zip_ignore.test | 10 | 0.000989s | 0.000991s | 0.001003s | byte equality observed |
| zip_view.test | 10 | 0.000984s | 0.000968s | 0.000986s | byte equality observed |
| zip_view2.test | 10 | 0.000986s | 0.000985s | 0.000983s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000981s | 0.000980s | 0.000970s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
