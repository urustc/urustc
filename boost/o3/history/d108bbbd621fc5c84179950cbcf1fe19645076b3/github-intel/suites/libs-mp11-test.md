# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.039161 | 0.082301 | 0.117363 | — | — | — |
| complex_h.test | COMPILE | 0.165902 | 0.345369 | 0.478298 | — | — | — |
| mp_size.test | RUN | 0.196620 | 1.111637 | 0.639878 | 0.001388 | 0.001546 | 0.001397 |
| mp_size_2.test | RUN | 0.016372 | 0.039579 | 0.053098 | 0.000561 | 0.000614 | 0.001470 |
| mp_empty.test | RUN | 0.177121 | 0.692108 | 0.589208 | 0.001483 | 0.001473 | 0.001366 |
| mp_empty_2.test | RUN | 0.016610 | 0.041110 | 0.058530 | 0.000567 | 0.000638 | 0.001360 |
| mp_assign.test | RUN | 0.209441 | 1.461579 | 0.801149 | 0.001706 | 0.001526 | 0.001426 |
| mp_assign_2.test | RUN | 0.015978 | 0.038850 | 0.056850 | 0.000626 | 0.000619 | 0.001262 |
| mp_clear.test | RUN | 0.178073 | 0.642401 | 0.601165 | 0.001450 | 0.001493 | 0.001460 |
| mp_clear_2.test | RUN | 0.017297 | 0.039062 | 0.051506 | 0.000516 | 0.000549 | 0.001468 |
| mp_front.test | RUN | 0.196947 | 0.990097 | 0.661330 | 0.001745 | 0.001436 | 0.001376 |
| mp_front_2.test | RUN | 0.015437 | 0.039506 | 0.055346 | 0.000600 | 0.000611 | 0.001438 |
| mp_pop_front.test | RUN | 0.199349 | 1.036555 | 0.666325 | 0.001485 | 0.001440 | 0.001592 |
| mp_pop_front_2.test | RUN | 0.017580 | 0.039073 | 0.054403 | 0.000608 | 0.000605 | 0.001308 |
| mp_second.test | RUN | 0.193699 | 0.644983 | 0.646383 | 0.001410 | 0.001448 | 0.001379 |
| mp_second_2.test | RUN | 0.017035 | 0.039885 | 0.055476 | 0.000571 | 0.000601 | 0.001579 |
| mp_third.test | RUN | 0.182338 | 0.603830 | 0.607543 | 0.001410 | 0.001486 | 0.001395 |
| mp_third_2.test | RUN | 0.015285 | 0.038025 | 0.052490 | 0.000578 | 0.000643 | 0.001260 |
| mp_push_front.test | RUN | 0.238044 | 2.238347 | 1.086848 | 0.001504 | 0.001548 | 0.001526 |
| mp_push_front_2.test | RUN | 0.015488 | 0.038244 | 0.052737 | 0.000551 | 0.000623 | 0.001428 |
| mp_push_back.test | RUN | 0.239863 | 2.255451 | 1.122150 | 0.001308 | 0.001527 | 0.001481 |
| mp_push_back_2.test | RUN | 0.014629 | 0.041057 | 0.054548 | 0.000611 | 0.000662 | 0.001369 |
| mp_rename.test | RUN | 0.228006 | 2.057825 | 0.967007 | 0.001434 | 0.001606 | 0.001468 |
| mp_rename_2.test | RUN | 0.015776 | 0.039829 | 0.056506 | 0.000536 | 0.000630 | 0.001397 |
| mp_append.test | RUN | 0.233453 | 2.334365 | 1.016781 | 0.001464 | 0.001536 | 0.001500 |
| mp_append_2.test | RUN | 0.575828 | 5.278623 | 1.381626 | 0.001485 | 0.001460 | 0.001331 |
| mp_append_3.test | RUN | 0.015442 | 0.039954 | 0.054880 | 0.000648 | 0.000612 | 0.001483 |
| mp_append_sf.test | RUN | 0.171229 | 0.575737 | 0.551589 | 0.001501 | 0.001484 | 0.001434 |
| mp_replace_front.test | RUN | 0.216063 | 1.658344 | 0.855203 | 0.001377 | 0.001519 | 0.001472 |
| mp_replace_front_2.test | RUN | 0.016195 | 0.038961 | 0.052986 | 0.000519 | 0.000589 | 0.001512 |
| mp_replace_second.test | RUN | 0.203314 | 1.074581 | 0.765402 | 0.001463 | 0.001462 | 0.001415 |
| mp_replace_second_2.test | RUN | 0.015495 | 0.039592 | 0.056855 | 0.000617 | 0.000563 | 0.001400 |
| mp_replace_third.test | RUN | 0.193634 | 0.879320 | 0.694991 | 0.001296 | 0.001424 | 0.001582 |
| mp_replace_third_2.test | RUN | 0.015861 | 0.039523 | 0.056146 | 0.000503 | 0.000575 | 0.001449 |
| mp_apply_q.test | RUN | 0.224736 | 2.053801 | 0.923052 | 0.001441 | 0.001504 | 0.001361 |
| mp_apply_q_sf.test | RUN | 0.178934 | 0.583068 | 0.582825 | 0.001359 | 0.001433 | 0.001481 |
| mp_is_list.test | RUN | 0.184778 | 0.695789 | 0.601472 | 0.001393 | 0.001453 | 0.001341 |
| mp_list_c.test | RUN | 0.192179 | 0.851545 | 0.651467 | 0.001403 | 0.001524 | 0.001515 |
| mp_transform_front.test | RUN | 0.207305 | 1.673544 | 0.844940 | 0.001331 | 0.001446 | 0.001342 |
| mp_transform_front_2.test | RUN | 0.016420 | 0.039076 | 0.053146 | 0.000601 | 0.000736 | 0.001440 |
| mp_transform_second.test | RUN | 0.200000 | 1.409904 | 0.768384 | 0.001340 | 0.001467 | 0.001323 |
| mp_transform_second_2.test | RUN | 0.014372 | 0.041095 | 0.052209 | 0.000566 | 0.000651 | 0.001353 |
| mp_transform_third.test | RUN | 0.182185 | 1.068556 | 0.653550 | 0.001528 | 0.001557 | 0.001371 |
| mp_transform_third_2.test | RUN | 0.015878 | 0.039951 | 0.056535 | 0.000626 | 0.000579 | 0.001391 |
| mp_list_v.test | RUN | 0.014833 | 0.039101 | 0.050352 | 0.000575 | 0.000612 | 0.001219 |
| mp_rename_v.test | RUN | 0.018540 | 0.039267 | 0.055737 | 0.000570 | 0.000590 | 0.001387 |
| mp_is_value_list.test | RUN | 0.165559 | 0.428085 | 0.538197 | 0.001428 | 0.001379 | 0.001457 |
| mp_transform.test | RUN | 0.460532 | 3.516138 | 1.770911 | 0.001384 | 0.001441 | 0.001566 |
| mp_transform_2.test | RUN | 0.165704 | 0.388787 | 0.529371 | 0.001248 | 0.001500 | 0.001484 |
| mp_transform_q.test | RUN | 0.448491 | 3.338019 | 1.712332 | 0.001437 | 0.001545 | 0.001435 |
| mp_transform_q_2.test | RUN | 0.435837 | 1.047931 | 2.182099 | 0.001585 | 0.001428 | 0.001482 |
| mp_transform_sf.test | RUN | 0.184197 | 0.584568 | 0.610719 | 0.001390 | 0.001421 | 0.001549 |
| mp_transform_if.test | RUN | 0.231870 | 1.679452 | 0.907665 | 0.001550 | 0.001369 | 0.001431 |
| mp_transform_if_q.test | RUN | 0.230685 | 1.675000 | 0.923998 | 0.001416 | 0.001346 | 0.001294 |
| mp_filter.test | RUN | 0.204910 | 0.979742 | 0.684648 | 0.001424 | 0.001524 | 0.001391 |
| mp_fill.test | RUN | 0.195088 | 0.732199 | 0.641649 | 0.001466 | 0.001459 | 0.001411 |
| mp_fill_2.test | RUN | 0.029217 | 0.061161 | 0.090812 | 0.000620 | 0.000626 | 0.001473 |
| mp_count.test | RUN | 0.373439 | 1.753951 | 1.040661 | 0.001394 | 0.001351 | 0.001356 |
| mp_count_if.test | RUN | 0.396539 | 1.795539 | 1.127787 | 0.001227 | 0.001550 | 0.001580 |
| mp_count_if_q.test | RUN | 0.187976 | 1.181070 | 0.663816 | 0.001467 | 0.001354 | 0.001386 |
| mp_contains.test | RUN | 0.186360 | 0.714753 | 0.619512 | 0.001486 | 0.001384 | 0.001394 |
| mp_starts_with.test | RUN | 0.187235 | 0.713953 | 0.608410 | 0.001329 | 0.001507 | 0.001417 |
| mp_starts_with_sf.test | RUN | 0.183334 | 0.605947 | 0.598359 | 0.001336 | 0.001083 | 0.001476 |
| mp_repeat.test | RUN | 0.263569 | 2.979862 | 1.187483 | 0.001377 | 0.001589 | 0.001383 |
| mp_repeat_2.test | RUN | 0.029664 | 0.063179 | 0.093000 | 0.000560 | 0.000630 | 0.001362 |
| mp_repeat_3.test | RUN | 0.249964 | 0.381157 | 0.570023 | 0.001391 | 0.001481 | 0.001349 |
| mp_product.test | RUN | 0.233407 | 1.793617 | 0.838117 | 0.001338 | 0.001607 | 0.001364 |
| mp_drop.test | RUN | 0.249444 | 2.269132 | 0.988728 | 0.001340 | 0.001462 | 0.001452 |
| mp_drop_2.test | RUN | 0.028958 | 0.064157 | 0.092108 | 0.000582 | 0.000633 | 0.001441 |
| mp_iota.test | RUN | 0.216496 | 1.912976 | 0.846527 | 0.001338 | 0.001414 | 0.001468 |
| mp_iota_2.test | RUN | 0.233334 | 2.254007 | 0.993362 | 0.001313 | 0.001465 | 0.001249 |
| mp_at.test | RUN | 0.197943 | 0.989211 | 0.695148 | 0.001268 | 0.001340 | 0.001459 |
| mp_at_2.test | RUN | 0.028719 | 0.056262 | 0.092396 | 0.000595 | 0.000617 | 0.001443 |
| mp_at_sf.test | RUN | 0.183662 | 0.593276 | 0.599587 | 0.001440 | 0.001621 | 0.001226 |
| mp_take.test | RUN | 0.316068 | 2.951037 | 1.212757 | 0.001430 | 0.001501 | 0.001448 |
| mp_take_2.test | RUN | 0.029374 | 0.060754 | 0.090286 | 0.000565 | 0.000541 | 0.001407 |
| mp_slice.test | RUN | 0.400002 | 2.988635 | 1.530484 | 0.001441 | 0.001400 | 0.001437 |
| mp_slice_2.test | RUN | 0.028631 | 0.059652 | 0.086281 | 0.000555 | 0.000672 | 0.001422 |
| mp_replace.test | RUN | 0.221736 | 1.527277 | 0.945635 | 0.001467 | 0.001465 | 0.001420 |
| mp_replace_if.test | RUN | 0.219348 | 1.329139 | 0.878710 | 0.001528 | 0.001501 | 0.001401 |
| mp_replace_if_q.test | RUN | 0.216149 | 1.330420 | 0.886890 | 0.001448 | 0.001516 | 0.001445 |
| mp_copy_if.test | RUN | 0.220866 | 1.865980 | 0.824070 | 0.001367 | 0.001564 | 0.001382 |
| mp_copy_if_q.test | RUN | 0.222934 | 1.863645 | 0.835609 | 0.001622 | 0.001567 | 0.001511 |
| mp_remove.test | RUN | 0.224529 | 1.263265 | 0.854734 | 0.001471 | 0.001472 | 0.001412 |
| mp_remove_if.test | RUN | 0.228309 | 1.972413 | 0.887095 | 0.001255 | 0.001666 | 0.001645 |
| mp_remove_if_q.test | RUN | 0.228552 | 1.970025 | 0.890725 | 0.001515 | 0.001540 | 0.001471 |
| mp_partition.test | RUN | 0.226995 | 1.861740 | 0.955147 | 0.001314 | 0.001559 | 0.001472 |
| mp_partition_q.test | RUN | 0.233742 | 1.878153 | 0.977983 | 0.001347 | 0.001551 | 0.001528 |
| mp_sort.test | RUN | 0.215563 | 1.329318 | 0.828010 | 0.001307 | 0.001608 | 0.001481 |
| mp_sort_q.test | RUN | 0.210695 | 1.333755 | 0.854630 | 0.001448 | 0.001533 | 0.001442 |
| mp_find.test | RUN | 0.205122 | 1.446012 | 0.739659 | 0.001286 | 0.001350 | 0.001400 |
| mp_find_if.test | RUN | 0.203077 | 1.323256 | 0.695725 | 0.001391 | 0.001537 | 0.001302 |
| mp_find_if_q.test | RUN | 0.222403 | 1.475275 | 0.844502 | 0.001408 | 0.001582 | 0.001475 |
| mp_reverse.test | RUN | 0.457021 | 3.889418 | 1.695833 | 0.001405 | 0.001572 | 0.001490 |
| mp_fold.test | RUN | 0.825229 | 3.016575 | 4.295003 | 0.001665 | 0.001567 | 0.001534 |
| mp_fold_q.test | RUN | 0.208096 | 1.318094 | 0.799313 | 0.001388 | 0.001486 | 0.001440 |
| mp_fold_q_sf.test | RUN | 0.184680 | 0.615763 | 0.613363 | 0.001489 | 0.001461 | 0.001546 |
| mp_reverse_fold.test | RUN | 0.412705 | 2.895393 | 1.187401 | 0.001514 | 0.001259 | 0.001411 |
| mp_reverse_fold_q.test | RUN | 0.222733 | 1.608672 | 0.864945 | 0.001425 | 0.001407 | 0.001511 |
| mp_unique.test | RUN | 0.224863 | 1.432258 | 0.840144 | 0.001288 | 0.001401 | 0.001435 |
| mp_unique_if.test | RUN | 0.418318 | 3.037676 | 1.345156 | 0.001368 | 0.001581 | 0.001578 |
| mp_unique_if_q.test | RUN | 0.372338 | 2.994062 | 1.093058 | 0.001480 | 0.001639 | 0.001642 |
| mp_all_of.test | RUN | 0.521344 | 1.604772 | 1.424624 | 0.001548 | 0.001616 | 0.001383 |
| mp_all_of_q.test | RUN | 0.189109 | 0.693198 | 0.635304 | 0.001382 | 0.001547 | 0.001481 |
| mp_any_of.test | RUN | 0.542524 | 1.651380 | 1.458378 | 0.001426 | 0.001374 | 0.001398 |
| mp_any_of_q.test | RUN | 0.190615 | 0.710253 | 0.601018 | 0.001523 | 0.001490 | 0.001501 |
| mp_none_of.test | RUN | 0.540790 | 1.686980 | 1.414447 | 0.001376 | 0.001526 | 0.001381 |
| mp_none_of_q.test | RUN | 0.186736 | 0.680639 | 0.606930 | 0.001456 | 0.001512 | 0.001373 |
| mp_replace_at.test | RUN | 0.221772 | 1.465792 | 0.933437 | 0.001444 | 0.001410 | 0.001434 |
| mp_replace_at_c.test | RUN | 0.227012 | 1.481531 | 0.921360 | 0.001413 | 0.001646 | 0.001417 |
| mp_for_each.test | RUN | 0.215305 | 0.982137 | 0.935638 | 0.001457 | 0.001425 | 0.001331 |
| mp_insert.test | RUN | 0.382181 | 2.998062 | 1.357283 | 0.001418 | 0.001556 | 0.001547 |
| mp_insert_2.test | RUN | 0.028781 | 0.058765 | 0.090902 | 0.000568 | 0.000622 | 0.001272 |
| mp_erase.test | RUN | 0.415586 | 3.164054 | 1.604786 | 0.001308 | 0.001475 | 0.001421 |
| mp_erase_2.test | RUN | 0.028698 | 0.059794 | 0.083979 | 0.000597 | 0.000634 | 0.001397 |
| mp_with_index.test | RUN | 0.549333 | 6.323475 | 3.423542 | 0.001860 | 0.002044 | 0.001826 |
| mp_with_index_cx.test | RUN | 0.003084 | 0.018181 | 0.025729 | 0.000573 | 0.000648 | 0.001393 |
| mp_from_sequence.test | RUN | 0.222480 | 1.669616 | 0.895912 | 0.001412 | 0.001418 | 0.001540 |
| mp_from_sequence_2.test | RUN | 0.228953 | 1.935940 | 0.991136 | 0.001246 | 0.001432 | 0.001454 |
| mp_from_sequence_3.test | RUN | 0.190342 | 0.847092 | 0.693706 | 0.001347 | 0.001494 | 0.001396 |
| mp_min_element.test | RUN | 0.180752 | 0.769186 | 0.622075 | 0.001367 | 0.001408 | 0.001403 |
| mp_min_element_2.test | RUN | 0.027691 | 0.062345 | 0.093007 | 0.000567 | 0.000647 | 0.001427 |
| mp_min_element_q.test | RUN | 0.190537 | 0.767639 | 0.640165 | 0.001404 | 0.001520 | 0.001490 |
| mp_min_element_q_2.test | RUN | 0.027796 | 0.060296 | 0.090647 | 0.000570 | 0.000517 | 0.001384 |
| mp_max_element.test | RUN | 0.197940 | 0.757044 | 0.637216 | 0.001452 | 0.001613 | 0.001404 |
| mp_max_element_2.test | RUN | 0.029586 | 0.062611 | 0.087559 | 0.000597 | 0.000604 | 0.001365 |
| mp_max_element_q.test | RUN | 0.199528 | 0.777014 | 0.641205 | 0.001533 | 0.001487 | 0.001437 |
| mp_max_element_q_2.test | RUN | 0.030221 | 0.062012 | 0.091617 | 0.000540 | 0.000596 | 0.001470 |
| mp_nth_element.test | RUN | 0.210195 | 1.096604 | 0.796434 | 0.001504 | 0.001459 | 0.001280 |
| mp_nth_element_q.test | RUN | 0.212339 | 1.098529 | 0.779281 | 0.001354 | 0.001393 | 0.001296 |
| mp_back.test | RUN | 0.208085 | 0.890468 | 0.747296 | 0.001214 | 0.001349 | 0.001382 |
| mp_back_2.test | RUN | 0.028863 | 0.060018 | 0.094360 | 0.000523 | 0.000551 | 0.001408 |
| mp_pop_back.test | RUN | 0.658032 | 6.041545 | 1.631212 | 0.001453 | 0.001559 | 0.001373 |
| mp_pop_back_2.test | RUN | 0.029303 | 0.057074 | 0.088471 | 0.000622 | 0.000546 | 0.001474 |
| mp_flatten.test | RUN | 0.250650 | 2.127361 | 1.087477 | 0.001459 | 0.001436 | 0.001406 |
| mp_rotate_left.test | RUN | 0.251541 | 2.285074 | 1.058893 | 0.001304 | 0.001514 | 0.001295 |
| mp_rotate_right.test | RUN | 0.250287 | 2.297615 | 1.075623 | 0.001377 | 0.001238 | 0.001450 |
| mp_power_set.test | RUN | 0.234272 | 2.177121 | 1.062448 | 0.001338 | 0.001469 | 0.001369 |
| mp_partial_sum.test | RUN | 0.346898 | 2.956747 | 1.216989 | 0.001440 | 0.001489 | 0.001486 |
| mp_iterate.test | RUN | 0.209746 | 0.864368 | 0.835711 | 0.001404 | 0.001549 | 0.001362 |
| mp_pairwise_fold.test | RUN | 0.260698 | 2.018927 | 1.098015 | 0.001558 | 0.001557 | 0.001580 |
| mp_pairwise_fold_q.test | RUN | 0.205011 | 0.587249 | 0.621476 | 0.001409 | 0.001598 | 0.001566 |
| mp_sliding_fold.test | RUN | 0.530291 | 3.895252 | 2.065141 | 0.001253 | 0.001600 | 0.001443 |
| mp_sliding_fold_q.test | RUN | 0.515726 | 3.887951 | 2.082566 | 0.001355 | 0.001406 | 0.001365 |
| mp_intersperse.test | RUN | 0.228089 | 1.434662 | 0.963645 | 0.001426 | 0.001460 | 0.001436 |
| mp_split.test | RUN | 0.350429 | 2.769870 | 1.339570 | 0.001438 | 0.001460 | 0.001379 |
| mp_join.test | RUN | 0.256964 | 2.306946 | 1.199064 | 0.001342 | 0.001451 | 0.001443 |
| integral.test | RUN | 0.190502 | 1.020287 | 0.715602 | 0.001380 | 0.001474 | 0.001404 |
| mp_value.test | RUN | 0.012377 | 0.032385 | 0.044032 | 0.000564 | 0.000607 | 0.001395 |
| mp_identity.test | RUN | 0.192460 | 0.935408 | 0.661802 | 0.001448 | 0.001556 | 0.001379 |
| mp_inherit.test | RUN | 0.178798 | 0.663897 | 0.621402 | 0.001332 | 0.001461 | 0.001511 |
| mp_if.test | RUN | 0.181568 | 0.765785 | 0.625589 | 0.001390 | 0.001509 | 0.001601 |
| mp_if_sf.test | RUN | 0.177764 | 0.559763 | 0.561482 | 0.001407 | 0.001502 | 0.001350 |
| mp_eval_if.test | RUN | 0.190120 | 0.821422 | 0.631536 | 0.001355 | 0.001394 | 0.001459 |
| mp_eval_if_sf.test | RUN | 0.177831 | 0.570943 | 0.568863 | 0.001307 | 0.001520 | 0.001480 |
| mp_valid.test | RUN | 0.174486 | 0.586004 | 0.589731 | 0.001469 | 0.001272 | 0.001296 |
| mp_defer.test | RUN | 0.191189 | 0.976649 | 0.702106 | 0.001401 | 0.001398 | 0.001497 |
| mp_quote.test | RUN | 0.198890 | 1.001736 | 0.715370 | 0.001538 | 0.001448 | 0.001468 |
| mp_invoke_q.test | RUN | 0.215469 | 1.311856 | 0.807123 | 0.001493 | 0.001496 | 0.001435 |
| mp_invoke_q_sf.test | RUN | 0.177478 | 0.564168 | 0.549267 | 0.001379 | 0.001648 | 0.001396 |
| mp_quote_trait.test | RUN | 0.194384 | 1.107910 | 0.684951 | 0.001535 | 0.001386 | 0.001402 |
| mp_cond.test | RUN | 0.185679 | 0.666473 | 0.586657 | 0.001303 | 0.001448 | 0.001397 |
| mp_cond_sf.test | RUN | 0.181172 | 0.563564 | 0.552884 | 0.001533 | 0.001442 | 0.001420 |
| mp_not_fn.test | RUN | 0.176587 | 0.561707 | 0.545023 | 0.001452 | 0.001476 | 0.001404 |
| mp_eval_if_not.test | RUN | 0.185360 | 0.803033 | 0.617055 | 0.001414 | 0.001490 | 0.001420 |
| mp_eval_or.test | RUN | 0.174931 | 0.436321 | 0.585597 | 0.001288 | 0.001460 | 0.001466 |
| mp_compose.test | RUN | 0.186149 | 1.334311 | 0.763288 | 0.001473 | 0.001440 | 0.001496 |
| mp_valid_and_true.test | RUN | 0.177429 | 0.698116 | 0.570894 | 0.001308 | 0.001472 | 0.001136 |
| mp_compose_sf.test | COMPILE | 0.038294 | 0.077573 | 0.134952 | — | — | — |
| integer_sequence.test | RUN | 0.214133 | 1.329887 | 0.865204 | 0.001471 | 0.001551 | 0.001420 |
| tuple_for_each.test | RUN | 0.178398 | 0.486998 | 0.614792 | 0.001526 | 0.001375 | 0.001392 |
| tuple_for_each_cx.test | COMPILE | 0.031737 | 0.069031 | 0.104285 | — | — | — |
| tuple_apply.test | RUN | 0.184642 | 0.478544 | 0.610210 | 0.001523 | 0.001582 | 0.001401 |
| tuple_apply_cx.test | COMPILE | 0.048214 | 0.100010 | 0.146314 | — | — | — |
| construct_from_tuple.test | RUN | 0.183821 | 0.518755 | 0.595806 | 0.001471 | 0.001331 | 0.001394 |
| construct_from_tuple_cx.test | COMPILE | 0.047892 | 0.101422 | 0.132488 | — | — | — |
| tuple_transform.test | RUN | 0.280191 | 1.045160 | 1.199423 | 0.001451 | 0.001554 | 0.001374 |
| tuple_transform_2.test | RUN | 0.247100 | 0.773949 | 1.084722 | 0.001535 | 0.001477 | 0.001386 |
| tuple_transform_cx.test | COMPILE | 0.039456 | 0.092062 | 0.136561 | — | — | — |
| mp_set_contains.test | RUN | 0.184283 | 0.692944 | 0.605501 | 0.001366 | 0.001424 | 0.001540 |
| mp_set_push_back.test | RUN | 0.246551 | 2.184134 | 1.071467 | 0.001396 | 0.001458 | 0.001501 |
| mp_set_push_front.test | RUN | 0.352024 | 2.607859 | 1.222971 | 0.001283 | 0.001584 | 0.001209 |
| mp_is_set.test | RUN | 0.192810 | 0.703966 | 0.621161 | 0.001511 | 0.001657 | 0.001528 |
| mp_set_union.test | RUN | 0.235321 | 1.851739 | 0.992339 | 0.001319 | 0.001435 | 0.001276 |
| mp_set_union_sf.test | RUN | 0.175466 | 0.543834 | 0.573112 | 0.001322 | 0.001333 | 0.001278 |
| mp_set_difference.test | RUN | 0.209485 | 1.424158 | 0.830316 | 0.001489 | 0.001523 | 0.001397 |
| mp_set_difference_sf.test | RUN | 0.180827 | 0.548767 | 0.555109 | 0.001386 | 0.001539 | 0.001330 |
| mp_set_intersection.test | RUN | 0.213448 | 1.421532 | 0.815996 | 0.001602 | 0.001604 | 0.001324 |
| mp_set_intersection_sf.test | RUN | 0.179388 | 0.543119 | 0.548007 | 0.001435 | 0.001609 | 0.001361 |
| mp_all.test | RUN | 0.188578 | 0.689725 | 0.602764 | 0.001367 | 0.001492 | 0.001484 |
| mp_all_2.test | RUN | 0.539789 | 1.499166 | 1.386555 | 0.001280 | 0.001458 | 0.001531 |
| mp_and.test | RUN | 0.185194 | 0.702330 | 0.599761 | 0.001468 | 0.001559 | 0.001415 |
| mp_any.test | RUN | 0.188242 | 0.677586 | 0.583390 | 0.001389 | 0.001431 | 0.001384 |
| mp_any_2.test | RUN | 0.528076 | 1.491216 | 1.391952 | 0.001727 | 0.001608 | 0.001435 |
| mp_or.test | RUN | 0.188824 | 0.675776 | 0.592660 | 0.001348 | 0.001650 | 0.001298 |
| mp_same.test | RUN | 0.368800 | 1.155197 | 0.966814 | 0.001319 | 0.001479 | 0.001321 |
| mp_plus.test | RUN | 0.186559 | 0.818972 | 0.667886 | 0.001409 | 0.001532 | 0.001371 |
| mp_less.test | RUN | 0.182807 | 0.698432 | 0.572254 | 0.001389 | 0.001416 | 0.001229 |
| mp_min.test | RUN | 0.184815 | 0.638071 | 0.598179 | 0.001310 | 0.001509 | 0.001392 |
| mp_max.test | RUN | 0.189299 | 0.706996 | 0.613778 | 0.001377 | 0.001517 | 0.001367 |
| mp_similar.test | RUN | 0.185662 | 0.694657 | 0.605237 | 0.001255 | 0.001473 | 0.001494 |
| mp_map_find.test | RUN | 0.209070 | 1.288937 | 0.799367 | 0.001590 | 0.001725 | 0.001512 |
| mp_map_find_2.test | RUN | 0.201504 | 0.487679 | 0.676730 | 0.001521 | 0.001580 | 0.001373 |
| mp_map_find_3.test | RUN | 0.201501 | 0.488697 | 0.673310 | 0.001430 | 0.001448 | 0.001425 |
| mp_map_find_4.test | RUN | 0.188450 | 0.459120 | 0.616837 | 0.001382 | 0.001401 | 0.001298 |
| mp_map_contains.test | RUN | 0.192286 | 0.717757 | 0.616613 | 0.001500 | 0.001621 | 0.001467 |
| mp_map_insert.test | RUN | 0.257357 | 2.448628 | 1.153853 | 0.001424 | 0.001617 | 0.001463 |
| mp_map_replace.test | RUN | 0.370542 | 2.815816 | 1.335878 | 0.001399 | 0.001563 | 0.001442 |
| mp_map_erase.test | RUN | 0.253947 | 2.073463 | 1.117626 | 0.001355 | 0.001374 | 0.001306 |
| mp_map_update.test | RUN | 0.217704 | 1.334992 | 0.851890 | 0.001384 | 0.001565 | 0.001465 |
| mp_map_update_q.test | RUN | 0.217823 | 1.353544 | 0.847501 | 0.001308 | 0.001571 | 0.001322 |
| mp_map_keys.test | RUN | 0.214529 | 1.184622 | 0.825979 | 0.001406 | 0.001431 | 0.001354 |
| mp_is_map.test | RUN | 0.201189 | 0.731922 | 0.645587 | 0.001394 | 0.001462 | 0.001371 |
| mp_bind.test | RUN | 0.240221 | 2.184361 | 0.986721 | 0.001500 | 0.001266 | 0.001400 |
| mp_bind_q.test | RUN | 0.219626 | 1.344511 | 0.806601 | 0.001397 | 0.001510 | 0.001392 |
| mp_bind_front.test | RUN | 0.219289 | 1.457775 | 0.768480 | 0.001326 | 0.001439 | 0.001368 |
| mp_bind_back.test | RUN | 0.215143 | 1.464668 | 0.784610 | 0.001448 | 0.001489 | 0.001276 |
| mp_lambda.test | RUN | 0.545881 | 4.319461 | 2.094285 | 0.001501 | 0.001156 | 0.001367 |
| mpl.test | RUN | 0.439961 | 1.131503 | 1.647764 | 0.001460 | 0.001401 | 0.001432 |
| mpl_list.test | RUN | 0.237520 | 0.866878 | 0.768141 | 0.001606 | 0.001477 | 0.001507 |
| mpl_tuple.test | RUN | 0.234220 | 0.859293 | 0.748598 | 0.001383 | 0.001344 | 0.001524 |
| version.test | RUN | 0.118730 | 0.309942 | 0.391963 | 0.001591 | 0.001616 | 0.001450 |
| mp11_version.test | RUN | 0.147888 | 0.353093 | 0.460501 | 0.001478 | 0.001505 | 0.001474 |
| list_version.test | RUN | 0.124301 | 0.313241 | 0.392784 | 0.001498 | 0.001459 | 0.001289 |
| algorithm_version.test | RUN | 0.139532 | 0.339091 | 0.418934 | 0.001457 | 0.001467 | 0.001309 |
| integral_version.test | RUN | 0.117990 | 0.310165 | 0.379065 | 0.001530 | 0.001466 | 0.001218 |
| utility_version.test | RUN | 0.122218 | 0.317781 | 0.384415 | 0.001441 | 0.001482 | 0.001328 |
| function_version.test | RUN | 0.126696 | 0.319708 | 0.383741 | 0.001375 | 0.001640 | 0.001414 |
| map_version.test | RUN | 0.138283 | 0.337219 | 0.425398 | 0.001369 | 0.001432 | 0.001293 |
| set_version.test | RUN | 0.125292 | 0.317528 | 0.396534 | 0.001634 | 0.001410 | 0.001337 |
| bind_version.test | RUN | 0.135114 | 0.334798 | 0.420535 | 0.001448 | 0.001470 | 0.001390 |
| integer_sequence_version.test | RUN | 0.117305 | 0.307743 | 0.333514 | 0.001416 | 0.001522 | 0.001412 |
| tuple_version.test | RUN | 0.134956 | 0.335559 | 0.308711 | 0.001048 | 0.001094 | 0.001037 |
| mpl_version.test | RUN | 0.092533 | 0.245162 | 0.405352 | 0.000975 | 0.001147 | 0.000960 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.993×, 1.011× | 1.003× |
| clang | 1.098× | 1.100×, 1.095× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000929s | 0.000927s | 0.000959s | byte equality observed |
| bind_version.test | 10 | 0.000933s | 0.000915s | 0.000922s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000951s | 0.000905s | 0.000976s | byte equality observed |
| function_version.test | 10 | 0.000924s | 0.000908s | 0.000967s | byte equality observed |
| integer_sequence.test | 10 | 0.000932s | 0.000929s | 0.001014s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000924s | 0.000911s | 0.000973s | byte equality observed |
| integral.test | 10 | 0.000931s | 0.000941s | 0.000970s | byte equality observed |
| integral_version.test | 10 | 0.000935s | 0.000938s | 0.000956s | byte equality observed |
| list_version.test | 10 | 0.000922s | 0.000902s | 0.000964s | byte equality observed |
| map_version.test | 10 | 0.000915s | 0.000904s | 0.000971s | byte equality observed |
| mp11_version.test | 10 | 0.000909s | 0.000897s | 0.001003s | byte equality observed |
| mp_all.test | 10 | 0.000935s | 0.000952s | 0.001036s | byte equality observed |
| mp_all_2.test | 10 | 0.000925s | 0.000939s | 0.000996s | byte equality observed |
| mp_all_of.test | 10 | 0.000920s | 0.000933s | 0.001000s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000941s | 0.000929s | 0.000957s | byte equality observed |
| mp_and.test | 9 | 0.000921s | 0.000928s | 0.000960s | byte equality observed |
| mp_any.test | 10 | 0.000932s | 0.000908s | 0.000948s | byte equality observed |
| mp_any_2.test | 10 | 0.000930s | 0.000938s | 0.000984s | byte equality observed |
| mp_any_of.test | 10 | 0.000933s | 0.000928s | 0.000997s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000924s | 0.000958s | 0.001004s | byte equality observed |
| mp_append.test | 10 | 0.000940s | 0.000957s | 0.001002s | byte equality observed |
| mp_append_2.test | 10 | 0.001000s | 0.000996s | 0.000990s | byte equality observed |
| mp_append_3.test | 10 | 0.000435s | 0.000450s | 0.001002s | byte equality observed |
| mp_append_sf.test | 10 | 0.000969s | 0.000976s | 0.000980s | byte equality observed |
| mp_apply_q.test | 10 | 0.000969s | 0.000976s | 0.000987s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000978s | 0.000994s | 0.001032s | byte equality observed |
| mp_assign.test | 10 | 0.000985s | 0.001024s | 0.000970s | byte equality observed |
| mp_assign_2.test | 10 | 0.000447s | 0.000460s | 0.000957s | byte equality observed |
| mp_at.test | 10 | 0.001004s | 0.001049s | 0.000988s | byte equality observed |
| mp_at_2.test | 10 | 0.000452s | 0.000458s | 0.000940s | byte equality observed |
| mp_at_sf.test | 10 | 0.000978s | 0.000996s | 0.000967s | byte equality observed |
| mp_back.test | 10 | 0.001000s | 0.000997s | 0.000969s | byte equality observed |
| mp_back_2.test | 10 | 0.000445s | 0.000447s | 0.000964s | byte equality observed |
| mp_bind.test | 10 | 0.000994s | 0.000971s | 0.000973s | byte equality observed |
| mp_bind_back.test | 10 | 0.000974s | 0.000972s | 0.001016s | byte equality observed |
| mp_bind_front.test | 10 | 0.000977s | 0.000980s | 0.000999s | byte equality observed |
| mp_bind_q.test | 10 | 0.001011s | 0.001022s | 0.001014s | byte equality observed |
| mp_clear.test | 10 | 0.000980s | 0.000997s | 0.000988s | byte equality observed |
| mp_clear_2.test | 10 | 0.000453s | 0.000445s | 0.000938s | byte equality observed |
| mp_compose.test | 10 | 0.000978s | 0.000980s | 0.000964s | byte equality observed |
| mp_cond.test | 10 | 0.000994s | 0.000979s | 0.000985s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000985s | 0.001006s | 0.000988s | byte equality observed |
| mp_contains.test | 10 | 0.000972s | 0.001051s | 0.000999s | byte equality observed |
| mp_copy_if.test | 10 | 0.001004s | 0.001004s | 0.000959s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000988s | 0.000998s | 0.000977s | byte equality observed |
| mp_count.test | 10 | 0.000982s | 0.001007s | 0.000986s | byte equality observed |
| mp_count_if.test | 10 | 0.000997s | 0.000968s | 0.000995s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000987s | 0.000975s | 0.000980s | byte equality observed |
| mp_defer.test | 10 | 0.001013s | 0.000981s | 0.000963s | byte equality observed |
| mp_drop.test | 10 | 0.001001s | 0.000963s | 0.000976s | byte equality observed |
| mp_drop_2.test | 10 | 0.000443s | 0.000444s | 0.000980s | byte equality observed |
| mp_empty.test | 10 | 0.001017s | 0.000991s | 0.000972s | byte equality observed |
| mp_empty_2.test | 10 | 0.000453s | 0.000451s | 0.000967s | byte equality observed |
| mp_erase.test | 10 | 0.001014s | 0.001027s | 0.000964s | byte equality observed |
| mp_erase_2.test | 10 | 0.000447s | 0.000448s | 0.000983s | byte equality observed |
| mp_eval_if.test | 10 | 0.000993s | 0.001006s | 0.000992s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000982s | 0.001037s | 0.000983s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000997s | 0.001057s | 0.000986s | byte equality observed |
| mp_eval_or.test | 10 | 0.000995s | 0.001030s | 0.001009s | byte equality observed |
| mp_fill.test | 10 | 0.000995s | 0.001011s | 0.000958s | byte equality observed |
| mp_fill_2.test | 10 | 0.000445s | 0.000447s | 0.000936s | byte equality observed |
| mp_filter.test | 10 | 0.000999s | 0.001006s | 0.000958s | byte equality observed |
| mp_find.test | 10 | 0.000978s | 0.000975s | 0.000982s | byte equality observed |
| mp_find_if.test | 10 | 0.001018s | 0.000984s | 0.000991s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000969s | 0.001031s | 0.000963s | byte equality observed |
| mp_flatten.test | 10 | 0.001011s | 0.001016s | 0.000935s | byte equality observed |
| mp_fold.test | 10 | 0.000988s | 0.000969s | 0.000977s | byte equality observed |
| mp_fold_q.test | 10 | 0.000987s | 0.001026s | 0.001028s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000980s | 0.000975s | 0.000994s | byte equality observed |
| mp_for_each.test | 10 | 0.000995s | 0.001021s | 0.000988s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000977s | 0.001033s | 0.000981s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000982s | 0.001023s | 0.000981s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.001004s | 0.000994s | 0.000989s | byte equality observed |
| mp_front.test | 10 | 0.000980s | 0.000994s | 0.000985s | byte equality observed |
| mp_front_2.test | 10 | 0.000437s | 0.000456s | 0.000957s | byte equality observed |
| mp_identity.test | 10 | 0.000987s | 0.001016s | 0.000966s | byte equality observed |
| mp_if.test | 10 | 0.000982s | 0.000982s | 0.000988s | byte equality observed |
| mp_if_sf.test | 10 | 0.000955s | 0.001047s | 0.000939s | byte equality observed |
| mp_inherit.test | 10 | 0.000986s | 0.001018s | 0.000968s | byte equality observed |
| mp_insert.test | 10 | 0.000991s | 0.000997s | 0.000988s | byte equality observed |
| mp_insert_2.test | 10 | 0.000451s | 0.000455s | 0.000945s | byte equality observed |
| mp_intersperse.test | 10 | 0.000992s | 0.000988s | 0.000977s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000981s | 0.001014s | 0.001005s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.001010s | 0.000998s | 0.000984s | byte equality observed |
| mp_iota.test | 10 | 0.001020s | 0.000978s | 0.000989s | byte equality observed |
| mp_iota_2.test | 10 | 0.001003s | 0.000993s | 0.000990s | byte equality observed |
| mp_is_list.test | 10 | 0.000974s | 0.000972s | 0.000946s | byte equality observed |
| mp_is_map.test | 10 | 0.000968s | 0.000980s | 0.000959s | byte equality observed |
| mp_is_set.test | 10 | 0.000972s | 0.000984s | 0.000974s | byte equality observed |
| mp_is_value_list.test | 10 | 0.001003s | 0.000999s | 0.000961s | byte equality observed |
| mp_iterate.test | 10 | 0.000996s | 0.000953s | 0.000941s | byte equality observed |
| mp_join.test | 10 | 0.000986s | 0.000978s | 0.000990s | byte equality observed |
| mp_lambda.test | 10 | 0.000973s | 0.000983s | 0.000979s | byte equality observed |
| mp_less.test | 10 | 0.000984s | 0.000995s | 0.001018s | byte equality observed |
| mp_list_c.test | 10 | 0.001028s | 0.000996s | 0.001020s | byte equality observed |
| mp_list_v.test | 10 | 0.000454s | 0.000439s | 0.001004s | byte equality observed |
| mp_map_contains.test | 10 | 0.000971s | 0.000994s | 0.001005s | byte equality observed |
| mp_map_erase.test | 10 | 0.000974s | 0.000973s | 0.001045s | byte equality observed |
| mp_map_find.test | 10 | 0.000965s | 0.001001s | 0.000995s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000995s | 0.000978s | 0.000995s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000968s | 0.000957s | 0.001038s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000961s | 0.000975s | 0.001003s | byte equality observed |
| mp_map_insert.test | 10 | 0.000989s | 0.000978s | 0.000989s | byte equality observed |
| mp_map_keys.test | 10 | 0.000982s | 0.000985s | 0.000980s | byte equality observed |
| mp_map_replace.test | 10 | 0.000986s | 0.000958s | 0.000955s | byte equality observed |
| mp_map_update.test | 10 | 0.000980s | 0.000954s | 0.000971s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000955s | 0.000988s | 0.001000s | byte equality observed |
| mp_max.test | 10 | 0.000964s | 0.000994s | 0.000972s | byte equality observed |
| mp_max_element.test | 10 | 0.000964s | 0.000984s | 0.000966s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000437s | 0.000438s | 0.000957s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000990s | 0.000975s | 0.001020s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000454s | 0.000445s | 0.001011s | byte equality observed |
| mp_min.test | 10 | 0.001025s | 0.000982s | 0.000973s | byte equality observed |
| mp_min_element.test | 10 | 0.000990s | 0.000996s | 0.000990s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000439s | 0.000438s | 0.000942s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000984s | 0.001000s | 0.001008s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000442s | 0.000457s | 0.000990s | byte equality observed |
| mp_none_of.test | 10 | 0.000975s | 0.000998s | 0.000981s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000955s | 0.000990s | 0.000974s | byte equality observed |
| mp_not_fn.test | 10 | 0.001018s | 0.000970s | 0.000961s | byte equality observed |
| mp_nth_element.test | 10 | 0.000976s | 0.000978s | 0.000954s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000982s | 0.000976s | 0.000981s | byte equality observed |
| mp_or.test | 10 | 0.000999s | 0.000998s | 0.001029s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.001010s | 0.000999s | 0.000976s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000975s | 0.001014s | 0.000988s | byte equality observed |
| mp_partial_sum.test | 10 | 0.001033s | 0.001003s | 0.000995s | byte equality observed |
| mp_partition.test | 10 | 0.000982s | 0.000978s | 0.000963s | byte equality observed |
| mp_partition_q.test | 10 | 0.000964s | 0.000977s | 0.000982s | byte equality observed |
| mp_plus.test | 10 | 0.000990s | 0.000996s | 0.000977s | byte equality observed |
| mp_pop_back.test | 10 | 0.000981s | 0.001014s | 0.000964s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000438s | 0.000442s | 0.000932s | byte equality observed |
| mp_pop_front.test | 10 | 0.000986s | 0.001007s | 0.000972s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000447s | 0.000447s | 0.000968s | byte equality observed |
| mp_power_set.test | 10 | 0.000982s | 0.000973s | 0.000957s | byte equality observed |
| mp_product.test | 10 | 0.000966s | 0.000953s | 0.000973s | byte equality observed |
| mp_push_back.test | 10 | 0.000959s | 0.001010s | 0.000985s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000434s | 0.000448s | 0.000976s | byte equality observed |
| mp_push_front.test | 10 | 0.000969s | 0.000985s | 0.000994s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000441s | 0.000435s | 0.000982s | byte equality observed |
| mp_quote.test | 10 | 0.000986s | 0.000988s | 0.001023s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000980s | 0.000992s | 0.000999s | byte equality observed |
| mp_remove.test | 10 | 0.000985s | 0.001000s | 0.000973s | byte equality observed |
| mp_remove_if.test | 10 | 0.000992s | 0.000977s | 0.000976s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000983s | 0.000993s | 0.000961s | byte equality observed |
| mp_rename.test | 10 | 0.000987s | 0.001014s | 0.000955s | byte equality observed |
| mp_rename_2.test | 10 | 0.000459s | 0.000453s | 0.000969s | byte equality observed |
| mp_rename_v.test | 10 | 0.000441s | 0.000446s | 0.000955s | byte equality observed |
| mp_repeat.test | 10 | 0.000997s | 0.000994s | 0.000990s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000451s | 0.000429s | 0.000939s | byte equality observed |
| mp_repeat_3.test | 10 | 0.001000s | 0.000943s | 0.000987s | byte equality observed |
| mp_replace.test | 10 | 0.000957s | 0.001010s | 0.000981s | byte equality observed |
| mp_replace_at.test | 10 | 0.000973s | 0.000975s | 0.001011s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000972s | 0.000963s | 0.000968s | byte equality observed |
| mp_replace_front.test | 10 | 0.000979s | 0.000998s | 0.001020s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000438s | 0.000466s | 0.000951s | byte equality observed |
| mp_replace_if.test | 10 | 0.001002s | 0.000994s | 0.000985s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000982s | 0.001033s | 0.001018s | byte equality observed |
| mp_replace_second.test | 10 | 0.000997s | 0.001012s | 0.000977s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000450s | 0.000443s | 0.000943s | byte equality observed |
| mp_replace_third.test | 10 | 0.000996s | 0.000991s | 0.000967s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000450s | 0.000466s | 0.000984s | byte equality observed |
| mp_reverse.test | 10 | 0.000975s | 0.001003s | 0.000954s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.001001s | 0.001000s | 0.000995s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000993s | 0.000993s | 0.001037s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000955s | 0.001000s | 0.000962s | byte equality observed |
| mp_rotate_right.test | 10 | 0.001000s | 0.000977s | 0.000973s | byte equality observed |
| mp_same.test | 10 | 0.000982s | 0.000984s | 0.000966s | byte equality observed |
| mp_second.test | 10 | 0.000984s | 0.000980s | 0.000987s | byte equality observed |
| mp_second_2.test | 10 | 0.000440s | 0.000443s | 0.000945s | byte equality observed |
| mp_set_contains.test | 10 | 0.000979s | 0.000986s | 0.000989s | byte equality observed |
| mp_set_difference.test | 10 | 0.000970s | 0.000983s | 0.000982s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000981s | 0.000989s | 0.000975s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000961s | 0.001002s | 0.000954s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000959s | 0.000989s | 0.000948s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000941s | 0.000981s | 0.000979s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000975s | 0.000989s | 0.000968s | byte equality observed |
| mp_set_union.test | 10 | 0.000971s | 0.000973s | 0.000977s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000955s | 0.000978s | 0.000997s | byte equality observed |
| mp_similar.test | 10 | 0.000982s | 0.000959s | 0.000973s | byte equality observed |
| mp_size.test | 10 | 0.000992s | 0.001021s | 0.000951s | byte equality observed |
| mp_size_2.test | 10 | 0.000449s | 0.000443s | 0.000963s | byte equality observed |
| mp_slice.test | 10 | 0.000991s | 0.001014s | 0.000982s | byte equality observed |
| mp_slice_2.test | 10 | 0.000444s | 0.000446s | 0.000933s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000968s | 0.001019s | 0.000992s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.001000s | 0.001016s | 0.000969s | byte equality observed |
| mp_sort.test | 10 | 0.000972s | 0.000998s | 0.000955s | byte equality observed |
| mp_sort_q.test | 10 | 0.000991s | 0.000997s | 0.000989s | byte equality observed |
| mp_split.test | 10 | 0.001020s | 0.001000s | 0.000957s | byte equality observed |
| mp_starts_with.test | 10 | 0.000994s | 0.000966s | 0.000980s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000969s | 0.000963s | 0.000958s | byte equality observed |
| mp_take.test | 10 | 0.001010s | 0.000999s | 0.000988s | byte equality observed |
| mp_take_2.test | 10 | 0.000444s | 0.000454s | 0.000921s | byte equality observed |
| mp_third.test | 10 | 0.001004s | 0.001011s | 0.000929s | byte equality observed |
| mp_third_2.test | 10 | 0.000455s | 0.000442s | 0.000940s | byte equality observed |
| mp_transform.test | 10 | 0.001015s | 0.001009s | 0.000935s | byte equality observed |
| mp_transform_2.test | 10 | 0.000952s | 0.000951s | 0.000957s | byte equality observed |
| mp_transform_front.test | 10 | 0.000993s | 0.000982s | 0.000959s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000445s | 0.000449s | 0.000966s | byte equality observed |
| mp_transform_if.test | 10 | 0.000978s | 0.000996s | 0.000963s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000973s | 0.000985s | 0.000974s | byte equality observed |
| mp_transform_q.test | 10 | 0.000978s | 0.001026s | 0.000962s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000969s | 0.000959s | 0.001000s | byte equality observed |
| mp_transform_second.test | 10 | 0.000998s | 0.000988s | 0.000963s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000450s | 0.000453s | 0.000951s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000977s | 0.000973s | 0.000983s | byte equality observed |
| mp_transform_third.test | 10 | 0.000978s | 0.000968s | 0.000986s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000444s | 0.000445s | 0.000928s | byte equality observed |
| mp_unique.test | 10 | 0.000973s | 0.000956s | 0.000965s | byte equality observed |
| mp_unique_if.test | 10 | 0.000981s | 0.000957s | 0.000968s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.001003s | 0.001002s | 0.000928s | byte equality observed |
| mp_valid.test | 10 | 0.000981s | 0.000993s | 0.000976s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.001002s | 0.000986s | 0.000973s | byte equality observed |
| mp_value.test | 10 | 0.000457s | 0.000449s | 0.000947s | byte equality observed |
| mp_with_index.test | 10 | 0.001355s | 0.001355s | 0.001233s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000425s | 0.000439s | 0.000934s | byte equality observed |
| mpl.test | 10 | 0.000966s | 0.000985s | 0.000991s | byte equality observed |
| mpl_list.test | 10 | 0.000964s | 0.001005s | 0.001010s | byte equality observed |
| mpl_tuple.test | 10 | 0.000963s | 0.000998s | 0.000978s | byte equality observed |
| mpl_version.test | 10 | 0.000994s | 0.000992s | 0.001000s | byte equality observed |
| set_version.test | 10 | 0.001002s | 0.001012s | 0.000953s | byte equality observed |
| tuple_apply.test | 10 | 0.000974s | 0.000982s | 0.000993s | byte equality observed |
| tuple_for_each.test | 10 | 0.000982s | 0.001030s | 0.000991s | byte equality observed |
| tuple_transform.test | 10 | 0.000972s | 0.001014s | 0.001010s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000976s | 0.000957s | 0.001009s | byte equality observed |
| tuple_version.test | 10 | 0.000966s | 0.000959s | 0.000970s | byte equality observed |
| utility_version.test | 10 | 0.000971s | 0.001041s | 0.000965s | byte equality observed |
| version.test | 10 | 0.000934s | 0.000966s | 0.000973s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
