# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.355020 | 0.722097 | 1.048376 | 0.001448 | 0.001384 | 0.001732 |
| any.test | RUN | 0.338920 | 0.707459 | 0.974865 | 0.001494 | 0.001673 | 0.001663 |
| clear.test | RUN | 0.248223 | 0.634548 | 0.803945 | 0.001474 | 0.001714 | 0.001623 |
| copy.test | RUN | 0.214801 | 0.469226 | 0.658406 | 0.001535 | 0.001750 | 0.001624 |
| count.test | RUN | 0.234067 | 0.523299 | 0.748238 | 0.001596 | 0.001743 | 0.001613 |
| count_if.test | RUN | 0.226068 | 0.487829 | 0.687193 | 0.001493 | 0.001800 | 0.001656 |
| erase.test | RUN | 0.314559 | 0.853719 | 1.101660 | 0.001644 | 0.001774 | 0.001523 |
| erase_key.test | RUN | 0.301277 | 0.842946 | 1.044923 | 0.001315 | 0.001766 | 0.001406 |
| filter.test | RUN | 0.272334 | 0.711765 | 0.918736 | 0.001822 | 0.001793 | 0.001794 |
| filter_if.test | RUN | 0.304045 | 0.844586 | 1.109342 | 0.001632 | 0.001704 | 0.001788 |
| find.test | RUN | 0.269501 | 0.601301 | 0.825796 | 0.001488 | 0.001763 | 0.001574 |
| find_if.test | RUN | 0.254556 | 0.531130 | 0.794467 | 0.001632 | 0.001783 | 0.001571 |
| fold.test | RUN | 0.275669 | 0.674560 | 0.903064 | 0.001707 | 0.001786 | 0.001751 |
| for_each.test | RUN | 0.250494 | 0.622607 | 0.802864 | 0.001656 | 0.001794 | 0.001832 |
| insert.test | RUN | 0.353554 | 1.060579 | 1.305361 | 0.001611 | 0.001786 | 0.001616 |
| insert_range.test | RUN | 0.357973 | 1.081034 | 1.299326 | 0.001635 | 0.001762 | 0.001554 |
| iter_fold.test | RUN | 0.428235 | 1.031361 | 1.566134 | 0.001815 | 0.001828 | 0.001659 |
| move.test | RUN | 0.217957 | 0.485274 | 0.691190 | 0.001698 | 0.001573 | 0.001771 |
| none.test | RUN | 0.357307 | 0.707118 | 1.018248 | 0.001732 | 0.001627 | 0.001701 |
| pop_back.test | RUN | 0.336962 | 0.929019 | 1.153615 | 0.001402 | 0.001724 | 0.001767 |
| pop_front.test | RUN | 0.283888 | 0.752623 | 0.935218 | 0.001823 | 0.001594 | 0.001515 |
| push_back.test | RUN | 0.354783 | 1.091408 | 1.280648 | 0.001723 | 0.001764 | 0.001826 |
| push_front.test | RUN | 0.324756 | 0.909099 | 1.077612 | 0.001504 | 0.001710 | 0.001552 |
| remove.test | RUN | 0.345811 | 1.003627 | 1.299329 | 0.001542 | 0.001477 | 0.001748 |
| remove_if.test | RUN | 0.308306 | 0.861139 | 1.092908 | 0.001757 | 0.001665 | 0.001876 |
| replace.test | RUN | 0.298464 | 0.823692 | 1.028019 | 0.001521 | 0.001781 | 0.001684 |
| replace_if.test | RUN | 0.296894 | 0.828724 | 0.984856 | 0.001812 | 0.001696 | 0.001862 |
| reverse_fold.test | RUN | 0.466185 | 1.141804 | 1.755499 | 0.001644 | 0.001733 | 0.001802 |
| reverse_iter_fold.test | RUN | 0.478569 | 1.175198 | 1.806581 | 0.001822 | 0.001564 | 0.001600 |
| reverse.test | RUN | 0.293192 | 0.842923 | 1.011982 | 0.001798 | 0.001828 | 0.001941 |
| segmented_for_each.test | RUN | 0.501176 | 1.616565 | 2.080891 | 0.001660 | 0.001746 | 0.001471 |
| segmented_find.test | RUN | 0.320577 | 0.830706 | 1.167423 | 0.001587 | 0.001697 | 0.001712 |
| segmented_find_if.test | RUN | 0.323664 | 0.833523 | 1.184258 | 0.001761 | 0.001438 | 0.001718 |
| segmented_fold.test | RUN | 0.409096 | 1.121818 | 1.464127 | 0.001774 | 0.001779 | 0.001762 |
| transform.test | RUN | 0.309939 | 0.894012 | 1.076581 | 0.001586 | 0.001865 | 0.001790 |
| join.test | RUN | 0.237814 | 0.559989 | 0.773634 | 0.001722 | 0.001751 | 0.001755 |
| zip.test | RUN | 0.418485 | 1.023678 | 1.432261 | 0.001626 | 0.001829 | 0.001814 |
| zip2.test | RUN | 0.392561 | 1.014283 | 1.411099 | 0.001544 | 0.001655 | 0.001640 |
| zip_ignore.test | RUN | 0.307536 | 0.695171 | 0.930551 | 0.001584 | 0.001755 | 0.001540 |
| flatten.test | RUN | 0.287188 | 0.745030 | 0.908386 | 0.001522 | 0.001834 | 0.001684 |
| ticket-5490.test | COMPILE | 0.153620 | 0.328944 | 0.396485 | — | — | — |
| as_deque.test | RUN | 0.279208 | 0.708345 | 0.975102 | 0.001572 | 0.001802 | 0.001551 |
| as_list.test | RUN | 0.317744 | 0.862070 | 1.086559 | 0.001670 | 0.001378 | 0.001390 |
| as_map.test | RUN | 0.312733 | 0.839533 | 1.088967 | 0.001299 | 0.001756 | 0.001661 |
| as_map_assoc.test | RUN | 0.308040 | 0.798419 | 1.007718 | 0.001353 | 0.001834 | 0.001583 |
| as_set.test | RUN | 0.352584 | 1.015760 | 1.226232 | 0.001574 | 0.001541 | 0.001442 |
| as_vector.test | RUN | 0.318326 | 0.916319 | 1.113580 | 0.001526 | 0.001636 | 0.001574 |
| boost_tuple.test | RUN | 0.315757 | 0.847784 | 1.106066 | 0.001593 | 0.001507 | 0.001659 |
| boost_tuple_iterator.test | RUN | 0.224754 | 0.523835 | 0.675976 | 0.001369 | 0.001550 | 0.001730 |
| cons.test | RUN | 0.405040 | 0.980360 | 1.288269 | 0.001538 | 0.001390 | 0.001547 |
| convert_boost_tuple.test | RUN | 0.254639 | 0.758390 | 0.862503 | 0.001590 | 0.001458 | 0.001555 |
| convert_deque.test | RUN | 0.256600 | 0.756827 | 0.855132 | 0.001329 | 0.001497 | 0.001447 |
| convert_list.test | RUN | 0.259345 | 0.771445 | 0.866392 | 0.001695 | 0.001693 | 0.001210 |
| convert_std_pair.test | RUN | 0.270630 | 0.764876 | 0.872231 | 0.001686 | 0.001482 | 0.001446 |
| convert_std_tuple.test | RUN | 0.263606 | 0.750282 | 0.844050 | 0.001395 | 0.001357 | 0.001378 |
| convert_vector.test | RUN | 0.258906 | 0.764205 | 0.859074 | 0.001722 | 0.001539 | 0.001692 |
| filter_view.test | RUN | 0.318099 | 0.786078 | 1.006718 | 0.001685 | 0.001488 | 0.001878 |
| hash.test | RUN | 0.310118 | 0.717027 | 0.999717 | 0.001760 | 0.001790 | 0.001739 |
| io.test | RUN | 0.317125 | 1.007740 | 1.157276 | 0.001707 | 0.001870 | 0.001931 |
| iterator_range.test | RUN | 0.288459 | 0.780549 | 0.963947 | 0.001592 | 0.001534 | 0.001615 |
| joint_view.test | RUN | 0.386907 | 1.250963 | 1.421117 | 0.001803 | 0.001777 | 0.001839 |
| list_comparison.test | RUN | 0.229463 | 0.536327 | 0.704808 | 0.001714 | 0.001595 | 0.001785 |
| list_construction.test | RUN | 0.226101 | 0.506403 | 0.704688 | 0.001510 | 0.001622 | 0.001752 |
| list_copy.test | RUN | 0.333254 | 0.925387 | 1.192088 | 0.001669 | 0.001528 | 0.001817 |
| list_iterator.test | RUN | 0.225746 | 0.511924 | 0.687687 | 0.001636 | 0.001823 | 0.001386 |
| list_hash.test | RUN | 0.303544 | 1.006898 | 0.939410 | 0.001394 | 0.001637 | 0.001773 |
| list_make.test | RUN | 0.238271 | 0.581403 | 0.729816 | 0.001758 | 0.001585 | 0.001662 |
| list_misc.test | RUN | 0.296353 | 0.679299 | 0.890947 | 0.001324 | 0.001786 | 0.001748 |
| list_mutate.test | RUN | 0.212837 | 0.460094 | 0.599582 | 0.001629 | 0.001819 | 0.001658 |
| list_nest.test | RUN | 0.405177 | 1.263888 | 1.634442 | 0.001408 | 0.001695 | 0.001515 |
| list_tie.test | RUN | 0.224553 | 0.499771 | 0.670503 | 0.001813 | 0.001744 | 0.001769 |
| list_value_at.test | RUN | 0.216119 | 0.507524 | 0.630211 | 0.001598 | 0.001644 | 0.001777 |
| deque_comparison.test | RUN | 0.223573 | 0.528677 | 0.734540 | 0.001294 | 0.001778 | 0.001540 |
| deque_construction.test | RUN | 0.228119 | 0.516636 | 0.678115 | 0.001844 | 0.001750 | 0.001434 |
| deque_copy.test | RUN | 0.323892 | 0.870031 | 1.124607 | 0.001642 | 0.001682 | 0.001717 |
| deque_iterator.test | RUN | 0.224494 | 0.540740 | 0.699431 | 0.001713 | 0.001618 | 0.001709 |
| deque_hash.test | RUN | 0.307787 | 0.969416 | 0.949100 | 0.001243 | 0.001792 | 0.001703 |
| deque_is_constructible.test | COMPILE | 0.119001 | 0.248633 | 0.313228 | — | — | — |
| deque_make.test | RUN | 0.230814 | 0.522767 | 0.700626 | 0.001774 | 0.001681 | 0.001674 |
| deque_misc.test | RUN | 0.291988 | 0.682893 | 0.898468 | 0.001472 | 0.001716 | 0.001474 |
| deque_move.test | RUN | 0.228720 | 0.568765 | 0.697807 | 0.001443 | 0.001419 | 0.001741 |
| deque_mutate.test | RUN | 0.213899 | 0.447513 | 0.593193 | 0.001578 | 0.001812 | 0.001703 |
| deque_nest.test | RUN | 0.592834 | 2.027983 | 2.689364 | 0.001743 | 0.001706 | 0.001629 |
| deque_tie.test | RUN | 0.214249 | 0.499878 | 0.645464 | 0.001640 | 0.001575 | 0.001563 |
| deque_value_at.test | RUN | 0.210674 | 0.461318 | 0.634340 | 0.001492 | 0.001686 | 0.001692 |
| front_extended_deque.test | RUN | 0.310112 | 0.689036 | 0.990941 | 0.001730 | 0.001942 | 0.001616 |
| back_extended_deque.test | RUN | 0.306887 | 0.728263 | 0.939701 | 0.001584 | 0.001838 | 0.001426 |
| make_list.test | RUN | 0.236557 | 0.568729 | 0.752569 | 0.001624 | 0.001640 | 0.001532 |
| make_vector.test | RUN | 0.236070 | 0.563150 | 0.780359 | 0.001563 | 0.001773 | 0.001331 |
| map.test | RUN | 0.304827 | 0.836327 | 1.038121 | 0.001770 | 0.001792 | 0.001728 |
| map_comparison.test | RUN | 0.231438 | 0.553668 | 0.745571 | 0.001668 | 0.001691 | 0.001724 |
| map_construction.test | RUN | 0.230064 | 0.516551 | 0.714051 | 0.001564 | 0.001703 | 0.001517 |
| map_copy.test | RUN | 0.274202 | 0.671605 | 0.869889 | 0.001676 | 0.001809 | 0.001828 |
| map_misc.test | RUN | 0.293453 | 0.693198 | 0.878017 | 0.001661 | 0.001704 | 0.001765 |
| map_move.test | RUN | 0.233391 | 0.555681 | 0.722707 | 0.001314 | 0.001576 | 0.001442 |
| map_mutate.test | RUN | 0.214627 | 0.475228 | 0.601164 | 0.001504 | 0.001633 | 0.001432 |
| map_tie.test | RUN | 0.219695 | 0.455906 | 0.641567 | 0.001783 | 0.001856 | 0.001869 |
| nil.test | RUN | 0.152207 | 0.329947 | 0.453163 | 0.001709 | 0.001702 | 0.001824 |
| nview.test | RUN | 0.292701 | 0.679271 | 0.901946 | 0.001720 | 0.001881 | 0.001816 |
| reverse_view.test | RUN | 0.363544 | 1.082477 | 1.342331 | 0.001753 | 0.001751 | 0.001752 |
| segmented_iterator_range.test | RUN | 0.437864 | 1.277917 | 1.663771 | 0.001731 | 0.001570 | 0.001603 |
| set.test | RUN | 0.285758 | 0.751588 | 0.927689 | 0.001716 | 0.001715 | 0.001830 |
| single_view.test | RUN | 0.254423 | 0.671371 | 0.856900 | 0.001795 | 0.001750 | 0.001898 |
| std_pair.test | RUN | 0.324999 | 0.858494 | 1.072655 | 0.001762 | 0.001809 | 0.001334 |
| boost_array.test | RUN | 0.275907 | 0.594420 | 0.830794 | 0.001799 | 0.001803 | 0.001682 |
| array.test | RUN | 0.270102 | 0.613699 | 0.777449 | 0.001568 | 0.001740 | 0.001581 |
| std_array.test | RUN | 0.268315 | 0.617613 | 0.807991 | 0.001626 | 0.001525 | 0.001650 |
| tuple_comparison.test | RUN | 0.244318 | 0.553928 | 0.711003 | 0.001712 | 0.001843 | 0.001682 |
| tuple_construction.test | RUN | 0.248027 | 0.562986 | 0.753691 | 0.001855 | 0.001764 | 0.001546 |
| tuple_conversion.test | RUN | 0.506131 | 1.724323 | 2.390954 | 0.001478 | 0.001906 | 0.001651 |
| tuple_copy.test | RUN | 0.350801 | 1.024132 | 1.267745 | 0.001862 | 0.001529 | 0.001525 |
| tuple_element.test | RUN | 0.238772 | 0.539301 | 0.713346 | 0.001562 | 0.001729 | 0.001328 |
| tuple_make.test | RUN | 0.251346 | 0.610985 | 0.769132 | 0.001686 | 0.001732 | 0.001406 |
| tuple_misc.test | RUN | 0.308190 | 0.719760 | 0.923882 | 0.001610 | 0.001681 | 0.001539 |
| tuple_mutate.test | RUN | 0.224396 | 0.485114 | 0.660688 | 0.001676 | 0.001315 | 0.001680 |
| tuple_nest.test | RUN | 0.825872 | 3.463246 | 4.540049 | 0.001718 | 0.001641 | 0.001732 |
| tuple_hash.test | RUN | 0.320221 | 1.020369 | 1.036472 | 0.001698 | 0.001729 | 0.001541 |
| tuple_tie.test | RUN | 0.241745 | 0.523885 | 0.696608 | 0.001663 | 0.001858 | 0.001506 |
| tuple_traits__maybe_variadic.test | RUN | 0.248275 | 0.650684 | 0.745941 | 0.001550 | 0.001821 | 0.001584 |
| tuple_traits__no_variadic.test | RUN | 0.278766 | 0.660780 | 0.803469 | 0.001746 | 0.001848 | 0.001674 |
| transform_view.test | RUN | 0.366219 | 1.090309 | 1.304799 | 0.001669 | 0.001590 | 0.001618 |
| identity_view.test | RUN | 0.346185 | 1.016228 | 1.217948 | 0.001600 | 0.001562 | 0.001707 |
| vector_comparison.test | RUN | 0.239793 | 0.573571 | 0.693674 | 0.001381 | 0.001622 | 0.001790 |
| vector_construction.test | RUN | 0.230372 | 0.542624 | 0.670688 | 0.001578 | 0.001655 | 0.001716 |
| vector_conversion.test | RUN | 0.597798 | 2.314931 | 3.141592 | 0.001623 | 0.001864 | 0.001666 |
| vector_copy.test | RUN | 0.331560 | 1.016334 | 1.252473 | 0.001615 | 0.001648 | 0.001486 |
| vector_iterator.test | RUN | 0.220157 | 0.525387 | 0.694682 | 0.001754 | 0.001701 | 0.001311 |
| vector_make.test | RUN | 0.245344 | 0.572030 | 0.756711 | 0.001526 | 0.001914 | 0.001752 |
| vector_misc.test | RUN | 0.302144 | 0.687969 | 0.884614 | 0.001594 | 0.001606 | 0.001498 |
| vector_move.test | RUN | 0.231699 | 0.563364 | 0.711856 | 0.001533 | 0.001702 | 0.001443 |
| vector_mutate.test | RUN | 0.217343 | 0.489888 | 0.657368 | 0.001544 | 0.001624 | 0.001664 |
| vector_n.test | RUN | 0.254243 | 0.582232 | 0.790940 | 0.001864 | 0.001772 | 0.001680 |
| vector_nest.test | RUN | 0.856581 | 3.644432 | 4.485536 | 0.001644 | 0.001828 | 0.001540 |
| vector_hash.test | RUN | 0.307983 | 0.983754 | 0.923552 | 0.001581 | 0.001848 | 0.001571 |
| vector_tie.test | RUN | 0.225932 | 0.525286 | 0.718336 | 0.001463 | 0.001779 | 0.001618 |
| vector_traits__maybe_variadic.test | RUN | 0.246600 | 0.580582 | 0.690727 | 0.001758 | 0.001802 | 0.001588 |
| vector_traits__no_variadic.test | RUN | 0.252577 | 0.626187 | 0.722598 | 0.001578 | 0.001690 | 0.001677 |
| vector_value_at.test | RUN | 0.211422 | 0.467033 | 0.665765 | 0.001686 | 0.001602 | 0.001559 |
| zip_view.test | RUN | 0.437400 | 1.142122 | 1.592992 | 0.001567 | 0.001620 | 0.001424 |
| zip_view2.test | RUN | 0.364461 | 0.902757 | 1.219916 | 0.001726 | 0.001401 | 0.001321 |
| zip_view_ignore.test | RUN | 0.322835 | 0.842042 | 1.101520 | 0.001244 | 0.001646 | 0.001490 |
| repetitive_view.test | RUN | 0.575882 | 1.509066 | 2.092717 | 0.001630 | 0.001607 | 0.001509 |
| deduce_sequence.test | RUN | 0.275076 | 0.633369 | 0.823662 | 0.001533 | 0.001580 | 0.001580 |
| adapt_adt_named.test | RUN | 0.318393 | 0.871734 | 1.033231 | 0.001554 | 0.001722 | 0.001711 |
| adapt_adt_named_empty.test | RUN | 0.279810 | 0.738687 | 0.848201 | 0.001726 | 0.001756 | 0.001584 |
| adapt_adt.test | RUN | 0.354744 | 1.145575 | 1.287274 | 0.001478 | 0.001682 | 0.001690 |
| adapt_adt_empty.test | RUN | 0.276016 | 0.750715 | 0.837507 | 0.001782 | 0.001554 | 0.001687 |
| adapt_assoc_adt_named.test | RUN | 0.361099 | 0.918170 | 1.152280 | 0.001552 | 0.001675 | 0.001696 |
| adapt_assoc_adt_named_empty.test | RUN | 0.290406 | 0.715467 | 0.843619 | 0.001695 | 0.001719 | 0.001627 |
| adapt_assoc_adt.test | RUN | 0.364942 | 0.935513 | 1.192396 | 0.001504 | 0.001598 | 0.001773 |
| adapt_assoc_adt_empty.test | RUN | 0.282405 | 0.716520 | 0.838165 | 0.001919 | 0.001782 | 0.001647 |
| adapt_assoc_struct_named.test | RUN | 0.358042 | 0.897726 | 1.113118 | 0.001588 | 0.001710 | 0.001718 |
| adapt_assoc_struct_named_empty.test | RUN | 0.281844 | 0.711756 | 0.859340 | 0.001639 | 0.001700 | 0.001706 |
| adapt_assoc_struct.test | RUN | 0.313581 | 0.845535 | 1.012700 | 0.001767 | 0.001703 | 0.001822 |
| adapt_assoc_struct_empty.test | RUN | 0.271686 | 0.710696 | 0.873460 | 0.001618 | 0.001603 | 0.001577 |
| adapt_assoc_tpl_adt.test | RUN | 0.376054 | 0.962408 | 1.219476 | 0.001605 | 0.002063 | 0.001643 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.279804 | 0.695098 | 0.854867 | 0.001775 | 0.001762 | 0.001682 |
| adapt_assoc_tpl_struct.test | RUN | 0.312545 | 0.832096 | 0.996145 | 0.001732 | 0.001651 | 0.001747 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.273406 | 0.713283 | 0.870894 | 0.001427 | 0.001556 | 0.001514 |
| adapt_struct_named.test | RUN | 0.311051 | 0.853495 | 1.011283 | 0.001508 | 0.001671 | 0.001750 |
| adapt_struct_named_empty.test | RUN | 0.284024 | 0.686586 | 0.874786 | 0.001492 | 0.001682 | 0.001597 |
| adapt_struct.test | RUN | 0.338903 | 0.986100 | 1.150916 | 0.001597 | 0.001839 | 0.001864 |
| adapt_struct_empty.test | RUN | 0.273877 | 0.708619 | 0.859913 | 0.001817 | 0.001680 | 0.001736 |
| adapt_tpl_adt.test | RUN | 0.363717 | 1.121169 | 1.178908 | 0.001554 | 0.001627 | 0.001466 |
| adapt_tpl_adt_empty.test | RUN | 0.276129 | 0.702491 | 0.875113 | 0.001762 | 0.001780 | 0.001788 |
| adapt_tpl_struct.test | RUN | 0.295776 | 0.786532 | 0.950325 | 0.001620 | 0.001446 | 0.001303 |
| adapt_tpl_struct_empty.test | RUN | 0.274516 | 0.718634 | 0.879254 | 0.001588 | 0.001722 | 0.001541 |
| adt_attribute_proxy.test | RUN | 0.313432 | 0.694417 | 0.918853 | 0.001633 | 0.001805 | 0.001613 |
| define_struct.test | RUN | 0.378088 | 0.988972 | 1.208070 | 0.001640 | 0.001689 | 0.001713 |
| define_struct_empty.test | RUN | 0.337527 | 0.802704 | 0.973979 | 0.001762 | 0.001608 | 0.001761 |
| define_struct_move.test | RUN | 0.215117 | 0.452981 | 0.608662 | 0.001632 | 0.001590 | 0.001807 |
| define_struct_inline.test | RUN | 0.396140 | 1.163969 | 1.367894 | 0.001648 | 0.001477 | 0.001706 |
| define_struct_inline_empty.test | RUN | 0.338886 | 0.835905 | 0.973348 | 0.001686 | 0.001745 | 0.001759 |
| define_struct_inline_move.test | RUN | 0.217022 | 0.437513 | 0.613286 | 0.001467 | 0.001767 | 0.001362 |
| define_assoc_struct.test | RUN | 0.359094 | 0.916198 | 1.176950 | 0.001769 | 0.001756 | 0.001698 |
| define_assoc_struct_empty.test | RUN | 0.327991 | 0.792462 | 0.974748 | 0.001608 | 0.001846 | 0.001775 |
| define_assoc_struct_move.test | RUN | 0.213971 | 0.452751 | 0.615772 | 0.001772 | 0.001550 | 0.001708 |
| define_tpl_struct.test | RUN | 0.357822 | 0.941477 | 1.168502 | 0.001766 | 0.001679 | 0.001541 |
| define_tpl_struct_empty.test | RUN | 0.333082 | 0.796311 | 1.008351 | 0.001791 | 0.001476 | 0.001520 |
| define_tpl_struct_move.test | RUN | 0.213800 | 0.480673 | 0.598985 | 0.001524 | 0.001664 | 0.001650 |
| define_tpl_struct_inline.test | RUN | 0.385810 | 1.081865 | 1.264117 | 0.001847 | 0.001550 | 0.001571 |
| define_tpl_struct_inline_empty.test | RUN | 0.327169 | 0.831290 | 1.016237 | 0.001576 | 0.001582 | 0.001787 |
| define_tpl_struct_inline_move.test | RUN | 0.220242 | 0.442668 | 0.627281 | 0.001735 | 0.001690 | 0.001508 |
| define_assoc_tpl_struct.test | RUN | 0.370450 | 0.928441 | 1.191337 | 0.001694 | 0.001868 | 0.001800 |
| define_assoc_tpl_struct_empty.test | RUN | 0.334354 | 0.798633 | 1.009906 | 0.001523 | 0.001852 | 0.001675 |
| define_assoc_tpl_struct_move.test | RUN | 0.216628 | 0.462422 | 0.618121 | 0.001497 | 0.001522 | 0.001371 |
| std_tuple.test | RUN | 0.224534 | 0.517235 | 0.691089 | 0.001507 | 0.001652 | 0.001432 |
| std_tuple_iterator.test | RUN | 0.225262 | 0.549595 | 0.674868 | 0.001549 | 0.001820 | 0.001761 |
| ref_vector.test | RUN | 0.246366 | 0.554378 | 0.730657 | 0.001574 | 0.001908 | 0.001718 |
| flatten_view.test | RUN | 0.272187 | 0.686956 | 0.851700 | 0.001743 | 0.001786 | 0.001725 |
| github-159.test | COMPILE | 0.122012 | 0.249372 | 0.334844 | — | — | — |
| github-176.test | RUN | 0.247992 | 0.600347 | 0.753767 | 0.001736 | 0.001761 | 0.001662 |
| size.test | COMPILE | 0.213049 | 0.434863 | 0.586183 | — | — | — |
| fused.test | RUN | 0.292513 | 0.628653 | 0.840377 | 0.001785 | 0.001702 | 0.001636 |
| fused_function_object.test | RUN | 0.220231 | 0.503026 | 0.631853 | 0.001549 | 0.001842 | 0.001624 |
| fused_procedure.test | RUN | 0.288943 | 0.644098 | 0.823698 | 0.001732 | 0.001509 | 0.001601 |
| unfused.test | RUN | 0.224602 | 0.526757 | 0.694801 | 0.001579 | 0.001689 | 0.001786 |
| unfused_typed.test | RUN | 0.231941 | 0.532800 | 0.651421 | 0.001678 | 0.001805 | 0.001646 |
| make_fused.test | RUN | 0.297779 | 0.651500 | 0.850029 | 0.001806 | 0.001636 | 0.001620 |
| make_fused_function_object.test | RUN | 0.224410 | 0.482286 | 0.645644 | 0.001678 | 0.001393 | 0.001443 |
| make_fused_procedure.test | RUN | 0.292437 | 0.625795 | 0.828924 | 0.001716 | 0.001639 | 0.001650 |
| make_unfused.test | RUN | 0.230195 | 0.484880 | 0.673008 | 0.001762 | 0.001787 | 0.001699 |
| invoke.test | RUN | 0.564247 | 1.782541 | 2.215303 | 0.001619 | 0.001626 | 0.001580 |
| invoke_function_object.test | RUN | 0.273401 | 0.621414 | 0.868285 | 0.001760 | 0.001744 | 0.001714 |
| invoke_procedure.test | RUN | 0.444348 | 1.310540 | 1.647153 | 0.001478 | 0.001723 | 0.001430 |
| swap.test | RUN | 0.334643 | 0.834611 | 1.092558 | 0.001464 | 0.001817 | 0.001716 |
| is_sequence.test | COMPILE | 0.058221 | 0.120840 | 0.138785 | — | — | — |
| is_view.test | COMPILE | 0.056964 | 0.117901 | 0.138284 | — | — | — |
| pair_deque.test | COMPILE | 0.124638 | 0.270573 | 0.333398 | — | — | — |
| pair_list.test | COMPILE | 0.123891 | 0.253007 | 0.315062 | — | — | — |
| pair_map.test | COMPILE | 0.126771 | 0.269805 | 0.334568 | — | — | — |
| pair_set.test | COMPILE | 0.129162 | 0.262451 | 0.332161 | — | — | — |
| pair_vector.test | COMPILE | 0.126236 | 0.266963 | 0.323487 | — | — | — |
| pair_nest.test | COMPILE | 0.053775 | 0.107962 | 0.122871 | — | — | — |
| index_sequence.test | COMPILE | 0.045751 | 0.077428 | 0.095193 | — | — | — |
| and.test | COMPILE | 0.034875 | 0.058597 | 0.067368 | — | — | — |
| tag_of.test | COMPILE | 0.057576 | 0.113044 | 0.128743 | — | — | — |
| unused.test | COMPILE | 0.031600 | 0.073680 | 0.078391 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.057454 | 0.112537 | 0.123987 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.052411 | 0.080143 | 0.093581 | — | — | — |
| quick.test | RUN | 0.159509 | 0.363397 | 0.410148 | 0.000504 | 0.001246 | 0.001191 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.002×, 1.010× | 0.993× |
| clang | 0.997× | 0.998×, 0.996× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001018s | 0.001011s | 0.001032s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000987s | 0.000986s | 0.000992s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000997s | 0.001001s | 0.000979s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000984s | 0.000980s | 0.000979s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000991s | 0.001031s | 0.000996s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000995s | 0.001015s | 0.000991s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000982s | 0.000987s | 0.000981s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001000s | 0.000994s | 0.000961s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000985s | 0.001002s | 0.000996s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000998s | 0.000980s | 0.000968s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000999s | 0.000990s | 0.000986s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000976s | 0.000974s | 0.000984s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000977s | 0.001002s | 0.000970s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000976s | 0.001000s | 0.000968s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000990s | 0.001000s | 0.001008s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000979s | 0.000991s | 0.000977s | byte equality observed |
| adapt_struct.test | 10 | 0.000994s | 0.000998s | 0.000999s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000988s | 0.000997s | 0.000975s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000989s | 0.001018s | 0.000979s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000997s | 0.000975s | 0.000990s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001027s | 0.000986s | 0.000989s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000993s | 0.000998s | 0.000984s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000994s | 0.000985s | 0.001003s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000987s | 0.001006s | 0.000987s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000980s | 0.000969s | 0.000971s | byte equality observed |
| all.test | 10 | 0.000958s | 0.000970s | 0.000987s | byte equality observed |
| any.test | 10 | 0.000957s | 0.000959s | 0.000960s | byte equality observed |
| array.test | 10 | 0.000951s | 0.000976s | 0.000981s | byte equality observed |
| as_deque.test | 10 | 0.000946s | 0.000984s | 0.000983s | byte equality observed |
| as_list.test | 10 | 0.001013s | 0.001024s | 0.000999s | byte equality observed |
| as_map.test | 10 | 0.001006s | 0.001058s | 0.001027s | byte equality observed |
| as_map_assoc.test | 10 | 0.000985s | 0.001008s | 0.000996s | byte equality observed |
| as_set.test | 10 | 0.001022s | 0.001028s | 0.001010s | byte equality observed |
| as_vector.test | 10 | 0.001004s | 0.001023s | 0.001005s | byte equality observed |
| back_extended_deque.test | 10 | 0.000997s | 0.000983s | 0.000957s | byte equality observed |
| boost_array.test | 10 | 0.000990s | 0.000961s | 0.000982s | byte equality observed |
| boost_tuple.test | 10 | 0.000987s | 0.001011s | 0.000995s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000971s | 0.000969s | 0.000963s | byte equality observed |
| clear.test | 10 | 0.001011s | 0.000981s | 0.001036s | byte equality observed |
| cons.test | 10 | 0.001016s | 0.001005s | 0.001009s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000989s | 0.000964s | 0.000973s | byte equality observed |
| convert_deque.test | 10 | 0.000973s | 0.001026s | 0.000961s | byte equality observed |
| convert_list.test | 10 | 0.000981s | 0.000993s | 0.000980s | byte equality observed |
| convert_std_pair.test | 10 | 0.000961s | 0.000975s | 0.000989s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000973s | 0.001010s | 0.000999s | byte equality observed |
| convert_vector.test | 10 | 0.000968s | 0.000994s | 0.000982s | byte equality observed |
| copy.test | 10 | 0.000967s | 0.000969s | 0.000983s | byte equality observed |
| count.test | 10 | 0.000957s | 0.000965s | 0.000987s | byte equality observed |
| count_if.test | 10 | 0.000972s | 0.000993s | 0.001001s | byte equality observed |
| deduce_sequence.test | 10 | 0.000967s | 0.000979s | 0.000996s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001002s | 0.001003s | 0.000993s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000993s | 0.001013s | 0.000982s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000974s | 0.000960s | 0.000967s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001002s | 0.001016s | 0.001003s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001000s | 0.001009s | 0.001004s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000961s | 0.000995s | 0.000977s | byte equality observed |
| define_struct.test | 10 | 0.000997s | 0.001000s | 0.001001s | byte equality observed |
| define_struct_empty.test | 10 | 0.000986s | 0.000983s | 0.000982s | byte equality observed |
| define_struct_inline.test | 10 | 0.000987s | 0.000991s | 0.000994s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001007s | 0.000997s | 0.000985s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000961s | 0.001001s | 0.000959s | byte equality observed |
| define_struct_move.test | 10 | 0.000992s | 0.000955s | 0.000968s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000997s | 0.001005s | 0.000980s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000984s | 0.000989s | 0.000990s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000987s | 0.000978s | 0.000986s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000994s | 0.000997s | 0.000985s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000977s | 0.000955s | 0.000970s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000965s | 0.000975s | 0.000980s | byte equality observed |
| deque_comparison.test | 10 | 0.000967s | 0.000965s | 0.000982s | byte equality observed |
| deque_construction.test | 10 | 0.000956s | 0.000985s | 0.000982s | byte equality observed |
| deque_copy.test | 10 | 0.000966s | 0.001004s | 0.000971s | byte equality observed |
| deque_hash.test | 10 | 0.000974s | 0.000964s | 0.000987s | byte equality observed |
| deque_iterator.test | 10 | 0.000974s | 0.000970s | 0.000984s | byte equality observed |
| deque_make.test | 10 | 0.001000s | 0.000977s | 0.000959s | byte equality observed |
| deque_misc.test | 10 | 0.000976s | 0.001007s | 0.000964s | byte equality observed |
| deque_move.test | 10 | 0.001005s | 0.000992s | 0.000985s | byte equality observed |
| deque_mutate.test | 10 | 0.000992s | 0.000974s | 0.000963s | byte equality observed |
| deque_nest.test | 10 | 0.000961s | 0.000947s | 0.000985s | byte equality observed |
| deque_tie.test | 10 | 0.000975s | 0.000964s | 0.000980s | byte equality observed |
| deque_value_at.test | 10 | 0.000977s | 0.000963s | 0.000983s | byte equality observed |
| erase.test | 10 | 0.001001s | 0.001007s | 0.000989s | byte equality observed |
| erase_key.test | 10 | 0.001008s | 0.001023s | 0.001004s | byte equality observed |
| filter.test | 10 | 0.000988s | 0.000977s | 0.001005s | byte equality observed |
| filter_if.test | 10 | 0.000997s | 0.001031s | 0.000999s | byte equality observed |
| filter_view.test | 10 | 0.001007s | 0.000999s | 0.001036s | byte equality observed |
| find.test | 10 | 0.000990s | 0.001008s | 0.001007s | byte equality observed |
| find_if.test | 10 | 0.000985s | 0.000976s | 0.000997s | byte equality observed |
| flatten.test | 10 | 0.000990s | 0.000969s | 0.000976s | byte equality observed |
| flatten_view.test | 10 | 0.000982s | 0.000966s | 0.000987s | byte equality observed |
| fold.test | 10 | 0.000998s | 0.001014s | 0.000996s | byte equality observed |
| for_each.test | 10 | 0.001011s | 0.001001s | 0.000992s | byte equality observed |
| front_extended_deque.test | 10 | 0.000967s | 0.000953s | 0.000961s | byte equality observed |
| fused.test | 10 | 0.000974s | 0.001007s | 0.000961s | byte equality observed |
| fused_function_object.test | 10 | 0.000987s | 0.000970s | 0.000966s | byte equality observed |
| fused_procedure.test | 10 | 0.000969s | 0.000986s | 0.000969s | byte equality observed |
| github-176.test | 10 | 0.000985s | 0.000967s | 0.000964s | byte equality observed |
| hash.test | 10 | 0.000983s | 0.000980s | 0.000981s | byte equality observed |
| identity_view.test | 10 | 0.000996s | 0.001021s | 0.001015s | byte equality observed |
| insert.test | 10 | 0.001022s | 0.000983s | 0.001038s | byte equality observed |
| insert_range.test | 10 | 0.001008s | 0.001007s | 0.000984s | byte equality observed |
| invoke.test | 10 | 0.000979s | 0.000974s | 0.001003s | byte equality observed |
| invoke_function_object.test | 10 | 0.000980s | 0.000980s | 0.000981s | byte equality observed |
| invoke_procedure.test | 10 | 0.000957s | 0.000979s | 0.000998s | byte equality observed |
| io.test | 10 | 0.001106s | 0.001126s | 0.001109s | byte equality observed |
| iter_fold.test | 10 | 0.000974s | 0.001003s | 0.001005s | byte equality observed |
| iterator_range.test | 10 | 0.000997s | 0.001004s | 0.001001s | byte equality observed |
| join.test | 10 | 0.000956s | 0.000978s | 0.000985s | byte equality observed |
| joint_view.test | 10 | 0.001038s | 0.001028s | 0.001038s | byte equality observed |
| list_comparison.test | 10 | 0.000961s | 0.000983s | 0.000977s | byte equality observed |
| list_construction.test | 10 | 0.000988s | 0.000965s | 0.000962s | byte equality observed |
| list_copy.test | 10 | 0.000972s | 0.001002s | 0.001002s | byte equality observed |
| list_hash.test | 10 | 0.000976s | 0.000994s | 0.000989s | byte equality observed |
| list_iterator.test | 10 | 0.000987s | 0.000967s | 0.000974s | byte equality observed |
| list_make.test | 10 | 0.000987s | 0.000994s | 0.000984s | byte equality observed |
| list_misc.test | 10 | 0.000986s | 0.000984s | 0.000974s | byte equality observed |
| list_mutate.test | 10 | 0.000968s | 0.000980s | 0.000964s | byte equality observed |
| list_nest.test | 10 | 0.000984s | 0.001003s | 0.000975s | byte equality observed |
| list_tie.test | 10 | 0.000991s | 0.000964s | 0.000970s | byte equality observed |
| list_value_at.test | 10 | 0.000998s | 0.000970s | 0.000978s | byte equality observed |
| make_fused.test | 10 | 0.000982s | 0.000978s | 0.000982s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000972s | 0.000994s | 0.000992s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000983s | 0.000998s | 0.000973s | byte equality observed |
| make_list.test | 10 | 0.001033s | 0.000968s | 0.000967s | byte equality observed |
| make_unfused.test | 10 | 0.000966s | 0.001000s | 0.000998s | byte equality observed |
| make_vector.test | 10 | 0.000988s | 0.000978s | 0.000957s | byte equality observed |
| map.test | 10 | 0.001003s | 0.001009s | 0.001002s | byte equality observed |
| map_comparison.test | 10 | 0.000967s | 0.000970s | 0.000950s | byte equality observed |
| map_construction.test | 10 | 0.000988s | 0.000964s | 0.000955s | byte equality observed |
| map_copy.test | 10 | 0.000991s | 0.000980s | 0.000983s | byte equality observed |
| map_misc.test | 10 | 0.000979s | 0.000974s | 0.000968s | byte equality observed |
| map_move.test | 10 | 0.000988s | 0.001015s | 0.000987s | byte equality observed |
| map_mutate.test | 10 | 0.000980s | 0.000982s | 0.000979s | byte equality observed |
| map_tie.test | 10 | 0.000968s | 0.000950s | 0.000999s | byte equality observed |
| move.test | 10 | 0.000983s | 0.000979s | 0.000994s | byte equality observed |
| nil.test | 10 | 0.000965s | 0.000964s | 0.000966s | byte equality observed |
| none.test | 10 | 0.000979s | 0.000974s | 0.000978s | byte equality observed |
| nview.test | 10 | 0.000974s | 0.000980s | 0.000955s | byte equality observed |
| pop_back.test | 10 | 0.001001s | 0.001017s | 0.001013s | byte equality observed |
| pop_front.test | 10 | 0.001001s | 0.001030s | 0.000991s | byte equality observed |
| push_back.test | 10 | 0.000996s | 0.000995s | 0.001011s | byte equality observed |
| push_front.test | 10 | 0.001013s | 0.001020s | 0.001019s | byte equality observed |
| quick.test | 10 | 0.000461s | 0.000961s | 0.000982s | byte equality observed |
| ref_vector.test | 10 | 0.000995s | 0.000974s | 0.000985s | byte equality observed |
| remove.test | 10 | 0.001010s | 0.001006s | 0.001011s | byte equality observed |
| remove_if.test | 10 | 0.001011s | 0.001011s | 0.001003s | byte equality observed |
| repetitive_view.test | 10 | 0.000960s | 0.000953s | 0.000967s | byte equality observed |
| replace.test | 10 | 0.001006s | 0.001001s | 0.000987s | byte equality observed |
| replace_if.test | 10 | 0.000996s | 0.001013s | 0.001023s | byte equality observed |
| reverse.test | 10 | 0.000995s | 0.001046s | 0.000990s | byte equality observed |
| reverse_fold.test | 10 | 0.000987s | 0.000988s | 0.001000s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000986s | 0.001011s | 0.000962s | byte equality observed |
| reverse_view.test | 10 | 0.001005s | 0.001006s | 0.000980s | byte equality observed |
| segmented_find.test | 10 | 0.000990s | 0.000979s | 0.000969s | byte equality observed |
| segmented_find_if.test | 10 | 0.000975s | 0.000965s | 0.000975s | byte equality observed |
| segmented_fold.test | 10 | 0.000992s | 0.001004s | 0.001022s | byte equality observed |
| segmented_for_each.test | 10 | 0.001009s | 0.001000s | 0.001007s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001013s | 0.001043s | 0.001007s | byte equality observed |
| set.test | 10 | 0.000999s | 0.001011s | 0.000992s | byte equality observed |
| single_view.test | 10 | 0.000999s | 0.001012s | 0.001011s | byte equality observed |
| std_array.test | 10 | 0.000983s | 0.000962s | 0.000967s | byte equality observed |
| std_pair.test | 10 | 0.001014s | 0.000999s | 0.001000s | byte equality observed |
| std_tuple.test | 10 | 0.000984s | 0.000960s | 0.000987s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000978s | 0.000954s | 0.000953s | byte equality observed |
| swap.test | 10 | 0.000983s | 0.000994s | 0.000950s | byte equality observed |
| transform.test | 5 | 0.001011s | 0.000981s | 0.001024s | byte equality observed |
| transform_view.test | 10 | 0.001013s | 0.001026s | 0.001013s | byte equality observed |
| tuple_comparison.test | 10 | 0.000961s | 0.000947s | 0.000971s | byte equality observed |
| tuple_construction.test | 10 | 0.000987s | 0.000980s | 0.000968s | byte equality observed |
| tuple_conversion.test | 10 | 0.000982s | 0.000974s | 0.000953s | byte equality observed |
| tuple_copy.test | 10 | 0.000972s | 0.000976s | 0.000966s | byte equality observed |
| tuple_element.test | 10 | 0.000989s | 0.000978s | 0.000981s | byte equality observed |
| tuple_hash.test | 10 | 0.000952s | 0.000983s | 0.000977s | byte equality observed |
| tuple_make.test | 10 | 0.000958s | 0.000988s | 0.000978s | byte equality observed |
| tuple_misc.test | 10 | 0.000985s | 0.000974s | 0.000977s | byte equality observed |
| tuple_mutate.test | 10 | 0.000985s | 0.000980s | 0.000978s | byte equality observed |
| tuple_nest.test | 10 | 0.000956s | 0.000995s | 0.000963s | byte equality observed |
| tuple_tie.test | 10 | 0.000969s | 0.000970s | 0.000979s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000977s | 0.000971s | 0.000951s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000973s | 0.000966s | 0.000964s | byte equality observed |
| unfused.test | 10 | 0.000951s | 0.000977s | 0.000966s | byte equality observed |
| unfused_typed.test | 10 | 0.000963s | 0.000987s | 0.000965s | byte equality observed |
| vector_comparison.test | 10 | 0.001004s | 0.000961s | 0.000962s | byte equality observed |
| vector_construction.test | 10 | 0.000980s | 0.000957s | 0.000961s | byte equality observed |
| vector_conversion.test | 10 | 0.000967s | 0.000938s | 0.001008s | byte equality observed |
| vector_copy.test | 10 | 0.000975s | 0.000950s | 0.000982s | byte equality observed |
| vector_hash.test | 10 | 0.000979s | 0.000959s | 0.000996s | byte equality observed |
| vector_iterator.test | 10 | 0.000954s | 0.000975s | 0.000992s | byte equality observed |
| vector_make.test | 10 | 0.000979s | 0.001011s | 0.000964s | byte equality observed |
| vector_misc.test | 10 | 0.000962s | 0.000972s | 0.000971s | byte equality observed |
| vector_move.test | 10 | 0.000995s | 0.000971s | 0.000990s | byte equality observed |
| vector_mutate.test | 10 | 0.000969s | 0.000968s | 0.000980s | byte equality observed |
| vector_n.test | 10 | 0.000996s | 0.001004s | 0.000996s | byte equality observed |
| vector_nest.test | 10 | 0.000981s | 0.000978s | 0.000963s | byte equality observed |
| vector_tie.test | 10 | 0.000972s | 0.000954s | 0.000995s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000976s | 0.000982s | 0.001005s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000970s | 0.000975s | 0.000984s | byte equality observed |
| vector_value_at.test | 10 | 0.000985s | 0.000998s | 0.000972s | byte equality observed |
| zip.test | 10 | 0.000979s | 0.001004s | 0.001000s | byte equality observed |
| zip2.test | 10 | 0.000967s | 0.000967s | 0.000969s | byte equality observed |
| zip_ignore.test | 10 | 0.000970s | 0.000994s | 0.000983s | byte equality observed |
| zip_view.test | 10 | 0.000970s | 0.000979s | 0.000985s | byte equality observed |
| zip_view2.test | 10 | 0.000977s | 0.000998s | 0.000964s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000959s | 0.000985s | 0.000966s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
