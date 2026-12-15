# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.355553 | 0.750858 | 1.006398 | 0.001291 | 0.001517 | 0.001238 |
| any.test | RUN | 0.349888 | 0.689890 | 0.985874 | 0.001604 | 0.001733 | 0.001555 |
| clear.test | RUN | 0.255358 | 0.643343 | 0.789371 | 0.001672 | 0.001648 | 0.001560 |
| copy.test | RUN | 0.218390 | 0.472076 | 0.654872 | 0.001658 | 0.001755 | 0.001655 |
| count.test | RUN | 0.241775 | 0.530024 | 0.735065 | 0.001684 | 0.001685 | 0.001655 |
| count_if.test | RUN | 0.229871 | 0.491235 | 0.670456 | 0.001492 | 0.001700 | 0.001446 |
| erase.test | RUN | 0.319505 | 0.869064 | 1.074394 | 0.001370 | 0.001716 | 0.001472 |
| erase_key.test | RUN | 0.313857 | 0.854126 | 1.018921 | 0.001391 | 0.001626 | 0.001558 |
| filter.test | RUN | 0.282262 | 0.716933 | 0.924345 | 0.001746 | 0.001807 | 0.001666 |
| filter_if.test | RUN | 0.314885 | 0.857171 | 1.066579 | 0.001568 | 0.001756 | 0.001758 |
| find.test | RUN | 0.270348 | 0.585813 | 0.826697 | 0.001453 | 0.001699 | 0.001403 |
| find_if.test | RUN | 0.258154 | 0.542022 | 0.772150 | 0.001704 | 0.001804 | 0.001760 |
| fold.test | RUN | 0.287338 | 0.674595 | 0.893250 | 0.001771 | 0.001846 | 0.001510 |
| for_each.test | RUN | 0.256618 | 0.605788 | 0.785889 | 0.001459 | 0.001866 | 0.001440 |
| insert.test | RUN | 0.366554 | 1.077659 | 1.295546 | 0.001626 | 0.001448 | 0.001409 |
| insert_range.test | RUN | 0.365796 | 1.067234 | 1.290050 | 0.001540 | 0.001717 | 0.001562 |
| iter_fold.test | RUN | 0.431040 | 1.043166 | 1.523267 | 0.001773 | 0.001828 | 0.001742 |
| move.test | RUN | 0.219189 | 0.498507 | 0.665217 | 0.001739 | 0.001662 | 0.001543 |
| none.test | RUN | 0.352138 | 0.703421 | 1.042787 | 0.001475 | 0.001726 | 0.001478 |
| pop_back.test | RUN | 0.340760 | 0.939624 | 1.128736 | 0.001776 | 0.001770 | 0.001575 |
| pop_front.test | RUN | 0.282971 | 0.752158 | 0.950541 | 0.001780 | 0.001626 | 0.001234 |
| push_back.test | RUN | 0.350937 | 1.106780 | 1.259672 | 0.001416 | 0.001780 | 0.001714 |
| push_front.test | RUN | 0.320010 | 0.891800 | 1.077716 | 0.001615 | 0.001729 | 0.001617 |
| remove.test | RUN | 0.354188 | 1.014373 | 1.252943 | 0.001520 | 0.001586 | 0.001694 |
| remove_if.test | RUN | 0.322138 | 0.861903 | 1.058467 | 0.001706 | 0.001774 | 0.001420 |
| replace.test | RUN | 0.310907 | 0.806122 | 1.002250 | 0.001634 | 0.001851 | 0.001695 |
| replace_if.test | RUN | 0.306183 | 0.819599 | 1.005157 | 0.001808 | 0.001730 | 0.001744 |
| reverse_fold.test | RUN | 0.471734 | 1.191921 | 1.701416 | 0.001600 | 0.001934 | 0.001593 |
| reverse_iter_fold.test | RUN | 0.496296 | 1.195489 | 1.762455 | 0.001775 | 0.001642 | 0.001715 |
| reverse.test | RUN | 0.299532 | 0.865853 | 1.038812 | 0.001806 | 0.001907 | 0.001810 |
| segmented_for_each.test | RUN | 0.510981 | 1.613169 | 2.068781 | 0.001396 | 0.001679 | 0.001421 |
| segmented_find.test | RUN | 0.324654 | 0.832124 | 1.168897 | 0.001604 | 0.001700 | 0.001681 |
| segmented_find_if.test | RUN | 0.326215 | 0.840567 | 1.165965 | 0.001703 | 0.001636 | 0.001447 |
| segmented_fold.test | RUN | 0.407685 | 1.122266 | 1.482510 | 0.001830 | 0.001778 | 0.001608 |
| transform.test | RUN | 0.313288 | 0.884523 | 1.058955 | 0.001661 | 0.001894 | 0.001696 |
| join.test | RUN | 0.241481 | 0.551479 | 0.756117 | 0.001688 | 0.001757 | 0.001714 |
| zip.test | RUN | 0.414071 | 1.031148 | 1.462576 | 0.001508 | 0.001792 | 0.001760 |
| zip2.test | RUN | 0.418975 | 0.996372 | 1.368478 | 0.001640 | 0.001646 | 0.001727 |
| zip_ignore.test | RUN | 0.305148 | 0.694475 | 0.917276 | 0.001549 | 0.001573 | 0.001680 |
| flatten.test | RUN | 0.291563 | 0.759407 | 0.930894 | 0.001516 | 0.001716 | 0.001817 |
| ticket-5490.test | COMPILE | 0.153289 | 0.348599 | 0.404334 | — | — | — |
| as_deque.test | RUN | 0.289206 | 0.710919 | 1.002381 | 0.001556 | 0.001616 | 0.001668 |
| as_list.test | RUN | 0.321249 | 0.866761 | 1.052612 | 0.001696 | 0.001664 | 0.001509 |
| as_map.test | RUN | 0.317329 | 0.848548 | 1.065014 | 0.001517 | 0.001699 | 0.001412 |
| as_map_assoc.test | RUN | 0.309833 | 0.822411 | 1.011057 | 0.001444 | 0.001700 | 0.001473 |
| as_set.test | RUN | 0.359790 | 1.009301 | 1.254546 | 0.001570 | 0.001517 | 0.001676 |
| as_vector.test | RUN | 0.325660 | 0.920865 | 1.109177 | 0.001446 | 0.001541 | 0.001348 |
| boost_tuple.test | RUN | 0.319513 | 0.870374 | 1.049299 | 0.001432 | 0.001566 | 0.001280 |
| boost_tuple_iterator.test | RUN | 0.224916 | 0.538355 | 0.668882 | 0.001638 | 0.001716 | 0.001695 |
| cons.test | RUN | 0.406583 | 1.007153 | 1.275642 | 0.001675 | 0.001741 | 0.001586 |
| convert_boost_tuple.test | RUN | 0.262768 | 0.757744 | 0.840004 | 0.001552 | 0.001735 | 0.001151 |
| convert_deque.test | RUN | 0.262237 | 0.767702 | 0.848126 | 0.001473 | 0.001560 | 0.001583 |
| convert_list.test | RUN | 0.259304 | 0.773004 | 0.852873 | 0.001219 | 0.001465 | 0.001172 |
| convert_std_pair.test | RUN | 0.270722 | 0.768104 | 0.853559 | 0.001641 | 0.001690 | 0.001338 |
| convert_std_tuple.test | RUN | 0.258447 | 0.748403 | 0.839633 | 0.001454 | 0.001594 | 0.001290 |
| convert_vector.test | RUN | 0.258219 | 0.758974 | 0.833801 | 0.001308 | 0.001635 | 0.001548 |
| filter_view.test | RUN | 0.309250 | 0.802541 | 1.007528 | 0.001653 | 0.001707 | 0.001650 |
| hash.test | RUN | 0.307040 | 0.721280 | 0.948305 | 0.001634 | 0.001589 | 0.001613 |
| io.test | RUN | 0.320622 | 1.029602 | 1.153841 | 0.001479 | 0.002057 | 0.001864 |
| iterator_range.test | RUN | 0.295350 | 0.760878 | 0.976367 | 0.001584 | 0.001726 | 0.001629 |
| joint_view.test | RUN | 0.387391 | 1.282313 | 1.436778 | 0.001796 | 0.001650 | 0.001586 |
| list_comparison.test | RUN | 0.229928 | 0.535466 | 0.707087 | 0.001657 | 0.001795 | 0.001336 |
| list_construction.test | RUN | 0.229017 | 0.524301 | 0.678502 | 0.001429 | 0.001504 | 0.001575 |
| list_copy.test | RUN | 0.336111 | 0.945419 | 1.163894 | 0.001592 | 0.001735 | 0.001719 |
| list_iterator.test | RUN | 0.224881 | 0.549707 | 0.661691 | 0.001740 | 0.001478 | 0.001653 |
| list_hash.test | RUN | 0.302371 | 0.995836 | 0.980431 | 0.001632 | 0.001812 | 0.001631 |
| list_make.test | RUN | 0.242822 | 0.571443 | 0.717835 | 0.001884 | 0.001517 | 0.001598 |
| list_misc.test | RUN | 0.301896 | 0.684797 | 0.888597 | 0.001532 | 0.001721 | 0.001642 |
| list_mutate.test | RUN | 0.214556 | 0.466704 | 0.607923 | 0.001478 | 0.001704 | 0.001693 |
| list_nest.test | RUN | 0.411410 | 1.269525 | 1.626571 | 0.001525 | 0.001578 | 0.001670 |
| list_tie.test | RUN | 0.229631 | 0.544025 | 0.668885 | 0.001638 | 0.001815 | 0.001635 |
| list_value_at.test | RUN | 0.221730 | 0.476529 | 0.677165 | 0.001524 | 0.001676 | 0.001680 |
| deque_comparison.test | RUN | 0.231852 | 0.546416 | 0.675419 | 0.001366 | 0.001647 | 0.001628 |
| deque_construction.test | RUN | 0.228580 | 0.518427 | 0.670795 | 0.001754 | 0.001765 | 0.001669 |
| deque_copy.test | RUN | 0.322988 | 0.888574 | 1.065116 | 0.001630 | 0.001610 | 0.001678 |
| deque_iterator.test | RUN | 0.229827 | 0.551717 | 0.697957 | 0.001782 | 0.001628 | 0.001665 |
| deque_hash.test | RUN | 0.311275 | 0.999023 | 0.940573 | 0.001598 | 0.001842 | 0.001671 |
| deque_is_constructible.test | COMPILE | 0.121379 | 0.236475 | 0.319945 | — | — | — |
| deque_make.test | RUN | 0.235632 | 0.537811 | 0.695646 | 0.001612 | 0.001629 | 0.001666 |
| deque_misc.test | RUN | 0.296806 | 0.684727 | 0.865537 | 0.001582 | 0.001616 | 0.001336 |
| deque_move.test | RUN | 0.234244 | 0.569255 | 0.701229 | 0.001699 | 0.001415 | 0.001332 |
| deque_mutate.test | RUN | 0.211047 | 0.457766 | 0.586772 | 0.001546 | 0.001752 | 0.001561 |
| deque_nest.test | RUN | 0.625302 | 2.063777 | 2.591968 | 0.001801 | 0.001727 | 0.001708 |
| deque_tie.test | RUN | 0.217221 | 0.500205 | 0.647621 | 0.001609 | 0.001484 | 0.001695 |
| deque_value_at.test | RUN | 0.219393 | 0.460237 | 0.631345 | 0.001600 | 0.001657 | 0.001275 |
| front_extended_deque.test | RUN | 0.303947 | 0.709933 | 0.954531 | 0.001688 | 0.001788 | 0.001590 |
| back_extended_deque.test | RUN | 0.300986 | 0.709137 | 0.919075 | 0.001567 | 0.001592 | 0.001739 |
| make_list.test | RUN | 0.244300 | 0.575192 | 0.746285 | 0.001344 | 0.001589 | 0.001736 |
| make_vector.test | RUN | 0.240730 | 0.590914 | 0.712900 | 0.001698 | 0.001749 | 0.001734 |
| map.test | RUN | 0.315027 | 0.844374 | 1.017829 | 0.001858 | 0.001768 | 0.001753 |
| map_comparison.test | RUN | 0.239559 | 0.550880 | 0.732539 | 0.001512 | 0.001694 | 0.001618 |
| map_construction.test | RUN | 0.236077 | 0.533250 | 0.683123 | 0.001538 | 0.001696 | 0.001580 |
| map_copy.test | RUN | 0.281918 | 0.693339 | 0.858390 | 0.001644 | 0.001796 | 0.001657 |
| map_misc.test | RUN | 0.300632 | 0.682742 | 0.860372 | 0.001448 | 0.001683 | 0.001523 |
| map_move.test | RUN | 0.237792 | 0.568990 | 0.694969 | 0.001646 | 0.001753 | 0.001512 |
| map_mutate.test | RUN | 0.214298 | 0.471159 | 0.607925 | 0.001321 | 0.001752 | 0.001584 |
| map_tie.test | RUN | 0.222849 | 0.454348 | 0.631798 | 0.001652 | 0.001590 | 0.001748 |
| nil.test | RUN | 0.155576 | 0.319731 | 0.424735 | 0.001816 | 0.001613 | 0.001659 |
| nview.test | RUN | 0.287741 | 0.683152 | 0.932367 | 0.001772 | 0.001778 | 0.001761 |
| reverse_view.test | RUN | 0.371412 | 1.092503 | 1.327547 | 0.001782 | 0.001679 | 0.001800 |
| segmented_iterator_range.test | RUN | 0.447758 | 1.290147 | 1.628247 | 0.001832 | 0.001829 | 0.001437 |
| set.test | RUN | 0.280115 | 0.751494 | 0.921944 | 0.001603 | 0.001569 | 0.001815 |
| single_view.test | RUN | 0.261348 | 0.670891 | 0.859128 | 0.001716 | 0.001664 | 0.001619 |
| std_pair.test | RUN | 0.329623 | 0.863499 | 1.050286 | 0.001621 | 0.001687 | 0.001353 |
| boost_array.test | RUN | 0.280351 | 0.600266 | 0.825466 | 0.001686 | 0.001786 | 0.001612 |
| array.test | RUN | 0.274994 | 0.615161 | 0.813607 | 0.001534 | 0.001717 | 0.001357 |
| std_array.test | RUN | 0.281822 | 0.618779 | 0.810994 | 0.001729 | 0.001618 | 0.001450 |
| tuple_comparison.test | RUN | 0.252869 | 0.573608 | 0.762487 | 0.001643 | 0.001859 | 0.001284 |
| tuple_construction.test | RUN | 0.246867 | 0.586183 | 0.765355 | 0.001757 | 0.001682 | 0.001479 |
| tuple_conversion.test | RUN | 0.543881 | 1.750439 | 2.396968 | 0.001233 | 0.001746 | 0.001647 |
| tuple_copy.test | RUN | 0.366436 | 1.031290 | 1.304067 | 0.001667 | 0.001821 | 0.001369 |
| tuple_element.test | RUN | 0.230731 | 0.500623 | 0.685947 | 0.001511 | 0.001672 | 0.001747 |
| tuple_make.test | RUN | 0.253305 | 0.587481 | 0.749237 | 0.001717 | 0.001736 | 0.001532 |
| tuple_misc.test | RUN | 0.318194 | 0.712697 | 0.962978 | 0.001590 | 0.001606 | 0.001721 |
| tuple_mutate.test | RUN | 0.227281 | 0.497751 | 0.696310 | 0.001819 | 0.001684 | 0.001475 |
| tuple_nest.test | RUN | 0.890740 | 3.543550 | 4.552759 | 0.001589 | 0.001762 | 0.001554 |
| tuple_hash.test | RUN | 0.327635 | 0.997067 | 0.987188 | 0.001699 | 0.001682 | 0.001574 |
| tuple_tie.test | RUN | 0.244019 | 0.556358 | 0.735992 | 0.001644 | 0.001742 | 0.001480 |
| tuple_traits__maybe_variadic.test | RUN | 0.255979 | 0.647474 | 0.792145 | 0.001608 | 0.001791 | 0.001606 |
| tuple_traits__no_variadic.test | RUN | 0.302491 | 0.646617 | 0.832631 | 0.001679 | 0.001906 | 0.001645 |
| transform_view.test | RUN | 0.371840 | 1.085641 | 1.302519 | 0.001902 | 0.001752 | 0.001828 |
| identity_view.test | RUN | 0.361666 | 1.027250 | 1.256677 | 0.001454 | 0.001560 | 0.001687 |
| vector_comparison.test | RUN | 0.232771 | 0.576343 | 0.703621 | 0.001535 | 0.001812 | 0.001858 |
| vector_construction.test | RUN | 0.240351 | 0.516145 | 0.761608 | 0.001702 | 0.001844 | 0.001516 |
| vector_conversion.test | RUN | 0.659253 | 2.267578 | 3.059563 | 0.001562 | 0.001536 | 0.001779 |
| vector_copy.test | RUN | 0.351740 | 0.978185 | 1.297315 | 0.001658 | 0.001667 | 0.001461 |
| vector_iterator.test | RUN | 0.223335 | 0.562171 | 0.667182 | 0.001621 | 0.001774 | 0.001582 |
| vector_make.test | RUN | 0.240382 | 0.561676 | 0.715117 | 0.001269 | 0.001647 | 0.001782 |
| vector_misc.test | RUN | 0.309475 | 0.711092 | 0.881691 | 0.001586 | 0.001642 | 0.001694 |
| vector_move.test | RUN | 0.235646 | 0.567894 | 0.720223 | 0.001530 | 0.001880 | 0.001645 |
| vector_mutate.test | RUN | 0.207139 | 0.477401 | 0.616209 | 0.001484 | 0.001558 | 0.001312 |
| vector_n.test | RUN | 0.261539 | 0.573557 | 0.821434 | 0.001786 | 0.001820 | 0.001742 |
| vector_nest.test | RUN | 0.889109 | 3.716422 | 4.468185 | 0.001741 | 0.001762 | 0.001380 |
| vector_hash.test | RUN | 0.303759 | 0.975046 | 0.939734 | 0.001542 | 0.001806 | 0.001506 |
| vector_tie.test | RUN | 0.229927 | 0.536475 | 0.695804 | 0.001720 | 0.001583 | 0.001345 |
| vector_traits__maybe_variadic.test | RUN | 0.246252 | 0.632709 | 0.726491 | 0.001834 | 0.001762 | 0.001698 |
| vector_traits__no_variadic.test | RUN | 0.259582 | 0.617892 | 0.741953 | 0.001403 | 0.001893 | 0.001664 |
| vector_value_at.test | RUN | 0.216828 | 0.481076 | 0.646972 | 0.001573 | 0.001794 | 0.001699 |
| zip_view.test | RUN | 0.447881 | 1.101021 | 1.596892 | 0.001590 | 0.001604 | 0.001556 |
| zip_view2.test | RUN | 0.354918 | 0.920918 | 1.229795 | 0.001454 | 0.001513 | 0.001548 |
| zip_view_ignore.test | RUN | 0.328388 | 0.817253 | 1.106607 | 0.001557 | 0.001622 | 0.001629 |
| repetitive_view.test | RUN | 0.570525 | 1.515209 | 2.123641 | 0.001512 | 0.001759 | 0.001632 |
| deduce_sequence.test | RUN | 0.276013 | 0.656254 | 0.814514 | 0.001612 | 0.001724 | 0.001456 |
| adapt_adt_named.test | RUN | 0.331767 | 0.883892 | 1.043441 | 0.001556 | 0.001690 | 0.001622 |
| adapt_adt_named_empty.test | RUN | 0.282113 | 0.742482 | 0.855822 | 0.001556 | 0.001669 | 0.001764 |
| adapt_adt.test | RUN | 0.356222 | 1.153261 | 1.277416 | 0.001543 | 0.001904 | 0.001563 |
| adapt_adt_empty.test | RUN | 0.280168 | 0.725960 | 0.854800 | 0.001335 | 0.001690 | 0.001508 |
| adapt_assoc_adt_named.test | RUN | 0.356810 | 0.900321 | 1.126145 | 0.001606 | 0.001766 | 0.001518 |
| adapt_assoc_adt_named_empty.test | RUN | 0.284311 | 0.694155 | 0.844899 | 0.001616 | 0.001724 | 0.001648 |
| adapt_assoc_adt.test | RUN | 0.367348 | 0.944016 | 1.179705 | 0.001424 | 0.001502 | 0.001685 |
| adapt_assoc_adt_empty.test | RUN | 0.280028 | 0.693502 | 0.859926 | 0.001645 | 0.001710 | 0.001742 |
| adapt_assoc_struct_named.test | RUN | 0.356756 | 0.929989 | 1.122750 | 0.001474 | 0.001695 | 0.001682 |
| adapt_assoc_struct_named_empty.test | RUN | 0.284479 | 0.721633 | 0.853306 | 0.001612 | 0.001644 | 0.001681 |
| adapt_assoc_struct.test | RUN | 0.325155 | 0.853744 | 1.029983 | 0.001685 | 0.001686 | 0.001278 |
| adapt_assoc_struct_empty.test | RUN | 0.282250 | 0.702598 | 0.858809 | 0.001544 | 0.001675 | 0.001650 |
| adapt_assoc_tpl_adt.test | RUN | 0.374825 | 0.976324 | 1.217351 | 0.001624 | 0.001811 | 0.001611 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.282048 | 0.723537 | 0.855642 | 0.001591 | 0.001694 | 0.001694 |
| adapt_assoc_tpl_struct.test | RUN | 0.314013 | 0.836211 | 1.027518 | 0.001629 | 0.001760 | 0.001518 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.280375 | 0.728220 | 0.846759 | 0.001362 | 0.001556 | 0.001773 |
| adapt_struct_named.test | RUN | 0.314677 | 0.864096 | 1.010519 | 0.001635 | 0.001571 | 0.001609 |
| adapt_struct_named_empty.test | RUN | 0.283026 | 0.715938 | 0.860482 | 0.001558 | 0.001738 | 0.001562 |
| adapt_struct.test | RUN | 0.344649 | 0.972636 | 1.152163 | 0.001826 | 0.001730 | 0.001736 |
| adapt_struct_empty.test | RUN | 0.278742 | 0.709536 | 0.856044 | 0.001517 | 0.001800 | 0.001700 |
| adapt_tpl_adt.test | RUN | 0.354561 | 1.112785 | 1.182841 | 0.001593 | 0.001371 | 0.001432 |
| adapt_tpl_adt_empty.test | RUN | 0.281144 | 0.719883 | 0.881490 | 0.001639 | 0.001844 | 0.001979 |
| adapt_tpl_struct.test | RUN | 0.293058 | 0.776328 | 0.939015 | 0.001568 | 0.001727 | 0.001368 |
| adapt_tpl_struct_empty.test | RUN | 0.279334 | 0.733851 | 0.887083 | 0.001543 | 0.001730 | 0.001588 |
| adt_attribute_proxy.test | RUN | 0.318048 | 0.690866 | 0.931401 | 0.001732 | 0.001827 | 0.001439 |
| define_struct.test | RUN | 0.379751 | 0.982268 | 1.205230 | 0.001712 | 0.001749 | 0.001651 |
| define_struct_empty.test | RUN | 0.337062 | 0.807210 | 1.004558 | 0.001820 | 0.001822 | 0.001498 |
| define_struct_move.test | RUN | 0.217182 | 0.461529 | 0.590755 | 0.001708 | 0.001645 | 0.001479 |
| define_struct_inline.test | RUN | 0.407711 | 1.157836 | 1.350397 | 0.001742 | 0.001566 | 0.001727 |
| define_struct_inline_empty.test | RUN | 0.347575 | 0.834318 | 1.017351 | 0.001610 | 0.001731 | 0.001582 |
| define_struct_inline_move.test | RUN | 0.225613 | 0.440869 | 0.611170 | 0.001696 | 0.001723 | 0.001612 |
| define_assoc_struct.test | RUN | 0.365976 | 0.917457 | 1.155325 | 0.001790 | 0.001835 | 0.001657 |
| define_assoc_struct_empty.test | RUN | 0.331550 | 0.810679 | 0.981962 | 0.001854 | 0.001709 | 0.001710 |
| define_assoc_struct_move.test | RUN | 0.217099 | 0.446148 | 0.598917 | 0.001746 | 0.001705 | 0.001682 |
| define_tpl_struct.test | RUN | 0.367512 | 0.930120 | 1.153890 | 0.001779 | 0.001763 | 0.001695 |
| define_tpl_struct_empty.test | RUN | 0.333070 | 0.807750 | 0.996657 | 0.001438 | 0.001684 | 0.001638 |
| define_tpl_struct_move.test | RUN | 0.218068 | 0.477151 | 0.600482 | 0.001639 | 0.001528 | 0.001616 |
| define_tpl_struct_inline.test | RUN | 0.382462 | 1.094364 | 1.252078 | 0.001556 | 0.001555 | 0.001712 |
| define_tpl_struct_inline_empty.test | RUN | 0.333969 | 0.830114 | 0.997151 | 0.001815 | 0.001619 | 0.001631 |
| define_tpl_struct_inline_move.test | RUN | 0.221483 | 0.437007 | 0.617369 | 0.001511 | 0.001806 | 0.001399 |
| define_assoc_tpl_struct.test | RUN | 0.371856 | 0.932830 | 1.172511 | 0.001774 | 0.001894 | 0.001672 |
| define_assoc_tpl_struct_empty.test | RUN | 0.331820 | 0.804591 | 0.947782 | 0.001654 | 0.001821 | 0.001593 |
| define_assoc_tpl_struct_move.test | RUN | 0.221643 | 0.462458 | 0.629637 | 0.001494 | 0.001651 | 0.001712 |
| std_tuple.test | RUN | 0.226959 | 0.523600 | 0.681328 | 0.001644 | 0.001717 | 0.001488 |
| std_tuple_iterator.test | RUN | 0.226511 | 0.541621 | 0.673819 | 0.001632 | 0.001854 | 0.001713 |
| ref_vector.test | RUN | 0.254928 | 0.543720 | 0.682337 | 0.001726 | 0.001740 | 0.001578 |
| flatten_view.test | RUN | 0.266394 | 0.671573 | 0.884231 | 0.001610 | 0.001808 | 0.001588 |
| github-159.test | COMPILE | 0.123569 | 0.258015 | 0.326419 | — | — | — |
| github-176.test | RUN | 0.249662 | 0.599844 | 0.733863 | 0.001649 | 0.001769 | 0.001720 |
| size.test | COMPILE | 0.214869 | 0.427692 | 0.557115 | — | — | — |
| fused.test | RUN | 0.295698 | 0.643901 | 0.862884 | 0.001634 | 0.001596 | 0.001666 |
| fused_function_object.test | RUN | 0.225825 | 0.488367 | 0.630191 | 0.001712 | 0.001729 | 0.001628 |
| fused_procedure.test | RUN | 0.286875 | 0.620040 | 0.807402 | 0.001659 | 0.001852 | 0.001577 |
| unfused.test | RUN | 0.226962 | 0.509709 | 0.661263 | 0.001643 | 0.001808 | 0.001504 |
| unfused_typed.test | RUN | 0.235253 | 0.540101 | 0.686061 | 0.001618 | 0.001842 | 0.001698 |
| make_fused.test | RUN | 0.296443 | 0.639395 | 0.844631 | 0.001623 | 0.001845 | 0.001514 |
| make_fused_function_object.test | RUN | 0.224722 | 0.499580 | 0.628249 | 0.001689 | 0.001602 | 0.001467 |
| make_fused_procedure.test | RUN | 0.288978 | 0.624266 | 0.819020 | 0.001708 | 0.001428 | 0.001736 |
| make_unfused.test | RUN | 0.230244 | 0.492238 | 0.650423 | 0.001784 | 0.001782 | 0.001598 |
| invoke.test | RUN | 0.578005 | 1.787331 | 2.213656 | 0.001592 | 0.001568 | 0.001656 |
| invoke_function_object.test | RUN | 0.271641 | 0.627306 | 0.828042 | 0.001728 | 0.001756 | 0.001684 |
| invoke_procedure.test | RUN | 0.462988 | 1.310264 | 1.653611 | 0.001636 | 0.001798 | 0.001733 |
| swap.test | RUN | 0.339529 | 0.825348 | 1.087557 | 0.001570 | 0.001776 | 0.001660 |
| is_sequence.test | COMPILE | 0.059813 | 0.120239 | 0.138659 | — | — | — |
| is_view.test | COMPILE | 0.058998 | 0.122159 | 0.137342 | — | — | — |
| pair_deque.test | COMPILE | 0.126272 | 0.276047 | 0.349115 | — | — | — |
| pair_list.test | COMPILE | 0.125770 | 0.262157 | 0.351030 | — | — | — |
| pair_map.test | COMPILE | 0.129898 | 0.267722 | 0.310819 | — | — | — |
| pair_set.test | COMPILE | 0.130674 | 0.267993 | 0.323805 | — | — | — |
| pair_vector.test | COMPILE | 0.129713 | 0.264893 | 0.319680 | — | — | — |
| pair_nest.test | COMPILE | 0.054815 | 0.105117 | 0.127279 | — | — | — |
| index_sequence.test | COMPILE | 0.046197 | 0.079186 | 0.093418 | — | — | — |
| and.test | COMPILE | 0.034310 | 0.060951 | 0.067711 | — | — | — |
| tag_of.test | COMPILE | 0.059431 | 0.114087 | 0.131651 | — | — | — |
| unused.test | COMPILE | 0.033473 | 0.073646 | 0.076597 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.053717 | 0.108913 | 0.128703 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.053874 | 0.079280 | 0.122964 | — | — | — |
| quick.test | RUN | 0.159465 | 0.364082 | 0.406645 | 0.000533 | 0.001235 | 0.001168 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 0.999×, 1.009× | 1.003× |
| clang | 1.002× | 1.000×, 1.004× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001017s | 0.001027s | 0.001016s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001017s | 0.001000s | 0.000998s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001005s | 0.001008s | 0.001003s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001028s | 0.000995s | 0.001015s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001031s | 0.000999s | 0.001006s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001010s | 0.000995s | 0.000988s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001012s | 0.000999s | 0.001012s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001013s | 0.001010s | 0.001000s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001025s | 0.000977s | 0.000990s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001015s | 0.001004s | 0.001002s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000995s | 0.001005s | 0.001005s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001020s | 0.001009s | 0.001034s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000987s | 0.001021s | 0.000998s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000977s | 0.000985s | 0.001030s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001010s | 0.001001s | 0.001018s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000983s | 0.000996s | 0.000996s | byte equality observed |
| adapt_struct.test | 10 | 0.001013s | 0.001008s | 0.001016s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001001s | 0.001022s | 0.001000s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000984s | 0.001012s | 0.001011s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000984s | 0.001034s | 0.000992s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001003s | 0.001016s | 0.001017s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000977s | 0.001004s | 0.001019s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001002s | 0.001042s | 0.001036s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000998s | 0.001007s | 0.001012s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001001s | 0.001036s | 0.000961s | byte equality observed |
| all.test | 10 | 0.000991s | 0.001000s | 0.000958s | byte equality observed |
| any.test | 10 | 0.000969s | 0.000971s | 0.000974s | byte equality observed |
| array.test | 10 | 0.000996s | 0.001038s | 0.000972s | byte equality observed |
| as_deque.test | 10 | 0.000984s | 0.000983s | 0.001003s | byte equality observed |
| as_list.test | 10 | 0.001022s | 0.001035s | 0.001014s | byte equality observed |
| as_map.test | 10 | 0.001026s | 0.001037s | 0.000985s | byte equality observed |
| as_map_assoc.test | 10 | 0.001013s | 0.001012s | 0.000979s | byte equality observed |
| as_set.test | 10 | 0.001009s | 0.001023s | 0.001030s | byte equality observed |
| as_vector.test | 10 | 0.001025s | 0.001022s | 0.001016s | byte equality observed |
| back_extended_deque.test | 10 | 0.000973s | 0.000967s | 0.001001s | byte equality observed |
| boost_array.test | 10 | 0.000988s | 0.000969s | 0.001011s | byte equality observed |
| boost_tuple.test | 10 | 0.001017s | 0.000995s | 0.000986s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000985s | 0.000975s | 0.000972s | byte equality observed |
| clear.test | 10 | 0.000996s | 0.001013s | 0.001006s | byte equality observed |
| cons.test | 10 | 0.001019s | 0.001029s | 0.001042s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000983s | 0.000996s | 0.000997s | byte equality observed |
| convert_deque.test | 10 | 0.000985s | 0.000985s | 0.000994s | byte equality observed |
| convert_list.test | 10 | 0.000992s | 0.000993s | 0.001025s | byte equality observed |
| convert_std_pair.test | 10 | 0.000989s | 0.000967s | 0.000993s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000992s | 0.000978s | 0.001001s | byte equality observed |
| convert_vector.test | 10 | 0.000981s | 0.000983s | 0.001004s | byte equality observed |
| copy.test | 10 | 0.000963s | 0.000970s | 0.000990s | byte equality observed |
| count.test | 10 | 0.000973s | 0.000986s | 0.000997s | byte equality observed |
| count_if.test | 10 | 0.000971s | 0.000993s | 0.001001s | byte equality observed |
| deduce_sequence.test | 10 | 0.000978s | 0.000968s | 0.000972s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001010s | 0.001004s | 0.001026s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001007s | 0.001001s | 0.001011s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000983s | 0.001004s | 0.000978s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001000s | 0.001034s | 0.001012s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000995s | 0.001016s | 0.001002s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000965s | 0.000968s | 0.000960s | byte equality observed |
| define_struct.test | 10 | 0.001005s | 0.001001s | 0.001026s | byte equality observed |
| define_struct_empty.test | 10 | 0.000991s | 0.000980s | 0.001004s | byte equality observed |
| define_struct_inline.test | 10 | 0.001006s | 0.000998s | 0.001007s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000991s | 0.000990s | 0.001015s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000990s | 0.000973s | 0.000980s | byte equality observed |
| define_struct_move.test | 10 | 0.000974s | 0.000982s | 0.000978s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001004s | 0.001012s | 0.000996s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001002s | 0.001009s | 0.000986s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001004s | 0.001035s | 0.000993s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001020s | 0.001004s | 0.000967s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000982s | 0.000974s | 0.000964s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000991s | 0.000971s | 0.001000s | byte equality observed |
| deque_comparison.test | 10 | 0.000974s | 0.000978s | 0.000987s | byte equality observed |
| deque_construction.test | 10 | 0.001004s | 0.000992s | 0.000971s | byte equality observed |
| deque_copy.test | 10 | 0.000988s | 0.000998s | 0.000977s | byte equality observed |
| deque_hash.test | 10 | 0.000978s | 0.001028s | 0.000979s | byte equality observed |
| deque_iterator.test | 10 | 0.000970s | 0.000990s | 0.001000s | byte equality observed |
| deque_make.test | 10 | 0.001032s | 0.000987s | 0.000968s | byte equality observed |
| deque_misc.test | 10 | 0.000992s | 0.001014s | 0.000968s | byte equality observed |
| deque_move.test | 10 | 0.001001s | 0.001002s | 0.001005s | byte equality observed |
| deque_mutate.test | 10 | 0.000976s | 0.000973s | 0.001006s | byte equality observed |
| deque_nest.test | 10 | 0.000963s | 0.001005s | 0.000998s | byte equality observed |
| deque_tie.test | 10 | 0.000976s | 0.001000s | 0.000979s | byte equality observed |
| deque_value_at.test | 10 | 0.000969s | 0.000977s | 0.000993s | byte equality observed |
| erase.test | 10 | 0.000991s | 0.001006s | 0.001011s | byte equality observed |
| erase_key.test | 10 | 0.001000s | 0.001022s | 0.001027s | byte equality observed |
| filter.test | 10 | 0.000982s | 0.001023s | 0.001012s | byte equality observed |
| filter_if.test | 10 | 0.001004s | 0.001008s | 0.001036s | byte equality observed |
| filter_view.test | 10 | 0.000989s | 0.001019s | 0.001017s | byte equality observed |
| find.test | 10 | 0.000999s | 0.001013s | 0.000983s | byte equality observed |
| find_if.test | 10 | 0.000985s | 0.001008s | 0.001017s | byte equality observed |
| flatten.test | 10 | 0.000990s | 0.000980s | 0.000975s | byte equality observed |
| flatten_view.test | 10 | 0.000993s | 0.000981s | 0.000996s | byte equality observed |
| fold.test | 10 | 0.000991s | 0.000986s | 0.000991s | byte equality observed |
| for_each.test | 10 | 0.001001s | 0.000991s | 0.001003s | byte equality observed |
| front_extended_deque.test | 10 | 0.000982s | 0.000987s | 0.000977s | byte equality observed |
| fused.test | 10 | 0.000979s | 0.001002s | 0.000978s | byte equality observed |
| fused_function_object.test | 10 | 0.000981s | 0.000979s | 0.001002s | byte equality observed |
| fused_procedure.test | 10 | 0.000986s | 0.000994s | 0.000974s | byte equality observed |
| github-176.test | 10 | 0.000969s | 0.000970s | 0.000986s | byte equality observed |
| hash.test | 10 | 0.000994s | 0.000994s | 0.000961s | byte equality observed |
| identity_view.test | 10 | 0.001008s | 0.001012s | 0.001012s | byte equality observed |
| insert.test | 10 | 0.001016s | 0.001036s | 0.001019s | byte equality observed |
| insert_range.test | 10 | 0.001016s | 0.001013s | 0.001003s | byte equality observed |
| invoke.test | 10 | 0.000984s | 0.000971s | 0.000970s | byte equality observed |
| invoke_function_object.test | 10 | 0.000990s | 0.000998s | 0.000983s | byte equality observed |
| invoke_procedure.test | 10 | 0.000977s | 0.000969s | 0.000991s | byte equality observed |
| io.test | 10 | 0.001110s | 0.001101s | 0.001108s | byte equality observed |
| iter_fold.test | 10 | 0.000997s | 0.000996s | 0.001041s | byte equality observed |
| iterator_range.test | 10 | 0.001032s | 0.001019s | 0.001024s | byte equality observed |
| join.test | 10 | 0.000975s | 0.000971s | 0.000983s | byte equality observed |
| joint_view.test | 10 | 0.001042s | 0.001059s | 0.001031s | byte equality observed |
| list_comparison.test | 10 | 0.000968s | 0.000969s | 0.001001s | byte equality observed |
| list_construction.test | 10 | 0.001001s | 0.000983s | 0.000994s | byte equality observed |
| list_copy.test | 10 | 0.000981s | 0.000989s | 0.000981s | byte equality observed |
| list_hash.test | 10 | 0.000989s | 0.000988s | 0.000980s | byte equality observed |
| list_iterator.test | 10 | 0.000968s | 0.000964s | 0.001041s | byte equality observed |
| list_make.test | 9 | 0.000968s | 0.001011s | 0.001017s | byte equality observed |
| list_misc.test | 10 | 0.001001s | 0.000996s | 0.001010s | byte equality observed |
| list_mutate.test | 10 | 0.000995s | 0.001003s | 0.001004s | byte equality observed |
| list_nest.test | 10 | 0.001002s | 0.000977s | 0.000971s | byte equality observed |
| list_tie.test | 10 | 0.000973s | 0.000999s | 0.000998s | byte equality observed |
| list_value_at.test | 10 | 0.000983s | 0.001012s | 0.000956s | byte equality observed |
| make_fused.test | 10 | 0.000968s | 0.000981s | 0.000980s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000971s | 0.000997s | 0.000959s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000982s | 0.000975s | 0.000996s | byte equality observed |
| make_list.test | 10 | 0.000987s | 0.001007s | 0.000966s | byte equality observed |
| make_unfused.test | 10 | 0.000959s | 0.000973s | 0.000986s | byte equality observed |
| make_vector.test | 10 | 0.000974s | 0.000986s | 0.000968s | byte equality observed |
| map.test | 10 | 0.001013s | 0.001006s | 0.001006s | byte equality observed |
| map_comparison.test | 10 | 0.000974s | 0.000982s | 0.000959s | byte equality observed |
| map_construction.test | 10 | 0.000976s | 0.000989s | 0.000984s | byte equality observed |
| map_copy.test | 10 | 0.000986s | 0.000995s | 0.000952s | byte equality observed |
| map_misc.test | 10 | 0.000987s | 0.000999s | 0.000970s | byte equality observed |
| map_move.test | 10 | 0.000989s | 0.000982s | 0.000981s | byte equality observed |
| map_mutate.test | 10 | 0.000984s | 0.000960s | 0.000989s | byte equality observed |
| map_tie.test | 10 | 0.000979s | 0.000977s | 0.000981s | byte equality observed |
| move.test | 10 | 0.000997s | 0.000962s | 0.000995s | byte equality observed |
| nil.test | 10 | 0.000987s | 0.001008s | 0.000984s | byte equality observed |
| none.test | 10 | 0.000974s | 0.000988s | 0.000969s | byte equality observed |
| nview.test | 10 | 0.000985s | 0.000985s | 0.000993s | byte equality observed |
| pop_back.test | 10 | 0.001025s | 0.001013s | 0.001007s | byte equality observed |
| pop_front.test | 10 | 0.001019s | 0.001013s | 0.001012s | byte equality observed |
| push_back.test | 10 | 0.001012s | 0.001057s | 0.001007s | byte equality observed |
| push_front.test | 10 | 0.001015s | 0.001003s | 0.001024s | byte equality observed |
| quick.test | 10 | 0.000466s | 0.000955s | 0.000950s | byte equality observed |
| ref_vector.test | 10 | 0.000977s | 0.000983s | 0.000996s | byte equality observed |
| remove.test | 10 | 0.001013s | 0.001022s | 0.001007s | byte equality observed |
| remove_if.test | 10 | 0.001016s | 0.001038s | 0.001026s | byte equality observed |
| repetitive_view.test | 10 | 0.000989s | 0.000988s | 0.000957s | byte equality observed |
| replace.test | 10 | 0.000987s | 0.001015s | 0.000991s | byte equality observed |
| replace_if.test | 10 | 0.001023s | 0.001025s | 0.001018s | byte equality observed |
| reverse.test | 10 | 0.000999s | 0.001005s | 0.000993s | byte equality observed |
| reverse_fold.test | 10 | 0.001006s | 0.000993s | 0.001022s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000988s | 0.000983s | 0.000981s | byte equality observed |
| reverse_view.test | 10 | 0.001007s | 0.001006s | 0.001014s | byte equality observed |
| segmented_find.test | 9 | 0.000970s | 0.000960s | 0.000984s | byte equality observed |
| segmented_find_if.test | 10 | 0.000987s | 0.000964s | 0.000994s | byte equality observed |
| segmented_fold.test | 10 | 0.001016s | 0.001010s | 0.000974s | byte equality observed |
| segmented_for_each.test | 10 | 0.001021s | 0.001018s | 0.001007s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001016s | 0.001031s | 0.001053s | byte equality observed |
| set.test | 10 | 0.001011s | 0.001038s | 0.001013s | byte equality observed |
| single_view.test | 10 | 0.000999s | 0.001019s | 0.001017s | byte equality observed |
| std_array.test | 10 | 0.000980s | 0.000970s | 0.000981s | byte equality observed |
| std_pair.test | 10 | 0.001010s | 0.001000s | 0.000986s | byte equality observed |
| std_tuple.test | 10 | 0.000998s | 0.000971s | 0.000984s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000995s | 0.000967s | 0.000966s | byte equality observed |
| swap.test | 10 | 0.001015s | 0.000991s | 0.000988s | byte equality observed |
| transform.test | 10 | 0.001023s | 0.000999s | 0.001000s | byte equality observed |
| transform_view.test | 10 | 0.001032s | 0.001013s | 0.001009s | byte equality observed |
| tuple_comparison.test | 10 | 0.000977s | 0.000979s | 0.000951s | byte equality observed |
| tuple_construction.test | 10 | 0.000965s | 0.000971s | 0.000988s | byte equality observed |
| tuple_conversion.test | 10 | 0.000985s | 0.000956s | 0.001023s | byte equality observed |
| tuple_copy.test | 10 | 0.000996s | 0.000949s | 0.001014s | byte equality observed |
| tuple_element.test | 10 | 0.000988s | 0.000952s | 0.001001s | byte equality observed |
| tuple_hash.test | 10 | 0.001014s | 0.000986s | 0.000983s | byte equality observed |
| tuple_make.test | 10 | 0.001016s | 0.000985s | 0.001014s | byte equality observed |
| tuple_misc.test | 10 | 0.001011s | 0.000970s | 0.001013s | byte equality observed |
| tuple_mutate.test | 10 | 0.001006s | 0.000966s | 0.000982s | byte equality observed |
| tuple_nest.test | 10 | 0.000999s | 0.000962s | 0.001002s | byte equality observed |
| tuple_tie.test | 10 | 0.000962s | 0.001005s | 0.000990s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000975s | 0.001033s | 0.000985s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000971s | 0.000993s | 0.000965s | byte equality observed |
| unfused.test | 10 | 0.000992s | 0.000977s | 0.000977s | byte equality observed |
| unfused_typed.test | 10 | 0.000994s | 0.001017s | 0.000979s | byte equality observed |
| vector_comparison.test | 10 | 0.000968s | 0.001022s | 0.001002s | byte equality observed |
| vector_construction.test | 10 | 0.000991s | 0.000963s | 0.000973s | byte equality observed |
| vector_conversion.test | 10 | 0.000984s | 0.000995s | 0.000995s | byte equality observed |
| vector_copy.test | 10 | 0.000979s | 0.001012s | 0.001003s | byte equality observed |
| vector_hash.test | 10 | 0.000980s | 0.001000s | 0.000987s | byte equality observed |
| vector_iterator.test | 10 | 0.001002s | 0.000996s | 0.000969s | byte equality observed |
| vector_make.test | 10 | 0.000994s | 0.000991s | 0.001010s | byte equality observed |
| vector_misc.test | 10 | 0.000978s | 0.001002s | 0.000996s | byte equality observed |
| vector_move.test | 10 | 0.001014s | 0.001001s | 0.000986s | byte equality observed |
| vector_mutate.test | 10 | 0.000964s | 0.000959s | 0.000972s | byte equality observed |
| vector_n.test | 10 | 0.001036s | 0.001014s | 0.001018s | byte equality observed |
| vector_nest.test | 10 | 0.000999s | 0.000967s | 0.000985s | byte equality observed |
| vector_tie.test | 10 | 0.000976s | 0.000983s | 0.000986s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000967s | 0.001005s | 0.000977s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000959s | 0.000972s | 0.000974s | byte equality observed |
| vector_value_at.test | 10 | 0.000977s | 0.000988s | 0.000972s | byte equality observed |
| zip.test | 10 | 0.000996s | 0.000992s | 0.000990s | byte equality observed |
| zip2.test | 10 | 0.001007s | 0.000993s | 0.001022s | byte equality observed |
| zip_ignore.test | 10 | 0.000984s | 0.000960s | 0.001011s | byte equality observed |
| zip_view.test | 10 | 0.001002s | 0.000988s | 0.000975s | byte equality observed |
| zip_view2.test | 10 | 0.000992s | 0.000968s | 0.000978s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000966s | 0.000970s | 0.000993s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
