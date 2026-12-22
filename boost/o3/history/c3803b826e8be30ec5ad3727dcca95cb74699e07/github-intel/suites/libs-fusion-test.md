# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.325849 | 0.699034 | 0.893518 | 0.001316 | 0.001369 | 0.001471 |
| any.test | RUN | 0.314860 | 0.660390 | 0.848415 | 0.001578 | 0.001063 | 0.001488 |
| clear.test | RUN | 0.239681 | 0.627595 | 0.696112 | 0.001331 | 0.001482 | 0.001525 |
| copy.test | RUN | 0.199127 | 0.462689 | 0.561548 | 0.001717 | 0.001608 | 0.001324 |
| count.test | RUN | 0.220179 | 0.527585 | 0.630522 | 0.001518 | 0.001474 | 0.001687 |
| count_if.test | RUN | 0.206245 | 0.487475 | 0.568054 | 0.001382 | 0.001448 | 0.001302 |
| erase.test | RUN | 0.300023 | 0.853773 | 0.963811 | 0.001526 | 0.001403 | 0.001334 |
| erase_key.test | RUN | 0.290541 | 0.837045 | 0.896460 | 0.001587 | 0.001388 | 0.001592 |
| filter.test | RUN | 0.263186 | 0.717602 | 0.815793 | 0.001528 | 0.001654 | 0.001532 |
| filter_if.test | RUN | 0.301565 | 0.860393 | 0.975129 | 0.001429 | 0.001496 | 0.001663 |
| find.test | RUN | 0.272386 | 0.574342 | 0.736943 | 0.001342 | 0.001376 | 0.001340 |
| find_if.test | RUN | 0.249796 | 0.521915 | 0.669057 | 0.001578 | 0.001583 | 0.001458 |
| fold.test | RUN | 0.269064 | 0.667391 | 0.842545 | 0.001699 | 0.001644 | 0.001402 |
| for_each.test | RUN | 0.237324 | 0.611965 | 0.742651 | 0.002686 | 0.001657 | 0.001431 |
| insert.test | RUN | 0.385180 | 1.064644 | 1.205747 | 0.001627 | 0.001787 | 0.001531 |
| insert_range.test | RUN | 0.375174 | 1.059216 | 1.206707 | 0.001670 | 0.001445 | 0.001460 |
| iter_fold.test | RUN | 0.407117 | 1.024691 | 1.390639 | 0.001642 | 0.001763 | 0.001482 |
| move.test | RUN | 0.207869 | 0.482041 | 0.609294 | 0.001611 | 0.001754 | 0.001467 |
| none.test | RUN | 0.341314 | 0.686790 | 0.893014 | 0.001334 | 0.001552 | 0.001519 |
| pop_back.test | RUN | 0.331854 | 0.937641 | 1.053320 | 0.001353 | 0.001489 | 0.001589 |
| pop_front.test | RUN | 0.282586 | 0.759063 | 0.860119 | 0.002122 | 0.001773 | 0.001469 |
| push_back.test | RUN | 0.351755 | 1.081960 | 1.156618 | 0.001480 | 0.001805 | 0.001274 |
| push_front.test | RUN | 0.313370 | 0.887508 | 0.958511 | 0.001613 | 0.001717 | 0.001507 |
| remove.test | RUN | 0.332072 | 1.032211 | 1.118891 | 0.001431 | 0.001520 | 0.001593 |
| remove_if.test | RUN | 0.314574 | 0.845890 | 0.961178 | 0.001716 | 0.001936 | 0.001426 |
| replace.test | RUN | 0.287584 | 0.824574 | 0.898320 | 0.001542 | 0.001718 | 0.001309 |
| replace_if.test | RUN | 0.287315 | 0.813020 | 0.894867 | 0.001648 | 0.001634 | 0.001734 |
| reverse_fold.test | RUN | 0.443032 | 1.158155 | 1.525688 | 0.001623 | 0.001690 | 0.001658 |
| reverse_iter_fold.test | RUN | 0.457347 | 1.202683 | 1.584632 | 0.001772 | 0.001744 | 0.001536 |
| reverse.test | RUN | 0.283408 | 0.859624 | 0.901641 | 0.001430 | 0.001956 | 0.001457 |
| segmented_for_each.test | RUN | 0.488548 | 1.623699 | 1.860190 | 0.001268 | 0.001373 | 0.001356 |
| segmented_find.test | RUN | 0.303978 | 0.836773 | 1.034674 | 0.001450 | 0.001576 | 0.001272 |
| segmented_find_if.test | RUN | 0.305532 | 0.846457 | 1.033912 | 0.001608 | 0.001385 | 0.001593 |
| segmented_fold.test | RUN | 0.390239 | 1.109239 | 1.344811 | 0.001654 | 0.001784 | 0.001461 |
| transform.test | RUN | 0.300408 | 0.893990 | 0.988238 | 0.001414 | 0.001700 | 0.001684 |
| join.test | RUN | 0.231124 | 0.537882 | 0.685312 | 0.001854 | 0.001684 | 0.001577 |
| zip.test | RUN | 0.392777 | 1.006854 | 1.315016 | 0.001789 | 0.001604 | 0.001543 |
| zip2.test | RUN | 0.384134 | 0.964664 | 1.248455 | 0.001426 | 0.001756 | 0.001658 |
| zip_ignore.test | RUN | 0.280205 | 0.674003 | 0.819590 | 0.001521 | 0.001454 | 0.001364 |
| flatten.test | RUN | 0.262631 | 0.736167 | 0.855611 | 0.001443 | 0.001614 | 0.001524 |
| ticket-5490.test | COMPILE | 0.140610 | 0.317339 | 0.404102 | — | — | — |
| as_deque.test | RUN | 0.267017 | 0.708891 | 0.899198 | 0.001532 | 0.001557 | 0.001396 |
| as_list.test | RUN | 0.306964 | 0.889147 | 0.980262 | 0.001502 | 0.001434 | 0.001468 |
| as_map.test | RUN | 0.303122 | 0.864831 | 0.979072 | 0.001472 | 0.001471 | 0.001746 |
| as_map_assoc.test | RUN | 0.297076 | 0.803931 | 0.905168 | 0.001440 | 0.001543 | 0.001387 |
| as_set.test | RUN | 0.354547 | 1.015228 | 1.137800 | 0.001610 | 0.001415 | 0.001440 |
| as_vector.test | RUN | 0.307034 | 0.900144 | 0.989285 | 0.001581 | 0.001416 | 0.001457 |
| boost_tuple.test | RUN | 0.309300 | 0.912709 | 0.967326 | 0.001530 | 0.001258 | 0.001528 |
| boost_tuple_iterator.test | RUN | 0.212294 | 0.512107 | 0.581352 | 0.001280 | 0.001378 | 0.001706 |
| cons.test | RUN | 0.391225 | 0.985427 | 1.171495 | 0.001562 | 0.001439 | 0.001434 |
| convert_boost_tuple.test | RUN | 0.242006 | 0.762835 | 0.762746 | 0.001529 | 0.001270 | 0.001378 |
| convert_deque.test | RUN | 0.244282 | 0.751775 | 0.754084 | 0.001395 | 0.001386 | 0.001313 |
| convert_list.test | RUN | 0.242526 | 0.772158 | 0.767410 | 0.001477 | 0.001357 | 0.001672 |
| convert_std_pair.test | RUN | 0.259171 | 0.759271 | 0.769284 | 0.001387 | 0.001596 | 0.001452 |
| convert_std_tuple.test | RUN | 0.246100 | 0.751986 | 0.759332 | 0.001488 | 0.001546 | 0.001203 |
| convert_vector.test | RUN | 0.243003 | 0.762501 | 0.776165 | 0.001437 | 0.001588 | 0.001524 |
| filter_view.test | RUN | 0.294245 | 0.793363 | 0.901459 | 0.001645 | 0.001495 | 0.001716 |
| hash.test | RUN | 0.291232 | 0.715191 | 0.847054 | 0.001475 | 0.001407 | 0.001789 |
| io.test | RUN | 0.325979 | 1.045160 | 1.036753 | 0.001594 | 0.001876 | 0.001467 |
| iterator_range.test | RUN | 0.278922 | 0.749241 | 0.856501 | 0.001421 | 0.001646 | 0.001531 |
| joint_view.test | RUN | 0.386369 | 1.285640 | 1.319597 | 0.001970 | 0.001574 | 0.001602 |
| list_comparison.test | RUN | 0.227251 | 0.523718 | 0.646822 | 0.001516 | 0.001420 | 0.001379 |
| list_construction.test | RUN | 0.212213 | 0.509522 | 0.602178 | 0.001337 | 0.001488 | 0.001481 |
| list_copy.test | RUN | 0.324707 | 0.942293 | 1.053752 | 0.001717 | 0.001385 | 0.001630 |
| list_iterator.test | RUN | 0.210870 | 0.516943 | 0.588655 | 0.001770 | 0.001469 | 0.001699 |
| list_hash.test | RUN | 0.300724 | 1.025774 | 0.879400 | 0.001544 | 0.001625 | 0.001496 |
| list_make.test | RUN | 0.247354 | 0.555763 | 0.651359 | 0.001435 | 0.001314 | 0.001378 |
| list_misc.test | RUN | 0.303568 | 0.668244 | 0.803610 | 0.001496 | 0.001542 | 0.001588 |
| list_mutate.test | RUN | 0.199881 | 0.451171 | 0.525325 | 0.001622 | 0.001644 | 0.001605 |
| list_nest.test | RUN | 0.389928 | 1.287955 | 1.490367 | 0.001176 | 0.001509 | 0.001458 |
| list_tie.test | RUN | 0.213343 | 0.510703 | 0.604597 | 0.001675 | 0.001731 | 0.001596 |
| list_value_at.test | RUN | 0.201871 | 0.470871 | 0.568736 | 0.001267 | 0.001621 | 0.001503 |
| deque_comparison.test | RUN | 0.214956 | 0.529688 | 0.637251 | 0.001385 | 0.001276 | 0.001566 |
| deque_construction.test | RUN | 0.219189 | 0.500963 | 0.622875 | 0.001793 | 0.001582 | 0.001626 |
| deque_copy.test | RUN | 0.305621 | 0.890535 | 0.994531 | 0.001507 | 0.001558 | 0.001715 |
| deque_iterator.test | RUN | 0.204641 | 0.541627 | 0.586043 | 0.001443 | 0.001555 | 0.001601 |
| deque_hash.test | RUN | 0.301808 | 1.010855 | 0.879418 | 0.001410 | 0.001675 | 0.001625 |
| deque_is_constructible.test | COMPILE | 0.110938 | 0.231150 | 0.272456 | — | — | — |
| deque_make.test | RUN | 0.214049 | 0.538762 | 0.626994 | 0.001732 | 0.001711 | 0.001469 |
| deque_misc.test | RUN | 0.282823 | 0.661553 | 0.801935 | 0.001543 | 0.001878 | 0.001652 |
| deque_move.test | RUN | 0.214643 | 0.548582 | 0.613577 | 0.001554 | 0.001445 | 0.001669 |
| deque_mutate.test | RUN | 0.191773 | 0.451931 | 0.537233 | 0.001571 | 0.001666 | 0.001678 |
| deque_nest.test | RUN | 0.605389 | 2.112000 | 2.450485 | 0.001704 | 0.001556 | 0.001309 |
| deque_tie.test | RUN | 0.204347 | 0.474864 | 0.563433 | 0.001503 | 0.001440 | 0.001750 |
| deque_value_at.test | RUN | 0.196446 | 0.460745 | 0.554877 | 0.001353 | 0.001394 | 0.001580 |
| front_extended_deque.test | RUN | 0.296344 | 0.696754 | 0.846074 | 0.001594 | 0.001752 | 0.001716 |
| back_extended_deque.test | RUN | 0.278116 | 0.693074 | 0.830873 | 0.001364 | 0.001619 | 0.001682 |
| make_list.test | RUN | 0.236797 | 0.578412 | 0.649146 | 0.001474 | 0.001665 | 0.001433 |
| make_vector.test | RUN | 0.221273 | 0.580194 | 0.715735 | 0.001463 | 0.001718 | 0.001766 |
| map.test | RUN | 0.318469 | 0.861308 | 0.937886 | 0.001884 | 0.001552 | 0.001703 |
| map_comparison.test | RUN | 0.220469 | 0.553369 | 0.634480 | 0.001407 | 0.001698 | 0.001611 |
| map_construction.test | RUN | 0.216642 | 0.520292 | 0.608966 | 0.001374 | 0.001590 | 0.001784 |
| map_copy.test | RUN | 0.256735 | 0.661126 | 0.764558 | 0.001686 | 0.001458 | 0.001588 |
| map_misc.test | RUN | 0.278530 | 0.666777 | 0.775149 | 0.001486 | 0.001602 | 0.001448 |
| map_move.test | RUN | 0.224737 | 0.557637 | 0.625285 | 0.001550 | 0.001595 | 0.001450 |
| map_mutate.test | RUN | 0.194395 | 0.454828 | 0.537857 | 0.001298 | 0.001349 | 0.001721 |
| map_tie.test | RUN | 0.207603 | 0.447895 | 0.554688 | 0.001644 | 0.001545 | 0.001558 |
| nil.test | RUN | 0.135506 | 0.314132 | 0.384418 | 0.001592 | 0.001685 | 0.001415 |
| nview.test | RUN | 0.266463 | 0.657807 | 0.796456 | 0.001549 | 0.001689 | 0.001524 |
| reverse_view.test | RUN | 0.385055 | 1.107420 | 1.194031 | 0.001678 | 0.001464 | 0.001674 |
| segmented_iterator_range.test | RUN | 0.421895 | 1.323089 | 1.521061 | 0.001674 | 0.001561 | 0.001478 |
| set.test | RUN | 0.267059 | 0.741064 | 0.817054 | 0.001816 | 0.001629 | 0.001469 |
| single_view.test | RUN | 0.253801 | 0.673727 | 0.744005 | 0.001664 | 0.001630 | 0.001541 |
| std_pair.test | RUN | 0.307885 | 0.873748 | 0.986566 | 0.001624 | 0.001399 | 0.001439 |
| boost_array.test | RUN | 0.258752 | 0.588730 | 0.713694 | 0.001446 | 0.001799 | 0.001536 |
| array.test | RUN | 0.252270 | 0.587772 | 0.700690 | 0.001413 | 0.001464 | 0.001367 |
| std_array.test | RUN | 0.256382 | 0.600013 | 0.709883 | 0.001595 | 0.001396 | 0.001442 |
| tuple_comparison.test | RUN | 0.224425 | 0.559751 | 0.660983 | 0.001475 | 0.001765 | 0.001518 |
| tuple_construction.test | RUN | 0.233057 | 0.558440 | 0.679258 | 0.001528 | 0.001632 | 0.001710 |
| tuple_conversion.test | RUN | 0.491266 | 1.767813 | 2.245295 | 0.001037 | 0.001509 | 0.001237 |
| tuple_copy.test | RUN | 0.330463 | 1.007278 | 1.161406 | 0.001028 | 0.001533 | 0.001532 |
| tuple_element.test | RUN | 0.212783 | 0.502895 | 0.595090 | 0.001578 | 0.001642 | 0.001383 |
| tuple_make.test | RUN | 0.240704 | 0.584906 | 0.661365 | 0.001426 | 0.001530 | 0.001494 |
| tuple_misc.test | RUN | 0.292534 | 0.696355 | 0.832018 | 0.001442 | 0.001334 | 0.001440 |
| tuple_mutate.test | RUN | 0.205626 | 0.473789 | 0.634318 | 0.001580 | 0.001540 | 0.001306 |
| tuple_nest.test | RUN | 0.823795 | 3.653042 | 4.143924 | 0.001366 | 0.001722 | 0.001487 |
| tuple_hash.test | RUN | 0.300654 | 1.014226 | 0.871103 | 0.001804 | 0.001702 | 0.001567 |
| tuple_tie.test | RUN | 0.217504 | 0.528702 | 0.637299 | 0.001626 | 0.001745 | 0.001632 |
| tuple_traits__maybe_variadic.test | RUN | 0.238871 | 0.630611 | 0.674079 | 0.001672 | 0.001628 | 0.001315 |
| tuple_traits__no_variadic.test | RUN | 0.274521 | 0.655363 | 0.728246 | 0.001486 | 0.001647 | 0.001700 |
| transform_view.test | RUN | 0.362955 | 1.083479 | 1.178655 | 0.001470 | 0.001740 | 0.001581 |
| identity_view.test | RUN | 0.344268 | 1.003291 | 1.120524 | 0.001567 | 0.001410 | 0.001464 |
| vector_comparison.test | RUN | 0.212988 | 0.539914 | 0.633960 | 0.001272 | 0.001313 | 0.001526 |
| vector_construction.test | RUN | 0.216266 | 0.515251 | 0.661264 | 0.001382 | 0.001690 | 0.001712 |
| vector_conversion.test | RUN | 0.580716 | 2.322151 | 2.845522 | 0.001736 | 0.001620 | 0.001636 |
| vector_copy.test | RUN | 0.319503 | 1.004419 | 1.148794 | 0.001349 | 0.001699 | 0.001451 |
| vector_iterator.test | RUN | 0.202893 | 0.523802 | 0.578039 | 0.001792 | 0.001533 | 0.001431 |
| vector_make.test | RUN | 0.218959 | 0.541035 | 0.626099 | 0.001213 | 0.001680 | 0.001538 |
| vector_misc.test | RUN | 0.275179 | 0.670001 | 0.816241 | 0.001477 | 0.001609 | 0.001612 |
| vector_move.test | RUN | 0.213690 | 0.566777 | 0.613304 | 0.001399 | 0.001556 | 0.001554 |
| vector_mutate.test | RUN | 0.194851 | 0.446964 | 0.532371 | 0.001429 | 0.001701 | 0.001362 |
| vector_n.test | RUN | 0.248570 | 0.564219 | 0.717473 | 0.001680 | 0.001796 | 0.001518 |
| vector_nest.test | RUN | 0.844574 | 3.860879 | 4.288059 | 0.001752 | 0.001634 | 0.001243 |
| vector_hash.test | RUN | 0.283036 | 1.007179 | 0.833725 | 0.001726 | 0.001472 | 0.001467 |
| vector_tie.test | RUN | 0.209166 | 0.503478 | 0.603832 | 0.001730 | 0.001553 | 0.001447 |
| vector_traits__maybe_variadic.test | RUN | 0.220698 | 0.548242 | 0.612524 | 0.001719 | 0.001389 | 0.001588 |
| vector_traits__no_variadic.test | RUN | 0.236151 | 0.618492 | 0.645349 | 0.001330 | 0.001466 | 0.001380 |
| vector_value_at.test | RUN | 0.201526 | 0.459057 | 0.569928 | 0.001378 | 0.001782 | 0.001544 |
| zip_view.test | RUN | 0.421236 | 1.140386 | 1.428061 | 0.001683 | 0.001420 | 0.001497 |
| zip_view2.test | RUN | 0.327412 | 0.881948 | 1.095741 | 0.001242 | 0.001750 | 0.001512 |
| zip_view_ignore.test | RUN | 0.305269 | 0.798459 | 0.955343 | 0.001434 | 0.001827 | 0.001504 |
| repetitive_view.test | RUN | 0.527000 | 1.503777 | 1.909355 | 0.001432 | 0.001575 | 0.001465 |
| deduce_sequence.test | RUN | 0.259762 | 0.637271 | 0.823846 | 0.001454 | 0.001465 | 0.001480 |
| adapt_adt_named.test | RUN | 0.316869 | 0.894854 | 0.944442 | 0.001461 | 0.001726 | 0.001468 |
| adapt_adt_named_empty.test | RUN | 0.269248 | 0.705094 | 0.779862 | 0.001494 | 0.001602 | 0.001611 |
| adapt_adt.test | RUN | 0.358701 | 1.164253 | 1.178107 | 0.001378 | 0.001788 | 0.001575 |
| adapt_adt_empty.test | RUN | 0.265106 | 0.681972 | 0.808477 | 0.001552 | 0.001714 | 0.001815 |
| adapt_assoc_adt_named.test | RUN | 0.351539 | 0.914335 | 1.026685 | 0.001380 | 0.001502 | 0.001745 |
| adapt_assoc_adt_named_empty.test | RUN | 0.267563 | 0.705515 | 0.794925 | 0.001384 | 0.001434 | 0.001594 |
| adapt_assoc_adt.test | RUN | 0.346490 | 0.945441 | 1.064684 | 0.001931 | 0.001560 | 0.001608 |
| adapt_assoc_adt_empty.test | RUN | 0.264725 | 0.688792 | 0.784709 | 0.001450 | 0.001671 | 0.001512 |
| adapt_assoc_struct_named.test | RUN | 0.343538 | 0.901423 | 1.006935 | 0.001311 | 0.001799 | 0.001458 |
| adapt_assoc_struct_named_empty.test | RUN | 0.277683 | 0.716987 | 0.767047 | 0.001683 | 0.001613 | 0.001211 |
| adapt_assoc_struct.test | RUN | 0.306439 | 0.845268 | 0.944153 | 0.001712 | 0.001638 | 0.001289 |
| adapt_assoc_struct_empty.test | RUN | 0.258830 | 0.693079 | 0.789738 | 0.001764 | 0.001622 | 0.001458 |
| adapt_assoc_tpl_adt.test | RUN | 0.383888 | 0.987280 | 1.107658 | 0.001926 | 0.001655 | 0.001567 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.268693 | 0.696896 | 0.778368 | 0.001917 | 0.001559 | 0.001488 |
| adapt_assoc_tpl_struct.test | RUN | 0.323879 | 0.821719 | 0.919557 | 0.001291 | 0.001515 | 0.001607 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.273575 | 0.697907 | 0.778547 | 0.001286 | 0.001649 | 0.001412 |
| adapt_struct_named.test | RUN | 0.297792 | 0.863890 | 0.921547 | 0.001557 | 0.001517 | 0.001501 |
| adapt_struct_named_empty.test | RUN | 0.272030 | 0.698376 | 0.781817 | 0.001460 | 0.001701 | 0.001498 |
| adapt_struct.test | RUN | 0.337026 | 0.985832 | 1.056966 | 0.001504 | 0.001860 | 0.001849 |
| adapt_struct_empty.test | RUN | 0.260373 | 0.702821 | 0.787822 | 0.001696 | 0.001751 | 0.001684 |
| adapt_tpl_adt.test | RUN | 0.352762 | 1.152848 | 1.123097 | 0.001592 | 0.001739 | 0.001402 |
| adapt_tpl_adt_empty.test | RUN | 0.268326 | 0.705257 | 0.804264 | 0.001317 | 0.001609 | 0.001491 |
| adapt_tpl_struct.test | RUN | 0.282108 | 0.777045 | 0.879622 | 0.001656 | 0.001482 | 0.001441 |
| adapt_tpl_struct_empty.test | RUN | 0.261630 | 0.708115 | 0.794918 | 0.001486 | 0.001754 | 0.001336 |
| adt_attribute_proxy.test | RUN | 0.295529 | 0.699654 | 0.823230 | 0.001615 | 0.001723 | 0.001457 |
| define_struct.test | RUN | 0.362718 | 0.968169 | 1.077062 | 0.001564 | 0.001529 | 0.001704 |
| define_struct_empty.test | RUN | 0.310257 | 0.787171 | 0.895034 | 0.001416 | 0.001682 | 0.001343 |
| define_struct_move.test | RUN | 0.198523 | 0.431183 | 0.534320 | 0.001537 | 0.001490 | 0.001545 |
| define_struct_inline.test | RUN | 0.379057 | 1.168826 | 1.250156 | 0.001478 | 0.001840 | 0.001428 |
| define_struct_inline_empty.test | RUN | 0.317877 | 0.806457 | 0.903216 | 0.001456 | 0.001489 | 0.001662 |
| define_struct_inline_move.test | RUN | 0.206040 | 0.430301 | 0.533853 | 0.001602 | 0.001695 | 0.001545 |
| define_assoc_struct.test | RUN | 0.358399 | 0.917126 | 1.038430 | 0.001532 | 0.001724 | 0.001484 |
| define_assoc_struct_empty.test | RUN | 0.309900 | 0.793492 | 0.908213 | 0.001443 | 0.001660 | 0.001574 |
| define_assoc_struct_move.test | RUN | 0.194409 | 0.434545 | 0.528115 | 0.001570 | 0.001708 | 0.001520 |
| define_tpl_struct.test | RUN | 0.349522 | 0.943757 | 1.064365 | 0.002374 | 0.001600 | 0.001275 |
| define_tpl_struct_empty.test | RUN | 0.330260 | 0.807917 | 0.886460 | 0.001722 | 0.001602 | 0.001362 |
| define_tpl_struct_move.test | RUN | 0.199201 | 0.433631 | 0.537328 | 0.001312 | 0.001650 | 0.001269 |
| define_tpl_struct_inline.test | RUN | 0.376646 | 1.100945 | 1.156759 | 0.001810 | 0.001852 | 0.001331 |
| define_tpl_struct_inline_empty.test | RUN | 0.314066 | 0.785784 | 0.918082 | 0.001634 | 0.001604 | 0.001526 |
| define_tpl_struct_inline_move.test | RUN | 0.200607 | 0.447661 | 0.537721 | 0.001472 | 0.001630 | 0.001419 |
| define_assoc_tpl_struct.test | RUN | 0.353076 | 0.959410 | 1.055759 | 0.001700 | 0.001716 | 0.001557 |
| define_assoc_tpl_struct_empty.test | RUN | 0.317428 | 0.808010 | 0.910918 | 0.001486 | 0.001479 | 0.001562 |
| define_assoc_tpl_struct_move.test | RUN | 0.201283 | 0.447998 | 0.532667 | 0.001555 | 0.001456 | 0.001653 |
| std_tuple.test | RUN | 0.212183 | 0.504377 | 0.600995 | 0.001424 | 0.001473 | 0.001354 |
| std_tuple_iterator.test | RUN | 0.217409 | 0.530719 | 0.603174 | 0.001940 | 0.001563 | 0.001463 |
| ref_vector.test | RUN | 0.239863 | 0.529958 | 0.648197 | 0.001705 | 0.001800 | 0.001626 |
| flatten_view.test | RUN | 0.251493 | 0.688279 | 0.767460 | 0.001592 | 0.001630 | 0.001527 |
| github-159.test | COMPILE | 0.109450 | 0.247115 | 0.285174 | — | — | — |
| github-176.test | RUN | 0.235736 | 0.596054 | 0.640861 | 0.001536 | 0.001515 | 0.001426 |
| size.test | COMPILE | 0.199370 | 0.424521 | 0.516004 | — | — | — |
| fused.test | RUN | 0.272250 | 0.633081 | 0.755834 | 0.001380 | 0.001476 | 0.001618 |
| fused_function_object.test | RUN | 0.208198 | 0.492471 | 0.572007 | 0.001300 | 0.001608 | 0.001546 |
| fused_procedure.test | RUN | 0.261959 | 0.597924 | 0.705636 | 0.001374 | 0.001324 | 0.001310 |
| unfused.test | RUN | 0.217889 | 0.494059 | 0.585088 | 0.001579 | 0.001526 | 0.001312 |
| unfused_typed.test | RUN | 0.216751 | 0.527787 | 0.611515 | 0.001558 | 0.001672 | 0.001420 |
| make_fused.test | RUN | 0.271826 | 0.638377 | 0.744026 | 0.001342 | 0.001418 | 0.001130 |
| make_fused_function_object.test | RUN | 0.204878 | 0.472143 | 0.575630 | 0.001332 | 0.001391 | 0.001420 |
| make_fused_procedure.test | RUN | 0.272408 | 0.604662 | 0.729547 | 0.001698 | 0.001622 | 0.001445 |
| make_unfused.test | RUN | 0.211158 | 0.483029 | 0.590346 | 0.001472 | 0.001721 | 0.001599 |
| invoke.test | RUN | 0.535318 | 1.790016 | 2.074311 | 0.001711 | 0.001582 | 0.001601 |
| invoke_function_object.test | RUN | 0.256956 | 0.622515 | 0.752985 | 0.001661 | 0.001645 | 0.001517 |
| invoke_procedure.test | RUN | 0.419732 | 1.320813 | 1.547922 | 0.001398 | 0.001759 | 0.001558 |
| swap.test | RUN | 0.321408 | 0.802402 | 0.982920 | 0.001768 | 0.001735 | 0.001530 |
| is_sequence.test | COMPILE | 0.053177 | 0.109782 | 0.127523 | — | — | — |
| is_view.test | COMPILE | 0.053094 | 0.107494 | 0.131074 | — | — | — |
| pair_deque.test | COMPILE | 0.113362 | 0.251385 | 0.295365 | — | — | — |
| pair_list.test | COMPILE | 0.111645 | 0.249882 | 0.283097 | — | — | — |
| pair_map.test | COMPILE | 0.119112 | 0.253144 | 0.288240 | — | — | — |
| pair_set.test | COMPILE | 0.117719 | 0.258816 | 0.290802 | — | — | — |
| pair_vector.test | COMPILE | 0.112525 | 0.252549 | 0.291776 | — | — | — |
| pair_nest.test | COMPILE | 0.049558 | 0.101866 | 0.112696 | — | — | — |
| index_sequence.test | COMPILE | 0.039773 | 0.068207 | 0.084466 | — | — | — |
| and.test | COMPILE | 0.030187 | 0.051835 | 0.061522 | — | — | — |
| tag_of.test | COMPILE | 0.050585 | 0.109307 | 0.117264 | — | — | — |
| unused.test | COMPILE | 0.027932 | 0.070892 | 0.071411 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.050862 | 0.105602 | 0.113061 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.038817 | 0.099115 | 0.095644 | — | — | — |
| quick.test | RUN | 0.147852 | 0.357949 | 0.375016 | 0.000557 | 0.001102 | 0.001135 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.994×, 1.009× | 1.004× |
| clang | 0.993× | 0.990×, 0.995× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000896s | 0.000889s | 0.000916s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000900s | 0.000897s | 0.000889s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000890s | 0.000889s | 0.000898s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000881s | 0.000875s | 0.000889s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000891s | 0.000887s | 0.000893s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000883s | 0.000865s | 0.000873s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000892s | 0.000869s | 0.000887s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000892s | 0.000881s | 0.000875s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000884s | 0.000891s | 0.000881s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000880s | 0.000887s | 0.000870s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000890s | 0.000879s | 0.000888s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000878s | 0.000879s | 0.000892s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000888s | 0.000883s | 0.000889s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000895s | 0.000880s | 0.000870s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000909s | 0.000896s | 0.000905s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000886s | 0.000890s | 0.000875s | byte equality observed |
| adapt_struct.test | 10 | 0.000902s | 0.000886s | 0.000903s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000875s | 0.000889s | 0.000872s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000880s | 0.000885s | 0.000876s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000884s | 0.000881s | 0.000867s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000888s | 0.000892s | 0.000886s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000892s | 0.000868s | 0.000886s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000899s | 0.000888s | 0.000878s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000892s | 0.000877s | 0.000887s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000888s | 0.000867s | 0.000871s | byte equality observed |
| all.test | 10 | 0.000882s | 0.000871s | 0.000873s | byte equality observed |
| any.test | 10 | 0.000871s | 0.000888s | 0.000870s | byte equality observed |
| array.test | 10 | 0.000865s | 0.000857s | 0.000872s | byte equality observed |
| as_deque.test | 10 | 0.000884s | 0.000876s | 0.000890s | byte equality observed |
| as_list.test | 10 | 0.000902s | 0.000899s | 0.000893s | byte equality observed |
| as_map.test | 10 | 0.000901s | 0.000872s | 0.000912s | byte equality observed |
| as_map_assoc.test | 10 | 0.000886s | 0.000895s | 0.000880s | byte equality observed |
| as_set.test | 10 | 0.000901s | 0.000887s | 0.000884s | byte equality observed |
| as_vector.test | 10 | 0.000905s | 0.000906s | 0.000905s | byte equality observed |
| back_extended_deque.test | 10 | 0.000889s | 0.000868s | 0.000853s | byte equality observed |
| boost_array.test | 10 | 0.000884s | 0.000860s | 0.000872s | byte equality observed |
| boost_tuple.test | 10 | 0.000919s | 0.000893s | 0.000892s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000888s | 0.000866s | 0.000859s | byte equality observed |
| clear.test | 10 | 0.000893s | 0.000885s | 0.000888s | byte equality observed |
| cons.test | 10 | 0.000911s | 0.000901s | 0.000902s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000897s | 0.000884s | 0.000886s | byte equality observed |
| convert_deque.test | 10 | 0.000889s | 0.000889s | 0.000869s | byte equality observed |
| convert_list.test | 10 | 0.000864s | 0.000913s | 0.000871s | byte equality observed |
| convert_std_pair.test | 10 | 0.000898s | 0.000888s | 0.000880s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000894s | 0.000885s | 0.000857s | byte equality observed |
| convert_vector.test | 10 | 0.000893s | 0.000893s | 0.000900s | byte equality observed |
| copy.test | 10 | 0.000886s | 0.000860s | 0.000873s | byte equality observed |
| count.test | 10 | 0.000891s | 0.000865s | 0.000876s | byte equality observed |
| count_if.test | 10 | 0.000904s | 0.000873s | 0.000881s | byte equality observed |
| deduce_sequence.test | 10 | 0.000872s | 0.000855s | 0.000886s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000897s | 0.000889s | 0.000888s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000907s | 0.000896s | 0.000874s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000887s | 0.000866s | 0.000875s | byte equality observed |
| define_assoc_tpl_struct.test | 9 | 0.000896s | 0.000915s | 0.000901s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000922s | 0.000893s | 0.000887s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000905s | 0.000871s | 0.000865s | byte equality observed |
| define_struct.test | 10 | 0.000907s | 0.000893s | 0.000890s | byte equality observed |
| define_struct_empty.test | 10 | 0.000900s | 0.000898s | 0.000877s | byte equality observed |
| define_struct_inline.test | 9 | 0.000914s | 0.000882s | 0.000885s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000923s | 0.000905s | 0.000894s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000865s | 0.000881s | 0.000858s | byte equality observed |
| define_struct_move.test | 10 | 0.000893s | 0.000864s | 0.000913s | byte equality observed |
| define_tpl_struct.test | 9 | 0.000902s | 0.000893s | 0.000907s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000910s | 0.000882s | 0.000872s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000889s | 0.000904s | 0.000889s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000889s | 0.000903s | 0.000878s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000869s | 0.000882s | 0.000875s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000884s | 0.000888s | 0.000877s | byte equality observed |
| deque_comparison.test | 10 | 0.000911s | 0.000880s | 0.000866s | byte equality observed |
| deque_construction.test | 10 | 0.000898s | 0.000868s | 0.000879s | byte equality observed |
| deque_copy.test | 10 | 0.000876s | 0.000894s | 0.000875s | byte equality observed |
| deque_hash.test | 10 | 0.000904s | 0.000890s | 0.000870s | byte equality observed |
| deque_iterator.test | 10 | 0.000884s | 0.000878s | 0.000874s | byte equality observed |
| deque_make.test | 10 | 0.000884s | 0.000875s | 0.000869s | byte equality observed |
| deque_misc.test | 10 | 0.000880s | 0.000867s | 0.000869s | byte equality observed |
| deque_move.test | 10 | 0.000910s | 0.000885s | 0.000890s | byte equality observed |
| deque_mutate.test | 10 | 0.000873s | 0.000869s | 0.000878s | byte equality observed |
| deque_nest.test | 10 | 0.000875s | 0.000865s | 0.000892s | byte equality observed |
| deque_tie.test | 10 | 0.000878s | 0.000900s | 0.000872s | byte equality observed |
| deque_value_at.test | 10 | 0.000866s | 0.000868s | 0.000883s | byte equality observed |
| erase.test | 10 | 0.000899s | 0.000894s | 0.000909s | byte equality observed |
| erase_key.test | 10 | 0.000905s | 0.000915s | 0.000904s | byte equality observed |
| filter.test | 10 | 0.000891s | 0.000886s | 0.000917s | byte equality observed |
| filter_if.test | 10 | 0.000888s | 0.000899s | 0.000890s | byte equality observed |
| filter_view.test | 10 | 0.000908s | 0.000908s | 0.000899s | byte equality observed |
| find.test | 10 | 0.000901s | 0.000886s | 0.000883s | byte equality observed |
| find_if.test | 10 | 0.000904s | 0.000889s | 0.000902s | byte equality observed |
| flatten.test | 10 | 0.000884s | 0.000883s | 0.000877s | byte equality observed |
| flatten_view.test | 10 | 0.000896s | 0.000882s | 0.000873s | byte equality observed |
| fold.test | 10 | 0.000896s | 0.000891s | 0.000883s | byte equality observed |
| for_each.test | 10 | 0.000910s | 0.000907s | 0.000894s | byte equality observed |
| front_extended_deque.test | 10 | 0.000871s | 0.000865s | 0.000875s | byte equality observed |
| fused.test | 10 | 0.000864s | 0.000871s | 0.000879s | byte equality observed |
| fused_function_object.test | 10 | 0.000883s | 0.000881s | 0.000865s | byte equality observed |
| fused_procedure.test | 10 | 0.000879s | 0.000863s | 0.000878s | byte equality observed |
| github-176.test | 10 | 0.000885s | 0.000907s | 0.000867s | byte equality observed |
| hash.test | 10 | 0.000896s | 0.000882s | 0.000882s | byte equality observed |
| identity_view.test | 10 | 0.000898s | 0.000910s | 0.000920s | byte equality observed |
| insert.test | 10 | 0.000903s | 0.000925s | 0.000902s | byte equality observed |
| insert_range.test | 10 | 0.000906s | 0.000901s | 0.000903s | byte equality observed |
| invoke.test | 10 | 0.000882s | 0.000890s | 0.000879s | byte equality observed |
| invoke_function_object.test | 10 | 0.000881s | 0.000868s | 0.000870s | byte equality observed |
| invoke_procedure.test | 10 | 0.000903s | 0.000877s | 0.000896s | byte equality observed |
| io.test | 10 | 0.001021s | 0.000988s | 0.000993s | byte equality observed |
| iter_fold.test | 10 | 0.000892s | 0.000886s | 0.000878s | byte equality observed |
| iterator_range.test | 10 | 0.000912s | 0.000923s | 0.000907s | byte equality observed |
| join.test | 10 | 0.000873s | 0.000881s | 0.000880s | byte equality observed |
| joint_view.test | 10 | 0.000921s | 0.000911s | 0.000918s | byte equality observed |
| list_comparison.test | 10 | 0.000886s | 0.000883s | 0.000880s | byte equality observed |
| list_construction.test | 10 | 0.000878s | 0.000859s | 0.000870s | byte equality observed |
| list_copy.test | 10 | 0.000893s | 0.000893s | 0.000885s | byte equality observed |
| list_hash.test | 10 | 0.000886s | 0.000871s | 0.000877s | byte equality observed |
| list_iterator.test | 10 | 0.000875s | 0.000864s | 0.000881s | byte equality observed |
| list_make.test | 10 | 0.000877s | 0.000900s | 0.000881s | byte equality observed |
| list_misc.test | 10 | 0.000888s | 0.000874s | 0.000867s | byte equality observed |
| list_mutate.test | 10 | 0.000889s | 0.000896s | 0.000873s | byte equality observed |
| list_nest.test | 10 | 0.000883s | 0.000879s | 0.000873s | byte equality observed |
| list_tie.test | 10 | 0.000860s | 0.000868s | 0.000883s | byte equality observed |
| list_value_at.test | 10 | 0.000874s | 0.000868s | 0.000884s | byte equality observed |
| make_fused.test | 10 | 0.000868s | 0.000886s | 0.000884s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000893s | 0.000890s | 0.000892s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000867s | 0.000880s | 0.000879s | byte equality observed |
| make_list.test | 10 | 0.000896s | 0.000880s | 0.000900s | byte equality observed |
| make_unfused.test | 10 | 0.000874s | 0.000887s | 0.000906s | byte equality observed |
| make_vector.test | 10 | 0.000879s | 0.000884s | 0.000912s | byte equality observed |
| map.test | 10 | 0.000896s | 0.000901s | 0.000905s | byte equality observed |
| map_comparison.test | 10 | 0.000873s | 0.000881s | 0.000887s | byte equality observed |
| map_construction.test | 10 | 0.000878s | 0.000888s | 0.000864s | byte equality observed |
| map_copy.test | 10 | 0.000877s | 0.000887s | 0.000896s | byte equality observed |
| map_misc.test | 10 | 0.000882s | 0.000889s | 0.000859s | byte equality observed |
| map_move.test | 10 | 0.000884s | 0.000875s | 0.000887s | byte equality observed |
| map_mutate.test | 10 | 0.000867s | 0.000854s | 0.000884s | byte equality observed |
| map_tie.test | 10 | 0.000880s | 0.000867s | 0.000908s | byte equality observed |
| move.test | 10 | 0.000890s | 0.000870s | 0.000884s | byte equality observed |
| nil.test | 10 | 0.000878s | 0.000874s | 0.000908s | byte equality observed |
| none.test | 10 | 0.000875s | 0.000897s | 0.000881s | byte equality observed |
| nview.test | 10 | 0.000878s | 0.000888s | 0.000879s | byte equality observed |
| pop_back.test | 10 | 0.000910s | 0.000911s | 0.000917s | byte equality observed |
| pop_front.test | 10 | 0.000902s | 0.000892s | 0.000907s | byte equality observed |
| push_back.test | 10 | 0.000913s | 0.000890s | 0.000895s | byte equality observed |
| push_front.test | 10 | 0.000891s | 0.000913s | 0.000930s | byte equality observed |
| quick.test | 10 | 0.000406s | 0.000862s | 0.000870s | byte equality observed |
| ref_vector.test | 10 | 0.000889s | 0.000884s | 0.000879s | byte equality observed |
| remove.test | 10 | 0.000901s | 0.000921s | 0.000902s | byte equality observed |
| remove_if.test | 10 | 0.000909s | 0.000919s | 0.000900s | byte equality observed |
| repetitive_view.test | 10 | 0.000869s | 0.000887s | 0.000872s | byte equality observed |
| replace.test | 10 | 0.000906s | 0.000887s | 0.000884s | byte equality observed |
| replace_if.test | 10 | 0.000920s | 0.000913s | 0.000927s | byte equality observed |
| reverse.test | 10 | 0.000900s | 0.000915s | 0.000901s | byte equality observed |
| reverse_fold.test | 10 | 0.000877s | 0.000877s | 0.000891s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000892s | 0.000899s | 0.000893s | byte equality observed |
| reverse_view.test | 10 | 0.000899s | 0.000893s | 0.000892s | byte equality observed |
| segmented_find.test | 10 | 0.000876s | 0.000884s | 0.000873s | byte equality observed |
| segmented_find_if.test | 10 | 0.000886s | 0.000868s | 0.000860s | byte equality observed |
| segmented_fold.test | 10 | 0.000897s | 0.000904s | 0.000905s | byte equality observed |
| segmented_for_each.test | 10 | 0.000898s | 0.000887s | 0.000901s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000921s | 0.000890s | 0.000914s | byte equality observed |
| set.test | 10 | 0.000879s | 0.000918s | 0.000883s | byte equality observed |
| single_view.test | 10 | 0.000895s | 0.000919s | 0.000885s | byte equality observed |
| std_array.test | 10 | 0.000878s | 0.000898s | 0.000881s | byte equality observed |
| std_pair.test | 10 | 0.000901s | 0.000905s | 0.000894s | byte equality observed |
| std_tuple.test | 10 | 0.000876s | 0.000871s | 0.000877s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000868s | 0.000877s | 0.000864s | byte equality observed |
| swap.test | 10 | 0.000901s | 0.000901s | 0.000876s | byte equality observed |
| transform.test | 10 | 0.000903s | 0.000901s | 0.000898s | byte equality observed |
| transform_view.test | 10 | 0.000910s | 0.000914s | 0.000912s | byte equality observed |
| tuple_comparison.test | 10 | 0.000873s | 0.000862s | 0.000908s | byte equality observed |
| tuple_construction.test | 10 | 0.000885s | 0.000881s | 0.000884s | byte equality observed |
| tuple_conversion.test | 10 | 0.000874s | 0.000878s | 0.000862s | byte equality observed |
| tuple_copy.test | 10 | 0.000894s | 0.000890s | 0.000868s | byte equality observed |
| tuple_element.test | 10 | 0.000865s | 0.000872s | 0.000883s | byte equality observed |
| tuple_hash.test | 10 | 0.000879s | 0.000893s | 0.000861s | byte equality observed |
| tuple_make.test | 10 | 0.000884s | 0.000887s | 0.000902s | byte equality observed |
| tuple_misc.test | 10 | 0.000880s | 0.000874s | 0.000878s | byte equality observed |
| tuple_mutate.test | 10 | 0.000874s | 0.000868s | 0.000878s | byte equality observed |
| tuple_nest.test | 10 | 0.000898s | 0.000878s | 0.000875s | byte equality observed |
| tuple_tie.test | 10 | 0.000886s | 0.000862s | 0.000894s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000874s | 0.000867s | 0.000893s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000867s | 0.000884s | 0.000888s | byte equality observed |
| unfused.test | 10 | 0.000905s | 0.000873s | 0.000883s | byte equality observed |
| unfused_typed.test | 10 | 0.000863s | 0.000867s | 0.000903s | byte equality observed |
| vector_comparison.test | 10 | 0.000893s | 0.000861s | 0.000890s | byte equality observed |
| vector_construction.test | 10 | 0.000869s | 0.000876s | 0.000901s | byte equality observed |
| vector_conversion.test | 10 | 0.000889s | 0.000886s | 0.000894s | byte equality observed |
| vector_copy.test | 10 | 0.000878s | 0.000888s | 0.000886s | byte equality observed |
| vector_hash.test | 10 | 0.000882s | 0.000867s | 0.000889s | byte equality observed |
| vector_iterator.test | 10 | 0.000881s | 0.000885s | 0.000871s | byte equality observed |
| vector_make.test | 10 | 0.000889s | 0.000902s | 0.000879s | byte equality observed |
| vector_misc.test | 10 | 0.000880s | 0.000875s | 0.000873s | byte equality observed |
| vector_move.test | 10 | 0.000887s | 0.000883s | 0.000893s | byte equality observed |
| vector_mutate.test | 10 | 0.000867s | 0.000867s | 0.000882s | byte equality observed |
| vector_n.test | 10 | 0.000894s | 0.000889s | 0.000899s | byte equality observed |
| vector_nest.test | 10 | 0.000874s | 0.000869s | 0.000877s | byte equality observed |
| vector_tie.test | 10 | 0.000887s | 0.000865s | 0.000869s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000877s | 0.000882s | 0.000864s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000873s | 0.000881s | 0.000870s | byte equality observed |
| vector_value_at.test | 10 | 0.000873s | 0.000881s | 0.000868s | byte equality observed |
| zip.test | 10 | 0.000879s | 0.000854s | 0.000860s | byte equality observed |
| zip2.test | 10 | 0.000873s | 0.000894s | 0.000897s | byte equality observed |
| zip_ignore.test | 10 | 0.000859s | 0.000847s | 0.000914s | byte equality observed |
| zip_view.test | 10 | 0.000879s | 0.000883s | 0.000892s | byte equality observed |
| zip_view2.test | 10 | 0.000871s | 0.000848s | 0.000892s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000869s | 0.000870s | 0.000883s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
