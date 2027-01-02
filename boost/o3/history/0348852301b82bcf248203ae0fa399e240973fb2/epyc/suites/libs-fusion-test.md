# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.279897 | 0.670036 | 0.679909 | 0.001346 | 0.001495 | 0.001276 |
| any.test | RUN | 0.274450 | 0.600987 | 0.637409 | 0.001657 | 0.001779 | 0.001363 |
| clear.test | RUN | 0.201138 | 0.556491 | 0.541110 | 0.001459 | 0.001800 | 0.001367 |
| copy.test | RUN | 0.169314 | 0.424638 | 0.426819 | 0.001557 | 0.003756 | 0.001405 |
| count.test | RUN | 0.195120 | 0.474128 | 0.484059 | 0.001427 | 0.002059 | 0.001500 |
| count_if.test | RUN | 0.185608 | 0.439715 | 0.453343 | 0.001424 | 0.001867 | 0.001623 |
| erase.test | RUN | 0.257720 | 0.768971 | 0.741662 | 0.001258 | 0.001893 | 0.001374 |
| erase_key.test | RUN | 0.252171 | 0.767573 | 0.699087 | 0.001586 | 0.001592 | 0.001478 |
| filter.test | RUN | 0.228747 | 0.647671 | 0.636560 | 0.001982 | 0.001948 | 0.001597 |
| filter_if.test | RUN | 0.257200 | 0.783866 | 0.767303 | 0.001468 | 0.001482 | 0.001573 |
| find.test | RUN | 0.218446 | 0.533201 | 0.563541 | 0.001501 | 0.001511 | 0.001389 |
| find_if.test | RUN | 0.214067 | 0.503367 | 0.520364 | 0.001724 | 0.001818 | 0.001676 |
| fold.test | RUN | 0.235511 | 0.607228 | 0.635817 | 0.001717 | 0.001723 | 0.001639 |
| for_each.test | RUN | 0.215784 | 0.538209 | 0.567024 | 0.001472 | 0.001869 | 0.001720 |
| insert.test | RUN | 0.301519 | 0.965877 | 0.910588 | 0.001734 | 0.001794 | 0.001565 |
| insert_range.test | RUN | 0.299694 | 0.980956 | 0.916911 | 0.001710 | 0.001667 | 0.001421 |
| iter_fold.test | RUN | 0.352622 | 0.912994 | 1.077774 | 0.001777 | 0.002119 | 0.001591 |
| move.test | RUN | 0.180921 | 0.444529 | 0.463608 | 0.001755 | 0.001884 | 0.001659 |
| none.test | RUN | 0.287341 | 0.608664 | 0.687202 | 0.001720 | 0.001781 | 0.001674 |
| pop_back.test | RUN | 0.285747 | 0.869507 | 0.817016 | 0.001336 | 0.002120 | 0.001449 |
| pop_front.test | RUN | 0.233658 | 0.690114 | 0.663035 | 0.001676 | 0.001746 | 0.001620 |
| push_back.test | RUN | 0.295444 | 0.959227 | 0.925784 | 0.001503 | 0.001785 | 0.001648 |
| push_front.test | RUN | 0.264796 | 0.772854 | 0.755408 | 0.001558 | 0.001780 | 0.001725 |
| remove.test | RUN | 0.296842 | 0.950079 | 0.937339 | 0.001465 | 0.001756 | 0.001670 |
| remove_if.test | RUN | 0.257086 | 0.803149 | 0.762706 | 0.001840 | 0.001646 | 0.001760 |
| replace.test | RUN | 0.243918 | 0.748244 | 0.807916 | 0.001707 | 0.001758 | 0.001700 |
| replace_if.test | RUN | 0.243199 | 0.740470 | 0.775574 | 0.001816 | 0.001970 | 0.001555 |
| reverse_fold.test | RUN | 0.382936 | 1.043843 | 1.268672 | 0.001580 | 0.001846 | 0.001583 |
| reverse_iter_fold.test | RUN | 0.387268 | 1.095831 | 1.348969 | 0.001595 | 0.001828 | 0.001194 |
| reverse.test | RUN | 0.245063 | 0.771913 | 0.736922 | 0.001559 | 0.001750 | 0.001675 |
| segmented_for_each.test | RUN | 0.420470 | 1.455563 | 1.476218 | 0.001994 | 0.001517 | 0.001478 |
| segmented_find.test | RUN | 0.271713 | 0.790151 | 0.857974 | 0.001367 | 0.001681 | 0.001467 |
| segmented_find_if.test | RUN | 0.273361 | 0.750025 | 0.855636 | 0.001792 | 0.001502 | 0.001636 |
| segmented_fold.test | RUN | 0.337710 | 1.003491 | 1.091957 | 0.001774 | 0.001846 | 0.001716 |
| transform.test | RUN | 0.263823 | 0.796363 | 0.775277 | 0.001566 | 0.001562 | 0.001652 |
| join.test | RUN | 0.194749 | 0.487589 | 0.542378 | 0.001728 | 0.001820 | 0.001549 |
| zip.test | RUN | 0.327496 | 0.912215 | 1.053500 | 0.001452 | 0.001667 | 0.001665 |
| zip2.test | RUN | 0.327963 | 0.909393 | 0.994465 | 0.001530 | 0.001593 | 0.001043 |
| zip_ignore.test | RUN | 0.247955 | 0.622423 | 0.658383 | 0.001462 | 0.001594 | 0.001504 |
| flatten.test | RUN | 0.227893 | 0.677117 | 0.675375 | 0.001630 | 0.001847 | 0.001606 |
| ticket-5490.test | COMPILE | 0.122490 | 0.287914 | 0.282899 | — | — | — |
| as_deque.test | RUN | 0.242856 | 0.638867 | 0.735587 | 0.001502 | 0.001844 | 0.001618 |
| as_list.test | RUN | 0.264809 | 0.796792 | 0.775743 | 0.001684 | 0.001743 | 0.001413 |
| as_map.test | RUN | 0.264630 | 0.779277 | 0.774790 | 0.001596 | 0.001748 | 0.001658 |
| as_map_assoc.test | RUN | 0.263871 | 0.746711 | 0.732114 | 0.001491 | 0.001882 | 0.001210 |
| as_set.test | RUN | 0.296134 | 0.925280 | 0.897696 | 0.001646 | 0.001737 | 0.001301 |
| as_vector.test | RUN | 0.264168 | 0.826070 | 0.822363 | 0.001445 | 0.001418 | 0.001595 |
| boost_tuple.test | RUN | 0.264638 | 0.805209 | 0.820728 | 0.001420 | 0.001764 | 0.001532 |
| boost_tuple_iterator.test | RUN | 0.183392 | 0.475103 | 0.478390 | 0.001435 | 0.001176 | 0.001766 |
| cons.test | RUN | 0.335776 | 0.914807 | 0.933105 | 0.001561 | 0.001908 | 0.001458 |
| convert_boost_tuple.test | RUN | 0.213376 | 0.667386 | 0.612042 | 0.001415 | 0.001170 | 0.001588 |
| convert_deque.test | RUN | 0.214028 | 0.659180 | 0.632923 | 0.001481 | 0.001542 | 0.001319 |
| convert_list.test | RUN | 0.211119 | 0.678100 | 0.628464 | 0.001445 | 0.001494 | 0.001425 |
| convert_std_pair.test | RUN | 0.221485 | 0.694005 | 0.609049 | 0.001419 | 0.001438 | 0.001562 |
| convert_std_tuple.test | RUN | 0.207703 | 0.650210 | 0.593048 | 0.001433 | 0.001602 | 0.001224 |
| convert_vector.test | RUN | 0.213594 | 0.650205 | 0.600375 | 0.001547 | 0.001609 | 0.001585 |
| filter_view.test | RUN | 0.250248 | 0.742939 | 0.721086 | 0.001781 | 0.001838 | 0.001698 |
| hash.test | RUN | 0.254110 | 0.632870 | 0.671627 | 0.001641 | 0.001774 | 0.001624 |
| io.test | RUN | 0.281966 | 0.923031 | 0.847911 | 0.001392 | 0.002125 | 0.001598 |
| iterator_range.test | RUN | 0.247719 | 0.666056 | 0.704730 | 0.001382 | 0.001779 | 0.001584 |
| joint_view.test | RUN | 0.319297 | 1.132103 | 1.057014 | 0.001700 | 0.001641 | 0.001598 |
| list_comparison.test | RUN | 0.181250 | 0.456297 | 0.497592 | 0.001531 | 0.001658 | 0.001772 |
| list_construction.test | RUN | 0.180039 | 0.443314 | 0.476264 | 0.001539 | 0.001978 | 0.001617 |
| list_copy.test | RUN | 0.261178 | 0.869750 | 0.817718 | 0.001731 | 0.001654 | 0.001660 |
| list_iterator.test | RUN | 0.181354 | 0.444443 | 0.451687 | 0.001784 | 0.001514 | 0.001631 |
| list_hash.test | RUN | 0.246666 | 0.877079 | 0.668915 | 0.001560 | 0.001885 | 0.001249 |
| list_make.test | RUN | 0.191607 | 0.497127 | 0.513117 | 0.001540 | 0.001880 | 0.001512 |
| list_misc.test | RUN | 0.236368 | 0.597542 | 0.622005 | 0.001539 | 0.001817 | 0.001565 |
| list_mutate.test | RUN | 0.174280 | 0.396011 | 0.423860 | 0.001229 | 0.001820 | 0.001509 |
| list_nest.test | RUN | 0.320345 | 1.123047 | 1.158979 | 0.001390 | 0.001782 | 0.001619 |
| list_tie.test | RUN | 0.176780 | 0.457562 | 0.470692 | 0.001749 | 0.001762 | 0.001595 |
| list_value_at.test | RUN | 0.170529 | 0.446199 | 0.442387 | 0.001460 | 0.001554 | 0.001641 |
| deque_comparison.test | RUN | 0.180133 | 0.456482 | 0.483166 | 0.001340 | 0.001788 | 0.001602 |
| deque_construction.test | RUN | 0.176249 | 0.440020 | 0.481189 | 0.001647 | 0.001906 | 0.001398 |
| deque_copy.test | RUN | 0.257254 | 0.743064 | 0.776822 | 0.001540 | 0.001654 | 0.001614 |
| deque_iterator.test | RUN | 0.178549 | 0.476575 | 0.453979 | 0.001752 | 0.001754 | 0.001568 |
| deque_hash.test | RUN | 0.250704 | 0.833575 | 0.690555 | 0.001582 | 0.001741 | 0.001544 |
| deque_is_constructible.test | COMPILE | 0.096291 | 0.211686 | 0.222956 | — | — | — |
| deque_make.test | RUN | 0.201601 | 0.472360 | 0.512764 | 0.001545 | 0.001695 | 0.001553 |
| deque_misc.test | RUN | 0.242886 | 0.574983 | 0.640304 | 0.001302 | 0.001818 | 0.001595 |
| deque_move.test | RUN | 0.193222 | 0.490173 | 0.506066 | 0.001430 | 0.001811 | 0.001502 |
| deque_mutate.test | RUN | 0.175697 | 0.394871 | 0.421743 | 0.001772 | 0.001895 | 0.001662 |
| deque_nest.test | RUN | 0.495944 | 1.785892 | 1.934003 | 0.001789 | 0.001581 | 0.001410 |
| deque_tie.test | RUN | 0.176142 | 0.409994 | 0.467525 | 0.001666 | 0.001609 | 0.001460 |
| deque_value_at.test | RUN | 0.175569 | 0.408005 | 0.427692 | 0.001643 | 0.001651 | 0.001536 |
| front_extended_deque.test | RUN | 0.248324 | 0.619431 | 0.669288 | 0.001854 | 0.001734 | 0.001702 |
| back_extended_deque.test | RUN | 0.251648 | 0.587102 | 0.665096 | 0.001534 | 0.001743 | 0.001604 |
| make_list.test | RUN | 0.200043 | 0.518413 | 0.535911 | 0.001756 | 0.001737 | 0.001711 |
| make_vector.test | RUN | 0.197959 | 0.513879 | 0.521492 | 0.001482 | 0.001620 | 0.001544 |
| map.test | RUN | 0.275333 | 0.763860 | 0.760700 | 0.001535 | 0.001802 | 0.001362 |
| map_comparison.test | RUN | 0.198495 | 0.482284 | 0.501687 | 0.001623 | 0.001728 | 0.001835 |
| map_construction.test | RUN | 0.194953 | 0.471264 | 0.483648 | 0.001424 | 0.001581 | 0.001527 |
| map_copy.test | RUN | 0.231131 | 0.580715 | 0.596022 | 0.001477 | 0.001822 | 0.001666 |
| map_misc.test | RUN | 0.242905 | 0.595259 | 0.619689 | 0.001804 | 0.001686 | 0.001384 |
| map_move.test | RUN | 0.194315 | 0.496404 | 0.492768 | 0.001696 | 0.001896 | 0.002260 |
| map_mutate.test | RUN | 0.175704 | 0.407587 | 0.430041 | 0.001382 | 0.001525 | 0.001635 |
| map_tie.test | RUN | 0.174578 | 0.408189 | 0.508810 | 0.001418 | 0.001562 | 0.001645 |
| nil.test | RUN | 0.115355 | 0.277994 | 0.314993 | 0.001708 | 0.001731 | 0.001726 |
| nview.test | RUN | 0.239122 | 0.569775 | 0.668518 | 0.001482 | 0.001743 | 0.001582 |
| reverse_view.test | RUN | 0.314678 | 0.959684 | 0.962422 | 0.001684 | 0.001555 | 0.001493 |
| segmented_iterator_range.test | RUN | 0.368937 | 1.147515 | 1.154466 | 0.001682 | 0.001706 | 0.001484 |
| set.test | RUN | 0.230471 | 0.660058 | 0.647728 | 0.001503 | 0.001772 | 0.001622 |
| single_view.test | RUN | 0.216110 | 0.599889 | 0.568221 | 0.001720 | 0.001982 | 0.001614 |
| std_pair.test | RUN | 0.274782 | 0.814034 | 0.770267 | 0.001781 | 0.001507 | 0.001261 |
| boost_array.test | RUN | 0.229575 | 0.561247 | 0.562204 | 0.001345 | 0.001744 | 0.001819 |
| array.test | RUN | 0.219145 | 0.567487 | 0.566745 | 0.001402 | 0.001754 | 0.001467 |
| std_array.test | RUN | 0.222335 | 0.544341 | 0.574974 | 0.001542 | 0.001824 | 0.001598 |
| tuple_comparison.test | RUN | 0.203903 | 0.483679 | 0.513763 | 0.001705 | 0.001848 | 0.001552 |
| tuple_construction.test | RUN | 0.201624 | 0.488549 | 0.537111 | 0.001487 | 0.001980 | 0.001598 |
| tuple_conversion.test | RUN | 0.420040 | 1.486411 | 1.841896 | 0.001525 | 0.001786 | 0.001480 |
| tuple_copy.test | RUN | 0.288367 | 0.881117 | 0.930646 | 0.001551 | 0.001941 | 0.001557 |
| tuple_element.test | RUN | 0.187728 | 0.458360 | 0.512477 | 0.001375 | 0.001924 | 0.001522 |
| tuple_make.test | RUN | 0.200524 | 0.516666 | 0.581618 | 0.001786 | 0.001804 | 0.001707 |
| tuple_misc.test | RUN | 0.256103 | 0.615406 | 0.732159 | 0.001628 | 0.001827 | 0.001697 |
| tuple_mutate.test | RUN | 0.186247 | 0.421484 | 0.490033 | 0.001447 | 0.001786 | 0.001641 |
| tuple_nest.test | RUN | 0.675075 | 3.220030 | 3.513964 | 0.001661 | 0.001789 | 0.001796 |
| tuple_hash.test | RUN | 0.267055 | 0.839166 | 0.724946 | 0.001684 | 0.001466 | 0.001221 |
| tuple_tie.test | RUN | 0.186420 | 0.463504 | 0.511933 | 0.001563 | 0.001550 | 0.001664 |
| tuple_traits__maybe_variadic.test | RUN | 0.202335 | 0.563247 | 0.531804 | 0.001514 | 0.001907 | 0.001699 |
| tuple_traits__no_variadic.test | RUN | 0.228895 | 0.576714 | 0.590414 | 0.001754 | 0.001762 | 0.001944 |
| transform_view.test | RUN | 0.307962 | 0.972704 | 0.990020 | 0.001239 | 0.001547 | 0.001660 |
| identity_view.test | RUN | 0.294175 | 0.873698 | 0.901572 | 0.001443 | 0.001611 | 0.001674 |
| vector_comparison.test | RUN | 0.189603 | 0.485350 | 0.550634 | 0.001592 | 0.001798 | 0.001670 |
| vector_construction.test | RUN | 0.196429 | 0.482388 | 0.545230 | 0.001776 | 0.001672 | 0.001788 |
| vector_conversion.test | RUN | 0.483654 | 2.019910 | 2.478805 | 0.001740 | 0.001582 | 0.001730 |
| vector_copy.test | RUN | 0.280393 | 0.888985 | 0.959295 | 0.001529 | 0.001724 | 0.001794 |
| vector_iterator.test | RUN | 0.178073 | 0.467947 | 0.498532 | 0.001597 | 0.001746 | 0.001551 |
| vector_make.test | RUN | 0.201410 | 0.505031 | 0.548079 | 0.001455 | 0.001980 | 0.001374 |
| vector_misc.test | RUN | 0.239244 | 0.634690 | 0.661577 | 0.001667 | 0.001714 | 0.001562 |
| vector_move.test | RUN | 0.184016 | 0.492592 | 0.519962 | 0.001432 | 0.001458 | 0.001676 |
| vector_mutate.test | RUN | 0.166150 | 0.410350 | 0.444801 | 0.001444 | 0.001948 | 0.001733 |
| vector_n.test | RUN | 0.212181 | 0.512033 | 0.630498 | 0.001820 | 0.001686 | 0.001716 |
| vector_nest.test | RUN | 0.686022 | 3.449228 | 3.466575 | 0.001367 | 0.001870 | 0.001645 |
| vector_hash.test | RUN | 0.248104 | 0.845810 | 0.681790 | 0.001644 | 0.001852 | 0.001645 |
| vector_tie.test | RUN | 0.177441 | 0.455481 | 0.519164 | 0.001743 | 0.001796 | 0.001518 |
| vector_traits__maybe_variadic.test | RUN | 0.189470 | 0.512536 | 0.506741 | 0.002024 | 0.001798 | 0.001673 |
| vector_traits__no_variadic.test | RUN | 0.205127 | 0.556781 | 0.532637 | 0.001742 | 0.001692 | 0.001435 |
| vector_value_at.test | RUN | 0.183479 | 0.402292 | 0.446071 | 0.001490 | 0.001776 | 0.001694 |
| zip_view.test | RUN | 0.351593 | 1.033177 | 1.175278 | 0.001606 | 0.001524 | 0.001630 |
| zip_view2.test | RUN | 0.281992 | 0.759964 | 0.903040 | 0.001902 | 0.001651 | 0.001338 |
| zip_view_ignore.test | RUN | 0.257654 | 0.686778 | 0.770107 | 0.001604 | 0.001450 | 0.001667 |
| repetitive_view.test | RUN | 0.448185 | 1.431718 | 1.619870 | 0.001775 | 0.001419 | 0.001593 |
| deduce_sequence.test | RUN | 0.229008 | 0.594239 | 0.634855 | 0.001783 | 0.001984 | 0.001577 |
| adapt_adt_named.test | RUN | 0.266625 | 0.844227 | 0.836690 | 0.001517 | 0.001847 | 0.001734 |
| adapt_adt_named_empty.test | RUN | 0.224955 | 0.639087 | 0.662625 | 0.001526 | 0.001842 | 0.001529 |
| adapt_adt.test | RUN | 0.301725 | 1.025856 | 0.961853 | 0.001719 | 0.001792 | 0.001382 |
| adapt_adt_empty.test | RUN | 0.223865 | 0.645341 | 0.649344 | 0.001513 | 0.001684 | 0.001697 |
| adapt_assoc_adt_named.test | RUN | 0.292882 | 0.809345 | 0.847776 | 0.001439 | 0.001898 | 0.001780 |
| adapt_assoc_adt_named_empty.test | RUN | 0.228137 | 0.625888 | 0.641947 | 0.002026 | 0.001677 | 0.001637 |
| adapt_assoc_adt.test | RUN | 0.294408 | 0.843089 | 0.932965 | 0.001504 | 0.003356 | 0.001710 |
| adapt_assoc_adt_empty.test | RUN | 0.232971 | 0.632446 | 0.677394 | 0.001599 | 0.001805 | 0.001653 |
| adapt_assoc_struct_named.test | RUN | 0.283107 | 0.835913 | 0.844362 | 0.001499 | 0.002655 | 0.001478 |
| adapt_assoc_struct_named_empty.test | RUN | 0.217068 | 0.663992 | 0.670298 | 0.001587 | 0.001713 | 0.001610 |
| adapt_assoc_struct.test | RUN | 0.244217 | 0.753110 | 0.786575 | 0.001710 | 0.001798 | 0.001687 |
| adapt_assoc_struct_empty.test | RUN | 0.214829 | 0.620647 | 0.652413 | 0.001704 | 0.001770 | 0.001677 |
| adapt_assoc_tpl_adt.test | RUN | 0.306987 | 0.875956 | 0.900398 | 0.001530 | 0.001830 | 0.001521 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.229086 | 0.636597 | 0.649514 | 0.001803 | 0.001858 | 0.001641 |
| adapt_assoc_tpl_struct.test | RUN | 0.255129 | 0.729258 | 0.749657 | 0.001587 | 0.001630 | 0.001446 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.223545 | 0.633320 | 0.636633 | 0.001766 | 0.001602 | 0.001446 |
| adapt_struct_named.test | RUN | 0.253190 | 0.765728 | 0.757676 | 0.001650 | 0.001826 | 0.001467 |
| adapt_struct_named_empty.test | RUN | 0.228725 | 0.633926 | 0.637899 | 0.001479 | 0.001591 | 0.001594 |
| adapt_struct.test | RUN | 0.294306 | 0.870746 | 0.876681 | 0.001856 | 0.002018 | 0.001686 |
| adapt_struct_empty.test | RUN | 0.236691 | 0.627088 | 0.649306 | 0.001731 | 0.001782 | 0.001649 |
| adapt_tpl_adt.test | RUN | 0.313155 | 1.015956 | 0.943725 | 0.001492 | 0.001718 | 0.001565 |
| adapt_tpl_adt_empty.test | RUN | 0.237115 | 0.621348 | 0.666647 | 0.001747 | 0.002038 | 0.001598 |
| adapt_tpl_struct.test | RUN | 0.240079 | 0.709214 | 0.722502 | 0.001535 | 0.001600 | 0.001595 |
| adapt_tpl_struct_empty.test | RUN | 0.229806 | 0.633884 | 0.694455 | 0.001640 | 0.001760 | 0.001649 |
| adt_attribute_proxy.test | RUN | 0.252557 | 0.597263 | 0.773346 | 0.001692 | 0.001865 | 0.001591 |
| define_struct.test | RUN | 0.301774 | 0.864885 | 0.966545 | 0.001789 | 0.001801 | 0.001746 |
| define_struct_empty.test | RUN | 0.272864 | 0.696645 | 0.816513 | 0.001885 | 0.001780 | 0.001654 |
| define_struct_move.test | RUN | 0.177614 | 0.381224 | 0.501154 | 0.001399 | 0.001957 | 0.001513 |
| define_struct_inline.test | RUN | 0.319616 | 1.024469 | 0.975050 | 0.001724 | 0.001348 | 0.001653 |
| define_struct_inline_empty.test | RUN | 0.265704 | 0.699836 | 0.734180 | 0.001420 | 0.001382 | 0.001504 |
| define_struct_inline_move.test | RUN | 0.176768 | 0.399978 | 0.454868 | 0.001537 | 0.001532 | 0.001693 |
| define_assoc_struct.test | RUN | 0.289684 | 0.816026 | 0.845988 | 0.001741 | 0.001892 | 0.001698 |
| define_assoc_struct_empty.test | RUN | 0.256965 | 0.700000 | 0.734221 | 0.001500 | 0.001906 | 0.001707 |
| define_assoc_struct_move.test | RUN | 0.167548 | 0.390723 | 0.426195 | 0.001652 | 0.001736 | 0.001467 |
| define_tpl_struct.test | RUN | 0.291556 | 0.813630 | 0.845100 | 0.001579 | 0.001726 | 0.001518 |
| define_tpl_struct_empty.test | RUN | 0.265180 | 0.707589 | 0.761613 | 0.001646 | 0.001820 | 0.001443 |
| define_tpl_struct_move.test | RUN | 0.174686 | 0.409639 | 0.453444 | 0.001472 | 0.001959 | 0.001676 |
| define_tpl_struct_inline.test | RUN | 0.306070 | 0.968764 | 0.926158 | 0.001696 | 0.001533 | 0.001676 |
| define_tpl_struct_inline_empty.test | RUN | 0.265793 | 0.707522 | 0.721237 | 0.001486 | 0.001444 | 0.001560 |
| define_tpl_struct_inline_move.test | RUN | 0.175473 | 0.392934 | 0.434816 | 0.001422 | 0.001538 | 0.001381 |
| define_assoc_tpl_struct.test | RUN | 0.297937 | 0.825641 | 0.851006 | 0.001699 | 0.001840 | 0.003904 |
| define_assoc_tpl_struct_empty.test | RUN | 0.261600 | 0.710126 | 0.750808 | 0.001625 | 0.001897 | 0.001249 |
| define_assoc_tpl_struct_move.test | RUN | 0.171043 | 0.397153 | 0.461842 | 0.001579 | 0.001781 | 0.001580 |
| std_tuple.test | RUN | 0.181830 | 0.434508 | 0.498155 | 0.001470 | 0.001569 | 0.001548 |
| std_tuple_iterator.test | RUN | 0.172289 | 0.464209 | 0.490510 | 0.001786 | 0.001902 | 0.001569 |
| ref_vector.test | RUN | 0.192537 | 0.475690 | 0.512703 | 0.001673 | 0.001642 | 0.001600 |
| flatten_view.test | RUN | 0.206199 | 0.600992 | 0.615068 | 0.001371 | 0.001819 | 0.001443 |
| github-159.test | COMPILE | 0.092791 | 0.206817 | 0.236595 | — | — | — |
| github-176.test | RUN | 0.197856 | 0.522755 | 0.523694 | 0.001700 | 0.001736 | 0.001601 |
| size.test | COMPILE | 0.165746 | 0.372505 | 0.392449 | — | — | — |
| fused.test | RUN | 0.229058 | 0.564409 | 0.589895 | 0.001462 | 0.001771 | 0.001396 |
| fused_function_object.test | RUN | 0.169314 | 0.425865 | 0.471435 | 0.001688 | 0.001569 | 0.001641 |
| fused_procedure.test | RUN | 0.217354 | 0.530426 | 0.577567 | 0.001338 | 0.001710 | 0.001471 |
| unfused.test | RUN | 0.181696 | 0.436264 | 0.465926 | 0.001708 | 0.001652 | 0.001715 |
| unfused_typed.test | RUN | 0.182038 | 0.466332 | 0.471773 | 0.001616 | 0.001682 | 0.001669 |
| make_fused.test | RUN | 0.228260 | 0.554159 | 0.593372 | 0.001414 | 0.001676 | 0.001407 |
| make_fused_function_object.test | RUN | 0.175364 | 0.418847 | 0.470666 | 0.001494 | 0.001760 | 0.001612 |
| make_fused_procedure.test | RUN | 0.230643 | 0.546807 | 0.552846 | 0.001751 | 0.001796 | 0.001596 |
| make_unfused.test | RUN | 0.182594 | 0.429040 | 0.467582 | 0.001429 | 0.001729 | 0.001632 |
| invoke.test | RUN | 0.459039 | 1.588123 | 1.618748 | 0.001707 | 0.001516 | 0.001344 |
| invoke_function_object.test | RUN | 0.216665 | 0.543438 | 0.605080 | 0.001818 | 0.001739 | 0.001715 |
| invoke_procedure.test | RUN | 0.367758 | 1.186449 | 1.154009 | 0.001585 | 0.001694 | 0.001565 |
| swap.test | RUN | 0.274428 | 0.675638 | 0.778984 | 0.001609 | 0.001950 | 0.001596 |
| is_sequence.test | COMPILE | 0.045476 | 0.098743 | 0.099348 | — | — | — |
| is_view.test | COMPILE | 0.045371 | 0.097314 | 0.101835 | — | — | — |
| pair_deque.test | COMPILE | 0.094815 | 0.229070 | 0.239387 | — | — | — |
| pair_list.test | COMPILE | 0.093587 | 0.215035 | 0.228317 | — | — | — |
| pair_map.test | COMPILE | 0.094189 | 0.225991 | 0.239333 | — | — | — |
| pair_set.test | COMPILE | 0.095975 | 0.229094 | 0.230153 | — | — | — |
| pair_vector.test | COMPILE | 0.093348 | 0.221866 | 0.229917 | — | — | — |
| pair_nest.test | COMPILE | 0.040544 | 0.093688 | 0.092077 | — | — | — |
| index_sequence.test | COMPILE | 0.034019 | 0.066232 | 0.074119 | — | — | — |
| and.test | COMPILE | 0.026896 | 0.051707 | 0.054785 | — | — | — |
| tag_of.test | COMPILE | 0.042202 | 0.098000 | 0.094959 | — | — | — |
| unused.test | COMPILE | 0.024387 | 0.067549 | 0.058698 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.043963 | 0.100621 | 0.083011 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.037353 | 0.089933 | 0.087853 | — | — | — |
| quick.test | RUN | 0.123940 | 0.314379 | 0.302200 | 0.000518 | 0.001371 | 0.001160 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.023× | 1.046×, 1.001× | 1.006× |
| clang | 1.006× | 1.001×, 1.011× | 1.034× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000921s | 0.000915s | 0.000959s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000919s | 0.000933s | 0.000952s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000920s | 0.000917s | 0.000922s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000913s | 0.000922s | 0.000938s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000903s | 0.000951s | 0.000935s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000887s | 0.000899s | 0.000976s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000899s | 0.000906s | 0.000958s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000902s | 0.000937s | 0.000958s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000922s | 0.000918s | 0.000978s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000908s | 0.000873s | 0.000931s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000918s | 0.000872s | 0.000931s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000906s | 0.000876s | 0.000923s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000891s | 0.000875s | 0.000938s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000893s | 0.000872s | 0.000933s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000923s | 0.000889s | 0.000970s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000913s | 0.000900s | 0.000956s | byte equality observed |
| adapt_struct.test | 10 | 0.000898s | 0.000923s | 0.000958s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000905s | 0.000889s | 0.000965s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000895s | 0.000898s | 0.000960s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000923s | 0.000898s | 0.000947s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000895s | 0.000910s | 0.000942s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000909s | 0.000881s | 0.000919s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000903s | 0.000890s | 0.000933s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000901s | 0.000868s | 0.000937s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000897s | 0.000886s | 0.000908s | byte equality observed |
| all.test | 10 | 0.000883s | 0.000897s | 0.000909s | byte equality observed |
| any.test | 10 | 0.000920s | 0.000872s | 0.000904s | byte equality observed |
| array.test | 10 | 0.000909s | 0.000879s | 0.000918s | byte equality observed |
| as_deque.test | 10 | 0.000892s | 0.000870s | 0.000906s | byte equality observed |
| as_list.test | 10 | 0.000933s | 0.000917s | 0.000951s | byte equality observed |
| as_map.test | 10 | 0.000909s | 0.000909s | 0.000944s | byte equality observed |
| as_map_assoc.test | 10 | 0.000912s | 0.000901s | 0.000940s | byte equality observed |
| as_set.test | 10 | 0.000936s | 0.000886s | 0.000947s | byte equality observed |
| as_vector.test | 10 | 0.000922s | 0.000886s | 0.000949s | byte equality observed |
| back_extended_deque.test | 10 | 0.000864s | 0.000868s | 0.000917s | byte equality observed |
| boost_array.test | 10 | 0.000902s | 0.000874s | 0.000923s | byte equality observed |
| boost_tuple.test | 10 | 0.000904s | 0.000899s | 0.000948s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000875s | 0.000877s | 0.000936s | byte equality observed |
| clear.test | 10 | 0.000914s | 0.000903s | 0.000942s | byte equality observed |
| cons.test | 10 | 0.000926s | 0.000910s | 0.000953s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000911s | 0.000926s | 0.000936s | byte equality observed |
| convert_deque.test | 10 | 0.000903s | 0.000906s | 0.000927s | byte equality observed |
| convert_list.test | 10 | 0.000891s | 0.000888s | 0.000921s | byte equality observed |
| convert_std_pair.test | 10 | 0.000904s | 0.000871s | 0.000913s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000881s | 0.000889s | 0.000916s | byte equality observed |
| convert_vector.test | 10 | 0.000886s | 0.000885s | 0.000919s | byte equality observed |
| copy.test | 10 | 0.000903s | 0.000898s | 0.000914s | byte equality observed |
| count.test | 10 | 0.000901s | 0.000882s | 0.000918s | byte equality observed |
| count_if.test | 10 | 0.000889s | 0.000870s | 0.000916s | byte equality observed |
| deduce_sequence.test | 10 | 0.000873s | 0.000885s | 0.000917s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000937s | 0.000895s | 0.000948s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000915s | 0.000883s | 0.000953s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000895s | 0.000886s | 0.000913s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000922s | 0.000886s | 0.000950s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000914s | 0.000893s | 0.000942s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000899s | 0.000861s | 0.000928s | byte equality observed |
| define_struct.test | 10 | 0.000918s | 0.000917s | 0.000957s | byte equality observed |
| define_struct_empty.test | 10 | 0.000913s | 0.000906s | 0.000961s | byte equality observed |
| define_struct_inline.test | 10 | 0.000912s | 0.000916s | 0.000943s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000910s | 0.000898s | 0.000929s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000885s | 0.000872s | 0.000910s | byte equality observed |
| define_struct_move.test | 10 | 0.000915s | 0.000877s | 0.000927s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000910s | 0.000897s | 0.000947s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000902s | 0.000883s | 0.000956s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000928s | 0.000929s | 0.000957s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000912s | 0.000898s | 0.000964s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000896s | 0.000888s | 0.000918s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000951s | 0.000899s | 0.000930s | byte equality observed |
| deque_comparison.test | 10 | 0.000917s | 0.000880s | 0.000903s | byte equality observed |
| deque_construction.test | 10 | 0.000909s | 0.000896s | 0.000917s | byte equality observed |
| deque_copy.test | 10 | 0.000919s | 0.000895s | 0.000934s | byte equality observed |
| deque_hash.test | 10 | 0.000932s | 0.000888s | 0.000926s | byte equality observed |
| deque_iterator.test | 10 | 0.000903s | 0.000886s | 0.000928s | byte equality observed |
| deque_make.test | 10 | 0.000905s | 0.000908s | 0.000922s | byte equality observed |
| deque_misc.test | 10 | 0.000877s | 0.000909s | 0.000914s | byte equality observed |
| deque_move.test | 10 | 0.000914s | 0.000896s | 0.000932s | byte equality observed |
| deque_mutate.test | 10 | 0.000880s | 0.000879s | 0.000915s | byte equality observed |
| deque_nest.test | 10 | 0.000882s | 0.000913s | 0.000898s | byte equality observed |
| deque_tie.test | 10 | 0.000894s | 0.000907s | 0.000902s | byte equality observed |
| deque_value_at.test | 10 | 0.000896s | 0.000892s | 0.000916s | byte equality observed |
| erase.test | 10 | 0.000915s | 0.000919s | 0.000943s | byte equality observed |
| erase_key.test | 10 | 0.000931s | 0.000945s | 0.000934s | byte equality observed |
| filter.test | 10 | 0.000914s | 0.000904s | 0.000919s | byte equality observed |
| filter_if.test | 10 | 0.000940s | 0.000905s | 0.000956s | byte equality observed |
| filter_view.test | 10 | 0.000893s | 0.000899s | 0.000949s | byte equality observed |
| find.test | 10 | 0.000899s | 0.000928s | 0.000937s | byte equality observed |
| find_if.test | 10 | 0.000905s | 0.000897s | 0.000944s | byte equality observed |
| flatten.test | 10 | 0.000892s | 0.000891s | 0.000946s | byte equality observed |
| flatten_view.test | 10 | 0.000904s | 0.000893s | 0.000944s | byte equality observed |
| fold.test | 10 | 0.000897s | 0.000902s | 0.000954s | byte equality observed |
| for_each.test | 10 | 0.000909s | 0.000901s | 0.000962s | byte equality observed |
| front_extended_deque.test | 10 | 0.000881s | 0.000870s | 0.000917s | byte equality observed |
| fused.test | 10 | 0.000926s | 0.000879s | 0.000937s | byte equality observed |
| fused_function_object.test | 10 | 0.000886s | 0.000864s | 0.000945s | byte equality observed |
| fused_procedure.test | 10 | 0.000900s | 0.000849s | 0.000912s | byte equality observed |
| github-176.test | 10 | 0.000896s | 0.000872s | 0.000919s | byte equality observed |
| hash.test | 10 | 0.000902s | 0.000887s | 0.000921s | byte equality observed |
| identity_view.test | 10 | 0.000909s | 0.000891s | 0.000949s | byte equality observed |
| insert.test | 10 | 0.000930s | 0.000910s | 0.000955s | byte equality observed |
| insert_range.test | 10 | 0.000929s | 0.000909s | 0.000945s | byte equality observed |
| invoke.test | 10 | 0.000906s | 0.000886s | 0.000941s | byte equality observed |
| invoke_function_object.test | 10 | 0.000892s | 0.000877s | 0.000921s | byte equality observed |
| invoke_procedure.test | 10 | 0.000893s | 0.000874s | 0.000910s | byte equality observed |
| io.test | 10 | 0.001031s | 0.001012s | 0.001069s | byte equality observed |
| iter_fold.test | 10 | 0.000924s | 0.000895s | 0.000923s | byte equality observed |
| iterator_range.test | 10 | 0.000938s | 0.000903s | 0.000954s | byte equality observed |
| join.test | 10 | 0.000874s | 0.000859s | 0.000915s | byte equality observed |
| joint_view.test | 10 | 0.000944s | 0.000940s | 0.000976s | byte equality observed |
| list_comparison.test | 10 | 0.000896s | 0.000861s | 0.000928s | byte equality observed |
| list_construction.test | 10 | 0.000908s | 0.000857s | 0.000933s | byte equality observed |
| list_copy.test | 10 | 0.000883s | 0.000891s | 0.000918s | byte equality observed |
| list_hash.test | 10 | 0.000905s | 0.000873s | 0.000918s | byte equality observed |
| list_iterator.test | 10 | 0.000901s | 0.000853s | 0.000940s | byte equality observed |
| list_make.test | 10 | 0.000875s | 0.000853s | 0.000928s | byte equality observed |
| list_misc.test | 10 | 0.000921s | 0.000870s | 0.000917s | byte equality observed |
| list_mutate.test | 10 | 0.000884s | 0.000862s | 0.000947s | byte equality observed |
| list_nest.test | 10 | 0.000891s | 0.000890s | 0.000921s | byte equality observed |
| list_tie.test | 10 | 0.000884s | 0.000872s | 0.000929s | byte equality observed |
| list_value_at.test | 10 | 0.000894s | 0.000901s | 0.000935s | byte equality observed |
| make_fused.test | 10 | 0.000882s | 0.000863s | 0.000939s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000882s | 0.000879s | 0.000927s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000925s | 0.000878s | 0.000923s | byte equality observed |
| make_list.test | 10 | 0.000908s | 0.000910s | 0.000936s | byte equality observed |
| make_unfused.test | 10 | 0.000894s | 0.000897s | 0.000975s | byte equality observed |
| make_vector.test | 10 | 0.000892s | 0.000922s | 0.000953s | byte equality observed |
| map.test | 10 | 0.000939s | 0.000922s | 0.000969s | byte equality observed |
| map_comparison.test | 10 | 0.000896s | 0.000884s | 0.000950s | byte equality observed |
| map_construction.test | 10 | 0.000893s | 0.000897s | 0.000915s | byte equality observed |
| map_copy.test | 10 | 0.000888s | 0.000902s | 0.000923s | byte equality observed |
| map_misc.test | 10 | 0.000915s | 0.000882s | 0.000923s | byte equality observed |
| map_move.test | 10 | 0.000924s | 0.000905s | 0.000938s | byte equality observed |
| map_mutate.test | 10 | 0.000886s | 0.000913s | 0.000935s | byte equality observed |
| map_tie.test | 10 | 0.000877s | 0.000894s | 0.000911s | byte equality observed |
| move.test | 10 | 0.000873s | 0.000884s | 0.000941s | byte equality observed |
| nil.test | 10 | 0.000916s | 0.000889s | 0.000933s | byte equality observed |
| none.test | 10 | 0.000886s | 0.000916s | 0.000937s | byte equality observed |
| nview.test | 10 | 0.000903s | 0.000855s | 0.000917s | byte equality observed |
| pop_back.test | 10 | 0.000932s | 0.000944s | 0.000963s | byte equality observed |
| pop_front.test | 10 | 0.000909s | 0.000901s | 0.000956s | byte equality observed |
| push_back.test | 10 | 0.000941s | 0.000904s | 0.000967s | byte equality observed |
| push_front.test | 10 | 0.000920s | 0.000900s | 0.000947s | byte equality observed |
| quick.test | 10 | 0.000425s | 0.000862s | 0.000886s | byte equality observed |
| ref_vector.test | 10 | 0.000908s | 0.000878s | 0.000935s | byte equality observed |
| remove.test | 10 | 0.000925s | 0.000915s | 0.000953s | byte equality observed |
| remove_if.test | 10 | 0.000918s | 0.000904s | 0.000940s | byte equality observed |
| repetitive_view.test | 10 | 0.000890s | 0.000877s | 0.000923s | byte equality observed |
| replace.test | 10 | 0.000912s | 0.000898s | 0.000930s | byte equality observed |
| replace_if.test | 10 | 0.000922s | 0.000910s | 0.000938s | byte equality observed |
| reverse.test | 10 | 0.000914s | 0.000888s | 0.000954s | byte equality observed |
| reverse_fold.test | 10 | 0.000906s | 0.000904s | 0.000941s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000907s | 0.000889s | 0.000948s | byte equality observed |
| reverse_view.test | 10 | 0.000933s | 0.000891s | 0.000935s | byte equality observed |
| segmented_find.test | 10 | 0.000896s | 0.000870s | 0.000916s | byte equality observed |
| segmented_find_if.test | 10 | 0.000914s | 0.000864s | 0.000918s | byte equality observed |
| segmented_fold.test | 10 | 0.000928s | 0.000904s | 0.000933s | byte equality observed |
| segmented_for_each.test | 10 | 0.000915s | 0.000888s | 0.000939s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000921s | 0.000884s | 0.000962s | byte equality observed |
| set.test | 10 | 0.000903s | 0.000914s | 0.000953s | byte equality observed |
| single_view.test | 10 | 0.000925s | 0.000899s | 0.000950s | byte equality observed |
| std_array.test | 10 | 0.000897s | 0.000872s | 0.000908s | byte equality observed |
| std_pair.test | 10 | 0.000913s | 0.000889s | 0.000941s | byte equality observed |
| std_tuple.test | 10 | 0.000896s | 0.000886s | 0.000909s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000889s | 0.000857s | 0.000903s | byte equality observed |
| swap.test | 10 | 0.000911s | 0.000872s | 0.000917s | byte equality observed |
| transform.test | 10 | 0.000932s | 0.000885s | 0.000944s | byte equality observed |
| transform_view.test | 10 | 0.000927s | 0.000901s | 0.000960s | byte equality observed |
| tuple_comparison.test | 10 | 0.000896s | 0.000869s | 0.000951s | byte equality observed |
| tuple_construction.test | 10 | 0.000916s | 0.000871s | 0.000905s | byte equality observed |
| tuple_conversion.test | 10 | 0.000887s | 0.000865s | 0.000925s | byte equality observed |
| tuple_copy.test | 10 | 0.000899s | 0.000881s | 0.000924s | byte equality observed |
| tuple_element.test | 10 | 0.000891s | 0.000877s | 0.000919s | byte equality observed |
| tuple_hash.test | 10 | 0.000888s | 0.000868s | 0.000904s | byte equality observed |
| tuple_make.test | 10 | 0.000901s | 0.000866s | 0.000918s | byte equality observed |
| tuple_misc.test | 10 | 0.000898s | 0.000868s | 0.000929s | byte equality observed |
| tuple_mutate.test | 10 | 0.000885s | 0.000859s | 0.000934s | byte equality observed |
| tuple_nest.test | 10 | 0.000897s | 0.000856s | 0.000920s | byte equality observed |
| tuple_tie.test | 10 | 0.000879s | 0.000854s | 0.000925s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000877s | 0.000874s | 0.000911s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000893s | 0.000885s | 0.000918s | byte equality observed |
| unfused.test | 10 | 0.000885s | 0.000875s | 0.000912s | byte equality observed |
| unfused_typed.test | 10 | 0.000911s | 0.000887s | 0.000908s | byte equality observed |
| vector_comparison.test | 10 | 0.000883s | 0.000909s | 0.000913s | byte equality observed |
| vector_construction.test | 10 | 0.000867s | 0.000899s | 0.000900s | byte equality observed |
| vector_conversion.test | 10 | 0.000903s | 0.000903s | 0.000896s | byte equality observed |
| vector_copy.test | 10 | 0.000897s | 0.000910s | 0.000896s | byte equality observed |
| vector_hash.test | 10 | 0.000891s | 0.000902s | 0.000895s | byte equality observed |
| vector_iterator.test | 10 | 0.000893s | 0.000897s | 0.000917s | byte equality observed |
| vector_make.test | 10 | 0.000888s | 0.000871s | 0.000909s | byte equality observed |
| vector_misc.test | 10 | 0.000886s | 0.000905s | 0.000899s | byte equality observed |
| vector_move.test | 10 | 0.000909s | 0.000899s | 0.000920s | byte equality observed |
| vector_mutate.test | 10 | 0.000907s | 0.000859s | 0.000918s | byte equality observed |
| vector_n.test | 10 | 0.000917s | 0.000902s | 0.000956s | byte equality observed |
| vector_nest.test | 10 | 0.000861s | 0.000867s | 0.000915s | byte equality observed |
| vector_tie.test | 10 | 0.000887s | 0.000858s | 0.000913s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000883s | 0.000851s | 0.000946s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000868s | 0.000848s | 0.000920s | byte equality observed |
| vector_value_at.test | 10 | 0.000891s | 0.000877s | 0.000928s | byte equality observed |
| zip.test | 10 | 0.000879s | 0.000868s | 0.000916s | byte equality observed |
| zip2.test | 10 | 0.000882s | 0.000867s | 0.000901s | byte equality observed |
| zip_ignore.test | 10 | 0.000906s | 0.000891s | 0.000928s | byte equality observed |
| zip_view.test | 10 | 0.000904s | 0.000877s | 0.000925s | byte equality observed |
| zip_view2.test | 10 | 0.000882s | 0.000881s | 0.000906s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000864s | 0.000864s | 0.000920s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
