# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.424183 | 0.955087 | 1.270687 | 0.001482 | 0.001402 | 0.001256 |
| any.test | RUN | 0.413473 | 0.904389 | 1.204830 | 0.001633 | 0.001578 | 0.001662 |
| clear.test | RUN | 0.303946 | 0.822311 | 0.962253 | 0.001447 | 0.001578 | 0.001641 |
| copy.test | RUN | 0.259569 | 0.622222 | 0.784520 | 0.001112 | 0.001639 | 0.001689 |
| count.test | RUN | 0.283122 | 0.685383 | 0.887745 | 0.001422 | 0.001737 | 0.001446 |
| count_if.test | RUN | 0.269163 | 0.627000 | 0.819683 | 0.001432 | 0.001635 | 0.001524 |
| erase.test | RUN | 0.376634 | 1.119730 | 1.284823 | 0.001426 | 0.001614 | 0.001374 |
| erase_key.test | RUN | 0.375417 | 1.104358 | 1.221464 | 0.001448 | 0.001568 | 0.001636 |
| filter.test | RUN | 0.335325 | 0.933787 | 1.110325 | 0.001728 | 0.001704 | 0.001654 |
| filter_if.test | RUN | 0.383698 | 1.093514 | 1.319909 | 0.001560 | 0.001704 | 0.001614 |
| find.test | RUN | 0.321142 | 0.759416 | 0.997653 | 0.001526 | 0.001406 | 0.001559 |
| find_if.test | RUN | 0.299931 | 0.703393 | 0.913206 | 0.001465 | 0.001489 | 0.001729 |
| fold.test | RUN | 0.332607 | 0.872034 | 1.132732 | 0.001863 | 0.001598 | 0.001428 |
| for_each.test | RUN | 0.302611 | 0.781240 | 0.989340 | 0.001556 | 0.001781 | 0.001617 |
| insert.test | RUN | 0.442235 | 1.375894 | 1.559329 | 0.001631 | 0.001766 | 0.001723 |
| insert_range.test | RUN | 0.444111 | 1.395958 | 1.576658 | 0.001523 | 0.001684 | 0.001598 |
| iter_fold.test | RUN | 0.513827 | 1.328201 | 1.874488 | 0.001645 | 0.001662 | 0.001631 |
| move.test | RUN | 0.259401 | 0.646439 | 0.805185 | 0.001640 | 0.001461 | 0.001576 |
| none.test | RUN | 0.414612 | 0.919505 | 1.239948 | 0.001615 | 0.001511 | 0.001612 |
| pop_back.test | RUN | 0.409430 | 1.214426 | 1.396444 | 0.001419 | 0.001652 | 0.001652 |
| pop_front.test | RUN | 0.341276 | 0.988242 | 1.121660 | 0.001625 | 0.001605 | 0.001518 |
| push_back.test | RUN | 0.434056 | 1.391724 | 1.543580 | 0.001657 | 0.001700 | 0.001614 |
| push_front.test | RUN | 0.380536 | 1.157209 | 1.307213 | 0.001668 | 0.001706 | 0.001712 |
| remove.test | RUN | 0.424400 | 1.333743 | 1.524310 | 0.001460 | 0.001642 | 0.001379 |
| remove_if.test | RUN | 0.378972 | 1.084201 | 1.291945 | 0.001604 | 0.001680 | 0.001483 |
| replace.test | RUN | 0.362784 | 1.057340 | 1.238075 | 0.001880 | 0.001636 | 0.001626 |
| replace_if.test | RUN | 0.363152 | 1.047417 | 1.231102 | 0.001692 | 0.001707 | 0.001674 |
| reverse_fold.test | RUN | 0.560445 | 1.490938 | 2.030611 | 0.001640 | 0.001503 | 0.001657 |
| reverse_iter_fold.test | RUN | 0.572654 | 1.554545 | 2.122999 | 0.001680 | 0.001560 | 0.001625 |
| reverse.test | RUN | 0.358187 | 1.095778 | 1.226462 | 0.001600 | 0.001691 | 0.001596 |
| segmented_for_each.test | RUN | 0.612144 | 2.071862 | 2.513484 | 0.001454 | 0.001756 | 0.001464 |
| segmented_find.test | RUN | 0.360469 | 1.095459 | 1.383551 | 0.001598 | 0.001612 | 0.001531 |
| segmented_find_if.test | RUN | 0.379616 | 1.102394 | 1.397185 | 0.001569 | 0.001608 | 0.001578 |
| segmented_fold.test | RUN | 0.485220 | 1.437975 | 1.820691 | 0.001746 | 0.001633 | 0.001668 |
| transform.test | RUN | 0.386535 | 1.152147 | 1.335612 | 0.001600 | 0.001620 | 0.001687 |
| join.test | RUN | 0.288209 | 0.717414 | 0.902053 | 0.001678 | 0.001674 | 0.001625 |
| zip.test | RUN | 0.489078 | 1.311861 | 1.729297 | 0.001707 | 0.001720 | 0.001644 |
| zip2.test | RUN | 0.482342 | 1.280594 | 1.685080 | 0.001686 | 0.001693 | 0.001556 |
| zip_ignore.test | RUN | 0.367634 | 0.883771 | 1.123821 | 0.001462 | 0.001613 | 0.001409 |
| flatten.test | RUN | 0.343442 | 0.995335 | 1.136549 | 0.001409 | 0.001648 | 0.001600 |
| ticket-5490.test | COMPILE | 0.185359 | 0.418542 | 0.517515 | — | — | — |
| as_deque.test | RUN | 0.344964 | 0.925923 | 1.218689 | 0.001540 | 0.001638 | 0.001607 |
| as_list.test | RUN | 0.393400 | 1.145183 | 1.298417 | 0.001511 | 0.001636 | 0.001524 |
| as_map.test | RUN | 0.388008 | 1.113720 | 1.295909 | 0.001487 | 0.001536 | 0.001428 |
| as_map_assoc.test | RUN | 0.370506 | 1.056219 | 1.229307 | 0.001378 | 0.001636 | 0.001667 |
| as_set.test | RUN | 0.443143 | 1.289727 | 1.512009 | 0.001633 | 0.001342 | 0.001398 |
| as_vector.test | RUN | 0.391389 | 1.153983 | 1.334033 | 0.001556 | 0.001430 | 0.001668 |
| boost_tuple.test | RUN | 0.407556 | 1.151184 | 1.300143 | 0.001546 | 0.001530 | 0.001630 |
| boost_tuple_iterator.test | RUN | 0.267979 | 0.676354 | 0.810632 | 0.001698 | 0.001552 | 0.001689 |
| cons.test | RUN | 0.494187 | 1.309185 | 1.595829 | 0.001498 | 0.001710 | 0.001678 |
| convert_boost_tuple.test | RUN | 0.314553 | 0.991779 | 1.037576 | 0.001726 | 0.001592 | 0.001591 |
| convert_deque.test | RUN | 0.311914 | 0.965487 | 1.016921 | 0.001575 | 0.001516 | 0.001401 |
| convert_list.test | RUN | 0.312935 | 0.977539 | 1.021474 | 0.001604 | 0.001464 | 0.001337 |
| convert_std_pair.test | RUN | 0.326137 | 1.004354 | 1.052280 | 0.001518 | 0.001570 | 0.001206 |
| convert_std_tuple.test | RUN | 0.312230 | 0.969549 | 1.024934 | 0.001544 | 0.001593 | 0.001314 |
| convert_vector.test | RUN | 0.314402 | 0.967537 | 1.018938 | 0.001417 | 0.001338 | 0.001419 |
| filter_view.test | RUN | 0.368090 | 1.041818 | 1.235174 | 0.001647 | 0.001700 | 0.001651 |
| hash.test | RUN | 0.378463 | 0.940047 | 1.172044 | 0.001392 | 0.001574 | 0.001490 |
| io.test | RUN | 0.409130 | 1.322668 | 1.389214 | 0.001546 | 0.001816 | 0.001842 |
| iterator_range.test | RUN | 0.358753 | 0.988774 | 1.165868 | 0.001504 | 0.001607 | 0.001625 |
| joint_view.test | RUN | 0.474990 | 1.654503 | 1.767100 | 0.001672 | 0.001494 | 0.001608 |
| list_comparison.test | RUN | 0.274302 | 0.709293 | 0.840139 | 0.001612 | 0.001434 | 0.001472 |
| list_construction.test | RUN | 0.265096 | 0.652783 | 0.854507 | 0.001478 | 0.001410 | 0.001385 |
| list_copy.test | RUN | 0.401305 | 1.207480 | 1.430192 | 0.001614 | 0.001360 | 0.001591 |
| list_iterator.test | RUN | 0.265441 | 0.687737 | 0.809908 | 0.001469 | 0.001564 | 0.001514 |
| list_hash.test | RUN | 0.363891 | 1.323815 | 1.193992 | 0.001429 | 0.001685 | 0.001578 |
| list_make.test | RUN | 0.284762 | 0.731202 | 0.896332 | 0.001644 | 0.001538 | 0.001399 |
| list_misc.test | RUN | 0.366170 | 0.883783 | 1.088489 | 0.001494 | 0.001537 | 0.001578 |
| list_mutate.test | RUN | 0.256437 | 0.593791 | 0.740261 | 0.001506 | 0.001684 | 0.001706 |
| list_nest.test | RUN | 0.485113 | 1.653610 | 1.998012 | 0.001477 | 0.001692 | 0.001535 |
| list_tie.test | RUN | 0.272209 | 0.686673 | 0.810757 | 0.001427 | 0.001388 | 0.001601 |
| list_value_at.test | RUN | 0.259314 | 0.609685 | 0.800473 | 0.001686 | 0.001640 | 0.001545 |
| deque_comparison.test | RUN | 0.271567 | 0.700093 | 0.825198 | 0.001389 | 0.001434 | 0.001440 |
| deque_construction.test | RUN | 0.276758 | 0.661308 | 0.836810 | 0.001624 | 0.001659 | 0.001598 |
| deque_copy.test | RUN | 0.388698 | 1.124623 | 1.354411 | 0.001448 | 0.001510 | 0.001503 |
| deque_iterator.test | RUN | 0.277174 | 0.709245 | 0.809529 | 0.001577 | 0.001401 | 0.001571 |
| deque_hash.test | RUN | 0.375798 | 1.280975 | 1.214136 | 0.001487 | 0.001650 | 0.001609 |
| deque_is_constructible.test | COMPILE | 0.143895 | 0.302598 | 0.375799 | — | — | — |
| deque_make.test | RUN | 0.278414 | 0.711919 | 0.865362 | 0.001616 | 0.001545 | 0.001606 |
| deque_misc.test | RUN | 0.355891 | 0.849126 | 1.071131 | 0.001358 | 0.001508 | 0.001532 |
| deque_move.test | RUN | 0.281129 | 0.738942 | 0.848192 | 0.001473 | 0.001580 | 0.001608 |
| deque_mutate.test | RUN | 0.253315 | 0.588715 | 0.748542 | 0.001448 | 0.001673 | 0.001356 |
| deque_nest.test | RUN | 0.736354 | 2.609444 | 3.118212 | 0.001733 | 0.001685 | 0.001638 |
| deque_tie.test | RUN | 0.259280 | 0.633800 | 0.773075 | 0.001504 | 0.001578 | 0.001554 |
| deque_value_at.test | RUN | 0.260956 | 0.600867 | 0.756725 | 0.001409 | 0.001590 | 0.001448 |
| front_extended_deque.test | RUN | 0.362251 | 0.881017 | 1.123898 | 0.001634 | 0.001718 | 0.001583 |
| back_extended_deque.test | RUN | 0.361907 | 0.892317 | 1.140222 | 0.001435 | 0.001588 | 0.001334 |
| make_list.test | RUN | 0.291294 | 0.742939 | 0.889947 | 0.001572 | 0.001664 | 0.001493 |
| make_vector.test | RUN | 0.281782 | 0.713354 | 0.866447 | 0.001486 | 0.001648 | 0.001467 |
| map.test | RUN | 0.395512 | 1.116244 | 1.267892 | 0.001603 | 0.001608 | 0.001391 |
| map_comparison.test | RUN | 0.279884 | 0.700882 | 0.855174 | 0.001517 | 0.001571 | 0.001553 |
| map_construction.test | RUN | 0.281285 | 0.696134 | 0.859255 | 0.001622 | 0.001541 | 0.001458 |
| map_copy.test | RUN | 0.327170 | 0.856107 | 1.036383 | 0.001642 | 0.001702 | 0.001691 |
| map_misc.test | RUN | 0.353137 | 0.884704 | 1.063933 | 0.001412 | 0.001648 | 0.001648 |
| map_move.test | RUN | 0.275292 | 0.739229 | 0.861866 | 0.001513 | 0.001646 | 0.001563 |
| map_mutate.test | RUN | 0.252900 | 0.601013 | 0.750994 | 0.001468 | 0.001474 | 0.001517 |
| map_tie.test | RUN | 0.263311 | 0.584372 | 0.742648 | 0.001702 | 0.001507 | 0.001618 |
| nil.test | RUN | 0.179730 | 0.414791 | 0.528473 | 0.001636 | 0.001773 | 0.001601 |
| nview.test | RUN | 0.344796 | 0.857068 | 1.102925 | 0.001498 | 0.001657 | 0.001632 |
| reverse_view.test | RUN | 0.471625 | 1.420019 | 1.599203 | 0.001710 | 0.001778 | 0.001626 |
| segmented_iterator_range.test | RUN | 0.532636 | 1.665718 | 1.995906 | 0.001563 | 0.001405 | 0.001533 |
| set.test | RUN | 0.334776 | 0.971079 | 1.125831 | 0.001652 | 0.001474 | 0.001712 |
| single_view.test | RUN | 0.315765 | 0.887701 | 1.037752 | 0.001716 | 0.001762 | 0.001633 |
| std_pair.test | RUN | 0.396604 | 1.121787 | 1.313792 | 0.001639 | 0.001684 | 0.001592 |
| boost_array.test | RUN | 0.331340 | 0.792129 | 0.967754 | 0.001430 | 0.001696 | 0.001623 |
| array.test | RUN | 0.328692 | 0.774893 | 0.987529 | 0.001569 | 0.001709 | 0.001507 |
| std_array.test | RUN | 0.314007 | 0.781382 | 0.956866 | 0.001649 | 0.001376 | 0.001534 |
| tuple_comparison.test | RUN | 0.298357 | 0.740033 | 0.907268 | 0.001685 | 0.001660 | 0.001599 |
| tuple_construction.test | RUN | 0.301904 | 0.748106 | 0.916257 | 0.001632 | 0.001714 | 0.001603 |
| tuple_conversion.test | RUN | 0.614571 | 2.213474 | 2.922622 | 0.001486 | 0.001409 | 0.001648 |
| tuple_copy.test | RUN | 0.425003 | 1.306580 | 1.559389 | 0.001558 | 0.001666 | 0.001321 |
| tuple_element.test | RUN | 0.277162 | 0.647319 | 0.843178 | 0.001528 | 0.001639 | 0.001539 |
| tuple_make.test | RUN | 0.297594 | 0.755912 | 0.929387 | 0.001442 | 0.001563 | 0.001571 |
| tuple_misc.test | RUN | 0.377782 | 0.925856 | 1.137088 | 0.001494 | 0.001528 | 0.001616 |
| tuple_mutate.test | RUN | 0.273753 | 0.634957 | 0.837199 | 0.001639 | 0.001538 | 0.001565 |
| tuple_nest.test | RUN | 1.013175 | 4.446248 | 5.404295 | 0.001605 | 0.001730 | 0.001603 |
| tuple_hash.test | RUN | 0.385921 | 1.330109 | 1.199599 | 0.001598 | 0.001578 | 0.001342 |
| tuple_tie.test | RUN | 0.284540 | 0.682794 | 0.867337 | 0.001660 | 0.001668 | 0.001521 |
| tuple_traits__maybe_variadic.test | RUN | 0.305896 | 0.841732 | 0.925118 | 0.001701 | 0.001533 | 0.001439 |
| tuple_traits__no_variadic.test | RUN | 0.343806 | 0.896256 | 1.028025 | 0.001559 | 0.001651 | 0.001642 |
| transform_view.test | RUN | 0.456573 | 1.393465 | 1.598776 | 0.001752 | 0.001705 | 0.001543 |
| identity_view.test | RUN | 0.439756 | 1.311163 | 1.501113 | 0.001643 | 0.001593 | 0.001694 |
| vector_comparison.test | RUN | 0.285274 | 0.697232 | 0.890915 | 0.001379 | 0.001620 | 0.001601 |
| vector_construction.test | RUN | 0.273137 | 0.661095 | 0.837369 | 0.001208 | 0.001703 | 0.001620 |
| vector_conversion.test | RUN | 0.735675 | 2.908444 | 3.764667 | 0.001660 | 0.001642 | 0.001599 |
| vector_copy.test | RUN | 0.413910 | 1.257547 | 1.535383 | 0.001553 | 0.001604 | 0.001624 |
| vector_iterator.test | RUN | 0.267647 | 0.712375 | 0.828573 | 0.001682 | 0.001590 | 0.001601 |
| vector_make.test | RUN | 0.281249 | 0.717275 | 0.869516 | 0.001522 | 0.001645 | 0.001668 |
| vector_misc.test | RUN | 0.358777 | 0.911240 | 1.121644 | 0.001443 | 0.001506 | 0.001452 |
| vector_move.test | RUN | 0.279086 | 0.726842 | 0.836852 | 0.001722 | 0.001594 | 0.001723 |
| vector_mutate.test | RUN | 0.250954 | 0.596191 | 0.736070 | 0.001588 | 0.001589 | 0.001499 |
| vector_n.test | RUN | 0.306237 | 0.760555 | 0.987344 | 0.001669 | 0.001740 | 0.001670 |
| vector_nest.test | RUN | 1.034648 | 4.680426 | 5.561041 | 0.001454 | 0.001610 | 0.001500 |
| vector_hash.test | RUN | 0.367192 | 1.278424 | 1.136974 | 0.001558 | 0.001630 | 0.001625 |
| vector_tie.test | RUN | 0.263596 | 0.641485 | 0.826567 | 0.001576 | 0.001671 | 0.001607 |
| vector_traits__maybe_variadic.test | RUN | 0.284407 | 0.810102 | 0.833634 | 0.001640 | 0.001664 | 0.001650 |
| vector_traits__no_variadic.test | RUN | 0.311654 | 0.814438 | 0.883772 | 0.001600 | 0.001486 | 0.001453 |
| vector_value_at.test | RUN | 0.260276 | 0.620925 | 0.782831 | 0.001392 | 0.001401 | 0.001575 |
| zip_view.test | RUN | 0.521577 | 1.426582 | 1.917284 | 0.001657 | 0.001725 | 0.001281 |
| zip_view2.test | RUN | 0.430091 | 1.131081 | 1.456120 | 0.001561 | 0.001429 | 0.001618 |
| zip_view_ignore.test | RUN | 0.390982 | 1.064665 | 1.346861 | 0.001651 | 0.001433 | 0.001690 |
| repetitive_view.test | RUN | 0.658929 | 1.915348 | 2.615503 | 0.001677 | 0.001629 | 0.001678 |
| deduce_sequence.test | RUN | 0.324269 | 0.806364 | 1.007118 | 0.001459 | 0.001575 | 0.001614 |
| adapt_adt_named.test | RUN | 0.388513 | 1.129859 | 1.257793 | 0.001421 | 0.001783 | 0.001401 |
| adapt_adt_named_empty.test | RUN | 0.336949 | 0.905899 | 1.043808 | 0.001465 | 0.001692 | 0.001690 |
| adapt_adt.test | RUN | 0.434781 | 1.485623 | 1.558332 | 0.001662 | 0.001694 | 0.001660 |
| adapt_adt_empty.test | RUN | 0.338724 | 0.911703 | 1.049022 | 0.001516 | 0.001630 | 0.001501 |
| adapt_assoc_adt_named.test | RUN | 0.431296 | 1.171810 | 1.377795 | 0.001592 | 0.001716 | 0.001451 |
| adapt_assoc_adt_named_empty.test | RUN | 0.338055 | 0.905395 | 1.057700 | 0.001675 | 0.001688 | 0.001510 |
| adapt_assoc_adt.test | RUN | 0.439155 | 1.227069 | 1.457379 | 0.001498 | 0.001657 | 0.001652 |
| adapt_assoc_adt_empty.test | RUN | 0.336921 | 0.900769 | 1.055047 | 0.001682 | 0.001582 | 0.001416 |
| adapt_assoc_struct_named.test | RUN | 0.424166 | 1.157740 | 1.353387 | 0.001186 | 0.001734 | 0.001543 |
| adapt_assoc_struct_named_empty.test | RUN | 0.335514 | 0.895098 | 1.048902 | 0.001606 | 0.001669 | 0.001679 |
| adapt_assoc_struct.test | RUN | 0.384850 | 1.087560 | 1.258258 | 0.001443 | 0.001721 | 0.001658 |
| adapt_assoc_struct_empty.test | RUN | 0.332329 | 0.913365 | 1.042493 | 0.001496 | 0.001733 | 0.001464 |
| adapt_assoc_tpl_adt.test | RUN | 0.456007 | 1.260583 | 1.476833 | 0.001528 | 0.001710 | 0.001594 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.338673 | 0.916697 | 1.052191 | 0.001652 | 0.001684 | 0.001497 |
| adapt_assoc_tpl_struct.test | RUN | 0.370058 | 1.085819 | 1.224574 | 0.001600 | 0.001734 | 0.001357 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.339493 | 0.916250 | 1.052362 | 0.001426 | 0.001683 | 0.001517 |
| adapt_struct_named.test | RUN | 0.383756 | 1.104770 | 1.235911 | 0.001612 | 0.001728 | 0.001524 |
| adapt_struct_named_empty.test | RUN | 0.338633 | 0.920687 | 1.050726 | 0.001525 | 0.001438 | 0.001640 |
| adapt_struct.test | RUN | 0.417444 | 1.287368 | 1.405899 | 0.001681 | 0.001706 | 0.001689 |
| adapt_struct_empty.test | RUN | 0.333259 | 0.919353 | 1.045651 | 0.001693 | 0.001677 | 0.001631 |
| adapt_tpl_adt.test | RUN | 0.432386 | 1.458418 | 1.494240 | 0.001480 | 0.001506 | 0.001637 |
| adapt_tpl_adt_empty.test | RUN | 0.338155 | 0.927666 | 1.066591 | 0.001750 | 0.001716 | 0.001673 |
| adapt_tpl_struct.test | RUN | 0.355221 | 1.019205 | 1.158262 | 0.001666 | 0.001622 | 0.001610 |
| adapt_tpl_struct_empty.test | RUN | 0.337753 | 0.935456 | 1.064628 | 0.001426 | 0.001645 | 0.001625 |
| adt_attribute_proxy.test | RUN | 0.377459 | 0.900606 | 1.128075 | 0.001479 | 0.001729 | 0.001671 |
| define_struct.test | RUN | 0.454513 | 1.255363 | 1.472990 | 0.001513 | 0.001738 | 0.001557 |
| define_struct_empty.test | RUN | 0.395014 | 1.036380 | 1.219040 | 0.001686 | 0.001632 | 0.001610 |
| define_struct_move.test | RUN | 0.258780 | 0.594519 | 0.724349 | 0.001736 | 0.001614 | 0.001569 |
| define_struct_inline.test | RUN | 0.474758 | 1.496402 | 1.670476 | 0.001477 | 0.001673 | 0.001596 |
| define_struct_inline_empty.test | RUN | 0.400262 | 1.031236 | 1.213048 | 0.001507 | 0.001607 | 0.001524 |
| define_struct_inline_move.test | RUN | 0.260158 | 0.595090 | 0.745021 | 0.001133 | 0.001654 | 0.001577 |
| define_assoc_struct.test | RUN | 0.439922 | 1.190736 | 1.415513 | 0.001657 | 0.001676 | 0.001658 |
| define_assoc_struct_empty.test | RUN | 0.398890 | 1.034238 | 1.222310 | 0.001610 | 0.001694 | 0.001622 |
| define_assoc_struct_move.test | RUN | 0.258282 | 0.591459 | 0.738721 | 0.001620 | 0.001634 | 0.001574 |
| define_tpl_struct.test | RUN | 0.438680 | 1.194600 | 1.408117 | 0.001720 | 0.001644 | 0.001444 |
| define_tpl_struct_empty.test | RUN | 0.398534 | 1.051187 | 1.212875 | 0.001664 | 0.001701 | 0.001628 |
| define_tpl_struct_move.test | RUN | 0.263333 | 0.581252 | 0.743753 | 0.001650 | 0.001626 | 0.001435 |
| define_tpl_struct_inline.test | RUN | 0.464464 | 1.405536 | 1.538429 | 0.001720 | 0.001519 | 0.001655 |
| define_tpl_struct_inline_empty.test | RUN | 0.399038 | 1.042656 | 1.232241 | 0.001443 | 0.001690 | 0.001629 |
| define_tpl_struct_inline_move.test | RUN | 0.261145 | 0.590515 | 0.735684 | 0.001558 | 0.001552 | 0.001584 |
| define_assoc_tpl_struct.test | RUN | 0.449239 | 1.210150 | 1.417518 | 0.001689 | 0.001744 | 0.001610 |
| define_assoc_tpl_struct_empty.test | RUN | 0.404565 | 1.045715 | 1.227471 | 0.001544 | 0.001636 | 0.001600 |
| define_assoc_tpl_struct_move.test | RUN | 0.260899 | 0.601761 | 0.738880 | 0.001629 | 0.001458 | 0.001621 |
| std_tuple.test | RUN | 0.271011 | 0.656084 | 0.818080 | 0.001462 | 0.001566 | 0.001602 |
| std_tuple_iterator.test | RUN | 0.269434 | 0.695888 | 0.823282 | 0.001509 | 0.001555 | 0.001627 |
| ref_vector.test | RUN | 0.301890 | 0.712140 | 0.892053 | 0.001565 | 0.001606 | 0.001650 |
| flatten_view.test | RUN | 0.327121 | 0.886349 | 1.049446 | 0.001892 | 0.001728 | 0.001607 |
| github-159.test | COMPILE | 0.145737 | 0.320899 | 0.381481 | — | — | — |
| github-176.test | RUN | 0.303883 | 0.781277 | 0.887623 | 0.001610 | 0.001650 | 0.001515 |
| size.test | COMPILE | 0.259820 | 0.554694 | 0.700333 | — | — | — |
| fused.test | RUN | 0.358840 | 0.829248 | 1.054233 | 0.001498 | 0.001524 | 0.001560 |
| fused_function_object.test | RUN | 0.269288 | 0.623173 | 0.794495 | 0.001388 | 0.001596 | 0.001532 |
| fused_procedure.test | RUN | 0.342954 | 0.802632 | 0.986462 | 0.001642 | 0.001555 | 0.001615 |
| unfused.test | RUN | 0.270614 | 0.652455 | 0.804767 | 0.001522 | 0.001577 | 0.001503 |
| unfused_typed.test | RUN | 0.279945 | 0.708403 | 0.835280 | 0.001630 | 0.001652 | 0.001666 |
| make_fused.test | RUN | 0.358123 | 0.822815 | 1.029178 | 0.001549 | 0.001668 | 0.001358 |
| make_fused_function_object.test | RUN | 0.266401 | 0.642192 | 0.791106 | 0.001395 | 0.001569 | 0.001552 |
| make_fused_procedure.test | RUN | 0.350870 | 0.797992 | 1.007712 | 0.001654 | 0.001571 | 0.001593 |
| make_unfused.test | RUN | 0.280839 | 0.646898 | 0.822576 | 0.001610 | 0.001575 | 0.001629 |
| invoke.test | RUN | 0.673461 | 2.327765 | 2.731142 | 0.001642 | 0.001657 | 0.001622 |
| invoke_function_object.test | RUN | 0.337969 | 0.844653 | 1.039530 | 0.001602 | 0.001730 | 0.001610 |
| invoke_procedure.test | RUN | 0.540123 | 1.712661 | 2.034331 | 0.001574 | 0.001684 | 0.001606 |
| swap.test | RUN | 0.402335 | 1.049308 | 1.285014 | 0.001646 | 0.001549 | 0.001595 |
| is_sequence.test | COMPILE | 0.068541 | 0.150127 | 0.158771 | — | — | — |
| is_view.test | COMPILE | 0.069791 | 0.145894 | 0.158587 | — | — | — |
| pair_deque.test | COMPILE | 0.147505 | 0.342962 | 0.394037 | — | — | — |
| pair_list.test | COMPILE | 0.147217 | 0.327631 | 0.386873 | — | — | — |
| pair_map.test | COMPILE | 0.152828 | 0.342622 | 0.407308 | — | — | — |
| pair_set.test | COMPILE | 0.154417 | 0.341730 | 0.404462 | — | — | — |
| pair_vector.test | COMPILE | 0.150192 | 0.334665 | 0.396753 | — | — | — |
| pair_nest.test | COMPILE | 0.061388 | 0.138716 | 0.156803 | — | — | — |
| index_sequence.test | COMPILE | 0.052112 | 0.093965 | 0.111976 | — | — | — |
| and.test | COMPILE | 0.038813 | 0.071230 | 0.080302 | — | — | — |
| tag_of.test | COMPILE | 0.067507 | 0.143543 | 0.156013 | — | — | — |
| unused.test | COMPILE | 0.035818 | 0.093005 | 0.094625 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.069876 | 0.144947 | 0.134570 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.052879 | 0.119041 | 0.138176 | — | — | — |
| quick.test | RUN | 0.170772 | 0.413807 | 0.485085 | 0.000543 | 0.001162 | 0.001013 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.001×, 0.997× | 1.003× |
| clang | 1.014× | 1.011×, 1.017× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000967s | 0.000977s | 0.000987s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000975s | 0.001024s | 0.000987s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000982s | 0.001019s | 0.001015s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001024s | 0.001047s | 0.001045s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001024s | 0.001003s | 0.001012s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000984s | 0.001019s | 0.001003s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001011s | 0.001031s | 0.000961s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001006s | 0.000980s | 0.001025s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000997s | 0.001003s | 0.001036s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001020s | 0.001005s | 0.001054s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001031s | 0.001022s | 0.000988s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000984s | 0.000970s | 0.000982s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001001s | 0.001014s | 0.001041s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001026s | 0.000981s | 0.000988s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001014s | 0.000990s | 0.001032s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000965s | 0.000996s | 0.000988s | byte equality observed |
| adapt_struct.test | 10 | 0.001015s | 0.001032s | 0.001049s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000994s | 0.000976s | 0.001000s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000989s | 0.001013s | 0.001013s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000996s | 0.001004s | 0.001019s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001008s | 0.000986s | 0.001012s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001024s | 0.001026s | 0.000994s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000998s | 0.000999s | 0.000984s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000990s | 0.000984s | 0.000984s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000983s | 0.000999s | 0.000987s | byte equality observed |
| all.test | 10 | 0.000952s | 0.000978s | 0.000972s | byte equality observed |
| any.test | 10 | 0.000985s | 0.000950s | 0.000961s | byte equality observed |
| array.test | 10 | 0.000961s | 0.000963s | 0.000975s | byte equality observed |
| as_deque.test | 10 | 0.000946s | 0.000937s | 0.001005s | byte equality observed |
| as_list.test | 10 | 0.001000s | 0.001001s | 0.000982s | byte equality observed |
| as_map.test | 10 | 0.000988s | 0.001043s | 0.001029s | byte equality observed |
| as_map_assoc.test | 10 | 0.000988s | 0.001049s | 0.001038s | byte equality observed |
| as_set.test | 10 | 0.001023s | 0.001021s | 0.001015s | byte equality observed |
| as_vector.test | 10 | 0.000989s | 0.001051s | 0.001041s | byte equality observed |
| back_extended_deque.test | 10 | 0.000952s | 0.000982s | 0.000972s | byte equality observed |
| boost_array.test | 10 | 0.000942s | 0.000966s | 0.001001s | byte equality observed |
| boost_tuple.test | 10 | 0.000978s | 0.000978s | 0.000998s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000985s | 0.000965s | 0.000966s | byte equality observed |
| clear.test | 10 | 0.000971s | 0.000967s | 0.000985s | byte equality observed |
| cons.test | 10 | 0.001004s | 0.001009s | 0.000991s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000965s | 0.000969s | 0.000981s | byte equality observed |
| convert_deque.test | 10 | 0.000960s | 0.000990s | 0.000973s | byte equality observed |
| convert_list.test | 10 | 0.000983s | 0.001022s | 0.001000s | byte equality observed |
| convert_std_pair.test | 10 | 0.000961s | 0.000981s | 0.000992s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001005s | 0.000968s | 0.000968s | byte equality observed |
| convert_vector.test | 10 | 0.000956s | 0.001011s | 0.000966s | byte equality observed |
| copy.test | 10 | 0.000975s | 0.000937s | 0.001040s | byte equality observed |
| count.test | 10 | 0.000993s | 0.000978s | 0.000993s | byte equality observed |
| count_if.test | 10 | 0.000983s | 0.000953s | 0.000992s | byte equality observed |
| deduce_sequence.test | 10 | 0.000968s | 0.000964s | 0.000958s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001028s | 0.000974s | 0.000986s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000971s | 0.000983s | 0.001002s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000951s | 0.000966s | 0.000979s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001015s | 0.001012s | 0.000981s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000988s | 0.000989s | 0.001053s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000971s | 0.000961s | 0.000961s | byte equality observed |
| define_struct.test | 10 | 0.000974s | 0.000975s | 0.000974s | byte equality observed |
| define_struct_empty.test | 10 | 0.000942s | 0.000979s | 0.000996s | byte equality observed |
| define_struct_inline.test | 10 | 0.000963s | 0.001019s | 0.001049s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000982s | 0.000958s | 0.001054s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000996s | 0.000956s | 0.001019s | byte equality observed |
| define_struct_move.test | 10 | 0.000958s | 0.000941s | 0.000939s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000996s | 0.000975s | 0.000983s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000993s | 0.000982s | 0.001031s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001012s | 0.001004s | 0.000984s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000989s | 0.001017s | 0.001030s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000996s | 0.000956s | 0.000963s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000947s | 0.000951s | 0.000999s | byte equality observed |
| deque_comparison.test | 10 | 0.000956s | 0.000946s | 0.000992s | byte equality observed |
| deque_construction.test | 10 | 0.001002s | 0.000995s | 0.001009s | byte equality observed |
| deque_copy.test | 10 | 0.000978s | 0.000952s | 0.000946s | byte equality observed |
| deque_hash.test | 10 | 0.001006s | 0.000957s | 0.000995s | byte equality observed |
| deque_iterator.test | 10 | 0.000944s | 0.000976s | 0.000946s | byte equality observed |
| deque_make.test | 10 | 0.000977s | 0.000986s | 0.000976s | byte equality observed |
| deque_misc.test | 10 | 0.000954s | 0.001013s | 0.001022s | byte equality observed |
| deque_move.test | 10 | 0.000973s | 0.000988s | 0.000970s | byte equality observed |
| deque_mutate.test | 10 | 0.000965s | 0.000959s | 0.000991s | byte equality observed |
| deque_nest.test | 10 | 0.001003s | 0.000941s | 0.000975s | byte equality observed |
| deque_tie.test | 10 | 0.000981s | 0.001007s | 0.001029s | byte equality observed |
| deque_value_at.test | 10 | 0.000962s | 0.000984s | 0.000963s | byte equality observed |
| erase.test | 10 | 0.000995s | 0.000990s | 0.000993s | byte equality observed |
| erase_key.test | 10 | 0.001018s | 0.001011s | 0.001049s | byte equality observed |
| filter.test | 8 | 0.000952s | 0.001011s | 0.001042s | byte equality observed |
| filter_if.test | 10 | 0.001010s | 0.001006s | 0.001035s | byte equality observed |
| filter_view.test | 10 | 0.001051s | 0.001042s | 0.001005s | byte equality observed |
| find.test | 10 | 0.001014s | 0.001033s | 0.001010s | byte equality observed |
| find_if.test | 10 | 0.001016s | 0.001013s | 0.001033s | byte equality observed |
| flatten.test | 10 | 0.000985s | 0.000970s | 0.000987s | byte equality observed |
| flatten_view.test | 10 | 0.000991s | 0.001007s | 0.000997s | byte equality observed |
| fold.test | 10 | 0.001018s | 0.001013s | 0.001030s | byte equality observed |
| for_each.test | 10 | 0.001020s | 0.000993s | 0.001018s | byte equality observed |
| front_extended_deque.test | 9 | 0.000969s | 0.000985s | 0.000936s | byte equality observed |
| fused.test | 10 | 0.000976s | 0.000984s | 0.000947s | byte equality observed |
| fused_function_object.test | 10 | 0.000964s | 0.000954s | 0.001015s | byte equality observed |
| fused_procedure.test | 10 | 0.000970s | 0.000936s | 0.000980s | byte equality observed |
| github-176.test | 10 | 0.000959s | 0.000945s | 0.000941s | byte equality observed |
| hash.test | 10 | 0.000998s | 0.000933s | 0.000959s | byte equality observed |
| identity_view.test | 10 | 0.000975s | 0.000981s | 0.000996s | byte equality observed |
| insert.test | 10 | 0.001009s | 0.001032s | 0.001035s | byte equality observed |
| insert_range.test | 10 | 0.001000s | 0.001027s | 0.001033s | byte equality observed |
| invoke.test | 10 | 0.000957s | 0.000975s | 0.000977s | byte equality observed |
| invoke_function_object.test | 10 | 0.000969s | 0.000950s | 0.000986s | byte equality observed |
| invoke_procedure.test | 10 | 0.000991s | 0.001019s | 0.000974s | byte equality observed |
| io.test | 10 | 0.001111s | 0.001108s | 0.001134s | byte equality observed |
| iter_fold.test | 10 | 0.000989s | 0.000991s | 0.000991s | byte equality observed |
| iterator_range.test | 10 | 0.000992s | 0.000987s | 0.000979s | byte equality observed |
| join.test | 10 | 0.000961s | 0.001021s | 0.000957s | byte equality observed |
| joint_view.test | 10 | 0.001017s | 0.001017s | 0.000987s | byte equality observed |
| list_comparison.test | 9 | 0.000946s | 0.000967s | 0.001022s | byte equality observed |
| list_construction.test | 10 | 0.000967s | 0.001018s | 0.000962s | byte equality observed |
| list_copy.test | 10 | 0.000988s | 0.000964s | 0.000983s | byte equality observed |
| list_hash.test | 10 | 0.001018s | 0.000941s | 0.001004s | byte equality observed |
| list_iterator.test | 10 | 0.000965s | 0.000978s | 0.000997s | byte equality observed |
| list_make.test | 10 | 0.000965s | 0.000981s | 0.001012s | byte equality observed |
| list_misc.test | 10 | 0.000981s | 0.000970s | 0.000997s | byte equality observed |
| list_mutate.test | 10 | 0.000972s | 0.000934s | 0.000963s | byte equality observed |
| list_nest.test | 10 | 0.000955s | 0.000949s | 0.001023s | byte equality observed |
| list_tie.test | 10 | 0.000973s | 0.000970s | 0.001019s | byte equality observed |
| list_value_at.test | 9 | 0.000983s | 0.000979s | 0.001046s | byte equality observed |
| make_fused.test | 10 | 0.000958s | 0.000991s | 0.000984s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000973s | 0.000969s | 0.000978s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000969s | 0.000948s | 0.000987s | byte equality observed |
| make_list.test | 10 | 0.001004s | 0.000950s | 0.001007s | byte equality observed |
| make_unfused.test | 10 | 0.000983s | 0.000952s | 0.000988s | byte equality observed |
| make_vector.test | 10 | 0.000965s | 0.000965s | 0.000981s | byte equality observed |
| map.test | 10 | 0.000985s | 0.000989s | 0.000977s | byte equality observed |
| map_comparison.test | 10 | 0.000963s | 0.000983s | 0.000961s | byte equality observed |
| map_construction.test | 10 | 0.000942s | 0.000995s | 0.001022s | byte equality observed |
| map_copy.test | 10 | 0.000979s | 0.000959s | 0.000964s | byte equality observed |
| map_misc.test | 10 | 0.000973s | 0.000979s | 0.000993s | byte equality observed |
| map_move.test | 10 | 0.000975s | 0.000968s | 0.001048s | byte equality observed |
| map_mutate.test | 10 | 0.000946s | 0.000998s | 0.000990s | byte equality observed |
| map_tie.test | 10 | 0.000973s | 0.000982s | 0.000975s | byte equality observed |
| move.test | 10 | 0.000969s | 0.000945s | 0.000948s | byte equality observed |
| nil.test | 10 | 0.000976s | 0.000998s | 0.000944s | byte equality observed |
| none.test | 10 | 0.000971s | 0.000933s | 0.000985s | byte equality observed |
| nview.test | 9 | 0.000972s | 0.000952s | 0.000969s | byte equality observed |
| pop_back.test | 10 | 0.001050s | 0.001011s | 0.000995s | byte equality observed |
| pop_front.test | 10 | 0.001026s | 0.001010s | 0.001035s | byte equality observed |
| push_back.test | 10 | 0.000992s | 0.000993s | 0.001019s | byte equality observed |
| push_front.test | 10 | 0.001068s | 0.000974s | 0.001042s | byte equality observed |
| quick.test | 10 | 0.000438s | 0.000966s | 0.000937s | byte equality observed |
| ref_vector.test | 10 | 0.000979s | 0.000958s | 0.000954s | byte equality observed |
| remove.test | 10 | 0.001024s | 0.000997s | 0.000995s | byte equality observed |
| remove_if.test | 10 | 0.000986s | 0.001000s | 0.001034s | byte equality observed |
| repetitive_view.test | 10 | 0.000968s | 0.000955s | 0.000985s | byte equality observed |
| replace.test | 10 | 0.000971s | 0.000988s | 0.000965s | byte equality observed |
| replace_if.test | 10 | 0.000987s | 0.001023s | 0.000967s | byte equality observed |
| reverse.test | 10 | 0.000996s | 0.001055s | 0.001040s | byte equality observed |
| reverse_fold.test | 10 | 0.000986s | 0.000977s | 0.001035s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000973s | 0.000983s | 0.001021s | byte equality observed |
| reverse_view.test | 10 | 0.000992s | 0.000991s | 0.000985s | byte equality observed |
| segmented_find.test | 10 | 0.000965s | 0.000962s | 0.000981s | byte equality observed |
| segmented_find_if.test | 10 | 0.000956s | 0.000952s | 0.000953s | byte equality observed |
| segmented_fold.test | 10 | 0.001022s | 0.000996s | 0.000966s | byte equality observed |
| segmented_for_each.test | 10 | 0.000982s | 0.000998s | 0.001044s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001029s | 0.001027s | 0.001012s | byte equality observed |
| set.test | 10 | 0.001045s | 0.000984s | 0.001022s | byte equality observed |
| single_view.test | 10 | 0.001002s | 0.000999s | 0.001031s | byte equality observed |
| std_array.test | 10 | 0.000988s | 0.000962s | 0.001044s | byte equality observed |
| std_pair.test | 10 | 0.000998s | 0.000977s | 0.000972s | byte equality observed |
| std_tuple.test | 10 | 0.000981s | 0.000981s | 0.000968s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000961s | 0.000949s | 0.001038s | byte equality observed |
| swap.test | 10 | 0.000989s | 0.000960s | 0.000985s | byte equality observed |
| transform.test | 10 | 0.000973s | 0.000989s | 0.001044s | byte equality observed |
| transform_view.test | 10 | 0.001022s | 0.001065s | 0.001009s | byte equality observed |
| tuple_comparison.test | 10 | 0.000961s | 0.001024s | 0.000961s | byte equality observed |
| tuple_construction.test | 10 | 0.000958s | 0.000966s | 0.001001s | byte equality observed |
| tuple_conversion.test | 10 | 0.000987s | 0.000978s | 0.000992s | byte equality observed |
| tuple_copy.test | 10 | 0.000953s | 0.001021s | 0.000989s | byte equality observed |
| tuple_element.test | 10 | 0.000970s | 0.000967s | 0.001009s | byte equality observed |
| tuple_hash.test | 10 | 0.000980s | 0.000968s | 0.000992s | byte equality observed |
| tuple_make.test | 10 | 0.000971s | 0.000984s | 0.000985s | byte equality observed |
| tuple_misc.test | 10 | 0.000984s | 0.000977s | 0.001010s | byte equality observed |
| tuple_mutate.test | 10 | 0.000954s | 0.001004s | 0.001012s | byte equality observed |
| tuple_nest.test | 10 | 0.000994s | 0.000986s | 0.000989s | byte equality observed |
| tuple_tie.test | 10 | 0.000972s | 0.000975s | 0.000966s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000970s | 0.000978s | 0.000955s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001006s | 0.000987s | 0.000998s | byte equality observed |
| unfused.test | 10 | 0.000948s | 0.001032s | 0.000946s | byte equality observed |
| unfused_typed.test | 10 | 0.000979s | 0.000963s | 0.000952s | byte equality observed |
| vector_comparison.test | 10 | 0.000988s | 0.001009s | 0.001030s | byte equality observed |
| vector_construction.test | 10 | 0.000998s | 0.000972s | 0.000961s | byte equality observed |
| vector_conversion.test | 10 | 0.000977s | 0.000948s | 0.000967s | byte equality observed |
| vector_copy.test | 10 | 0.000986s | 0.000973s | 0.000991s | byte equality observed |
| vector_hash.test | 10 | 0.000982s | 0.000969s | 0.000998s | byte equality observed |
| vector_iterator.test | 10 | 0.000962s | 0.000968s | 0.000985s | byte equality observed |
| vector_make.test | 10 | 0.000973s | 0.000944s | 0.000983s | byte equality observed |
| vector_misc.test | 10 | 0.001003s | 0.001003s | 0.000981s | byte equality observed |
| vector_move.test | 10 | 0.000988s | 0.000988s | 0.000987s | byte equality observed |
| vector_mutate.test | 10 | 0.000976s | 0.000993s | 0.001015s | byte equality observed |
| vector_n.test | 10 | 0.000983s | 0.000984s | 0.000993s | byte equality observed |
| vector_nest.test | 10 | 0.000948s | 0.001008s | 0.000966s | byte equality observed |
| vector_tie.test | 10 | 0.000999s | 0.000963s | 0.000958s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000975s | 0.000983s | 0.001043s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000960s | 0.000959s | 0.000989s | byte equality observed |
| vector_value_at.test | 10 | 0.000958s | 0.000988s | 0.000939s | byte equality observed |
| zip.test | 10 | 0.000985s | 0.000979s | 0.000948s | byte equality observed |
| zip2.test | 10 | 0.000978s | 0.000978s | 0.000926s | byte equality observed |
| zip_ignore.test | 10 | 0.000998s | 0.000952s | 0.000958s | byte equality observed |
| zip_view.test | 10 | 0.000979s | 0.000950s | 0.000989s | byte equality observed |
| zip_view2.test | 10 | 0.000984s | 0.000955s | 0.000987s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000953s | 0.000994s | 0.000986s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
