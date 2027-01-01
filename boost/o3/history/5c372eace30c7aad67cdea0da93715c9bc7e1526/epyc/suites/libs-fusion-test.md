# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.280390 | 0.594909 | 0.741222 | 0.001530 | 0.001445 | 0.001474 |
| any.test | RUN | 0.266264 | 0.560803 | 0.693763 | 0.001553 | 0.001384 | 0.001653 |
| clear.test | RUN | 0.198153 | 0.525429 | 0.582588 | 0.001465 | 0.001645 | 0.001383 |
| copy.test | RUN | 0.165032 | 0.384128 | 0.481502 | 0.001618 | 0.001723 | 0.001536 |
| count.test | RUN | 0.194252 | 0.429717 | 0.514600 | 0.001825 | 0.001681 | 0.001305 |
| count_if.test | RUN | 0.181878 | 0.397683 | 0.466758 | 0.001550 | 0.001640 | 0.001445 |
| erase.test | RUN | 0.265964 | 0.704546 | 0.750200 | 0.001610 | 0.001603 | 0.001401 |
| erase_key.test | RUN | 0.257953 | 0.700617 | 0.717144 | 0.001604 | 0.001412 | 0.001371 |
| filter.test | RUN | 0.219699 | 0.593176 | 0.641241 | 0.001811 | 0.001755 | 0.001592 |
| filter_if.test | RUN | 0.252486 | 0.713029 | 0.752036 | 0.001454 | 0.001482 | 0.001598 |
| find.test | RUN | 0.222964 | 0.481607 | 0.605048 | 0.001469 | 0.001248 | 0.001568 |
| find_if.test | RUN | 0.207334 | 0.443086 | 0.514178 | 0.001621 | 0.001576 | 0.001490 |
| fold.test | RUN | 0.228546 | 0.527640 | 0.659033 | 0.001682 | 0.001837 | 0.001720 |
| for_each.test | RUN | 0.197976 | 0.486723 | 0.558226 | 0.001631 | 0.001730 | 0.001466 |
| insert.test | RUN | 0.308761 | 0.865759 | 0.942815 | 0.001732 | 0.001411 | 0.001525 |
| insert_range.test | RUN | 0.301552 | 0.860569 | 0.955824 | 0.001538 | 0.001510 | 0.001451 |
| iter_fold.test | RUN | 0.348356 | 0.821078 | 1.109725 | 0.002174 | 0.001778 | 0.001687 |
| move.test | RUN | 0.180738 | 0.397115 | 0.483056 | 0.001724 | 0.001440 | 0.001320 |
| none.test | RUN | 0.287250 | 0.559351 | 0.687903 | 0.001160 | 0.001536 | 0.001483 |
| pop_back.test | RUN | 0.279707 | 0.756300 | 0.797007 | 0.001505 | 0.001730 | 0.001579 |
| pop_front.test | RUN | 0.238034 | 0.608978 | 0.645431 | 0.001786 | 0.001759 | 0.001398 |
| push_back.test | RUN | 0.287896 | 0.904807 | 0.885011 | 0.001694 | 0.001728 | 0.001538 |
| push_front.test | RUN | 0.255382 | 0.732540 | 0.760015 | 0.001721 | 0.001690 | 0.001582 |
| remove.test | RUN | 0.284792 | 0.807039 | 0.911564 | 0.001520 | 0.001611 | 0.001276 |
| remove_if.test | RUN | 0.262636 | 0.680281 | 0.778051 | 0.001741 | 0.001747 | 0.001564 |
| replace.test | RUN | 0.241913 | 0.665750 | 0.779636 | 0.001778 | 0.001850 | 0.001708 |
| replace_if.test | RUN | 0.242228 | 0.667315 | 0.756474 | 0.001774 | 0.001882 | 0.001586 |
| reverse_fold.test | RUN | 0.373299 | 0.949233 | 1.196542 | 0.001500 | 0.001663 | 0.001565 |
| reverse_iter_fold.test | RUN | 0.379036 | 0.977745 | 1.284121 | 0.001677 | 0.001640 | 0.001528 |
| reverse.test | RUN | 0.236698 | 0.687744 | 0.728661 | 0.001542 | 0.001666 | 0.001523 |
| segmented_for_each.test | RUN | 0.395880 | 1.259026 | 1.451575 | 0.001859 | 0.001510 | 0.001256 |
| segmented_find.test | RUN | 0.260070 | 0.671007 | 0.791929 | 0.001395 | 0.001698 | 0.001442 |
| segmented_find_if.test | RUN | 0.264625 | 0.647525 | 0.820132 | 0.001568 | 0.001397 | 0.001516 |
| segmented_fold.test | RUN | 0.324497 | 0.871206 | 1.019355 | 0.001786 | 0.001662 | 0.001466 |
| transform.test | RUN | 0.251129 | 0.712752 | 0.763477 | 0.001581 | 0.001944 | 0.002202 |
| join.test | RUN | 0.191931 | 0.434192 | 0.528096 | 0.001631 | 0.001710 | 0.001536 |
| zip.test | RUN | 0.335882 | 0.766914 | 1.039413 | 0.001746 | 0.001708 | 0.001582 |
| zip2.test | RUN | 0.321699 | 0.759892 | 0.992075 | 0.001414 | 0.001738 | 0.001302 |
| zip_ignore.test | RUN | 0.249797 | 0.538613 | 0.663481 | 0.001348 | 0.001240 | 0.001546 |
| flatten.test | RUN | 0.225336 | 0.596844 | 0.644426 | 0.001560 | 0.001766 | 0.001508 |
| ticket-5490.test | COMPILE | 0.119499 | 0.251421 | 0.287514 | — | — | — |
| as_deque.test | RUN | 0.222548 | 0.537387 | 0.692784 | 0.001734 | 0.001630 | 0.001537 |
| as_list.test | RUN | 0.259135 | 0.670471 | 0.765073 | 0.001407 | 0.001149 | 0.001316 |
| as_map.test | RUN | 0.257700 | 0.656718 | 0.758333 | 0.001259 | 0.001626 | 0.001630 |
| as_map_assoc.test | RUN | 0.249379 | 0.629256 | 0.702148 | 0.001581 | 0.001721 | 0.001411 |
| as_set.test | RUN | 0.285623 | 0.769765 | 0.896846 | 0.001482 | 0.001506 | 0.001291 |
| as_vector.test | RUN | 0.254221 | 0.695340 | 0.751634 | 0.001592 | 0.001358 | 0.001437 |
| boost_tuple.test | RUN | 0.262234 | 0.699371 | 0.778016 | 0.001431 | 0.001219 | 0.001435 |
| boost_tuple_iterator.test | RUN | 0.171488 | 0.407716 | 0.459608 | 0.001435 | 0.001453 | 0.001635 |
| cons.test | RUN | 0.324117 | 0.788228 | 0.886693 | 0.001368 | 0.001466 | 0.001588 |
| convert_boost_tuple.test | RUN | 0.205557 | 0.599196 | 0.610467 | 0.001616 | 0.001394 | 0.001304 |
| convert_deque.test | RUN | 0.207588 | 0.599461 | 0.601232 | 0.001427 | 0.001384 | 0.001069 |
| convert_list.test | RUN | 0.208308 | 0.601715 | 0.601234 | 0.001420 | 0.001224 | 0.001277 |
| convert_std_pair.test | RUN | 0.216639 | 0.622397 | 0.645086 | 0.001581 | 0.001198 | 0.001358 |
| convert_std_tuple.test | RUN | 0.210383 | 0.593525 | 0.629499 | 0.001355 | 0.001253 | 0.001468 |
| convert_vector.test | RUN | 0.210085 | 0.593179 | 0.639358 | 0.001448 | 0.001200 | 0.001394 |
| filter_view.test | RUN | 0.252358 | 0.638786 | 0.759936 | 0.001740 | 0.001578 | 0.001767 |
| hash.test | RUN | 0.248487 | 0.570297 | 0.663956 | 0.001765 | 0.001679 | 0.001459 |
| io.test | RUN | 0.270209 | 0.851054 | 0.840294 | 0.001614 | 0.001810 | 0.001473 |
| iterator_range.test | RUN | 0.239070 | 0.612061 | 0.701799 | 0.001478 | 0.002471 | 0.001615 |
| joint_view.test | RUN | 0.319115 | 1.052612 | 1.036758 | 0.001865 | 0.001660 | 0.001439 |
| list_comparison.test | RUN | 0.179892 | 0.466825 | 0.500966 | 0.001657 | 0.001429 | 0.001457 |
| list_construction.test | RUN | 0.182379 | 0.403241 | 0.481553 | 0.001408 | 0.001514 | 0.001453 |
| list_copy.test | RUN | 0.266993 | 0.750745 | 0.827187 | 0.001562 | 0.001336 | 0.001442 |
| list_iterator.test | RUN | 0.173613 | 0.408981 | 0.454807 | 0.001474 | 0.001597 | 0.001528 |
| list_hash.test | RUN | 0.240556 | 0.812286 | 0.675401 | 0.001441 | 0.001607 | 0.001365 |
| list_make.test | RUN | 0.188840 | 0.474570 | 0.504679 | 0.001644 | 0.001503 | 0.001349 |
| list_misc.test | RUN | 0.245677 | 0.530611 | 0.681136 | 0.001505 | 0.001614 | 0.001577 |
| list_mutate.test | RUN | 0.172373 | 0.363066 | 0.430718 | 0.001773 | 0.001538 | 0.001680 |
| list_nest.test | RUN | 0.320296 | 1.000963 | 1.180522 | 0.001458 | 0.001308 | 0.001317 |
| list_tie.test | RUN | 0.178942 | 0.426781 | 0.514614 | 0.001592 | 0.001748 | 0.001510 |
| list_value_at.test | RUN | 0.175893 | 0.372786 | 0.477395 | 0.001579 | 0.001432 | 0.001544 |
| deque_comparison.test | RUN | 0.183090 | 0.428131 | 0.484405 | 0.001355 | 0.001549 | 0.001402 |
| deque_construction.test | RUN | 0.180275 | 0.397949 | 0.489424 | 0.001695 | 0.001719 | 0.001456 |
| deque_copy.test | RUN | 0.249452 | 0.732424 | 0.747539 | 0.001436 | 0.001433 | 0.001534 |
| deque_iterator.test | RUN | 0.176240 | 0.469741 | 0.475942 | 0.001634 | 0.001549 | 0.001387 |
| deque_hash.test | RUN | 0.245477 | 0.827592 | 0.679956 | 0.001405 | 0.001681 | 0.001588 |
| deque_is_constructible.test | COMPILE | 0.094765 | 0.202354 | 0.215823 | — | — | — |
| deque_make.test | RUN | 0.183148 | 0.449149 | 0.506498 | 0.001648 | 0.001518 | 0.001524 |
| deque_misc.test | RUN | 0.232641 | 0.529978 | 0.610574 | 0.001398 | 0.001375 | 0.001126 |
| deque_move.test | RUN | 0.184909 | 0.459510 | 0.486377 | 0.001426 | 0.001595 | 0.000874 |
| deque_mutate.test | RUN | 0.165719 | 0.369213 | 0.412768 | 0.001571 | 0.001589 | 0.001493 |
| deque_nest.test | RUN | 0.481141 | 1.625915 | 1.873604 | 0.001734 | 0.001663 | 0.001358 |
| deque_tie.test | RUN | 0.181036 | 0.375321 | 0.444527 | 0.001468 | 0.001586 | 0.000981 |
| deque_value_at.test | RUN | 0.177858 | 0.382736 | 0.433532 | 0.001514 | 0.001483 | 0.001416 |
| front_extended_deque.test | RUN | 0.241194 | 0.541545 | 0.677756 | 0.001680 | 0.001668 | 0.001510 |
| back_extended_deque.test | RUN | 0.244571 | 0.571015 | 0.651424 | 0.001462 | 0.001713 | 0.001589 |
| make_list.test | RUN | 0.190026 | 0.446040 | 0.518634 | 0.002400 | 0.001542 | 0.001428 |
| make_vector.test | RUN | 0.187930 | 0.443182 | 0.557706 | 0.002102 | 0.001722 | 0.001439 |
| map.test | RUN | 0.298976 | 0.738575 | 0.741224 | 0.001551 | 0.001618 | 0.001542 |
| map_comparison.test | RUN | 0.188878 | 0.489716 | 0.504177 | 0.001517 | 0.001461 | 0.001764 |
| map_construction.test | RUN | 0.183406 | 0.463269 | 0.497704 | 0.001366 | 0.001459 | 0.001516 |
| map_copy.test | RUN | 0.220562 | 0.544295 | 0.605892 | 0.001697 | 0.001721 | 0.001602 |
| map_misc.test | RUN | 0.231106 | 0.532451 | 0.616709 | 0.001548 | 0.001536 | 0.001261 |
| map_move.test | RUN | 0.189920 | 0.454756 | 0.493051 | 0.001412 | 0.001291 | 0.001347 |
| map_mutate.test | RUN | 0.168648 | 0.372757 | 0.433668 | 0.001561 | 0.001378 | 0.001536 |
| map_tie.test | RUN | 0.175852 | 0.357156 | 0.445239 | 0.001684 | 0.001389 | 0.001677 |
| nil.test | RUN | 0.119106 | 0.260445 | 0.330212 | 0.001778 | 0.001577 | 0.001627 |
| nview.test | RUN | 0.227008 | 0.533906 | 0.691291 | 0.001635 | 0.001696 | 0.001648 |
| reverse_view.test | RUN | 0.307158 | 0.856493 | 0.969382 | 0.001757 | 0.001734 | 0.001746 |
| segmented_iterator_range.test | RUN | 0.357507 | 1.012001 | 1.244050 | 0.001803 | 0.001551 | 0.001780 |
| set.test | RUN | 0.235727 | 0.597574 | 0.676178 | 0.001415 | 0.001690 | 0.001717 |
| single_view.test | RUN | 0.211546 | 0.534005 | 0.638297 | 0.001826 | 0.001606 | 0.001514 |
| std_pair.test | RUN | 0.262284 | 0.687960 | 0.777385 | 0.001651 | 0.001525 | 0.001341 |
| boost_array.test | RUN | 0.216278 | 0.471009 | 0.588871 | 0.001747 | 0.001731 | 0.001320 |
| array.test | RUN | 0.211473 | 0.480276 | 0.575236 | 0.001411 | 0.001459 | 0.001590 |
| std_array.test | RUN | 0.214208 | 0.479087 | 0.568102 | 0.001673 | 0.001552 | 0.001638 |
| tuple_comparison.test | RUN | 0.194611 | 0.446222 | 0.577898 | 0.001450 | 0.001561 | 0.001432 |
| tuple_construction.test | RUN | 0.198284 | 0.433702 | 0.593031 | 0.001697 | 0.001446 | 0.001292 |
| tuple_conversion.test | RUN | 0.403100 | 1.338072 | 1.861386 | 0.001684 | 0.001576 | 0.001523 |
| tuple_copy.test | RUN | 0.278207 | 0.792955 | 0.977600 | 0.001374 | 0.001507 | 0.001358 |
| tuple_element.test | RUN | 0.183560 | 0.408608 | 0.499182 | 0.001536 | 0.001135 | 0.001508 |
| tuple_make.test | RUN | 0.205497 | 0.479964 | 0.546960 | 0.001630 | 0.001532 | 0.001422 |
| tuple_misc.test | RUN | 0.250682 | 0.566051 | 0.707949 | 0.001794 | 0.001672 | 0.001707 |
| tuple_mutate.test | RUN | 0.179949 | 0.381666 | 0.468872 | 0.001721 | 0.001475 | 0.001692 |
| tuple_nest.test | RUN | 0.679141 | 2.823472 | 3.424818 | 0.001660 | 0.001368 | 0.001655 |
| tuple_hash.test | RUN | 0.261038 | 0.787522 | 0.730272 | 0.001796 | 0.001266 | 0.001479 |
| tuple_tie.test | RUN | 0.188067 | 0.426325 | 0.515986 | 0.001671 | 0.001617 | 0.001594 |
| tuple_traits__maybe_variadic.test | RUN | 0.202915 | 0.493665 | 0.544564 | 0.001709 | 0.001414 | 0.001432 |
| tuple_traits__no_variadic.test | RUN | 0.224625 | 0.518833 | 0.602432 | 0.001677 | 0.001660 | 0.001763 |
| transform_view.test | RUN | 0.306852 | 0.853860 | 0.964249 | 0.001462 | 0.001431 | 0.001545 |
| identity_view.test | RUN | 0.285930 | 0.814011 | 0.893442 | 0.001589 | 0.001613 | 0.001830 |
| vector_comparison.test | RUN | 0.178906 | 0.432549 | 0.517950 | 0.001408 | 0.001539 | 0.001674 |
| vector_construction.test | RUN | 0.188615 | 0.399529 | 0.545153 | 0.001567 | 0.001494 | 0.001609 |
| vector_conversion.test | RUN | 0.476115 | 1.787231 | 2.328979 | 0.001764 | 0.001516 | 0.001678 |
| vector_copy.test | RUN | 0.273247 | 0.772757 | 0.932451 | 0.001624 | 0.001586 | 0.001484 |
| vector_iterator.test | RUN | 0.180024 | 0.418981 | 0.497333 | 0.001626 | 0.001581 | 0.001478 |
| vector_make.test | RUN | 0.195542 | 0.433292 | 0.530723 | 0.001252 | 0.001340 | 0.001723 |
| vector_misc.test | RUN | 0.235906 | 0.562637 | 0.641766 | 0.001370 | 0.001463 | 0.001631 |
| vector_move.test | RUN | 0.186800 | 0.436203 | 0.511770 | 0.001472 | 0.001302 | 0.001694 |
| vector_mutate.test | RUN | 0.169919 | 0.357698 | 0.478930 | 0.001477 | 0.001467 | 0.001540 |
| vector_n.test | RUN | 0.209200 | 0.455145 | 0.605021 | 0.001863 | 0.001656 | 0.001739 |
| vector_nest.test | RUN | 0.674548 | 2.972769 | 3.486264 | 0.001512 | 0.001529 | 0.001298 |
| vector_hash.test | RUN | 0.246562 | 0.755322 | 0.684511 | 0.001509 | 0.002593 | 0.001836 |
| vector_tie.test | RUN | 0.178763 | 0.398388 | 0.512934 | 0.001684 | 0.001590 | 0.001590 |
| vector_traits__maybe_variadic.test | RUN | 0.185418 | 0.534065 | 0.484085 | 0.001759 | 0.001582 | 0.001707 |
| vector_traits__no_variadic.test | RUN | 0.200872 | 0.537504 | 0.552143 | 0.001626 | 0.001716 | 0.001321 |
| vector_value_at.test | RUN | 0.176202 | 0.361493 | 0.451748 | 0.001387 | 0.001431 | 0.001337 |
| zip_view.test | RUN | 0.345603 | 0.796669 | 1.182742 | 0.001678 | 0.001413 | 0.001724 |
| zip_view2.test | RUN | 0.264492 | 0.654775 | 0.877516 | 0.001599 | 0.001518 | 0.001523 |
| zip_view_ignore.test | RUN | 0.249208 | 0.651074 | 0.795438 | 0.001415 | 0.001574 | 0.001622 |
| repetitive_view.test | RUN | 0.430694 | 1.184409 | 1.576955 | 0.001630 | 0.001542 | 0.001411 |
| deduce_sequence.test | RUN | 0.207224 | 0.489990 | 0.666567 | 0.001436 | 0.001642 | 0.001619 |
| adapt_adt_named.test | RUN | 0.254746 | 0.686049 | 0.771312 | 0.001463 | 0.001689 | 0.001777 |
| adapt_adt_named_empty.test | RUN | 0.217939 | 0.548907 | 0.656412 | 0.001539 | 0.001712 | 0.001726 |
| adapt_adt.test | RUN | 0.280266 | 0.917106 | 0.934426 | 0.001689 | 0.001681 | 0.001639 |
| adapt_adt_empty.test | RUN | 0.215168 | 0.570038 | 0.641116 | 0.001476 | 0.001798 | 0.001632 |
| adapt_assoc_adt_named.test | RUN | 0.274985 | 0.731957 | 0.846315 | 0.001418 | 0.001718 | 0.001690 |
| adapt_assoc_adt_named_empty.test | RUN | 0.220595 | 0.551371 | 0.631626 | 0.001587 | 0.001706 | 0.001460 |
| adapt_assoc_adt.test | RUN | 0.285745 | 0.740061 | 0.877917 | 0.001638 | 0.001435 | 0.001799 |
| adapt_assoc_adt_empty.test | RUN | 0.215818 | 0.543018 | 0.661002 | 0.001373 | 0.001566 | 0.001711 |
| adapt_assoc_struct_named.test | RUN | 0.283503 | 0.706487 | 0.838000 | 0.001431 | 0.001528 | 0.001441 |
| adapt_assoc_struct_named_empty.test | RUN | 0.225820 | 0.556081 | 0.642351 | 0.001481 | 0.001583 | 0.001540 |
| adapt_assoc_struct.test | RUN | 0.252188 | 0.679677 | 0.778388 | 0.001558 | 0.001775 | 0.001508 |
| adapt_assoc_struct_empty.test | RUN | 0.215018 | 0.562007 | 0.636647 | 0.001616 | 0.001600 | 0.001820 |
| adapt_assoc_tpl_adt.test | RUN | 0.302578 | 0.791805 | 0.912918 | 0.001642 | 0.001679 | 0.001401 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.228904 | 0.577729 | 0.644018 | 0.001798 | 0.001684 | 0.001743 |
| adapt_assoc_tpl_struct.test | RUN | 0.243306 | 0.678708 | 0.766783 | 0.001601 | 0.001472 | 0.001777 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.217717 | 0.590157 | 0.637561 | 0.001679 | 0.001346 | 0.001357 |
| adapt_struct_named.test | RUN | 0.253183 | 0.734149 | 0.754511 | 0.001633 | 0.001641 | 0.001683 |
| adapt_struct_named_empty.test | RUN | 0.222556 | 0.607855 | 0.642520 | 0.001426 | 0.001498 | 0.001543 |
| adapt_struct.test | RUN | 0.270514 | 0.763329 | 0.878179 | 0.001456 | 0.001766 | 0.001659 |
| adapt_struct_empty.test | RUN | 0.217806 | 0.560436 | 0.629115 | 0.001456 | 0.001602 | 0.001666 |
| adapt_tpl_adt.test | RUN | 0.286286 | 0.887694 | 0.913141 | 0.001514 | 0.001504 | 0.001442 |
| adapt_tpl_adt_empty.test | RUN | 0.224664 | 0.565600 | 0.646121 | 0.001690 | 0.001739 | 0.001433 |
| adapt_tpl_struct.test | RUN | 0.236477 | 0.665320 | 0.700843 | 0.001661 | 0.001341 | 0.001475 |
| adapt_tpl_struct_empty.test | RUN | 0.221795 | 0.570438 | 0.658277 | 0.001415 | 0.001540 | 0.001736 |
| adt_attribute_proxy.test | RUN | 0.247897 | 0.544395 | 0.654885 | 0.001681 | 0.001698 | 0.001626 |
| define_struct.test | RUN | 0.296140 | 0.777608 | 0.881109 | 0.001904 | 0.001596 | 0.001742 |
| define_struct_empty.test | RUN | 0.262417 | 0.627385 | 0.714524 | 0.001580 | 0.001501 | 0.001730 |
| define_struct_move.test | RUN | 0.171546 | 0.363543 | 0.433998 | 0.001585 | 0.001657 | 0.001343 |
| define_struct_inline.test | RUN | 0.318766 | 0.922274 | 1.009986 | 0.001725 | 0.001423 | 0.001790 |
| define_struct_inline_empty.test | RUN | 0.271023 | 0.625182 | 0.739613 | 0.001382 | 0.001754 | 0.001682 |
| define_struct_inline_move.test | RUN | 0.172363 | 0.378636 | 0.441418 | 0.001456 | 0.001446 | 0.001607 |
| define_assoc_struct.test | RUN | 0.292231 | 0.737484 | 0.849486 | 0.001720 | 0.001620 | 0.001690 |
| define_assoc_struct_empty.test | RUN | 0.262654 | 0.624365 | 0.750308 | 0.001466 | 0.001622 | 0.001698 |
| define_assoc_struct_move.test | RUN | 0.166951 | 0.358152 | 0.423164 | 0.001635 | 0.001717 | 0.001709 |
| define_tpl_struct.test | RUN | 0.283280 | 0.733450 | 0.856938 | 0.001700 | 0.001722 | 0.001644 |
| define_tpl_struct_empty.test | RUN | 0.269393 | 0.639010 | 0.757563 | 0.001691 | 0.001552 | 0.001442 |
| define_tpl_struct_move.test | RUN | 0.176331 | 0.370688 | 0.465901 | 0.001722 | 0.001595 | 0.001420 |
| define_tpl_struct_inline.test | RUN | 0.296735 | 0.841373 | 0.978588 | 0.001702 | 0.001605 | 0.001604 |
| define_tpl_struct_inline_empty.test | RUN | 0.264682 | 0.636210 | 0.743416 | 0.001460 | 0.001341 | 0.001708 |
| define_tpl_struct_inline_move.test | RUN | 0.170812 | 0.361481 | 0.470324 | 0.001378 | 0.001379 | 0.001323 |
| define_assoc_tpl_struct.test | RUN | 0.282338 | 0.749507 | 0.901722 | 0.001695 | 0.001710 | 0.001717 |
| define_assoc_tpl_struct_empty.test | RUN | 0.272498 | 0.638419 | 0.756643 | 0.001130 | 0.001615 | 0.001621 |
| define_assoc_tpl_struct_move.test | RUN | 0.169762 | 0.361423 | 0.436096 | 0.001877 | 0.001619 | 0.001657 |
| std_tuple.test | RUN | 0.182362 | 0.401496 | 0.511800 | 0.001504 | 0.001427 | 0.001345 |
| std_tuple_iterator.test | RUN | 0.180905 | 0.416739 | 0.495350 | 0.001548 | 0.001617 | 0.001768 |
| ref_vector.test | RUN | 0.200776 | 0.425917 | 0.520689 | 0.001754 | 0.001568 | 0.001515 |
| flatten_view.test | RUN | 0.217273 | 0.520013 | 0.648352 | 0.001756 | 0.001676 | 0.001440 |
| github-159.test | COMPILE | 0.094002 | 0.200373 | 0.244769 | — | — | — |
| github-176.test | RUN | 0.203706 | 0.473913 | 0.528958 | 0.001744 | 0.001746 | 0.001759 |
| size.test | COMPILE | 0.173964 | 0.327508 | 0.410745 | — | — | — |
| fused.test | RUN | 0.231288 | 0.500345 | 0.613389 | 0.001606 | 0.001668 | 0.001733 |
| fused_function_object.test | RUN | 0.180213 | 0.385458 | 0.457097 | 0.001512 | 0.001400 | 0.001723 |
| fused_procedure.test | RUN | 0.229860 | 0.492360 | 0.601005 | 0.001765 | 0.001586 | 0.001530 |
| unfused.test | RUN | 0.185268 | 0.386983 | 0.503985 | 0.001497 | 0.001633 | 0.001698 |
| unfused_typed.test | RUN | 0.191376 | 0.413984 | 0.505904 | 0.001274 | 0.001484 | 0.001759 |
| make_fused.test | RUN | 0.232051 | 0.504093 | 0.610734 | 0.001557 | 0.001556 | 0.001519 |
| make_fused_function_object.test | RUN | 0.178693 | 0.392310 | 0.463364 | 0.001518 | 0.001515 | 0.001358 |
| make_fused_procedure.test | RUN | 0.226313 | 0.517847 | 0.589729 | 0.001689 | 0.001531 | 0.001663 |
| make_unfused.test | RUN | 0.181930 | 0.419407 | 0.492626 | 0.001774 | 0.001650 | 0.001716 |
| invoke.test | RUN | 0.454672 | 1.365265 | 1.693969 | 0.001541 | 0.001260 | 0.001637 |
| invoke_function_object.test | RUN | 0.224022 | 0.491826 | 0.610719 | 0.001740 | 0.001674 | 0.001783 |
| invoke_procedure.test | RUN | 0.366080 | 1.013082 | 1.266449 | 0.001466 | 0.001470 | 0.001769 |
| swap.test | RUN | 0.276098 | 0.651760 | 0.800979 | 0.001649 | 0.001664 | 0.001804 |
| is_sequence.test | COMPILE | 0.045816 | 0.094700 | 0.107640 | — | — | — |
| is_view.test | COMPILE | 0.046036 | 0.094699 | 0.107053 | — | — | — |
| pair_deque.test | COMPILE | 0.099817 | 0.213221 | 0.260072 | — | — | — |
| pair_list.test | COMPILE | 0.098474 | 0.200718 | 0.230943 | — | — | — |
| pair_map.test | COMPILE | 0.098547 | 0.205897 | 0.252581 | — | — | — |
| pair_set.test | COMPILE | 0.101497 | 0.206146 | 0.254854 | — | — | — |
| pair_vector.test | COMPILE | 0.098130 | 0.202088 | 0.240832 | — | — | — |
| pair_nest.test | COMPILE | 0.044912 | 0.086766 | 0.098146 | — | — | — |
| index_sequence.test | COMPILE | 0.035457 | 0.059781 | 0.077813 | — | — | — |
| and.test | COMPILE | 0.028713 | 0.047354 | 0.058138 | — | — | — |
| tag_of.test | COMPILE | 0.044767 | 0.090372 | 0.102347 | — | — | — |
| unused.test | COMPILE | 0.025986 | 0.059791 | 0.062778 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.044793 | 0.089624 | 0.104530 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.031087 | 0.074643 | 0.093053 | — | — | — |
| quick.test | RUN | 0.131389 | 0.274615 | 0.317323 | 0.000507 | 0.001143 | 0.001236 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.042× | 1.029×, 1.055× | 1.006× |
| clang | 0.987× | 1.003×, 0.972× | 1.019× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000949s | 0.000962s | 0.000900s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000922s | 0.000943s | 0.000885s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000925s | 0.000948s | 0.000902s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000902s | 0.000940s | 0.000912s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000905s | 0.000979s | 0.000911s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000909s | 0.000975s | 0.000889s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000916s | 0.000953s | 0.000886s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000915s | 0.000982s | 0.000875s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000913s | 0.000968s | 0.000895s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000923s | 0.000955s | 0.000884s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000925s | 0.000960s | 0.000892s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000934s | 0.000938s | 0.000880s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000915s | 0.000989s | 0.000879s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000906s | 0.000974s | 0.000901s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000923s | 0.001023s | 0.000891s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000905s | 0.000992s | 0.000884s | byte equality observed |
| adapt_struct.test | 10 | 0.000924s | 0.000986s | 0.000904s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000893s | 0.000982s | 0.000887s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000911s | 0.000975s | 0.000907s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000910s | 0.000946s | 0.000884s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000905s | 0.000984s | 0.000901s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000912s | 0.000957s | 0.000892s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000911s | 0.001008s | 0.000897s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000901s | 0.000965s | 0.000882s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000922s | 0.000945s | 0.000874s | byte equality observed |
| all.test | 10 | 0.000908s | 0.000963s | 0.000872s | byte equality observed |
| any.test | 10 | 0.000902s | 0.000950s | 0.000881s | byte equality observed |
| array.test | 10 | 0.000896s | 0.000985s | 0.000888s | byte equality observed |
| as_deque.test | 10 | 0.000910s | 0.000949s | 0.000891s | byte equality observed |
| as_list.test | 10 | 0.000933s | 0.001029s | 0.000919s | byte equality observed |
| as_map.test | 10 | 0.000916s | 0.001085s | 0.000915s | byte equality observed |
| as_map_assoc.test | 10 | 0.000905s | 0.001008s | 0.000904s | byte equality observed |
| as_set.test | 10 | 0.000937s | 0.001036s | 0.000928s | byte equality observed |
| as_vector.test | 10 | 0.000928s | 0.001012s | 0.000911s | byte equality observed |
| back_extended_deque.test | 10 | 0.000891s | 0.000950s | 0.000879s | byte equality observed |
| boost_array.test | 10 | 0.000915s | 0.001007s | 0.000868s | byte equality observed |
| boost_tuple.test | 10 | 0.000940s | 0.001008s | 0.000912s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000905s | 0.001009s | 0.000879s | byte equality observed |
| clear.test | 10 | 0.000930s | 0.001035s | 0.000881s | byte equality observed |
| cons.test | 10 | 0.000958s | 0.001008s | 0.000908s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000916s | 0.000974s | 0.000864s | byte equality observed |
| convert_deque.test | 10 | 0.000909s | 0.000952s | 0.000900s | byte equality observed |
| convert_list.test | 10 | 0.000920s | 0.000983s | 0.000876s | byte equality observed |
| convert_std_pair.test | 10 | 0.000907s | 0.000986s | 0.000880s | byte equality observed |
| convert_std_tuple.test | 9 | 0.000930s | 0.000974s | 0.000885s | byte equality observed |
| convert_vector.test | 9 | 0.000902s | 0.000989s | 0.000878s | byte equality observed |
| copy.test | 8 | 0.000914s | 0.000977s | 0.000878s | byte equality observed |
| count.test | 9 | 0.000917s | 0.000947s | 0.000870s | byte equality observed |
| count_if.test | 10 | 0.000914s | 0.000938s | 0.000869s | byte equality observed |
| deduce_sequence.test | 10 | 0.000931s | 0.000936s | 0.000892s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000924s | 0.000979s | 0.000900s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000932s | 0.000965s | 0.000894s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000918s | 0.000930s | 0.000871s | byte equality observed |
| define_assoc_tpl_struct.test | 9 | 0.000950s | 0.000968s | 0.000898s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000937s | 0.000968s | 0.000888s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000903s | 0.000949s | 0.000879s | byte equality observed |
| define_struct.test | 10 | 0.000929s | 0.000968s | 0.000874s | byte equality observed |
| define_struct_empty.test | 10 | 0.000929s | 0.000959s | 0.000880s | byte equality observed |
| define_struct_inline.test | 10 | 0.000940s | 0.000958s | 0.000898s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000934s | 0.000967s | 0.000893s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000915s | 0.000948s | 0.000871s | byte equality observed |
| define_struct_move.test | 10 | 0.000905s | 0.000961s | 0.000878s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000937s | 0.000962s | 0.000898s | byte equality observed |
| define_tpl_struct_empty.test | 9 | 0.000936s | 0.000952s | 0.000882s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000941s | 0.000978s | 0.000906s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000930s | 0.000959s | 0.000888s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000908s | 0.000960s | 0.000863s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000924s | 0.000954s | 0.000874s | byte equality observed |
| deque_comparison.test | 10 | 0.000901s | 0.000953s | 0.000865s | byte equality observed |
| deque_construction.test | 10 | 0.000912s | 0.000947s | 0.000870s | byte equality observed |
| deque_copy.test | 10 | 0.000932s | 0.000972s | 0.000871s | byte equality observed |
| deque_hash.test | 10 | 0.000932s | 0.000966s | 0.000889s | byte equality observed |
| deque_iterator.test | 10 | 0.000902s | 0.000927s | 0.000877s | byte equality observed |
| deque_make.test | 10 | 0.000919s | 0.000947s | 0.000883s | byte equality observed |
| deque_misc.test | 10 | 0.000911s | 0.000932s | 0.000861s | byte equality observed |
| deque_move.test | 10 | 0.000924s | 0.000971s | 0.000899s | byte equality observed |
| deque_mutate.test | 10 | 0.000896s | 0.000946s | 0.000904s | byte equality observed |
| deque_nest.test | 10 | 0.000896s | 0.000946s | 0.000869s | byte equality observed |
| deque_tie.test | 10 | 0.000906s | 0.000975s | 0.000891s | byte equality observed |
| deque_value_at.test | 10 | 0.000908s | 0.000942s | 0.000874s | byte equality observed |
| erase.test | 10 | 0.000929s | 0.000977s | 0.000901s | byte equality observed |
| erase_key.test | 10 | 0.000938s | 0.000982s | 0.000908s | byte equality observed |
| filter.test | 10 | 0.000932s | 0.000966s | 0.000890s | byte equality observed |
| filter_if.test | 10 | 0.000935s | 0.000979s | 0.000938s | byte equality observed |
| filter_view.test | 10 | 0.000929s | 0.000967s | 0.000916s | byte equality observed |
| find.test | 10 | 0.000937s | 0.000962s | 0.000913s | byte equality observed |
| find_if.test | 10 | 0.000945s | 0.000962s | 0.000899s | byte equality observed |
| flatten.test | 10 | 0.000930s | 0.000952s | 0.000902s | byte equality observed |
| flatten_view.test | 10 | 0.000916s | 0.000970s | 0.000882s | byte equality observed |
| fold.test | 10 | 0.000916s | 0.000980s | 0.000911s | byte equality observed |
| for_each.test | 10 | 0.000927s | 0.000985s | 0.000904s | byte equality observed |
| front_extended_deque.test | 10 | 0.000905s | 0.000962s | 0.000880s | byte equality observed |
| fused.test | 9 | 0.000898s | 0.000963s | 0.000894s | byte equality observed |
| fused_function_object.test | 10 | 0.000887s | 0.000963s | 0.000879s | byte equality observed |
| fused_procedure.test | 8 | 0.000907s | 0.000955s | 0.000898s | byte equality observed |
| github-176.test | 10 | 0.000919s | 0.000935s | 0.000910s | byte equality observed |
| hash.test | 10 | 0.000907s | 0.000967s | 0.000867s | byte equality observed |
| identity_view.test | 9 | 0.000937s | 0.000972s | 0.000905s | byte equality observed |
| insert.test | 10 | 0.000933s | 0.001005s | 0.000920s | byte equality observed |
| insert_range.test | 8 | 0.000959s | 0.000981s | 0.000909s | byte equality observed |
| invoke.test | 10 | 0.000921s | 0.000956s | 0.000900s | byte equality observed |
| invoke_function_object.test | 10 | 0.000902s | 0.000933s | 0.000881s | byte equality observed |
| invoke_procedure.test | 10 | 0.000897s | 0.000929s | 0.000879s | byte equality observed |
| io.test | 3 | 0.001063s | 0.001107s | 0.001004s | byte equality observed |
| iter_fold.test | 10 | 0.000946s | 0.000962s | 0.000926s | byte equality observed |
| iterator_range.test | 10 | 0.000965s | 0.000971s | 0.000908s | byte equality observed |
| join.test | 8 | 0.000907s | 0.000919s | 0.000875s | byte equality observed |
| joint_view.test | 10 | 0.000955s | 0.001017s | 0.000930s | byte equality observed |
| list_comparison.test | 10 | 0.000890s | 0.000929s | 0.000869s | byte equality observed |
| list_construction.test | 10 | 0.000897s | 0.000935s | 0.000866s | byte equality observed |
| list_copy.test | 10 | 0.000908s | 0.000936s | 0.000877s | byte equality observed |
| list_hash.test | 10 | 0.000908s | 0.000918s | 0.000865s | byte equality observed |
| list_iterator.test | 10 | 0.000899s | 0.000921s | 0.000867s | byte equality observed |
| list_make.test | 10 | 0.000928s | 0.000936s | 0.000882s | byte equality observed |
| list_misc.test | 10 | 0.000932s | 0.000935s | 0.000863s | byte equality observed |
| list_mutate.test | 10 | 0.000911s | 0.000956s | 0.000902s | byte equality observed |
| list_nest.test | 10 | 0.000911s | 0.000937s | 0.000883s | byte equality observed |
| list_tie.test | 10 | 0.000911s | 0.000922s | 0.000861s | byte equality observed |
| list_value_at.test | 10 | 0.000905s | 0.000938s | 0.000874s | byte equality observed |
| make_fused.test | 10 | 0.000908s | 0.000969s | 0.000873s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000909s | 0.000926s | 0.000877s | byte equality observed |
| make_fused_procedure.test | 9 | 0.000901s | 0.000942s | 0.000877s | byte equality observed |
| make_list.test | 10 | 0.000902s | 0.000923s | 0.000876s | byte equality observed |
| make_unfused.test | 10 | 0.000909s | 0.000923s | 0.000870s | byte equality observed |
| make_vector.test | 10 | 0.000902s | 0.000929s | 0.000884s | byte equality observed |
| map.test | 10 | 0.000957s | 0.000972s | 0.000906s | byte equality observed |
| map_comparison.test | 10 | 0.000897s | 0.000932s | 0.000872s | byte equality observed |
| map_construction.test | 10 | 0.000910s | 0.000965s | 0.000882s | byte equality observed |
| map_copy.test | 10 | 0.000915s | 0.000947s | 0.000867s | byte equality observed |
| map_misc.test | 10 | 0.000903s | 0.000945s | 0.000872s | byte equality observed |
| map_move.test | 10 | 0.000924s | 0.000972s | 0.000900s | byte equality observed |
| map_mutate.test | 10 | 0.000905s | 0.000951s | 0.000882s | byte equality observed |
| map_tie.test | 10 | 0.000915s | 0.000944s | 0.000883s | byte equality observed |
| move.test | 8 | 0.000898s | 0.000955s | 0.000864s | byte equality observed |
| nil.test | 10 | 0.000884s | 0.000945s | 0.000876s | byte equality observed |
| none.test | 10 | 0.000914s | 0.000947s | 0.000881s | byte equality observed |
| nview.test | 10 | 0.000915s | 0.000946s | 0.000875s | byte equality observed |
| pop_back.test | 10 | 0.000950s | 0.001007s | 0.000913s | byte equality observed |
| pop_front.test | 10 | 0.000939s | 0.001007s | 0.000889s | byte equality observed |
| push_back.test | 10 | 0.000946s | 0.001046s | 0.000906s | byte equality observed |
| push_front.test | 10 | 0.000945s | 0.000991s | 0.000893s | byte equality observed |
| quick.test | 10 | 0.000434s | 0.000925s | 0.000858s | byte equality observed |
| ref_vector.test | 10 | 0.000911s | 0.000963s | 0.000865s | byte equality observed |
| remove.test | 10 | 0.000939s | 0.001020s | 0.000892s | byte equality observed |
| remove_if.test | 10 | 0.000939s | 0.000971s | 0.000899s | byte equality observed |
| repetitive_view.test | 10 | 0.000912s | 0.000963s | 0.000858s | byte equality observed |
| replace.test | 10 | 0.000935s | 0.000971s | 0.000888s | byte equality observed |
| replace_if.test | 10 | 0.000941s | 0.000990s | 0.000900s | byte equality observed |
| reverse.test | 10 | 0.000939s | 0.001042s | 0.000891s | byte equality observed |
| reverse_fold.test | 10 | 0.000921s | 0.000984s | 0.000893s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000920s | 0.001024s | 0.000871s | byte equality observed |
| reverse_view.test | 10 | 0.000915s | 0.001076s | 0.000870s | byte equality observed |
| segmented_find.test | 10 | 0.000900s | 0.000931s | 0.000850s | byte equality observed |
| segmented_find_if.test | 10 | 0.000891s | 0.000934s | 0.000879s | byte equality observed |
| segmented_fold.test | 10 | 0.000921s | 0.000972s | 0.000916s | byte equality observed |
| segmented_for_each.test | 10 | 0.000947s | 0.000969s | 0.000908s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000966s | 0.000991s | 0.000918s | byte equality observed |
| set.test | 10 | 0.000954s | 0.000989s | 0.000889s | byte equality observed |
| single_view.test | 10 | 0.000936s | 0.000980s | 0.000903s | byte equality observed |
| std_array.test | 10 | 0.000900s | 0.000974s | 0.000869s | byte equality observed |
| std_pair.test | 10 | 0.000925s | 0.001001s | 0.000889s | byte equality observed |
| std_tuple.test | 10 | 0.000898s | 0.000971s | 0.000879s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000908s | 0.000947s | 0.000864s | byte equality observed |
| swap.test | 10 | 0.000913s | 0.000943s | 0.000862s | byte equality observed |
| transform.test | 10 | 0.000919s | 0.000993s | 0.000899s | byte equality observed |
| transform_view.test | 10 | 0.000931s | 0.000989s | 0.000928s | byte equality observed |
| tuple_comparison.test | 10 | 0.000897s | 0.000954s | 0.000872s | byte equality observed |
| tuple_construction.test | 10 | 0.000938s | 0.000933s | 0.000858s | byte equality observed |
| tuple_conversion.test | 10 | 0.000919s | 0.000934s | 0.000880s | byte equality observed |
| tuple_copy.test | 10 | 0.000924s | 0.000939s | 0.000866s | byte equality observed |
| tuple_element.test | 10 | 0.000939s | 0.000948s | 0.000891s | byte equality observed |
| tuple_hash.test | 10 | 0.000936s | 0.000934s | 0.000878s | byte equality observed |
| tuple_make.test | 10 | 0.000914s | 0.000929s | 0.000889s | byte equality observed |
| tuple_misc.test | 10 | 0.000911s | 0.000949s | 0.000884s | byte equality observed |
| tuple_mutate.test | 10 | 0.000918s | 0.000942s | 0.000895s | byte equality observed |
| tuple_nest.test | 10 | 0.000923s | 0.000935s | 0.000867s | byte equality observed |
| tuple_tie.test | 10 | 0.000907s | 0.000941s | 0.000879s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000895s | 0.000954s | 0.000869s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000906s | 0.000926s | 0.000902s | byte equality observed |
| unfused.test | 10 | 0.000898s | 0.000975s | 0.000867s | byte equality observed |
| unfused_typed.test | 10 | 0.000909s | 0.000958s | 0.000895s | byte equality observed |
| vector_comparison.test | 10 | 0.000900s | 0.000955s | 0.000880s | byte equality observed |
| vector_construction.test | 10 | 0.000924s | 0.000946s | 0.000879s | byte equality observed |
| vector_conversion.test | 10 | 0.000910s | 0.000980s | 0.000886s | byte equality observed |
| vector_copy.test | 10 | 0.000921s | 0.000952s | 0.000872s | byte equality observed |
| vector_hash.test | 10 | 0.000911s | 0.000977s | 0.000876s | byte equality observed |
| vector_iterator.test | 10 | 0.000921s | 0.000955s | 0.000874s | byte equality observed |
| vector_make.test | 10 | 0.000934s | 0.000958s | 0.000862s | byte equality observed |
| vector_misc.test | 10 | 0.000901s | 0.000947s | 0.000868s | byte equality observed |
| vector_move.test | 10 | 0.000926s | 0.000961s | 0.000879s | byte equality observed |
| vector_mutate.test | 10 | 0.000892s | 0.000952s | 0.000888s | byte equality observed |
| vector_n.test | 10 | 0.000917s | 0.000969s | 0.000902s | byte equality observed |
| vector_nest.test | 10 | 0.000910s | 0.000928s | 0.000883s | byte equality observed |
| vector_tie.test | 10 | 0.000914s | 0.000935s | 0.000871s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000913s | 0.000941s | 0.000873s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000912s | 0.000947s | 0.000880s | byte equality observed |
| vector_value_at.test | 10 | 0.000901s | 0.000939s | 0.000889s | byte equality observed |
| zip.test | 10 | 0.000919s | 0.000956s | 0.000876s | byte equality observed |
| zip2.test | 10 | 0.000910s | 0.000947s | 0.000871s | byte equality observed |
| zip_ignore.test | 10 | 0.000911s | 0.000921s | 0.000881s | byte equality observed |
| zip_view.test | 10 | 0.000888s | 0.000943s | 0.000886s | byte equality observed |
| zip_view2.test | 10 | 0.000897s | 0.000957s | 0.000895s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000901s | 0.000946s | 0.000861s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
