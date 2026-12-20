# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.361078 | 0.851040 | 1.040609 | 0.001384 | 0.001351 | 0.001444 |
| any.test | RUN | 0.349315 | 0.797277 | 1.002770 | 0.001401 | 0.001557 | 0.001379 |
| clear.test | RUN | 0.257331 | 0.749237 | 0.823780 | 0.001386 | 0.001385 | 0.001613 |
| copy.test | RUN | 0.218677 | 0.552184 | 0.667887 | 0.001388 | 0.001658 | 0.001469 |
| count.test | RUN | 0.245788 | 0.616486 | 0.740463 | 0.001528 | 0.001466 | 0.001450 |
| count_if.test | RUN | 0.226934 | 0.571273 | 0.680559 | 0.001386 | 0.001421 | 0.001534 |
| erase.test | RUN | 0.328143 | 1.009551 | 1.115298 | 0.001360 | 0.001615 | 0.001419 |
| erase_key.test | RUN | 0.320205 | 0.998696 | 1.060077 | 0.001331 | 0.001446 | 0.001386 |
| filter.test | RUN | 0.289895 | 0.848786 | 0.964064 | 0.001533 | 0.001567 | 0.001413 |
| filter_if.test | RUN | 0.318947 | 0.992593 | 1.122691 | 0.001305 | 0.001442 | 0.001649 |
| find.test | RUN | 0.278872 | 0.677410 | 0.860990 | 0.001534 | 0.001512 | 0.001456 |
| find_if.test | RUN | 0.267453 | 0.628631 | 0.783249 | 0.001467 | 0.001413 | 0.001481 |
| fold.test | RUN | 0.291521 | 0.769072 | 0.973308 | 0.001437 | 0.001623 | 0.001423 |
| for_each.test | RUN | 0.263515 | 0.717312 | 0.833817 | 0.001478 | 0.001571 | 0.001462 |
| insert.test | RUN | 0.388024 | 1.249779 | 1.360656 | 0.001449 | 0.001666 | 0.001512 |
| insert_range.test | RUN | 0.384772 | 1.255504 | 1.354707 | 0.001535 | 0.001492 | 0.001335 |
| iter_fold.test | RUN | 0.425919 | 1.186210 | 1.589915 | 0.001426 | 0.001563 | 0.001574 |
| move.test | RUN | 0.221931 | 0.568647 | 0.696777 | 0.001474 | 0.001492 | 0.001281 |
| none.test | RUN | 0.349828 | 0.816652 | 1.023927 | 0.001462 | 0.001528 | 0.001460 |
| pop_back.test | RUN | 0.355426 | 1.099160 | 1.202690 | 0.001321 | 0.001478 | 0.001520 |
| pop_front.test | RUN | 0.300609 | 0.893016 | 0.970585 | 0.001805 | 0.001540 | 0.001348 |
| push_back.test | RUN | 0.378296 | 1.234692 | 1.310008 | 0.001492 | 0.001651 | 0.001397 |
| push_front.test | RUN | 0.334271 | 1.030156 | 1.114628 | 0.001329 | 0.001499 | 0.001427 |
| remove.test | RUN | 0.362170 | 1.154453 | 1.334016 | 0.001312 | 0.001552 | 0.001303 |
| remove_if.test | RUN | 0.316217 | 0.984993 | 1.139471 | 0.001384 | 0.001481 | 0.001501 |
| replace.test | RUN | 0.302730 | 0.946708 | 1.041123 | 0.001457 | 0.001535 | 0.001503 |
| replace_if.test | RUN | 0.324081 | 0.938539 | 1.038740 | 0.001616 | 0.001550 | 0.001558 |
| reverse_fold.test | RUN | 0.471220 | 1.299981 | 1.744886 | 0.001479 | 0.001346 | 0.001522 |
| reverse_iter_fold.test | RUN | 0.485217 | 1.342851 | 1.832639 | 0.001488 | 0.001366 | 0.001438 |
| reverse.test | RUN | 0.318392 | 0.978868 | 1.069113 | 0.001580 | 0.001437 | 0.001520 |
| segmented_for_each.test | RUN | 0.523589 | 1.818820 | 2.170094 | 0.001462 | 0.001503 | 0.001413 |
| segmented_find.test | RUN | 0.324466 | 0.994893 | 1.201511 | 0.001648 | 0.001547 | 0.001049 |
| segmented_find_if.test | RUN | 0.331639 | 0.989275 | 1.229189 | 0.001474 | 0.001405 | 0.001521 |
| segmented_fold.test | RUN | 0.423510 | 1.281407 | 1.563682 | 0.001538 | 0.001564 | 0.001493 |
| transform.test | RUN | 0.328094 | 1.032223 | 1.143259 | 0.001559 | 0.001603 | 0.001473 |
| join.test | RUN | 0.247290 | 0.631073 | 0.774693 | 0.001526 | 0.001520 | 0.001410 |
| zip.test | RUN | 0.409743 | 1.157985 | 1.482026 | 0.001305 | 0.001491 | 0.001502 |
| zip2.test | RUN | 0.402581 | 1.143681 | 1.398895 | 0.001441 | 0.001524 | 0.001580 |
| zip_ignore.test | RUN | 0.304516 | 0.794566 | 0.942831 | 0.001422 | 0.001539 | 0.001346 |
| flatten.test | RUN | 0.294245 | 0.892759 | 1.002387 | 0.001474 | 0.001512 | 0.001385 |
| ticket-5490.test | COMPILE | 0.157437 | 0.385855 | 0.444439 | — | — | — |
| as_deque.test | RUN | 0.298563 | 0.809546 | 1.011877 | 0.001284 | 0.001582 | 0.001534 |
| as_list.test | RUN | 0.342370 | 1.022667 | 1.132228 | 0.001590 | 0.001484 | 0.001489 |
| as_map.test | RUN | 0.331425 | 0.988666 | 1.127542 | 0.001348 | 0.001301 | 0.001558 |
| as_map_assoc.test | RUN | 0.328462 | 0.920227 | 1.071176 | 0.001282 | 0.001619 | 0.001551 |
| as_set.test | RUN | 0.364600 | 1.157802 | 1.322448 | 0.001364 | 0.001358 | 0.001478 |
| as_vector.test | RUN | 0.328210 | 1.039630 | 1.168624 | 0.001222 | 0.001426 | 0.001545 |
| boost_tuple.test | RUN | 0.338721 | 1.018962 | 1.154237 | 0.001252 | 0.001385 | 0.001500 |
| boost_tuple_iterator.test | RUN | 0.226790 | 0.605704 | 0.705586 | 0.001353 | 0.001418 | 0.001504 |
| cons.test | RUN | 0.426615 | 1.144756 | 1.354939 | 0.001313 | 0.001478 | 0.001589 |
| convert_boost_tuple.test | RUN | 0.268016 | 0.878844 | 0.891911 | 0.001455 | 0.001476 | 0.001476 |
| convert_deque.test | RUN | 0.267013 | 0.864633 | 0.890271 | 0.001277 | 0.001248 | 0.001468 |
| convert_list.test | RUN | 0.263673 | 0.891051 | 0.905739 | 0.001320 | 0.001422 | 0.001415 |
| convert_std_pair.test | RUN | 0.280566 | 0.890039 | 0.903744 | 0.001299 | 0.001562 | 0.001399 |
| convert_std_tuple.test | RUN | 0.264831 | 0.875734 | 0.872745 | 0.001411 | 0.001508 | 0.001499 |
| convert_vector.test | RUN | 0.271039 | 0.867977 | 0.894916 | 0.001395 | 0.001469 | 0.001533 |
| filter_view.test | RUN | 0.321463 | 0.924490 | 1.038021 | 0.001558 | 0.001485 | 0.001518 |
| hash.test | RUN | 0.338164 | 0.833478 | 1.016458 | 0.001465 | 0.001675 | 0.001443 |
| io.test | RUN | 0.360983 | 1.187106 | 1.225261 | 0.001426 | 0.001751 | 0.001602 |
| iterator_range.test | RUN | 0.315676 | 0.886864 | 0.997027 | 0.001369 | 0.001629 | 0.001491 |
| joint_view.test | RUN | 0.423745 | 1.473750 | 1.525724 | 0.001556 | 0.001450 | 0.001534 |
| list_comparison.test | RUN | 0.237194 | 0.604160 | 0.729662 | 0.001437 | 0.001559 | 0.001518 |
| list_construction.test | RUN | 0.227740 | 0.595477 | 0.732335 | 0.001376 | 0.001575 | 0.001342 |
| list_copy.test | RUN | 0.351201 | 1.096497 | 1.247958 | 0.001401 | 0.001580 | 0.001556 |
| list_iterator.test | RUN | 0.226851 | 0.593382 | 0.704527 | 0.001288 | 0.001601 | 0.001502 |
| list_hash.test | RUN | 0.309638 | 1.231503 | 1.014506 | 0.001406 | 0.001579 | 0.001327 |
| list_make.test | RUN | 0.245865 | 0.670275 | 0.783251 | 0.001480 | 0.001518 | 0.001323 |
| list_misc.test | RUN | 0.305776 | 0.770320 | 0.943979 | 0.001356 | 0.001590 | 0.001374 |
| list_mutate.test | RUN | 0.215357 | 0.534366 | 0.640556 | 0.001332 | 0.001495 | 0.001301 |
| list_nest.test | RUN | 0.425300 | 1.492985 | 1.746272 | 0.001351 | 0.001453 | 0.001367 |
| list_tie.test | RUN | 0.235714 | 0.591372 | 0.717265 | 0.001409 | 0.001451 | 0.001448 |
| list_value_at.test | RUN | 0.222471 | 0.564923 | 0.660981 | 0.001443 | 0.001495 | 0.001397 |
| deque_comparison.test | RUN | 0.232291 | 0.629704 | 0.719674 | 0.001337 | 0.001540 | 0.001533 |
| deque_construction.test | RUN | 0.233087 | 0.596905 | 0.759449 | 0.001474 | 0.001594 | 0.001441 |
| deque_copy.test | RUN | 0.333018 | 1.014833 | 1.154675 | 0.001261 | 0.001330 | 0.001472 |
| deque_iterator.test | RUN | 0.225930 | 0.630179 | 0.717723 | 0.001399 | 0.001508 | 0.001488 |
| deque_hash.test | RUN | 0.312837 | 1.158418 | 1.004052 | 0.001376 | 0.001674 | 0.001515 |
| deque_is_constructible.test | COMPILE | 0.120631 | 0.271303 | 0.326892 | — | — | — |
| deque_make.test | RUN | 0.237328 | 0.632876 | 0.745935 | 0.001688 | 0.001525 | 0.001485 |
| deque_misc.test | RUN | 0.300109 | 0.764338 | 0.931505 | 0.001240 | 0.001469 | 0.001517 |
| deque_move.test | RUN | 0.232749 | 0.664427 | 0.727223 | 0.001364 | 0.001161 | 0.001392 |
| deque_mutate.test | RUN | 0.214026 | 0.520292 | 0.640689 | 0.001498 | 0.001592 | 0.001536 |
| deque_nest.test | RUN | 0.630213 | 2.378187 | 2.744660 | 0.001450 | 0.001464 | 0.001420 |
| deque_tie.test | RUN | 0.223786 | 0.575607 | 0.685190 | 0.001462 | 0.001464 | 0.001486 |
| deque_value_at.test | RUN | 0.220105 | 0.544058 | 0.645062 | 0.001308 | 0.001436 | 0.001329 |
| front_extended_deque.test | RUN | 0.309611 | 0.787870 | 0.976426 | 0.001404 | 0.001523 | 0.001605 |
| back_extended_deque.test | RUN | 0.314218 | 0.799847 | 0.971072 | 0.001437 | 0.001510 | 0.001391 |
| make_list.test | RUN | 0.243931 | 0.659928 | 0.790055 | 0.001315 | 0.001400 | 0.001493 |
| make_vector.test | RUN | 0.245527 | 0.648958 | 0.730652 | 0.001413 | 0.001476 | 0.001432 |
| map.test | RUN | 0.352024 | 0.989627 | 1.097994 | 0.001538 | 0.001588 | 0.001635 |
| map_comparison.test | RUN | 0.233854 | 0.640022 | 0.733218 | 0.001392 | 0.001451 | 0.001445 |
| map_construction.test | RUN | 0.233582 | 0.605664 | 0.723203 | 0.001422 | 0.001516 | 0.001427 |
| map_copy.test | RUN | 0.280973 | 0.791423 | 0.907262 | 0.001414 | 0.001653 | 0.001537 |
| map_misc.test | RUN | 0.302671 | 0.797898 | 0.914198 | 0.001307 | 0.001525 | 0.001374 |
| map_move.test | RUN | 0.238963 | 0.662435 | 0.734809 | 0.001524 | 0.001480 | 0.001270 |
| map_mutate.test | RUN | 0.215181 | 0.541497 | 0.634889 | 0.001398 | 0.001397 | 0.001124 |
| map_tie.test | RUN | 0.222274 | 0.521694 | 0.637060 | 0.001356 | 0.001492 | 0.001498 |
| nil.test | RUN | 0.159008 | 0.371218 | 0.456123 | 0.001588 | 0.001670 | 0.001557 |
| nview.test | RUN | 0.314531 | 0.785165 | 0.931393 | 0.001393 | 0.001546 | 0.001525 |
| reverse_view.test | RUN | 0.429665 | 1.296674 | 1.393906 | 0.001433 | 0.001616 | 0.001565 |
| segmented_iterator_range.test | RUN | 0.468348 | 1.508567 | 1.732936 | 0.001507 | 0.001642 | 0.001572 |
| set.test | RUN | 0.301023 | 0.862906 | 0.981734 | 0.001429 | 0.001551 | 0.001409 |
| single_view.test | RUN | 0.272564 | 0.777449 | 0.896528 | 0.001329 | 0.001632 | 0.001559 |
| std_pair.test | RUN | 0.341033 | 1.021857 | 1.141089 | 0.001339 | 0.001611 | 0.001360 |
| boost_array.test | RUN | 0.283488 | 0.711399 | 0.872372 | 0.001448 | 0.001622 | 0.001386 |
| array.test | RUN | 0.274414 | 0.723185 | 0.845236 | 0.001412 | 0.001497 | 0.001469 |
| std_array.test | RUN | 0.272154 | 0.711509 | 0.846943 | 0.001462 | 0.001401 | 0.001523 |
| tuple_comparison.test | RUN | 0.249679 | 0.663441 | 0.761277 | 0.001461 | 0.001611 | 0.001418 |
| tuple_construction.test | RUN | 0.262038 | 0.656378 | 0.761575 | 0.001511 | 0.001451 | 0.001434 |
| tuple_conversion.test | RUN | 0.524883 | 2.007024 | 2.533586 | 0.001378 | 0.001421 | 0.001401 |
| tuple_copy.test | RUN | 0.364135 | 1.197846 | 1.333940 | 0.001400 | 0.001585 | 0.001440 |
| tuple_element.test | RUN | 0.239290 | 0.577167 | 0.734856 | 0.001328 | 0.001594 | 0.001289 |
| tuple_make.test | RUN | 0.258670 | 0.686034 | 0.806745 | 0.001479 | 0.001494 | 0.001334 |
| tuple_misc.test | RUN | 0.321669 | 0.833204 | 1.015326 | 0.001509 | 0.001549 | 0.001377 |
| tuple_mutate.test | RUN | 0.229835 | 0.547920 | 0.665122 | 0.001274 | 0.001465 | 0.001507 |
| tuple_nest.test | RUN | 0.869768 | 4.024476 | 4.674077 | 0.001321 | 0.001656 | 0.001480 |
| tuple_hash.test | RUN | 0.324536 | 1.207908 | 1.044597 | 0.001545 | 0.001627 | 0.001386 |
| tuple_tie.test | RUN | 0.241589 | 0.629086 | 0.730893 | 0.001418 | 0.001606 | 0.001292 |
| tuple_traits__maybe_variadic.test | RUN | 0.262571 | 0.745283 | 0.782453 | 0.001300 | 0.001483 | 0.001365 |
| tuple_traits__no_variadic.test | RUN | 0.291488 | 0.777755 | 0.844758 | 0.001518 | 0.001522 | 0.001477 |
| transform_view.test | RUN | 0.392352 | 1.273763 | 1.358247 | 0.001477 | 0.001570 | 0.001408 |
| identity_view.test | RUN | 0.371851 | 1.175965 | 1.295791 | 0.001448 | 0.001410 | 0.001448 |
| vector_comparison.test | RUN | 0.233906 | 0.640541 | 0.720883 | 0.001472 | 0.001441 | 0.001353 |
| vector_construction.test | RUN | 0.237303 | 0.595274 | 0.697632 | 0.001228 | 0.001572 | 0.001565 |
| vector_conversion.test | RUN | 0.610241 | 2.635129 | 3.204777 | 0.001474 | 0.001535 | 0.001327 |
| vector_copy.test | RUN | 0.345727 | 1.139832 | 1.298038 | 0.001439 | 0.001538 | 0.001368 |
| vector_iterator.test | RUN | 0.226551 | 0.642229 | 0.714785 | 0.001484 | 0.001642 | 0.001506 |
| vector_make.test | RUN | 0.242739 | 0.644291 | 0.728371 | 0.001431 | 0.001504 | 0.001432 |
| vector_misc.test | RUN | 0.300734 | 0.788817 | 0.912232 | 0.001191 | 0.001395 | 0.001378 |
| vector_move.test | RUN | 0.237887 | 0.655810 | 0.722449 | 0.001348 | 0.001351 | 0.001525 |
| vector_mutate.test | RUN | 0.210809 | 0.538543 | 0.679723 | 0.001155 | 0.001500 | 0.001383 |
| vector_n.test | RUN | 0.256462 | 0.668028 | 0.835989 | 0.001384 | 0.001627 | 0.001436 |
| vector_nest.test | RUN | 0.912971 | 4.272306 | 4.777832 | 0.001422 | 0.001461 | 0.001332 |
| vector_hash.test | RUN | 0.314915 | 1.171369 | 0.960101 | 0.001488 | 0.001482 | 0.001358 |
| vector_tie.test | RUN | 0.227957 | 0.558896 | 0.692072 | 0.001432 | 0.001487 | 0.001276 |
| vector_traits__maybe_variadic.test | RUN | 0.248042 | 0.723924 | 0.740891 | 0.001357 | 0.001629 | 0.001412 |
| vector_traits__no_variadic.test | RUN | 0.253753 | 0.735328 | 0.749015 | 0.001390 | 0.001258 | 0.001475 |
| vector_value_at.test | RUN | 0.212405 | 0.569266 | 0.652471 | 0.001242 | 0.001347 | 0.001598 |
| zip_view.test | RUN | 0.431259 | 1.320008 | 1.696972 | 0.001304 | 0.001481 | 0.001385 |
| zip_view2.test | RUN | 0.356945 | 0.989012 | 1.258837 | 0.001431 | 0.001268 | 0.001288 |
| zip_view_ignore.test | RUN | 0.337903 | 0.910250 | 1.136010 | 0.001469 | 0.001345 | 0.001400 |
| repetitive_view.test | RUN | 0.555804 | 1.706513 | 2.130337 | 0.001230 | 0.001536 | 0.001508 |
| deduce_sequence.test | RUN | 0.285058 | 0.744407 | 0.938903 | 0.001364 | 0.001534 | 0.001319 |
| adapt_adt_named.test | RUN | 0.329632 | 1.019779 | 1.100018 | 0.001450 | 0.001530 | 0.001519 |
| adapt_adt_named_empty.test | RUN | 0.290497 | 0.843186 | 0.905952 | 0.001365 | 0.001488 | 0.001407 |
| adapt_adt.test | RUN | 0.392558 | 1.327607 | 1.323679 | 0.001334 | 0.001573 | 0.001457 |
| adapt_adt_empty.test | RUN | 0.301449 | 0.833608 | 0.886006 | 0.001533 | 0.001550 | 0.001434 |
| adapt_assoc_adt_named.test | RUN | 0.379605 | 1.076215 | 1.179114 | 0.001257 | 0.001506 | 0.001116 |
| adapt_assoc_adt_named_empty.test | RUN | 0.299301 | 0.825012 | 0.888086 | 0.001447 | 0.001597 | 0.001507 |
| adapt_assoc_adt.test | RUN | 0.376654 | 1.118938 | 1.229120 | 0.001222 | 0.001490 | 0.001379 |
| adapt_assoc_adt_empty.test | RUN | 0.292205 | 0.818631 | 0.893061 | 0.001346 | 0.001593 | 0.001402 |
| adapt_assoc_struct_named.test | RUN | 0.369190 | 1.055679 | 1.166670 | 0.001357 | 0.001524 | 0.001378 |
| adapt_assoc_struct_named_empty.test | RUN | 0.291706 | 0.818995 | 0.897220 | 0.001358 | 0.001679 | 0.001352 |
| adapt_assoc_struct.test | RUN | 0.325837 | 0.994746 | 1.097304 | 0.001496 | 0.001518 | 0.001413 |
| adapt_assoc_struct_empty.test | RUN | 0.285949 | 0.844371 | 0.885203 | 0.001549 | 0.001486 | 0.001497 |
| adapt_assoc_tpl_adt.test | RUN | 0.387649 | 1.134299 | 1.272929 | 0.001483 | 0.001588 | 0.001338 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.293128 | 0.820208 | 0.921041 | 0.001423 | 0.001482 | 0.001392 |
| adapt_assoc_tpl_struct.test | RUN | 0.324055 | 0.962451 | 1.056434 | 0.001369 | 0.001430 | 0.001290 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.292417 | 0.835464 | 0.897049 | 0.001519 | 0.001500 | 0.001291 |
| adapt_struct_named.test | RUN | 0.334428 | 1.005780 | 1.065027 | 0.001480 | 0.001479 | 0.001533 |
| adapt_struct_named_empty.test | RUN | 0.298597 | 0.817660 | 0.897090 | 0.001381 | 0.001414 | 0.001413 |
| adapt_struct.test | RUN | 0.363067 | 1.141291 | 1.213136 | 0.001436 | 0.001536 | 0.001410 |
| adapt_struct_empty.test | RUN | 0.289842 | 0.827307 | 0.902974 | 0.001542 | 0.001427 | 0.001392 |
| adapt_tpl_adt.test | RUN | 0.371575 | 1.305510 | 1.272806 | 0.001314 | 0.001485 | 0.001424 |
| adapt_tpl_adt_empty.test | RUN | 0.288122 | 0.820719 | 0.900731 | 0.001473 | 0.001593 | 0.001457 |
| adapt_tpl_struct.test | RUN | 0.301473 | 0.912970 | 0.996927 | 0.001594 | 0.001524 | 0.001426 |
| adapt_tpl_struct_empty.test | RUN | 0.289636 | 0.837935 | 0.902485 | 0.001311 | 0.001421 | 0.001340 |
| adt_attribute_proxy.test | RUN | 0.317189 | 0.811153 | 0.952602 | 0.001407 | 0.001577 | 0.001423 |
| define_struct.test | RUN | 0.386708 | 1.120285 | 1.266362 | 0.001426 | 0.001554 | 0.001429 |
| define_struct_empty.test | RUN | 0.345578 | 0.929727 | 1.036662 | 0.001438 | 0.001420 | 0.001444 |
| define_struct_move.test | RUN | 0.219169 | 0.519224 | 0.616691 | 0.001274 | 0.001507 | 0.001437 |
| define_struct_inline.test | RUN | 0.406291 | 1.338289 | 1.437858 | 0.001481 | 0.001504 | 0.001508 |
| define_struct_inline_empty.test | RUN | 0.336085 | 0.919913 | 1.044574 | 0.001501 | 0.001517 | 0.001426 |
| define_struct_inline_move.test | RUN | 0.220672 | 0.522845 | 0.631393 | 0.001320 | 0.001435 | 0.001422 |
| define_assoc_struct.test | RUN | 0.382642 | 1.086137 | 1.214849 | 0.001380 | 0.001529 | 0.001590 |
| define_assoc_struct_empty.test | RUN | 0.337921 | 0.904537 | 1.059636 | 0.001355 | 0.001607 | 0.001546 |
| define_assoc_struct_move.test | RUN | 0.215241 | 0.505480 | 0.618451 | 0.001590 | 0.001588 | 0.001482 |
| define_tpl_struct.test | RUN | 0.375093 | 1.077417 | 1.215345 | 0.001435 | 0.001563 | 0.001430 |
| define_tpl_struct_empty.test | RUN | 0.346817 | 0.920470 | 1.038667 | 0.001601 | 0.001423 | 0.001340 |
| define_tpl_struct_move.test | RUN | 0.225298 | 0.529707 | 0.625951 | 0.001374 | 0.001394 | 0.001397 |
| define_tpl_struct_inline.test | RUN | 0.396081 | 1.254788 | 1.340647 | 0.001452 | 0.001467 | 0.001301 |
| define_tpl_struct_inline_empty.test | RUN | 0.344541 | 0.938982 | 1.061267 | 0.001322 | 0.001523 | 0.001462 |
| define_tpl_struct_inline_move.test | RUN | 0.222913 | 0.527930 | 0.651728 | 0.001453 | 0.001576 | 0.001541 |
| define_assoc_tpl_struct.test | RUN | 0.379742 | 1.104876 | 1.215977 | 0.001351 | 0.001587 | 0.001403 |
| define_assoc_tpl_struct_empty.test | RUN | 0.340177 | 0.936912 | 1.025515 | 0.001586 | 0.001367 | 0.001443 |
| define_assoc_tpl_struct_move.test | RUN | 0.224345 | 0.531643 | 0.617710 | 0.001415 | 0.001472 | 0.001434 |
| std_tuple.test | RUN | 0.234809 | 0.592152 | 0.669626 | 0.001379 | 0.001431 | 0.001419 |
| std_tuple_iterator.test | RUN | 0.228673 | 0.630503 | 0.691398 | 0.001486 | 0.001596 | 0.001355 |
| ref_vector.test | RUN | 0.258214 | 0.645862 | 0.737738 | 0.001583 | 0.001687 | 0.001080 |
| flatten_view.test | RUN | 0.268114 | 0.812147 | 0.888270 | 0.001442 | 0.001592 | 0.001524 |
| github-159.test | COMPILE | 0.119969 | 0.298156 | 0.325373 | — | — | — |
| github-176.test | RUN | 0.255350 | 0.697850 | 0.753280 | 0.001382 | 0.001504 | 0.001415 |
| size.test | COMPILE | 0.217701 | 0.484569 | 0.566954 | — | — | — |
| fused.test | RUN | 0.296211 | 0.750741 | 0.878531 | 0.001237 | 0.001515 | 0.001517 |
| fused_function_object.test | RUN | 0.221809 | 0.582369 | 0.657857 | 0.001362 | 0.001290 | 0.001488 |
| fused_procedure.test | RUN | 0.281056 | 0.706208 | 0.839886 | 0.001322 | 0.001407 | 0.001417 |
| unfused.test | RUN | 0.229889 | 0.568412 | 0.691956 | 0.001278 | 0.001571 | 0.001305 |
| unfused_typed.test | RUN | 0.235870 | 0.642858 | 0.720876 | 0.001451 | 0.001478 | 0.001452 |
| make_fused.test | RUN | 0.301057 | 0.772976 | 0.873762 | 0.001473 | 0.001453 | 0.001514 |
| make_fused_function_object.test | RUN | 0.229844 | 0.582414 | 0.664313 | 0.001398 | 0.001388 | 0.001484 |
| make_fused_procedure.test | RUN | 0.298486 | 0.732204 | 0.849689 | 0.001312 | 0.001543 | 0.001354 |
| make_unfused.test | RUN | 0.224095 | 0.551155 | 0.689200 | 0.001485 | 0.001539 | 0.001478 |
| invoke.test | RUN | 0.557469 | 2.046119 | 2.324670 | 0.001393 | 0.001337 | 0.001354 |
| invoke_function_object.test | RUN | 0.282640 | 0.722654 | 0.870269 | 0.001478 | 0.001597 | 0.001418 |
| invoke_procedure.test | RUN | 0.457776 | 1.527633 | 1.722030 | 0.001377 | 0.001470 | 0.001393 |
| swap.test | RUN | 0.352269 | 0.955151 | 1.122546 | 0.001371 | 0.001525 | 0.001461 |
| is_sequence.test | COMPILE | 0.060817 | 0.133776 | 0.133785 | — | — | — |
| is_view.test | COMPILE | 0.058797 | 0.134149 | 0.136826 | — | — | — |
| pair_deque.test | COMPILE | 0.128976 | 0.307320 | 0.350665 | — | — | — |
| pair_list.test | COMPILE | 0.127848 | 0.292066 | 0.353905 | — | — | — |
| pair_map.test | COMPILE | 0.128038 | 0.301699 | 0.341050 | — | — | — |
| pair_set.test | COMPILE | 0.128156 | 0.303130 | 0.342653 | — | — | — |
| pair_vector.test | COMPILE | 0.125681 | 0.300403 | 0.332889 | — | — | — |
| pair_nest.test | COMPILE | 0.051658 | 0.118334 | 0.127376 | — | — | — |
| index_sequence.test | COMPILE | 0.043960 | 0.087012 | 0.097714 | — | — | — |
| and.test | COMPILE | 0.032260 | 0.061776 | 0.068621 | — | — | — |
| tag_of.test | COMPILE | 0.056565 | 0.126135 | 0.130414 | — | — | — |
| unused.test | COMPILE | 0.029361 | 0.080551 | 0.077467 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.052704 | 0.128772 | 0.128623 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.051975 | 0.109326 | 0.106321 | — | — | — |
| quick.test | RUN | 0.156185 | 0.376111 | 0.407412 | 0.000474 | 0.001086 | 0.001058 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.986×, 1.007× | 1.011× |
| clang | 0.996× | 1.007×, 0.986× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001026s | 0.000973s | 0.000990s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001004s | 0.000994s | 0.001008s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000977s | 0.001018s | 0.000980s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000994s | 0.000996s | 0.000989s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000992s | 0.001036s | 0.000992s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001020s | 0.001012s | 0.000974s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001013s | 0.000976s | 0.000964s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001011s | 0.000974s | 0.000980s | byte equality observed |
| adapt_assoc_struct.test | 9 | 0.000998s | 0.001008s | 0.000976s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000974s | 0.000976s | 0.000985s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000977s | 0.000988s | 0.000981s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000981s | 0.000997s | 0.000981s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001010s | 0.001007s | 0.000985s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000984s | 0.000986s | 0.000978s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000999s | 0.000988s | 0.001000s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001002s | 0.000992s | 0.000980s | byte equality observed |
| adapt_struct.test | 10 | 0.001007s | 0.000959s | 0.000971s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000984s | 0.000976s | 0.001024s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001019s | 0.000980s | 0.000971s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001005s | 0.000967s | 0.000981s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001009s | 0.000982s | 0.000979s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000977s | 0.001005s | 0.000962s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000989s | 0.000978s | 0.000983s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001000s | 0.001017s | 0.001018s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000973s | 0.001015s | 0.001023s | byte equality observed |
| all.test | 10 | 0.000996s | 0.001020s | 0.001004s | byte equality observed |
| any.test | 10 | 0.000969s | 0.000991s | 0.000981s | byte equality observed |
| array.test | 10 | 0.000984s | 0.000998s | 0.000989s | byte equality observed |
| as_deque.test | 10 | 0.000993s | 0.000981s | 0.000954s | byte equality observed |
| as_list.test | 10 | 0.001016s | 0.001044s | 0.000983s | byte equality observed |
| as_map.test | 10 | 0.001019s | 0.001028s | 0.001011s | byte equality observed |
| as_map_assoc.test | 10 | 0.000991s | 0.000997s | 0.000999s | byte equality observed |
| as_set.test | 10 | 0.001029s | 0.001016s | 0.001025s | byte equality observed |
| as_vector.test | 10 | 0.001003s | 0.001004s | 0.001008s | byte equality observed |
| back_extended_deque.test | 10 | 0.000978s | 0.000986s | 0.001003s | byte equality observed |
| boost_array.test | 10 | 0.000976s | 0.001020s | 0.001044s | byte equality observed |
| boost_tuple.test | 10 | 0.001016s | 0.001025s | 0.001027s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000987s | 0.001013s | 0.001024s | byte equality observed |
| clear.test | 10 | 0.001009s | 0.001022s | 0.000995s | byte equality observed |
| cons.test | 10 | 0.001022s | 0.000995s | 0.001007s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000970s | 0.001044s | 0.000992s | byte equality observed |
| convert_deque.test | 10 | 0.001023s | 0.000987s | 0.001032s | byte equality observed |
| convert_list.test | 10 | 0.001005s | 0.000987s | 0.001036s | byte equality observed |
| convert_std_pair.test | 10 | 0.001023s | 0.000981s | 0.001008s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000993s | 0.001039s | 0.000984s | byte equality observed |
| convert_vector.test | 10 | 0.000974s | 0.001011s | 0.000984s | byte equality observed |
| copy.test | 10 | 0.000973s | 0.000950s | 0.000966s | byte equality observed |
| count.test | 10 | 0.000973s | 0.000963s | 0.000987s | byte equality observed |
| count_if.test | 10 | 0.001003s | 0.000979s | 0.000983s | byte equality observed |
| deduce_sequence.test | 8 | 0.000987s | 0.000954s | 0.001015s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000996s | 0.001010s | 0.001016s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001009s | 0.000994s | 0.000987s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000992s | 0.000970s | 0.000998s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001002s | 0.001017s | 0.001030s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001025s | 0.000981s | 0.001013s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000988s | 0.000935s | 0.000978s | byte equality observed |
| define_struct.test | 10 | 0.000976s | 0.000968s | 0.001004s | byte equality observed |
| define_struct_empty.test | 10 | 0.001004s | 0.000977s | 0.000999s | byte equality observed |
| define_struct_inline.test | 10 | 0.001012s | 0.001021s | 0.001007s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001026s | 0.001050s | 0.001003s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001019s | 0.000972s | 0.000957s | byte equality observed |
| define_struct_move.test | 10 | 0.001016s | 0.000958s | 0.000984s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001010s | 0.000977s | 0.001029s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001009s | 0.000963s | 0.001034s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001009s | 0.000953s | 0.001005s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001016s | 0.000968s | 0.000986s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000958s | 0.000988s | 0.000950s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000991s | 0.000971s | 0.000961s | byte equality observed |
| deque_comparison.test | 10 | 0.000972s | 0.000945s | 0.000992s | byte equality observed |
| deque_construction.test | 10 | 0.000979s | 0.000952s | 0.001030s | byte equality observed |
| deque_copy.test | 10 | 0.000981s | 0.001007s | 0.000964s | byte equality observed |
| deque_hash.test | 10 | 0.001002s | 0.000990s | 0.001034s | byte equality observed |
| deque_iterator.test | 10 | 0.001030s | 0.000964s | 0.000971s | byte equality observed |
| deque_make.test | 10 | 0.000990s | 0.000949s | 0.000969s | byte equality observed |
| deque_misc.test | 10 | 0.001004s | 0.000946s | 0.000978s | byte equality observed |
| deque_move.test | 10 | 0.001029s | 0.000977s | 0.000945s | byte equality observed |
| deque_mutate.test | 10 | 0.000991s | 0.000961s | 0.000968s | byte equality observed |
| deque_nest.test | 10 | 0.000989s | 0.000985s | 0.000965s | byte equality observed |
| deque_tie.test | 10 | 0.000971s | 0.000965s | 0.000976s | byte equality observed |
| deque_value_at.test | 10 | 0.000992s | 0.000998s | 0.001007s | byte equality observed |
| erase.test | 10 | 0.001010s | 0.001002s | 0.000986s | byte equality observed |
| erase_key.test | 10 | 0.001008s | 0.001012s | 0.000999s | byte equality observed |
| filter.test | 10 | 0.001005s | 0.001021s | 0.000982s | byte equality observed |
| filter_if.test | 10 | 0.001017s | 0.000976s | 0.000978s | byte equality observed |
| filter_view.test | 10 | 0.001010s | 0.000999s | 0.001034s | byte equality observed |
| find.test | 10 | 0.001002s | 0.000990s | 0.000998s | byte equality observed |
| find_if.test | 10 | 0.000999s | 0.000987s | 0.000985s | byte equality observed |
| flatten.test | 10 | 0.000996s | 0.000976s | 0.001015s | byte equality observed |
| flatten_view.test | 10 | 0.001006s | 0.000980s | 0.001008s | byte equality observed |
| fold.test | 10 | 0.000972s | 0.001018s | 0.000990s | byte equality observed |
| for_each.test | 10 | 0.001004s | 0.000996s | 0.000981s | byte equality observed |
| front_extended_deque.test | 10 | 0.000990s | 0.000973s | 0.000979s | byte equality observed |
| fused.test | 10 | 0.000968s | 0.000967s | 0.000981s | byte equality observed |
| fused_function_object.test | 10 | 0.000999s | 0.001019s | 0.000970s | byte equality observed |
| fused_procedure.test | 10 | 0.000981s | 0.000973s | 0.001001s | byte equality observed |
| github-176.test | 10 | 0.001012s | 0.000972s | 0.001009s | byte equality observed |
| hash.test | 10 | 0.001018s | 0.000973s | 0.001055s | byte equality observed |
| identity_view.test | 10 | 0.001017s | 0.000973s | 0.001037s | byte equality observed |
| insert.test | 10 | 0.001030s | 0.000987s | 0.001014s | byte equality observed |
| insert_range.test | 10 | 0.001035s | 0.000981s | 0.001037s | byte equality observed |
| invoke.test | 10 | 0.000986s | 0.000980s | 0.001026s | byte equality observed |
| invoke_function_object.test | 10 | 0.000969s | 0.001000s | 0.000996s | byte equality observed |
| invoke_procedure.test | 10 | 0.000965s | 0.000987s | 0.001026s | byte equality observed |
| io.test | 10 | 0.001117s | 0.001082s | 0.001150s | byte equality observed |
| iter_fold.test | 10 | 0.001007s | 0.001030s | 0.001005s | byte equality observed |
| iterator_range.test | 10 | 0.001021s | 0.001023s | 0.001044s | byte equality observed |
| join.test | 10 | 0.000975s | 0.000973s | 0.000972s | byte equality observed |
| joint_view.test | 10 | 0.001055s | 0.001029s | 0.001022s | byte equality observed |
| list_comparison.test | 10 | 0.000975s | 0.000986s | 0.000987s | byte equality observed |
| list_construction.test | 10 | 0.000953s | 0.000969s | 0.000950s | byte equality observed |
| list_copy.test | 10 | 0.000995s | 0.000981s | 0.000996s | byte equality observed |
| list_hash.test | 10 | 0.001012s | 0.001001s | 0.001013s | byte equality observed |
| list_iterator.test | 10 | 0.000990s | 0.001000s | 0.001031s | byte equality observed |
| list_make.test | 10 | 0.001013s | 0.001014s | 0.000990s | byte equality observed |
| list_misc.test | 10 | 0.001010s | 0.001005s | 0.001011s | byte equality observed |
| list_mutate.test | 10 | 0.000976s | 0.000984s | 0.000988s | byte equality observed |
| list_nest.test | 10 | 0.000976s | 0.000998s | 0.001003s | byte equality observed |
| list_tie.test | 10 | 0.000971s | 0.000999s | 0.000939s | byte equality observed |
| list_value_at.test | 10 | 0.000981s | 0.001050s | 0.000953s | byte equality observed |
| make_fused.test | 10 | 0.000990s | 0.001005s | 0.000994s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000987s | 0.001002s | 0.001008s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000972s | 0.001006s | 0.001014s | byte equality observed |
| make_list.test | 10 | 0.000962s | 0.000991s | 0.000966s | byte equality observed |
| make_unfused.test | 10 | 0.000981s | 0.000970s | 0.000969s | byte equality observed |
| make_vector.test | 10 | 0.000985s | 0.000970s | 0.000949s | byte equality observed |
| map.test | 10 | 0.001030s | 0.001026s | 0.000999s | byte equality observed |
| map_comparison.test | 10 | 0.000996s | 0.000968s | 0.000982s | byte equality observed |
| map_construction.test | 10 | 0.000986s | 0.001007s | 0.000979s | byte equality observed |
| map_copy.test | 10 | 0.001011s | 0.001020s | 0.000994s | byte equality observed |
| map_misc.test | 10 | 0.000980s | 0.000991s | 0.000980s | byte equality observed |
| map_move.test | 10 | 0.001003s | 0.001000s | 0.000990s | byte equality observed |
| map_mutate.test | 10 | 0.001005s | 0.000972s | 0.000977s | byte equality observed |
| map_tie.test | 10 | 0.000998s | 0.000994s | 0.001014s | byte equality observed |
| move.test | 10 | 0.000979s | 0.000994s | 0.001002s | byte equality observed |
| nil.test | 10 | 0.001001s | 0.000971s | 0.000989s | byte equality observed |
| none.test | 10 | 0.000993s | 0.000990s | 0.001006s | byte equality observed |
| nview.test | 10 | 0.000984s | 0.000978s | 0.000974s | byte equality observed |
| pop_back.test | 10 | 0.001033s | 0.001034s | 0.001009s | byte equality observed |
| pop_front.test | 10 | 0.001019s | 0.001009s | 0.000987s | byte equality observed |
| push_back.test | 10 | 0.001016s | 0.001015s | 0.000977s | byte equality observed |
| push_front.test | 10 | 0.001028s | 0.000993s | 0.000992s | byte equality observed |
| quick.test | 10 | 0.000457s | 0.000954s | 0.000976s | byte equality observed |
| ref_vector.test | 10 | 0.000993s | 0.000978s | 0.001039s | byte equality observed |
| remove.test | 10 | 0.001026s | 0.001018s | 0.000989s | byte equality observed |
| remove_if.test | 10 | 0.001013s | 0.001001s | 0.000985s | byte equality observed |
| repetitive_view.test | 10 | 0.000975s | 0.000986s | 0.000968s | byte equality observed |
| replace.test | 10 | 0.001008s | 0.001049s | 0.001012s | byte equality observed |
| replace_if.test | 10 | 0.001021s | 0.001017s | 0.000983s | byte equality observed |
| reverse.test | 10 | 0.001005s | 0.001007s | 0.001026s | byte equality observed |
| reverse_fold.test | 10 | 0.001013s | 0.000970s | 0.000982s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001015s | 0.000979s | 0.000997s | byte equality observed |
| reverse_view.test | 10 | 0.000994s | 0.000987s | 0.000997s | byte equality observed |
| segmented_find.test | 10 | 0.000981s | 0.000956s | 0.000978s | byte equality observed |
| segmented_find_if.test | 10 | 0.001024s | 0.000979s | 0.000938s | byte equality observed |
| segmented_fold.test | 10 | 0.001039s | 0.001013s | 0.000996s | byte equality observed |
| segmented_for_each.test | 10 | 0.001025s | 0.001019s | 0.001016s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001035s | 0.001034s | 0.001026s | byte equality observed |
| set.test | 10 | 0.001048s | 0.001000s | 0.000988s | byte equality observed |
| single_view.test | 10 | 0.001017s | 0.001025s | 0.000983s | byte equality observed |
| std_array.test | 10 | 0.001009s | 0.000966s | 0.000924s | byte equality observed |
| std_pair.test | 10 | 0.001001s | 0.000988s | 0.000992s | byte equality observed |
| std_tuple.test | 10 | 0.000965s | 0.000955s | 0.000964s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000990s | 0.000980s | 0.000989s | byte equality observed |
| swap.test | 10 | 0.000991s | 0.001028s | 0.000952s | byte equality observed |
| transform.test | 10 | 0.001008s | 0.001004s | 0.000971s | byte equality observed |
| transform_view.test | 10 | 0.001027s | 0.000996s | 0.001028s | byte equality observed |
| tuple_comparison.test | 10 | 0.000948s | 0.000959s | 0.000945s | byte equality observed |
| tuple_construction.test | 10 | 0.000950s | 0.000974s | 0.000947s | byte equality observed |
| tuple_conversion.test | 10 | 0.000994s | 0.000965s | 0.000958s | byte equality observed |
| tuple_copy.test | 10 | 0.001009s | 0.001010s | 0.000972s | byte equality observed |
| tuple_element.test | 10 | 0.000988s | 0.000979s | 0.001030s | byte equality observed |
| tuple_hash.test | 10 | 0.000971s | 0.001007s | 0.000995s | byte equality observed |
| tuple_make.test | 10 | 0.000995s | 0.001013s | 0.000985s | byte equality observed |
| tuple_misc.test | 10 | 0.001014s | 0.001006s | 0.001008s | byte equality observed |
| tuple_mutate.test | 10 | 0.000983s | 0.000983s | 0.000953s | byte equality observed |
| tuple_nest.test | 10 | 0.000999s | 0.001013s | 0.000963s | byte equality observed |
| tuple_tie.test | 10 | 0.000970s | 0.001014s | 0.000993s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000991s | 0.000967s | 0.000998s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000987s | 0.001012s | 0.000979s | byte equality observed |
| unfused.test | 10 | 0.000967s | 0.000991s | 0.001003s | byte equality observed |
| unfused_typed.test | 10 | 0.000975s | 0.000972s | 0.001007s | byte equality observed |
| vector_comparison.test | 10 | 0.000991s | 0.000981s | 0.001052s | byte equality observed |
| vector_construction.test | 10 | 0.000987s | 0.000962s | 0.001012s | byte equality observed |
| vector_conversion.test | 10 | 0.000957s | 0.000978s | 0.001004s | byte equality observed |
| vector_copy.test | 10 | 0.000972s | 0.001003s | 0.000994s | byte equality observed |
| vector_hash.test | 10 | 0.000965s | 0.001006s | 0.000990s | byte equality observed |
| vector_iterator.test | 10 | 0.000980s | 0.000984s | 0.000995s | byte equality observed |
| vector_make.test | 10 | 0.000991s | 0.000983s | 0.000985s | byte equality observed |
| vector_misc.test | 10 | 0.000976s | 0.000953s | 0.000985s | byte equality observed |
| vector_move.test | 9 | 0.000983s | 0.001028s | 0.000965s | byte equality observed |
| vector_mutate.test | 10 | 0.000933s | 0.000963s | 0.000958s | byte equality observed |
| vector_n.test | 10 | 0.000991s | 0.000974s | 0.000988s | byte equality observed |
| vector_nest.test | 10 | 0.000973s | 0.000965s | 0.000942s | byte equality observed |
| vector_tie.test | 10 | 0.000964s | 0.000972s | 0.000960s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000965s | 0.000972s | 0.000969s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000978s | 0.000966s | 0.000949s | byte equality observed |
| vector_value_at.test | 10 | 0.000973s | 0.000968s | 0.000997s | byte equality observed |
| zip.test | 10 | 0.000971s | 0.001003s | 0.000970s | byte equality observed |
| zip2.test | 10 | 0.000976s | 0.000961s | 0.000985s | byte equality observed |
| zip_ignore.test | 10 | 0.000976s | 0.000987s | 0.000979s | byte equality observed |
| zip_view.test | 10 | 0.000971s | 0.000980s | 0.000972s | byte equality observed |
| zip_view2.test | 10 | 0.000972s | 0.000972s | 0.001019s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000985s | 0.000972s | 0.000982s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
