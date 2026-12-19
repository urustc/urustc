# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.263299 | 0.540163 | 0.685132 | 0.001076 | 0.001286 | 0.001232 |
| any.test | RUN | 0.259494 | 0.504758 | 0.656883 | 0.001320 | 0.001299 | 0.001456 |
| clear.test | RUN | 0.188231 | 0.473903 | 0.542323 | 0.001140 | 0.001437 | 0.001443 |
| copy.test | RUN | 0.161078 | 0.348557 | 0.442356 | 0.001396 | 0.001388 | 0.001310 |
| count.test | RUN | 0.170906 | 0.396823 | 0.503881 | 0.001485 | 0.001587 | 0.001353 |
| count_if.test | RUN | 0.160540 | 0.369584 | 0.460313 | 0.001206 | 0.001520 | 0.001264 |
| erase.test | RUN | 0.226169 | 0.662505 | 0.746818 | 0.001510 | 0.001522 | 0.001146 |
| erase_key.test | RUN | 0.223406 | 0.647959 | 0.712552 | 0.001097 | 0.001290 | 0.001428 |
| filter.test | RUN | 0.202958 | 0.545788 | 0.639124 | 0.001358 | 0.001608 | 0.001436 |
| filter_if.test | RUN | 0.232097 | 0.634709 | 0.742152 | 0.001410 | 0.001494 | 0.001573 |
| find.test | RUN | 0.208159 | 0.450896 | 0.562356 | 0.001343 | 0.001401 | 0.001277 |
| find_if.test | RUN | 0.195146 | 0.402300 | 0.514097 | 0.001450 | 0.001590 | 0.001503 |
| fold.test | RUN | 0.206465 | 0.501880 | 0.637784 | 0.001563 | 0.001568 | 0.001556 |
| for_each.test | RUN | 0.189717 | 0.458945 | 0.567343 | 0.001360 | 0.001660 | 0.001505 |
| insert.test | RUN | 0.268835 | 0.795034 | 0.928577 | 0.001497 | 0.001640 | 0.001683 |
| insert_range.test | RUN | 0.265870 | 0.799392 | 0.924192 | 0.001279 | 0.001566 | 0.001378 |
| iter_fold.test | RUN | 0.300848 | 0.819258 | 1.048973 | 0.001441 | 0.001579 | 0.001562 |
| move.test | RUN | 0.158111 | 0.388091 | 0.454507 | 0.001499 | 0.001441 | 0.001458 |
| none.test | RUN | 0.267156 | 0.530610 | 0.694573 | 0.001243 | 0.001652 | 0.001456 |
| pop_back.test | RUN | 0.246307 | 0.713662 | 0.821179 | 0.001482 | 0.001405 | 0.001498 |
| pop_front.test | RUN | 0.217546 | 0.568845 | 0.657270 | 0.001590 | 0.001429 | 0.001506 |
| push_back.test | RUN | 0.254576 | 0.810872 | 0.888615 | 0.001503 | 0.001633 | 0.001165 |
| push_front.test | RUN | 0.233395 | 0.678485 | 0.747667 | 0.001572 | 0.001558 | 0.001457 |
| remove.test | RUN | 0.252168 | 0.760457 | 0.881783 | 0.001366 | 0.001611 | 0.001451 |
| remove_if.test | RUN | 0.235112 | 0.640894 | 0.750660 | 0.001583 | 0.001448 | 0.001605 |
| replace.test | RUN | 0.220845 | 0.616054 | 0.690569 | 0.001452 | 0.001618 | 0.001481 |
| replace_if.test | RUN | 0.213969 | 0.617960 | 0.680123 | 0.001487 | 0.001704 | 0.001349 |
| reverse_fold.test | RUN | 0.339590 | 0.859160 | 1.171119 | 0.001660 | 0.001411 | 0.001557 |
| reverse_iter_fold.test | RUN | 0.352397 | 0.883246 | 1.246929 | 0.001585 | 0.001578 | 0.001441 |
| reverse.test | RUN | 0.227281 | 0.637730 | 0.713006 | 0.001449 | 0.001498 | 0.001280 |
| segmented_for_each.test | RUN | 0.362151 | 1.174038 | 1.445413 | 0.001856 | 0.001487 | 0.001560 |
| segmented_find.test | RUN | 0.231735 | 0.610112 | 0.811539 | 0.001550 | 0.001482 | 0.001480 |
| segmented_find_if.test | RUN | 0.236918 | 0.641639 | 0.806614 | 0.001385 | 0.001425 | 0.001454 |
| segmented_fold.test | RUN | 0.290607 | 0.819963 | 1.021661 | 0.001509 | 0.001524 | 0.001515 |
| transform.test | RUN | 0.232762 | 0.674814 | 0.743811 | 0.001398 | 0.001527 | 0.001523 |
| join.test | RUN | 0.176312 | 0.420171 | 0.527649 | 0.001504 | 0.001576 | 0.001540 |
| zip.test | RUN | 0.297822 | 0.740340 | 1.002719 | 0.001524 | 0.001616 | 0.001461 |
| zip2.test | RUN | 0.289649 | 0.724370 | 0.934502 | 0.001527 | 0.001392 | 0.001492 |
| zip_ignore.test | RUN | 0.221389 | 0.504442 | 0.641678 | 0.001396 | 0.002126 | 0.001513 |
| flatten.test | RUN | 0.204630 | 0.571613 | 0.650785 | 0.001300 | 0.001534 | 0.001427 |
| ticket-5490.test | COMPILE | 0.105107 | 0.243894 | 0.293851 | — | — | — |
| as_deque.test | RUN | 0.201472 | 0.535943 | 0.706106 | 0.001386 | 0.001602 | 0.001562 |
| as_list.test | RUN | 0.229534 | 0.657082 | 0.767137 | 0.001399 | 0.001575 | 0.001438 |
| as_map.test | RUN | 0.225567 | 0.634885 | 0.763768 | 0.001219 | 0.001189 | 0.001355 |
| as_map_assoc.test | RUN | 0.223028 | 0.567148 | 0.728297 | 0.001257 | 0.001174 | 0.001191 |
| as_set.test | RUN | 0.257704 | 0.543030 | 0.879063 | 0.001540 | 0.001560 | 0.001305 |
| as_vector.test | RUN | 0.234568 | 0.672773 | 0.788882 | 0.001243 | 0.001404 | 0.001586 |
| boost_tuple.test | RUN | 0.229059 | 0.655483 | 0.753348 | 0.001237 | 0.001453 | 0.001443 |
| boost_tuple_iterator.test | RUN | 0.160863 | 0.379804 | 0.452116 | 0.001358 | 0.001602 | 0.001267 |
| cons.test | RUN | 0.294581 | 0.763417 | 0.905947 | 0.001304 | 0.001620 | 0.001492 |
| convert_boost_tuple.test | RUN | 0.185277 | 0.586605 | 0.597386 | 0.001346 | 0.001686 | 0.001507 |
| convert_deque.test | RUN | 0.189112 | 0.577790 | 0.592001 | 0.001273 | 0.001518 | 0.001355 |
| convert_list.test | RUN | 0.187445 | 0.594582 | 0.594380 | 0.001163 | 0.001384 | 0.001389 |
| convert_std_pair.test | RUN | 0.193020 | 0.607851 | 0.612907 | 0.001360 | 0.001468 | 0.001435 |
| convert_std_tuple.test | RUN | 0.184446 | 0.587548 | 0.595949 | 0.001244 | 0.001521 | 0.001298 |
| convert_vector.test | RUN | 0.184181 | 0.586616 | 0.611842 | 0.001240 | 0.001506 | 0.001382 |
| filter_view.test | RUN | 0.226290 | 0.602763 | 0.706171 | 0.001480 | 0.001459 | 0.001518 |
| hash.test | RUN | 0.223173 | 0.564922 | 0.658566 | 0.001382 | 0.001476 | 0.001476 |
| io.test | RUN | 0.233072 | 0.808853 | 0.804183 | 0.001266 | 0.001717 | 0.001747 |
| iterator_range.test | RUN | 0.212933 | 0.599004 | 0.669022 | 0.001267 | 0.001488 | 0.001562 |
| joint_view.test | RUN | 0.281997 | 0.989340 | 1.024598 | 0.001494 | 0.001564 | 0.001308 |
| list_comparison.test | RUN | 0.160481 | 0.443941 | 0.480990 | 0.001346 | 0.001423 | 0.001350 |
| list_construction.test | RUN | 0.159722 | 0.380988 | 0.474869 | 0.001268 | 0.001599 | 0.001364 |
| list_copy.test | RUN | 0.238056 | 0.697579 | 0.824994 | 0.001385 | 0.001740 | 0.001564 |
| list_iterator.test | RUN | 0.168501 | 0.391426 | 0.449953 | 0.001362 | 0.001480 | 0.001507 |
| list_hash.test | RUN | 0.221048 | 0.773996 | 0.659890 | 0.001374 | 0.001380 | 0.001370 |
| list_make.test | RUN | 0.171570 | 0.422178 | 0.510718 | 0.001520 | 0.001442 | 0.001403 |
| list_misc.test | RUN | 0.219748 | 0.521347 | 0.620410 | 0.001374 | 0.001536 | 0.001512 |
| list_mutate.test | RUN | 0.157227 | 0.336727 | 0.409006 | 0.001390 | 0.001422 | 0.001412 |
| list_nest.test | RUN | 0.300576 | 0.926479 | 1.134189 | 0.001470 | 0.001466 | 0.001265 |
| list_tie.test | RUN | 0.160543 | 0.391791 | 0.464420 | 0.001360 | 0.001414 | 0.001530 |
| list_value_at.test | RUN | 0.165080 | 0.357040 | 0.424464 | 0.001207 | 0.001171 | 0.001496 |
| deque_comparison.test | RUN | 0.169166 | 0.402857 | 0.512446 | 0.001178 | 0.001591 | 0.001461 |
| deque_construction.test | RUN | 0.166252 | 0.391084 | 0.478771 | 0.001530 | 0.001575 | 0.001388 |
| deque_copy.test | RUN | 0.229884 | 0.664230 | 0.745967 | 0.001558 | 0.001320 | 0.001494 |
| deque_iterator.test | RUN | 0.157320 | 0.401618 | 0.462601 | 0.001364 | 0.001554 | 0.001447 |
| deque_hash.test | RUN | 0.229357 | 0.735785 | 0.667177 | 0.001199 | 0.001408 | 0.001480 |
| deque_is_constructible.test | COMPILE | 0.086251 | 0.178338 | 0.219105 | — | — | — |
| deque_make.test | RUN | 0.162342 | 0.403757 | 0.494670 | 0.001516 | 0.001498 | 0.001476 |
| deque_misc.test | RUN | 0.213827 | 0.518179 | 0.597080 | 0.001352 | 0.001510 | 0.001230 |
| deque_move.test | RUN | 0.167811 | 0.428923 | 0.467159 | 0.001362 | 0.001416 | 0.001368 |
| deque_mutate.test | RUN | 0.149438 | 0.338962 | 0.415467 | 0.001362 | 0.001576 | 0.001511 |
| deque_nest.test | RUN | 0.421459 | 1.516020 | 1.837975 | 0.001447 | 0.001528 | 0.001422 |
| deque_tie.test | RUN | 0.156894 | 0.358164 | 0.459501 | 0.001510 | 0.001480 | 0.001366 |
| deque_value_at.test | RUN | 0.155283 | 0.353262 | 0.422573 | 0.001254 | 0.001544 | 0.001532 |
| front_extended_deque.test | RUN | 0.223736 | 0.532848 | 0.634088 | 0.001470 | 0.001619 | 0.001542 |
| back_extended_deque.test | RUN | 0.213012 | 0.520377 | 0.672538 | 0.001390 | 0.002410 | 0.001275 |
| make_list.test | RUN | 0.172216 | 0.432447 | 0.500566 | 0.001372 | 0.001710 | 0.001573 |
| make_vector.test | RUN | 0.182450 | 0.439266 | 0.479147 | 0.001495 | 0.001657 | 0.001468 |
| map.test | RUN | 0.235275 | 0.638298 | 0.739142 | 0.001498 | 0.001349 | 0.001445 |
| map_comparison.test | RUN | 0.173482 | 0.410287 | 0.471593 | 0.001379 | 0.001592 | 0.001471 |
| map_construction.test | RUN | 0.169401 | 0.407650 | 0.494194 | 0.001274 | 0.001342 | 0.001186 |
| map_copy.test | RUN | 0.200474 | 0.511875 | 0.603548 | 0.001510 | 0.001541 | 0.001528 |
| map_misc.test | RUN | 0.216635 | 0.515009 | 0.599295 | 0.001473 | 0.001343 | 0.001333 |
| map_move.test | RUN | 0.177940 | 0.432240 | 0.487526 | 0.001251 | 0.001422 | 0.001276 |
| map_mutate.test | RUN | 0.159789 | 0.336166 | 0.422159 | 0.001418 | 0.001238 | 0.001384 |
| map_tie.test | RUN | 0.163425 | 0.343411 | 0.430137 | 0.001491 | 0.001554 | 0.001490 |
| nil.test | RUN | 0.109100 | 0.242509 | 0.305957 | 0.001550 | 0.001602 | 0.001469 |
| nview.test | RUN | 0.208129 | 0.499657 | 0.617398 | 0.001464 | 0.001692 | 0.001463 |
| reverse_view.test | RUN | 0.268033 | 0.812574 | 0.924955 | 0.001562 | 0.001542 | 0.001511 |
| segmented_iterator_range.test | RUN | 0.327354 | 0.971204 | 1.185526 | 0.001362 | 0.001605 | 0.001614 |
| set.test | RUN | 0.205887 | 0.571620 | 0.651958 | 0.001494 | 0.001552 | 0.001558 |
| single_view.test | RUN | 0.196585 | 0.509339 | 0.590385 | 0.001461 | 0.001292 | 0.001412 |
| std_pair.test | RUN | 0.237158 | 0.660021 | 0.772845 | 0.001465 | 0.001395 | 0.001430 |
| boost_array.test | RUN | 0.198970 | 0.452980 | 0.558257 | 0.001477 | 0.001480 | 0.001293 |
| array.test | RUN | 0.195597 | 0.459496 | 0.567321 | 0.001444 | 0.001530 | 0.001335 |
| std_array.test | RUN | 0.193830 | 0.463291 | 0.554008 | 0.001467 | 0.001277 | 0.001308 |
| tuple_comparison.test | RUN | 0.177070 | 0.417901 | 0.508852 | 0.001500 | 0.001458 | 0.001138 |
| tuple_construction.test | RUN | 0.187825 | 0.432061 | 0.507683 | 0.001472 | 0.001456 | 0.001440 |
| tuple_conversion.test | RUN | 0.372558 | 1.300644 | 1.711187 | 0.002403 | 0.001476 | 0.001537 |
| tuple_copy.test | RUN | 0.257164 | 0.757444 | 0.909917 | 0.001407 | 0.001390 | 0.001377 |
| tuple_element.test | RUN | 0.172253 | 0.374287 | 0.465217 | 0.001207 | 0.001484 | 0.001440 |
| tuple_make.test | RUN | 0.186471 | 0.434908 | 0.509964 | 0.002421 | 0.001530 | 0.001194 |
| tuple_misc.test | RUN | 0.262930 | 0.531457 | 0.654093 | 0.001364 | 0.001608 | 0.001391 |
| tuple_mutate.test | RUN | 0.200079 | 0.371371 | 0.492310 | 0.001421 | 0.001374 | 0.001348 |
| tuple_nest.test | RUN | 0.635021 | 2.658784 | 3.147514 | 0.001327 | 0.001523 | 0.001367 |
| tuple_hash.test | RUN | 0.237465 | 0.710081 | 0.672838 | 0.001555 | 0.001370 | 0.001279 |
| tuple_tie.test | RUN | 0.178729 | 0.399254 | 0.505745 | 0.001140 | 0.001450 | 0.001374 |
| tuple_traits__maybe_variadic.test | RUN | 0.183948 | 0.472636 | 0.522600 | 0.001406 | 0.001279 | 0.001351 |
| tuple_traits__no_variadic.test | RUN | 0.203083 | 0.497429 | 0.560089 | 0.001521 | 0.001571 | 0.001593 |
| transform_view.test | RUN | 0.267863 | 0.817606 | 0.895120 | 0.001242 | 0.001369 | 0.001404 |
| identity_view.test | RUN | 0.259818 | 0.749084 | 0.856726 | 0.001336 | 0.001506 | 0.001460 |
| vector_comparison.test | RUN | 0.172700 | 0.407996 | 0.496950 | 0.001423 | 0.001563 | 0.001559 |
| vector_construction.test | RUN | 0.170676 | 0.376169 | 0.476008 | 0.001432 | 0.001565 | 0.001495 |
| vector_conversion.test | RUN | 0.437321 | 1.689493 | 2.140846 | 0.001499 | 0.001377 | 0.001475 |
| vector_copy.test | RUN | 0.243376 | 0.739288 | 0.857892 | 0.001495 | 0.001371 | 0.001263 |
| vector_iterator.test | RUN | 0.161372 | 0.423791 | 0.481953 | 0.001435 | 0.001202 | 0.001205 |
| vector_make.test | RUN | 0.179221 | 0.430056 | 0.523192 | 0.001506 | 0.001428 | 0.001278 |
| vector_misc.test | RUN | 0.217508 | 0.529786 | 0.604752 | 0.001443 | 0.001342 | 0.001542 |
| vector_move.test | RUN | 0.169232 | 0.417356 | 0.503976 | 0.001098 | 0.001399 | 0.001175 |
| vector_mutate.test | RUN | 0.156242 | 0.340061 | 0.418874 | 0.001412 | 0.001363 | 0.001375 |
| vector_n.test | RUN | 0.192519 | 0.426717 | 0.563825 | 0.001520 | 0.001590 | 0.001493 |
| vector_nest.test | RUN | 0.637269 | 2.796591 | 3.189801 | 0.001375 | 0.001263 | 0.001596 |
| vector_hash.test | RUN | 0.221973 | 0.752705 | 0.633022 | 0.001457 | 0.001515 | 0.001612 |
| vector_tie.test | RUN | 0.164997 | 0.377980 | 0.479366 | 0.001390 | 0.001344 | 0.001420 |
| vector_traits__maybe_variadic.test | RUN | 0.177132 | 0.435309 | 0.465306 | 0.001446 | 0.001501 | 0.001507 |
| vector_traits__no_variadic.test | RUN | 0.192774 | 0.462430 | 0.523373 | 0.001333 | 0.001459 | 0.001361 |
| vector_value_at.test | RUN | 0.159882 | 0.331755 | 0.424433 | 0.001453 | 0.001482 | 0.001648 |
| zip_view.test | RUN | 0.319655 | 0.803699 | 1.091313 | 0.001578 | 0.001428 | 0.001383 |
| zip_view2.test | RUN | 0.250273 | 0.637132 | 0.851631 | 0.001291 | 0.001328 | 0.001277 |
| zip_view_ignore.test | RUN | 0.232073 | 0.626315 | 0.750746 | 0.001518 | 0.001525 | 0.001583 |
| repetitive_view.test | RUN | 0.415010 | 0.955224 | 1.483170 | 0.001584 | 0.001412 | 0.001427 |
| deduce_sequence.test | RUN | 0.193965 | 0.457825 | 0.569997 | 0.001320 | 0.001206 | 0.001417 |
| adapt_adt_named.test | RUN | 0.230981 | 0.572291 | 0.733844 | 0.001358 | 0.001402 | 0.001471 |
| adapt_adt_named_empty.test | RUN | 0.207219 | 0.525759 | 0.630045 | 0.001457 | 0.001426 | 0.001511 |
| adapt_adt.test | RUN | 0.266830 | 0.863595 | 0.882766 | 0.001342 | 0.001641 | 0.001209 |
| adapt_adt_empty.test | RUN | 0.204166 | 0.525590 | 0.632364 | 0.001464 | 0.001224 | 0.001396 |
| adapt_assoc_adt_named.test | RUN | 0.273383 | 0.719922 | 0.792324 | 0.001384 | 0.001479 | 0.001507 |
| adapt_assoc_adt_named_empty.test | RUN | 0.209124 | 0.535299 | 0.620663 | 0.001530 | 0.001593 | 0.001398 |
| adapt_assoc_adt.test | RUN | 0.270674 | 0.717715 | 0.828253 | 0.001816 | 0.001511 | 0.001542 |
| adapt_assoc_adt_empty.test | RUN | 0.202064 | 0.553913 | 0.603703 | 0.001558 | 0.001457 | 0.001579 |
| adapt_assoc_struct_named.test | RUN | 0.264224 | 0.673742 | 0.787140 | 0.001490 | 0.001588 | 0.001416 |
| adapt_assoc_struct_named_empty.test | RUN | 0.201511 | 0.533983 | 0.617669 | 0.001505 | 0.001629 | 0.001667 |
| adapt_assoc_struct.test | RUN | 0.230839 | 0.631506 | 0.727611 | 0.001460 | 0.001576 | 0.001511 |
| adapt_assoc_struct_empty.test | RUN | 0.196192 | 0.535255 | 0.618316 | 0.001275 | 0.001393 | 0.001447 |
| adapt_assoc_tpl_adt.test | RUN | 0.275311 | 0.734358 | 0.866407 | 0.001418 | 0.001433 | 0.001510 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.199831 | 0.523827 | 0.621868 | 0.001594 | 0.001473 | 0.001615 |
| adapt_assoc_tpl_struct.test | RUN | 0.221436 | 0.621324 | 0.707250 | 0.001349 | 0.001574 | 0.001438 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.208011 | 0.532409 | 0.615026 | 0.001411 | 0.001570 | 0.001154 |
| adapt_struct_named.test | RUN | 0.228804 | 0.639614 | 0.712197 | 0.001407 | 0.001566 | 0.001414 |
| adapt_struct_named_empty.test | RUN | 0.204798 | 0.536717 | 0.616669 | 0.001357 | 0.001480 | 0.001527 |
| adapt_struct.test | RUN | 0.254326 | 0.734904 | 0.816614 | 0.001399 | 0.001663 | 0.001509 |
| adapt_struct_empty.test | RUN | 0.208199 | 0.529841 | 0.602160 | 0.001513 | 0.001532 | 0.001370 |
| adapt_tpl_adt.test | RUN | 0.253201 | 0.837811 | 0.856099 | 0.001405 | 0.001065 | 0.001439 |
| adapt_tpl_adt_empty.test | RUN | 0.204198 | 0.535299 | 0.612746 | 0.001616 | 0.001636 | 0.001392 |
| adapt_tpl_struct.test | RUN | 0.225963 | 0.612383 | 0.663306 | 0.001496 | 0.001022 | 0.001556 |
| adapt_tpl_struct_empty.test | RUN | 0.206077 | 0.542321 | 0.622146 | 0.001196 | 0.001132 | 0.001456 |
| adt_attribute_proxy.test | RUN | 0.228336 | 0.358772 | 0.649052 | 0.001401 | 0.001417 | 0.001466 |
| define_struct.test | RUN | 0.274859 | 0.747951 | 0.846254 | 0.001380 | 0.001496 | 0.001487 |
| define_struct_empty.test | RUN | 0.246069 | 0.617207 | 0.687826 | 0.001435 | 0.001373 | 0.001450 |
| define_struct_move.test | RUN | 0.159352 | 0.340196 | 0.413173 | 0.001316 | 0.001662 | 0.001349 |
| define_struct_inline.test | RUN | 0.278031 | 0.870913 | 0.981393 | 0.001338 | 0.001634 | 0.001500 |
| define_struct_inline_empty.test | RUN | 0.240237 | 0.615285 | 0.710905 | 0.001448 | 0.001387 | 0.001542 |
| define_struct_inline_move.test | RUN | 0.157054 | 0.331131 | 0.424551 | 0.001534 | 0.001540 | 0.001427 |
| define_assoc_struct.test | RUN | 0.270009 | 0.696439 | 0.812624 | 0.001441 | 0.001467 | 0.001427 |
| define_assoc_struct_empty.test | RUN | 0.240784 | 0.609460 | 0.713828 | 0.001444 | 0.001489 | 0.001550 |
| define_assoc_struct_move.test | RUN | 0.156115 | 0.358789 | 0.406819 | 0.001317 | 0.001305 | 0.001509 |
| define_tpl_struct.test | RUN | 0.263811 | 0.710889 | 0.812422 | 0.001546 | 0.001693 | 0.001180 |
| define_tpl_struct_empty.test | RUN | 0.252080 | 0.616157 | 0.703535 | 0.001447 | 0.001570 | 0.001365 |
| define_tpl_struct_move.test | RUN | 0.164431 | 0.351777 | 0.428373 | 0.001446 | 0.001502 | 0.001520 |
| define_tpl_struct_inline.test | RUN | 0.278571 | 0.813430 | 0.889718 | 0.001425 | 0.001444 | 0.001665 |
| define_tpl_struct_inline_empty.test | RUN | 0.237018 | 0.609136 | 0.702911 | 0.001350 | 0.001492 | 0.001470 |
| define_tpl_struct_inline_move.test | RUN | 0.159166 | 0.342564 | 0.427176 | 0.001276 | 0.001361 | 0.001422 |
| define_assoc_tpl_struct.test | RUN | 0.265557 | 0.699119 | 0.838150 | 0.001586 | 0.001382 | 0.001532 |
| define_assoc_tpl_struct_empty.test | RUN | 0.245638 | 0.615904 | 0.715045 | 0.001315 | 0.001303 | 0.001177 |
| define_assoc_tpl_struct_move.test | RUN | 0.160993 | 0.339644 | 0.422183 | 0.001527 | 0.001394 | 0.001510 |
| std_tuple.test | RUN | 0.164017 | 0.384852 | 0.460018 | 0.001308 | 0.001507 | 0.001396 |
| std_tuple_iterator.test | RUN | 0.163042 | 0.391234 | 0.492061 | 0.001353 | 0.001413 | 0.001444 |
| ref_vector.test | RUN | 0.179891 | 0.396982 | 0.516253 | 0.001500 | 0.001419 | 0.001521 |
| flatten_view.test | RUN | 0.196169 | 0.503246 | 0.596728 | 0.001430 | 0.001513 | 0.001377 |
| github-159.test | COMPILE | 0.085488 | 0.190613 | 0.226706 | — | — | — |
| github-176.test | RUN | 0.180997 | 0.470986 | 0.513939 | 0.001406 | 0.001470 | 0.001459 |
| size.test | COMPILE | 0.155044 | 0.355197 | 0.411648 | — | — | — |
| fused.test | RUN | 0.214475 | 0.501202 | 0.581141 | 0.001212 | 0.001527 | 0.001473 |
| fused_function_object.test | RUN | 0.159882 | 0.390499 | 0.437191 | 0.001494 | 0.001588 | 0.001392 |
| fused_procedure.test | RUN | 0.203907 | 0.458248 | 0.548565 | 0.001397 | 0.001521 | 0.001471 |
| unfused.test | RUN | 0.169835 | 0.370810 | 0.461215 | 0.001395 | 0.001271 | 0.001425 |
| unfused_typed.test | RUN | 0.167434 | 0.407562 | 0.482088 | 0.001441 | 0.001583 | 0.001517 |
| make_fused.test | RUN | 0.217640 | 0.478973 | 0.587339 | 0.001371 | 0.001532 | 0.001168 |
| make_fused_function_object.test | RUN | 0.163879 | 0.382800 | 0.445972 | 0.001329 | 0.001474 | 0.001469 |
| make_fused_procedure.test | RUN | 0.218283 | 0.457454 | 0.558683 | 0.001504 | 0.001507 | 0.001463 |
| make_unfused.test | RUN | 0.161840 | 0.377639 | 0.457473 | 0.001558 | 0.001574 | 0.001468 |
| invoke.test | RUN | 0.390601 | 1.299464 | 1.579411 | 0.001324 | 0.001365 | 0.001412 |
| invoke_function_object.test | RUN | 0.201045 | 0.476408 | 0.596097 | 0.001592 | 0.001572 | 0.001489 |
| invoke_procedure.test | RUN | 0.320214 | 0.969050 | 1.187763 | 0.001289 | 0.001435 | 0.001538 |
| swap.test | RUN | 0.244068 | 0.603824 | 0.722910 | 0.001373 | 0.001428 | 0.001587 |
| is_sequence.test | COMPILE | 0.042317 | 0.090828 | 0.099341 | — | — | — |
| is_view.test | COMPILE | 0.042256 | 0.092068 | 0.099664 | — | — | — |
| pair_deque.test | COMPILE | 0.089322 | 0.194137 | 0.218654 | — | — | — |
| pair_list.test | COMPILE | 0.089821 | 0.197701 | 0.220300 | — | — | — |
| pair_map.test | COMPILE | 0.092074 | 0.228078 | 0.229449 | — | — | — |
| pair_set.test | COMPILE | 0.094423 | 0.236669 | 0.227207 | — | — | — |
| pair_vector.test | COMPILE | 0.090744 | 0.242354 | 0.221229 | — | — | — |
| pair_nest.test | COMPILE | 0.040375 | 0.110488 | 0.094721 | — | — | — |
| index_sequence.test | COMPILE | 0.033816 | 0.057512 | 0.066681 | — | — | — |
| and.test | COMPILE | 0.026610 | 0.045205 | 0.053242 | — | — | — |
| tag_of.test | COMPILE | 0.042398 | 0.087596 | 0.094040 | — | — | — |
| unused.test | COMPILE | 0.023793 | 0.058663 | 0.056174 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.041416 | 0.064536 | 0.092793 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.028371 | 0.077469 | 0.073128 | — | — | — |
| quick.test | RUN | 0.117892 | 0.276059 | 0.275672 | 0.000436 | 0.001053 | 0.001058 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 1.003×, 0.987× | 1.018× |
| clang | 0.999× | 0.988×, 1.011× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000890s | 0.000901s | 0.000895s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000868s | 0.000867s | 0.000877s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000870s | 0.000888s | 0.000884s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000862s | 0.000865s | 0.000882s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000865s | 0.000863s | 0.000869s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000866s | 0.000867s | 0.000873s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000884s | 0.000867s | 0.000907s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000885s | 0.000872s | 0.000876s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000872s | 0.000880s | 0.000907s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000847s | 0.000876s | 0.000888s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000894s | 0.000890s | 0.000874s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000866s | 0.000890s | 0.000876s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000878s | 0.000880s | 0.000877s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000863s | 0.000885s | 0.000892s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000879s | 0.000891s | 0.000889s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000874s | 0.000878s | 0.000868s | byte equality observed |
| adapt_struct.test | 10 | 0.000883s | 0.000890s | 0.000911s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000877s | 0.000876s | 0.000877s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000888s | 0.000871s | 0.000893s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000883s | 0.000874s | 0.000875s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000879s | 0.000868s | 0.000899s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000872s | 0.000841s | 0.000883s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000868s | 0.000864s | 0.000895s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000870s | 0.000854s | 0.000875s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000869s | 0.000859s | 0.000875s | byte equality observed |
| all.test | 10 | 0.000855s | 0.000860s | 0.000879s | byte equality observed |
| any.test | 10 | 0.000868s | 0.000826s | 0.000879s | byte equality observed |
| array.test | 10 | 0.000869s | 0.000850s | 0.000878s | byte equality observed |
| as_deque.test | 10 | 0.000863s | 0.000847s | 0.000873s | byte equality observed |
| as_list.test | 10 | 0.000900s | 0.000898s | 0.000894s | byte equality observed |
| as_map.test | 10 | 0.000903s | 0.000895s | 0.000908s | byte equality observed |
| as_map_assoc.test | 10 | 0.000891s | 0.000880s | 0.000895s | byte equality observed |
| as_set.test | 10 | 0.000906s | 0.000900s | 0.000886s | byte equality observed |
| as_vector.test | 10 | 0.000903s | 0.000912s | 0.000926s | byte equality observed |
| back_extended_deque.test | 10 | 0.000866s | 0.000857s | 0.000877s | byte equality observed |
| boost_array.test | 10 | 0.000875s | 0.000835s | 0.000868s | byte equality observed |
| boost_tuple.test | 10 | 0.000897s | 0.000883s | 0.000886s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000868s | 0.000863s | 0.000860s | byte equality observed |
| clear.test | 10 | 0.000889s | 0.000889s | 0.000904s | byte equality observed |
| cons.test | 10 | 0.000911s | 0.000890s | 0.000904s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000896s | 0.000857s | 0.000892s | byte equality observed |
| convert_deque.test | 10 | 0.000902s | 0.000875s | 0.000884s | byte equality observed |
| convert_list.test | 10 | 0.000881s | 0.000890s | 0.000878s | byte equality observed |
| convert_std_pair.test | 10 | 0.000881s | 0.000867s | 0.000859s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000867s | 0.000858s | 0.000890s | byte equality observed |
| convert_vector.test | 10 | 0.000883s | 0.000856s | 0.000860s | byte equality observed |
| copy.test | 10 | 0.000871s | 0.000853s | 0.000874s | byte equality observed |
| count.test | 10 | 0.000875s | 0.000854s | 0.000879s | byte equality observed |
| count_if.test | 10 | 0.000872s | 0.000855s | 0.000875s | byte equality observed |
| deduce_sequence.test | 10 | 0.000872s | 0.000845s | 0.000876s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000913s | 0.000888s | 0.000894s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000895s | 0.000864s | 0.000907s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000865s | 0.000830s | 0.000878s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000881s | 0.000876s | 0.000895s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000893s | 0.000864s | 0.000885s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000852s | 0.000841s | 0.000882s | byte equality observed |
| define_struct.test | 10 | 0.000903s | 0.000869s | 0.000905s | byte equality observed |
| define_struct_empty.test | 10 | 0.000877s | 0.000856s | 0.000892s | byte equality observed |
| define_struct_inline.test | 10 | 0.000921s | 0.000877s | 0.000886s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000886s | 0.000849s | 0.000896s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000871s | 0.000849s | 0.000878s | byte equality observed |
| define_struct_move.test | 10 | 0.000874s | 0.000858s | 0.000864s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000901s | 0.000890s | 0.000893s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000899s | 0.000869s | 0.000888s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000906s | 0.000863s | 0.000892s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000891s | 0.000871s | 0.000882s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000864s | 0.000844s | 0.000878s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000871s | 0.000872s | 0.000887s | byte equality observed |
| deque_comparison.test | 10 | 0.000875s | 0.000883s | 0.000886s | byte equality observed |
| deque_construction.test | 10 | 0.000873s | 0.000845s | 0.000889s | byte equality observed |
| deque_copy.test | 10 | 0.000865s | 0.000842s | 0.000893s | byte equality observed |
| deque_hash.test | 10 | 0.000869s | 0.000865s | 0.000876s | byte equality observed |
| deque_iterator.test | 10 | 0.000869s | 0.000868s | 0.000891s | byte equality observed |
| deque_make.test | 10 | 0.000892s | 0.000870s | 0.000904s | byte equality observed |
| deque_misc.test | 10 | 0.000868s | 0.000866s | 0.000897s | byte equality observed |
| deque_move.test | 10 | 0.000895s | 0.000890s | 0.000899s | byte equality observed |
| deque_mutate.test | 10 | 0.000880s | 0.000875s | 0.000884s | byte equality observed |
| deque_nest.test | 10 | 0.000882s | 0.000881s | 0.000902s | byte equality observed |
| deque_tie.test | 10 | 0.000870s | 0.000871s | 0.000896s | byte equality observed |
| deque_value_at.test | 10 | 0.000866s | 0.000857s | 0.000890s | byte equality observed |
| erase.test | 10 | 0.000883s | 0.000886s | 0.000895s | byte equality observed |
| erase_key.test | 10 | 0.000914s | 0.000902s | 0.000902s | byte equality observed |
| filter.test | 10 | 0.000880s | 0.000859s | 0.000886s | byte equality observed |
| filter_if.test | 10 | 0.000891s | 0.000890s | 0.000898s | byte equality observed |
| filter_view.test | 10 | 0.000890s | 0.000915s | 0.000892s | byte equality observed |
| find.test | 10 | 0.000888s | 0.000885s | 0.000918s | byte equality observed |
| find_if.test | 10 | 0.000880s | 0.000847s | 0.000885s | byte equality observed |
| flatten.test | 10 | 0.000878s | 0.000860s | 0.000911s | byte equality observed |
| flatten_view.test | 10 | 0.000878s | 0.000866s | 0.000877s | byte equality observed |
| fold.test | 10 | 0.000877s | 0.000877s | 0.000887s | byte equality observed |
| for_each.test | 10 | 0.000904s | 0.000867s | 0.000885s | byte equality observed |
| front_extended_deque.test | 10 | 0.000875s | 0.000841s | 0.000888s | byte equality observed |
| fused.test | 10 | 0.000870s | 0.000853s | 0.000871s | byte equality observed |
| fused_function_object.test | 10 | 0.000853s | 0.000843s | 0.000865s | byte equality observed |
| fused_procedure.test | 10 | 0.000853s | 0.000849s | 0.000858s | byte equality observed |
| github-176.test | 10 | 0.000870s | 0.000831s | 0.000861s | byte equality observed |
| hash.test | 10 | 0.000879s | 0.000871s | 0.000910s | byte equality observed |
| identity_view.test | 10 | 0.000891s | 0.000892s | 0.000904s | byte equality observed |
| insert.test | 10 | 0.000925s | 0.000924s | 0.000925s | byte equality observed |
| insert_range.test | 10 | 0.000909s | 0.000874s | 0.000925s | byte equality observed |
| invoke.test | 10 | 0.000883s | 0.000847s | 0.000875s | byte equality observed |
| invoke_function_object.test | 10 | 0.000879s | 0.000863s | 0.000863s | byte equality observed |
| invoke_procedure.test | 10 | 0.000886s | 0.000860s | 0.000884s | byte equality observed |
| io.test | 10 | 0.001006s | 0.000971s | 0.001011s | byte equality observed |
| iter_fold.test | 10 | 0.000898s | 0.000874s | 0.000919s | byte equality observed |
| iterator_range.test | 10 | 0.000907s | 0.000902s | 0.000903s | byte equality observed |
| join.test | 10 | 0.000855s | 0.000851s | 0.000869s | byte equality observed |
| joint_view.test | 10 | 0.000929s | 0.000907s | 0.000903s | byte equality observed |
| list_comparison.test | 10 | 0.000861s | 0.000854s | 0.000854s | byte equality observed |
| list_construction.test | 10 | 0.000852s | 0.000852s | 0.000885s | byte equality observed |
| list_copy.test | 10 | 0.000891s | 0.000857s | 0.000857s | byte equality observed |
| list_hash.test | 10 | 0.000873s | 0.000844s | 0.000896s | byte equality observed |
| list_iterator.test | 10 | 0.000878s | 0.000842s | 0.000873s | byte equality observed |
| list_make.test | 10 | 0.000870s | 0.000834s | 0.000875s | byte equality observed |
| list_misc.test | 10 | 0.000886s | 0.000832s | 0.000882s | byte equality observed |
| list_mutate.test | 10 | 0.000867s | 0.000852s | 0.000858s | byte equality observed |
| list_nest.test | 10 | 0.000856s | 0.000859s | 0.000906s | byte equality observed |
| list_tie.test | 10 | 0.000861s | 0.000849s | 0.000871s | byte equality observed |
| list_value_at.test | 10 | 0.000877s | 0.000848s | 0.000881s | byte equality observed |
| make_fused.test | 10 | 0.000869s | 0.000855s | 0.000880s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000881s | 0.000860s | 0.000877s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000885s | 0.000845s | 0.000874s | byte equality observed |
| make_list.test | 10 | 0.000872s | 0.000853s | 0.000886s | byte equality observed |
| make_unfused.test | 10 | 0.000881s | 0.000851s | 0.000884s | byte equality observed |
| make_vector.test | 10 | 0.000881s | 0.000878s | 0.000883s | byte equality observed |
| map.test | 10 | 0.000908s | 0.000876s | 0.000882s | byte equality observed |
| map_comparison.test | 10 | 0.000870s | 0.000849s | 0.000875s | byte equality observed |
| map_construction.test | 10 | 0.000880s | 0.000838s | 0.000867s | byte equality observed |
| map_copy.test | 10 | 0.000892s | 0.000841s | 0.000885s | byte equality observed |
| map_misc.test | 10 | 0.000855s | 0.000873s | 0.000854s | byte equality observed |
| map_move.test | 10 | 0.000874s | 0.000871s | 0.000893s | byte equality observed |
| map_mutate.test | 10 | 0.000867s | 0.000856s | 0.000852s | byte equality observed |
| map_tie.test | 10 | 0.000857s | 0.000840s | 0.000859s | byte equality observed |
| move.test | 10 | 0.000879s | 0.000844s | 0.000869s | byte equality observed |
| nil.test | 10 | 0.000871s | 0.000844s | 0.000877s | byte equality observed |
| none.test | 10 | 0.000859s | 0.000833s | 0.000878s | byte equality observed |
| nview.test | 10 | 0.000894s | 0.000864s | 0.000863s | byte equality observed |
| pop_back.test | 10 | 0.000912s | 0.000888s | 0.000898s | byte equality observed |
| pop_front.test | 10 | 0.000895s | 0.000875s | 0.000895s | byte equality observed |
| push_back.test | 10 | 0.000910s | 0.000878s | 0.000906s | byte equality observed |
| push_front.test | 10 | 0.000903s | 0.000866s | 0.000883s | byte equality observed |
| quick.test | 10 | 0.000417s | 0.000816s | 0.000852s | byte equality observed |
| ref_vector.test | 10 | 0.000885s | 0.000851s | 0.000887s | byte equality observed |
| remove.test | 10 | 0.000914s | 0.000893s | 0.000893s | byte equality observed |
| remove_if.test | 10 | 0.000904s | 0.000867s | 0.000896s | byte equality observed |
| repetitive_view.test | 10 | 0.000875s | 0.000847s | 0.000858s | byte equality observed |
| replace.test | 10 | 0.000891s | 0.000863s | 0.000887s | byte equality observed |
| replace_if.test | 10 | 0.000900s | 0.000859s | 0.000902s | byte equality observed |
| reverse.test | 10 | 0.000886s | 0.000872s | 0.000882s | byte equality observed |
| reverse_fold.test | 10 | 0.000894s | 0.000855s | 0.000887s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000879s | 0.000868s | 0.000907s | byte equality observed |
| reverse_view.test | 10 | 0.000883s | 0.000867s | 0.000916s | byte equality observed |
| segmented_find.test | 10 | 0.000847s | 0.000861s | 0.000882s | byte equality observed |
| segmented_find_if.test | 10 | 0.000843s | 0.000843s | 0.000888s | byte equality observed |
| segmented_fold.test | 10 | 0.000882s | 0.000867s | 0.000888s | byte equality observed |
| segmented_for_each.test | 10 | 0.000894s | 0.000869s | 0.000906s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000886s | 0.000917s | 0.000909s | byte equality observed |
| set.test | 10 | 0.000881s | 0.000886s | 0.000884s | byte equality observed |
| single_view.test | 10 | 0.000910s | 0.000889s | 0.000896s | byte equality observed |
| std_array.test | 10 | 0.000867s | 0.000838s | 0.000872s | byte equality observed |
| std_pair.test | 10 | 0.000893s | 0.000877s | 0.000896s | byte equality observed |
| std_tuple.test | 10 | 0.000863s | 0.000844s | 0.000870s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000858s | 0.000851s | 0.000873s | byte equality observed |
| swap.test | 10 | 0.000870s | 0.000836s | 0.000861s | byte equality observed |
| transform.test | 10 | 0.000884s | 0.000876s | 0.000886s | byte equality observed |
| transform_view.test | 10 | 0.000892s | 0.000900s | 0.000908s | byte equality observed |
| tuple_comparison.test | 10 | 0.000871s | 0.000858s | 0.000849s | byte equality observed |
| tuple_construction.test | 10 | 0.000859s | 0.000865s | 0.000856s | byte equality observed |
| tuple_conversion.test | 10 | 0.000881s | 0.000855s | 0.000859s | byte equality observed |
| tuple_copy.test | 10 | 0.000879s | 0.000858s | 0.000867s | byte equality observed |
| tuple_element.test | 10 | 0.000863s | 0.000849s | 0.000872s | byte equality observed |
| tuple_hash.test | 10 | 0.000866s | 0.000863s | 0.000875s | byte equality observed |
| tuple_make.test | 10 | 0.000853s | 0.000852s | 0.000879s | byte equality observed |
| tuple_misc.test | 10 | 0.000853s | 0.000860s | 0.000892s | byte equality observed |
| tuple_mutate.test | 10 | 0.000858s | 0.000858s | 0.000874s | byte equality observed |
| tuple_nest.test | 10 | 0.000855s | 0.000860s | 0.000858s | byte equality observed |
| tuple_tie.test | 10 | 0.000862s | 0.000848s | 0.000859s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000843s | 0.000845s | 0.000882s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000859s | 0.000855s | 0.000874s | byte equality observed |
| unfused.test | 10 | 0.000845s | 0.000863s | 0.000852s | byte equality observed |
| unfused_typed.test | 10 | 0.000855s | 0.000843s | 0.000868s | byte equality observed |
| vector_comparison.test | 10 | 0.000856s | 0.000844s | 0.000853s | byte equality observed |
| vector_construction.test | 10 | 0.000832s | 0.000848s | 0.000854s | byte equality observed |
| vector_conversion.test | 10 | 0.000874s | 0.000837s | 0.000865s | byte equality observed |
| vector_copy.test | 10 | 0.000844s | 0.000859s | 0.000880s | byte equality observed |
| vector_hash.test | 10 | 0.000863s | 0.000860s | 0.000864s | byte equality observed |
| vector_iterator.test | 10 | 0.000845s | 0.000867s | 0.000866s | byte equality observed |
| vector_make.test | 10 | 0.000880s | 0.000856s | 0.000854s | byte equality observed |
| vector_misc.test | 10 | 0.000849s | 0.000846s | 0.000868s | byte equality observed |
| vector_move.test | 10 | 0.000875s | 0.000870s | 0.000877s | byte equality observed |
| vector_mutate.test | 10 | 0.000865s | 0.000854s | 0.000852s | byte equality observed |
| vector_n.test | 10 | 0.000899s | 0.000874s | 0.000895s | byte equality observed |
| vector_nest.test | 10 | 0.000861s | 0.000864s | 0.000866s | byte equality observed |
| vector_tie.test | 10 | 0.000856s | 0.000847s | 0.000881s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000875s | 0.000844s | 0.000885s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000870s | 0.000859s | 0.000860s | byte equality observed |
| vector_value_at.test | 10 | 0.000856s | 0.000866s | 0.000881s | byte equality observed |
| zip.test | 10 | 0.000863s | 0.000860s | 0.000863s | byte equality observed |
| zip2.test | 10 | 0.000868s | 0.000835s | 0.000873s | byte equality observed |
| zip_ignore.test | 10 | 0.000872s | 0.000828s | 0.000883s | byte equality observed |
| zip_view.test | 10 | 0.000865s | 0.000852s | 0.000885s | byte equality observed |
| zip_view2.test | 10 | 0.000860s | 0.000836s | 0.000892s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000861s | 0.000857s | 0.000869s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
