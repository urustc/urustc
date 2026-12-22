# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.035123 | 0.069970 | 0.104594 | — | — | — |
| complex_h.test | COMPILE | 0.141022 | 0.294740 | 0.390567 | — | — | — |
| mp_size.test | RUN | 0.171994 | 0.959478 | 0.537711 | 0.001333 | 0.001627 | 0.001453 |
| mp_size_2.test | RUN | 0.014126 | 0.035872 | 0.045114 | 0.000619 | 0.000619 | 0.001527 |
| mp_empty.test | RUN | 0.167711 | 0.595752 | 0.502079 | 0.001386 | 0.001715 | 0.001542 |
| mp_empty_2.test | RUN | 0.014517 | 0.035602 | 0.049459 | 0.000501 | 0.000581 | 0.001439 |
| mp_assign.test | RUN | 0.176054 | 1.273536 | 0.668929 | 0.001481 | 0.001731 | 0.001474 |
| mp_assign_2.test | RUN | 0.014516 | 0.034866 | 0.049563 | 0.000589 | 0.000717 | 0.001281 |
| mp_clear.test | RUN | 0.158079 | 0.538058 | 0.489590 | 0.001396 | 0.001549 | 0.001303 |
| mp_clear_2.test | RUN | 0.014976 | 0.034140 | 0.049733 | 0.000589 | 0.000560 | 0.001438 |
| mp_front.test | RUN | 0.170643 | 0.870424 | 0.578155 | 0.001412 | 0.001748 | 0.001441 |
| mp_front_2.test | RUN | 0.013579 | 0.034478 | 0.049736 | 0.000547 | 0.000683 | 0.001204 |
| mp_pop_front.test | RUN | 0.170313 | 0.925526 | 0.584799 | 0.001314 | 0.001800 | 0.001290 |
| mp_pop_front_2.test | RUN | 0.014073 | 0.035271 | 0.046811 | 0.000537 | 0.000681 | 0.001510 |
| mp_second.test | RUN | 0.165321 | 0.579034 | 0.523532 | 0.001512 | 0.001514 | 0.001241 |
| mp_second_2.test | RUN | 0.014316 | 0.036524 | 0.049795 | 0.000525 | 0.000712 | 0.001438 |
| mp_third.test | RUN | 0.158118 | 0.553155 | 0.509306 | 0.001481 | 0.001502 | 0.001396 |
| mp_third_2.test | RUN | 0.014500 | 0.035630 | 0.049508 | 0.000615 | 0.000502 | 0.001249 |
| mp_push_front.test | RUN | 0.216884 | 1.949293 | 0.923962 | 0.001327 | 0.001509 | 0.001433 |
| mp_push_front_2.test | RUN | 0.012684 | 0.035723 | 0.048116 | 0.000477 | 0.000534 | 0.001308 |
| mp_push_back.test | RUN | 0.211797 | 1.953591 | 0.911278 | 0.001598 | 0.001478 | 0.001364 |
| mp_push_back_2.test | RUN | 0.014328 | 0.035254 | 0.048231 | 0.000738 | 0.000654 | 0.001369 |
| mp_rename.test | RUN | 0.199547 | 1.767954 | 0.797409 | 0.001415 | 0.001454 | 0.001318 |
| mp_rename_2.test | RUN | 0.014929 | 0.035379 | 0.050142 | 0.000546 | 0.000656 | 0.001332 |
| mp_append.test | RUN | 0.209370 | 2.007518 | 0.884496 | 0.001319 | 0.001504 | 0.001542 |
| mp_append_2.test | RUN | 0.494250 | 4.553722 | 1.200001 | 0.001372 | 0.001630 | 0.001485 |
| mp_append_3.test | RUN | 0.014217 | 0.033459 | 0.049294 | 0.000702 | 0.000686 | 0.001495 |
| mp_append_sf.test | RUN | 0.158660 | 0.487477 | 0.467544 | 0.001573 | 0.001588 | 0.001343 |
| mp_replace_front.test | RUN | 0.190689 | 1.414359 | 0.696673 | 0.001686 | 0.001531 | 0.001302 |
| mp_replace_front_2.test | RUN | 0.014301 | 0.035039 | 0.050966 | 0.000614 | 0.000678 | 0.001380 |
| mp_replace_second.test | RUN | 0.188451 | 0.918735 | 0.674331 | 0.001555 | 0.001425 | 0.001561 |
| mp_replace_second_2.test | RUN | 0.014878 | 0.034129 | 0.052144 | 0.000520 | 0.000720 | 0.001750 |
| mp_replace_third.test | RUN | 0.172843 | 0.747322 | 0.589470 | 0.001406 | 0.001567 | 0.001417 |
| mp_replace_third_2.test | RUN | 0.014413 | 0.033697 | 0.051094 | 0.000517 | 0.000555 | 0.001387 |
| mp_apply_q.test | RUN | 0.196098 | 1.757601 | 0.794572 | 0.001395 | 0.001674 | 0.001398 |
| mp_apply_q_sf.test | RUN | 0.158010 | 0.497605 | 0.475513 | 0.001538 | 0.001614 | 0.001276 |
| mp_is_list.test | RUN | 0.160058 | 0.593026 | 0.513586 | 0.001479 | 0.001639 | 0.001392 |
| mp_list_c.test | RUN | 0.174851 | 0.722588 | 0.560301 | 0.001560 | 0.001792 | 0.001433 |
| mp_transform_front.test | RUN | 0.190943 | 1.429510 | 0.691836 | 0.001498 | 0.001427 | 0.001517 |
| mp_transform_front_2.test | RUN | 0.011691 | 0.034399 | 0.050732 | 0.000476 | 0.000456 | 0.001333 |
| mp_transform_second.test | RUN | 0.179262 | 1.238122 | 0.626091 | 0.001344 | 0.001510 | 0.001378 |
| mp_transform_second_2.test | RUN | 0.014896 | 0.033283 | 0.051000 | 0.000620 | 0.000729 | 0.001425 |
| mp_transform_third.test | RUN | 0.173581 | 0.946633 | 0.544397 | 0.001518 | 0.001691 | 0.001302 |
| mp_transform_third_2.test | RUN | 0.014813 | 0.034419 | 0.049938 | 0.000480 | 0.000486 | 0.001155 |
| mp_list_v.test | RUN | 0.014470 | 0.034842 | 0.048081 | 0.000609 | 0.000747 | 0.001388 |
| mp_rename_v.test | RUN | 0.014677 | 0.037858 | 0.046206 | 0.000597 | 0.000697 | 0.001230 |
| mp_is_value_list.test | RUN | 0.149839 | 0.392591 | 0.475998 | 0.001616 | 0.001524 | 0.001386 |
| mp_transform.test | RUN | 0.399375 | 3.106041 | 1.482138 | 0.001378 | 0.001466 | 0.001336 |
| mp_transform_2.test | RUN | 0.145061 | 0.325143 | 0.426995 | 0.001472 | 0.001735 | 0.001537 |
| mp_transform_q.test | RUN | 0.389338 | 2.928841 | 1.454608 | 0.001507 | 0.001644 | 0.001564 |
| mp_transform_q_2.test | RUN | 0.386346 | 0.920009 | 1.903287 | 0.001577 | 0.001521 | 0.001378 |
| mp_transform_sf.test | RUN | 0.169026 | 0.523579 | 0.528204 | 0.001592 | 0.001656 | 0.001783 |
| mp_transform_if.test | RUN | 0.209412 | 1.417344 | 0.773328 | 0.001488 | 0.001632 | 0.001333 |
| mp_transform_if_q.test | RUN | 0.205266 | 1.421703 | 0.794677 | 0.001590 | 0.001466 | 0.001308 |
| mp_filter.test | RUN | 0.182124 | 0.849922 | 0.587354 | 0.001434 | 0.001774 | 0.001532 |
| mp_fill.test | RUN | 0.175603 | 0.638949 | 0.559444 | 0.001377 | 0.001650 | 0.001470 |
| mp_fill_2.test | RUN | 0.026799 | 0.052176 | 0.082531 | 0.000571 | 0.000514 | 0.001358 |
| mp_count.test | RUN | 0.356325 | 1.562857 | 0.848262 | 0.001328 | 0.001647 | 0.001500 |
| mp_count_if.test | RUN | 0.355438 | 1.581319 | 0.932019 | 0.001641 | 0.001453 | 0.001390 |
| mp_count_if_q.test | RUN | 0.174515 | 1.020978 | 0.559828 | 0.001104 | 0.001322 | 0.001347 |
| mp_contains.test | RUN | 0.169353 | 0.609261 | 0.511080 | 0.001400 | 0.001640 | 0.001313 |
| mp_starts_with.test | RUN | 0.170888 | 0.618045 | 0.542624 | 0.001254 | 0.001662 | 0.001344 |
| mp_starts_with_sf.test | RUN | 0.166497 | 0.505188 | 0.515153 | 0.001541 | 0.001496 | 0.001507 |
| mp_repeat.test | RUN | 0.232008 | 2.593110 | 0.984195 | 0.001563 | 0.001560 | 0.001428 |
| mp_repeat_2.test | RUN | 0.025785 | 0.054982 | 0.081041 | 0.000717 | 0.000738 | 0.001544 |
| mp_repeat_3.test | RUN | 0.210964 | 0.322857 | 0.489016 | 0.001567 | 0.001543 | 0.001435 |
| mp_product.test | RUN | 0.195885 | 1.559530 | 0.742437 | 0.001343 | 0.001575 | 0.001569 |
| mp_drop.test | RUN | 0.202858 | 1.963533 | 0.825682 | 0.001443 | 0.001330 | 0.001447 |
| mp_drop_2.test | RUN | 0.026321 | 0.054438 | 0.083289 | 0.000504 | 0.000734 | 0.001403 |
| mp_iota.test | RUN | 0.199885 | 1.619755 | 0.735221 | 0.001674 | 0.001414 | 0.001483 |
| mp_iota_2.test | RUN | 0.214615 | 1.960189 | 0.834627 | 0.001344 | 0.001757 | 0.001568 |
| mp_at.test | RUN | 0.173057 | 0.846987 | 0.593302 | 0.001320 | 0.001340 | 0.001466 |
| mp_at_2.test | RUN | 0.025517 | 0.054308 | 0.082215 | 0.000520 | 0.000745 | 0.001512 |
| mp_at_sf.test | RUN | 0.168028 | 0.515165 | 0.513721 | 0.001285 | 0.001718 | 0.001429 |
| mp_take.test | RUN | 0.273075 | 2.548294 | 1.025104 | 0.001579 | 0.001622 | 0.001794 |
| mp_take_2.test | RUN | 0.026270 | 0.052659 | 0.081163 | 0.000601 | 0.000488 | 0.001413 |
| mp_slice.test | RUN | 0.356446 | 2.634801 | 1.302802 | 0.001807 | 0.001652 | 0.001262 |
| mp_slice_2.test | RUN | 0.026041 | 0.052545 | 0.079788 | 0.000675 | 0.000771 | 0.001493 |
| mp_replace.test | RUN | 0.209767 | 1.316428 | 0.852787 | 0.001521 | 0.001690 | 0.001579 |
| mp_replace_if.test | RUN | 0.197251 | 1.138142 | 0.791441 | 0.001630 | 0.001432 | 0.001415 |
| mp_replace_if_q.test | RUN | 0.202124 | 1.164599 | 0.775507 | 0.001453 | 0.001699 | 0.001541 |
| mp_copy_if.test | RUN | 0.204705 | 1.585766 | 0.728026 | 0.001430 | 0.001681 | 0.001306 |
| mp_copy_if_q.test | RUN | 0.201148 | 1.619667 | 0.717976 | 0.001476 | 0.001566 | 0.001428 |
| mp_remove.test | RUN | 0.200416 | 1.081316 | 0.718361 | 0.001506 | 0.001654 | 0.001185 |
| mp_remove_if.test | RUN | 0.206636 | 1.724282 | 0.769929 | 0.001393 | 0.001773 | 0.001498 |
| mp_remove_if_q.test | RUN | 0.212305 | 1.700699 | 0.787317 | 0.001624 | 0.001540 | 0.001392 |
| mp_partition.test | RUN | 0.206151 | 1.622093 | 0.795419 | 0.001539 | 0.001702 | 0.001249 |
| mp_partition_q.test | RUN | 0.205921 | 1.603912 | 0.796123 | 0.001490 | 0.001652 | 0.001415 |
| mp_sort.test | RUN | 0.195567 | 1.155386 | 0.708642 | 0.001323 | 0.002126 | 0.001532 |
| mp_sort_q.test | RUN | 0.197607 | 1.168937 | 0.703383 | 0.001609 | 0.001401 | 0.001388 |
| mp_find.test | RUN | 0.185994 | 1.255522 | 0.609076 | 0.001474 | 0.001615 | 0.001205 |
| mp_find_if.test | RUN | 0.182214 | 1.155456 | 0.578668 | 0.001617 | 0.001583 | 0.001353 |
| mp_find_if_q.test | RUN | 0.200461 | 1.278456 | 0.714531 | 0.001463 | 0.001693 | 0.001462 |
| mp_reverse.test | RUN | 0.409670 | 3.378590 | 1.410340 | 0.001494 | 0.001572 | 0.001529 |
| mp_fold.test | RUN | 0.716633 | 2.689241 | 3.649357 | 0.002044 | 0.001686 | 0.001500 |
| mp_fold_q.test | RUN | 0.186434 | 1.151693 | 0.667322 | 0.001390 | 0.001864 | 0.001572 |
| mp_fold_q_sf.test | RUN | 0.165876 | 0.532817 | 0.519578 | 0.001447 | 0.001466 | 0.001606 |
| mp_reverse_fold.test | RUN | 0.360034 | 2.531383 | 1.001977 | 0.001644 | 0.001550 | 0.001595 |
| mp_reverse_fold_q.test | RUN | 0.192498 | 1.369893 | 0.737542 | 0.001350 | 0.001695 | 0.001445 |
| mp_unique.test | RUN | 0.188370 | 1.240392 | 0.692427 | 0.001471 | 0.001716 | 0.001409 |
| mp_unique_if.test | RUN | 0.378459 | 2.660002 | 1.119910 | 0.001382 | 0.001420 | 0.001207 |
| mp_unique_if_q.test | RUN | 0.308766 | 2.592344 | 0.935050 | 0.001415 | 0.001780 | 0.001512 |
| mp_all_of.test | RUN | 0.498614 | 1.464689 | 1.192122 | 0.001484 | 0.001801 | 0.001320 |
| mp_all_of_q.test | RUN | 0.166195 | 0.620087 | 0.505434 | 0.001338 | 0.001667 | 0.001548 |
| mp_any_of.test | RUN | 0.547061 | 1.495628 | 1.137602 | 0.001554 | 0.001618 | 0.001309 |
| mp_any_of_q.test | RUN | 0.179384 | 0.608755 | 0.533070 | 0.001768 | 0.001546 | 0.001492 |
| mp_none_of.test | RUN | 0.524063 | 1.508878 | 1.148735 | 0.001462 | 0.001514 | 0.001438 |
| mp_none_of_q.test | RUN | 0.165682 | 0.606538 | 0.523551 | 0.001414 | 0.001634 | 0.001526 |
| mp_replace_at.test | RUN | 0.220092 | 1.260629 | 0.774429 | 0.001512 | 0.001532 | 0.001530 |
| mp_replace_at_c.test | RUN | 0.207083 | 1.260690 | 0.789980 | 0.001691 | 0.001574 | 0.001383 |
| mp_for_each.test | RUN | 0.197146 | 0.820424 | 0.825314 | 0.001474 | 0.001542 | 0.001263 |
| mp_insert.test | RUN | 0.330972 | 2.575280 | 1.141554 | 0.001427 | 0.001393 | 0.001576 |
| mp_insert_2.test | RUN | 0.026372 | 0.051292 | 0.077384 | 0.000519 | 0.000625 | 0.001291 |
| mp_erase.test | RUN | 0.372158 | 2.710566 | 1.357481 | 0.001690 | 0.001578 | 0.001687 |
| mp_erase_2.test | RUN | 0.026993 | 0.053776 | 0.083241 | 0.000541 | 0.000653 | 0.001484 |
| mp_with_index.test | RUN | 0.489602 | 5.433213 | 2.923301 | 0.002066 | 0.001884 | 0.001728 |
| mp_with_index_cx.test | RUN | 0.003001 | 0.017431 | 0.026017 | 0.000648 | 0.000708 | 0.001490 |
| mp_from_sequence.test | RUN | 0.204983 | 1.433338 | 0.762498 | 0.001526 | 0.001194 | 0.001411 |
| mp_from_sequence_2.test | RUN | 0.210690 | 1.680879 | 0.853772 | 0.001412 | 0.001562 | 0.001632 |
| mp_from_sequence_3.test | RUN | 0.178251 | 0.738353 | 0.591362 | 0.001473 | 0.001604 | 0.001296 |
| mp_min_element.test | RUN | 0.177997 | 0.659824 | 0.534956 | 0.001437 | 0.001636 | 0.001354 |
| mp_min_element_2.test | RUN | 0.025690 | 0.055085 | 0.081845 | 0.000547 | 0.000767 | 0.001501 |
| mp_min_element_q.test | RUN | 0.176112 | 0.672111 | 0.549129 | 0.001607 | 0.001624 | 0.001337 |
| mp_min_element_q_2.test | RUN | 0.027303 | 0.053456 | 0.078666 | 0.000613 | 0.000664 | 0.001443 |
| mp_max_element.test | RUN | 0.171659 | 0.662475 | 0.550843 | 0.001470 | 0.001740 | 0.001463 |
| mp_max_element_2.test | RUN | 0.027132 | 0.052897 | 0.077434 | 0.000551 | 0.000597 | 0.001343 |
| mp_max_element_q.test | RUN | 0.173434 | 0.659731 | 0.542267 | 0.001560 | 0.001420 | 0.001552 |
| mp_max_element_q_2.test | RUN | 0.025644 | 0.052918 | 0.080947 | 0.000492 | 0.000765 | 0.001230 |
| mp_nth_element.test | RUN | 0.197400 | 0.939267 | 0.674690 | 0.001421 | 0.001297 | 0.001198 |
| mp_nth_element_q.test | RUN | 0.190025 | 0.941131 | 0.677960 | 0.001438 | 0.001640 | 0.001453 |
| mp_back.test | RUN | 0.192061 | 0.779707 | 0.636244 | 0.001438 | 0.001422 | 0.001362 |
| mp_back_2.test | RUN | 0.026850 | 0.052954 | 0.079920 | 0.000519 | 0.000760 | 0.001410 |
| mp_pop_back.test | RUN | 0.558129 | 5.267560 | 1.362478 | 0.001799 | 0.001678 | 0.001460 |
| mp_pop_back_2.test | RUN | 0.026480 | 0.054088 | 0.092856 | 0.000678 | 0.000489 | 0.001418 |
| mp_flatten.test | RUN | 0.217963 | 1.845649 | 0.892947 | 0.001395 | 0.001606 | 0.001327 |
| mp_rotate_left.test | RUN | 0.216538 | 1.962618 | 0.885845 | 0.001338 | 0.001433 | 0.001364 |
| mp_rotate_right.test | RUN | 0.219873 | 1.947511 | 0.879922 | 0.001600 | 0.001338 | 0.001367 |
| mp_power_set.test | RUN | 0.217621 | 1.892646 | 0.884136 | 0.001356 | 0.001682 | 0.001139 |
| mp_partial_sum.test | RUN | 0.312812 | 2.538242 | 1.007625 | 0.001417 | 0.001614 | 0.001384 |
| mp_iterate.test | RUN | 0.191185 | 0.751728 | 0.696547 | 0.001482 | 0.001512 | 0.001406 |
| mp_pairwise_fold.test | RUN | 0.211625 | 1.754811 | 0.902925 | 0.001710 | 0.001715 | 0.001402 |
| mp_pairwise_fold_q.test | RUN | 0.170486 | 0.504325 | 0.520286 | 0.001663 | 0.001665 | 0.001521 |
| mp_sliding_fold.test | RUN | 0.465362 | 3.384525 | 1.692690 | 0.001548 | 0.001524 | 0.001317 |
| mp_sliding_fold_q.test | RUN | 0.461913 | 3.417618 | 1.701507 | 0.001478 | 0.001471 | 0.001387 |
| mp_intersperse.test | RUN | 0.207247 | 1.259680 | 0.789042 | 0.001589 | 0.001674 | 0.001405 |
| mp_split.test | RUN | 0.323121 | 2.400833 | 1.098106 | 0.001457 | 0.001713 | 0.001334 |
| mp_join.test | RUN | 0.232394 | 2.009694 | 0.954282 | 0.001592 | 0.001587 | 0.001389 |
| integral.test | RUN | 0.177089 | 0.895581 | 0.599729 | 0.001640 | 0.001534 | 0.001424 |
| mp_value.test | RUN | 0.011049 | 0.030423 | 0.041724 | 0.000523 | 0.000500 | 0.001352 |
| mp_identity.test | RUN | 0.164568 | 0.822581 | 0.575024 | 0.001656 | 0.001531 | 0.001552 |
| mp_inherit.test | RUN | 0.164562 | 0.588809 | 0.499071 | 0.001512 | 0.001604 | 0.001490 |
| mp_if.test | RUN | 0.162457 | 0.669729 | 0.512887 | 0.001480 | 0.001420 | 0.001355 |
| mp_if_sf.test | RUN | 0.151373 | 0.489613 | 0.462874 | 0.001669 | 0.001602 | 0.001511 |
| mp_eval_if.test | RUN | 0.168011 | 0.712032 | 0.545217 | 0.001603 | 0.001295 | 0.001634 |
| mp_eval_if_sf.test | RUN | 0.157726 | 0.500826 | 0.493799 | 0.001319 | 0.001597 | 0.001757 |
| mp_valid.test | RUN | 0.161770 | 0.503626 | 0.512392 | 0.001390 | 0.001384 | 0.001598 |
| mp_defer.test | RUN | 0.180604 | 0.864066 | 0.601205 | 0.001593 | 0.001747 | 0.001515 |
| mp_quote.test | RUN | 0.178570 | 0.881796 | 0.606090 | 0.001512 | 0.001767 | 0.001391 |
| mp_invoke_q.test | RUN | 0.188890 | 1.149077 | 0.684185 | 0.001683 | 0.001686 | 0.001523 |
| mp_invoke_q_sf.test | RUN | 0.164369 | 0.506649 | 0.470689 | 0.001548 | 0.001700 | 0.001422 |
| mp_quote_trait.test | RUN | 0.174961 | 0.965002 | 0.587388 | 0.001701 | 0.001538 | 0.001507 |
| mp_cond.test | RUN | 0.164836 | 0.577477 | 0.499968 | 0.001683 | 0.001616 | 0.001495 |
| mp_cond_sf.test | RUN | 0.154952 | 0.504937 | 0.477477 | 0.001288 | 0.001709 | 0.001401 |
| mp_not_fn.test | RUN | 0.161917 | 0.492163 | 0.468406 | 0.001642 | 0.001262 | 0.001380 |
| mp_eval_if_not.test | RUN | 0.186880 | 0.718110 | 0.529869 | 0.001546 | 0.001678 | 0.001428 |
| mp_eval_or.test | RUN | 0.155266 | 0.373786 | 0.486249 | 0.001460 | 0.001696 | 0.001542 |
| mp_compose.test | RUN | 0.172875 | 1.185831 | 0.637183 | 0.001404 | 0.001622 | 0.001345 |
| mp_valid_and_true.test | RUN | 0.161319 | 0.600256 | 0.502906 | 0.001342 | 0.001567 | 0.001230 |
| mp_compose_sf.test | COMPILE | 0.038243 | 0.070388 | 0.116660 | — | — | — |
| integer_sequence.test | RUN | 0.194429 | 1.164288 | 0.720948 | 0.001240 | 0.001277 | 0.001196 |
| tuple_for_each.test | RUN | 0.163492 | 0.428580 | 0.506834 | 0.001468 | 0.001485 | 0.001525 |
| tuple_for_each_cx.test | COMPILE | 0.029343 | 0.061964 | 0.088349 | — | — | — |
| tuple_apply.test | RUN | 0.167868 | 0.418160 | 0.525465 | 0.001584 | 0.001839 | 0.001318 |
| tuple_apply_cx.test | COMPILE | 0.042526 | 0.081900 | 0.123806 | — | — | — |
| construct_from_tuple.test | RUN | 0.167417 | 0.456169 | 0.519718 | 0.001454 | 0.001712 | 0.001424 |
| construct_from_tuple_cx.test | COMPILE | 0.044484 | 0.084729 | 0.121669 | — | — | — |
| tuple_transform.test | RUN | 0.272567 | 0.930559 | 1.001930 | 0.001472 | 0.001348 | 0.001300 |
| tuple_transform_2.test | RUN | 0.237339 | 0.677806 | 0.927445 | 0.001410 | 0.001619 | 0.001335 |
| tuple_transform_cx.test | COMPILE | 0.037853 | 0.084744 | 0.121318 | — | — | — |
| mp_set_contains.test | RUN | 0.171100 | 0.613186 | 0.516444 | 0.001653 | 0.001720 | 0.001382 |
| mp_set_push_back.test | RUN | 0.219869 | 1.901212 | 0.897157 | 0.001524 | 0.001613 | 0.001614 |
| mp_set_push_front.test | RUN | 0.304034 | 2.286270 | 1.031401 | 0.001476 | 0.001696 | 0.001480 |
| mp_is_set.test | RUN | 0.167399 | 0.608056 | 0.526821 | 0.001279 | 0.001558 | 0.001546 |
| mp_set_union.test | RUN | 0.206263 | 1.652384 | 0.853014 | 0.001420 | 0.001767 | 0.001391 |
| mp_set_union_sf.test | RUN | 0.154533 | 0.511265 | 0.491265 | 0.001252 | 0.001555 | 0.001678 |
| mp_set_difference.test | RUN | 0.190217 | 1.267718 | 0.712978 | 0.001710 | 0.001597 | 0.001347 |
| mp_set_difference_sf.test | RUN | 0.157477 | 0.484513 | 0.481525 | 0.001475 | 0.001700 | 0.001419 |
| mp_set_intersection.test | RUN | 0.184503 | 1.268442 | 0.709010 | 0.001288 | 0.001623 | 0.001673 |
| mp_set_intersection_sf.test | RUN | 0.158475 | 0.498207 | 0.476685 | 0.001332 | 0.001435 | 0.001282 |
| mp_all.test | RUN | 0.163701 | 0.608910 | 0.527732 | 0.001582 | 0.001630 | 0.001582 |
| mp_all_2.test | RUN | 0.515754 | 1.354261 | 1.201540 | 0.001800 | 0.001643 | 0.001612 |
| mp_and.test | RUN | 0.161907 | 0.606560 | 0.522525 | 0.001469 | 0.001751 | 0.001483 |
| mp_any.test | RUN | 0.165575 | 0.603287 | 0.507368 | 0.001328 | 0.001752 | 0.001522 |
| mp_any_2.test | RUN | 0.492444 | 1.352128 | 1.185454 | 0.001437 | 0.001645 | 0.001375 |
| mp_or.test | RUN | 0.170829 | 0.612021 | 0.518195 | 0.001477 | 0.001591 | 0.001468 |
| mp_same.test | RUN | 0.328585 | 1.004889 | 0.828352 | 0.001647 | 0.001457 | 0.001410 |
| mp_plus.test | RUN | 0.176414 | 0.696813 | 0.572039 | 0.001561 | 0.001852 | 0.001504 |
| mp_less.test | RUN | 0.161810 | 0.600839 | 0.494340 | 0.001623 | 0.001399 | 0.001421 |
| mp_min.test | RUN | 0.166206 | 0.562386 | 0.505006 | 0.001680 | 0.001572 | 0.001314 |
| mp_max.test | RUN | 0.167766 | 0.618429 | 0.509388 | 0.001679 | 0.001606 | 0.001253 |
| mp_similar.test | RUN | 0.163474 | 0.599290 | 0.510479 | 0.001671 | 0.001443 | 0.001392 |
| mp_map_find.test | RUN | 0.189871 | 1.119181 | 0.680650 | 0.001556 | 0.001506 | 0.001451 |
| mp_map_find_2.test | RUN | 0.185404 | 0.428502 | 0.571832 | 0.001702 | 0.001654 | 0.001358 |
| mp_map_find_3.test | RUN | 0.186566 | 0.422684 | 0.585926 | 0.001716 | 0.001557 | 0.001341 |
| mp_map_find_4.test | RUN | 0.178721 | 0.402669 | 0.536026 | 0.001591 | 0.001571 | 0.001274 |
| mp_map_contains.test | RUN | 0.183345 | 0.616613 | 0.529979 | 0.001349 | 0.001809 | 0.001469 |
| mp_map_insert.test | RUN | 0.232799 | 2.128957 | 0.965320 | 0.001594 | 0.001574 | 0.001352 |
| mp_map_replace.test | RUN | 0.330137 | 2.388525 | 1.127045 | 0.001259 | 0.001804 | 0.001364 |
| mp_map_erase.test | RUN | 0.226303 | 1.755595 | 0.930201 | 0.001943 | 0.001533 | 0.001292 |
| mp_map_update.test | RUN | 0.191695 | 1.159063 | 0.716174 | 0.001555 | 0.001701 | 0.001211 |
| mp_map_update_q.test | RUN | 0.209032 | 1.134760 | 0.717706 | 0.001768 | 0.001360 | 0.001513 |
| mp_map_keys.test | RUN | 0.199578 | 1.034073 | 0.689495 | 0.001356 | 0.001409 | 0.001421 |
| mp_is_map.test | RUN | 0.178460 | 0.619264 | 0.539579 | 0.001474 | 0.001473 | 0.001358 |
| mp_bind.test | RUN | 0.225939 | 1.871289 | 0.842363 | 0.001144 | 0.001769 | 0.001449 |
| mp_bind_q.test | RUN | 0.193931 | 1.133203 | 0.676970 | 0.001606 | 0.001380 | 0.001706 |
| mp_bind_front.test | RUN | 0.185121 | 1.251766 | 0.660344 | 0.001594 | 0.001431 | 0.001436 |
| mp_bind_back.test | RUN | 0.189601 | 1.248499 | 0.664873 | 0.001357 | 0.001500 | 0.001272 |
| mp_lambda.test | RUN | 0.459500 | 3.834491 | 1.800438 | 0.001688 | 0.001156 | 0.001277 |
| mpl.test | RUN | 0.395928 | 0.986614 | 1.415608 | 0.001470 | 0.001751 | 0.001440 |
| mpl_list.test | RUN | 0.209988 | 0.738675 | 0.630788 | 0.001682 | 0.001492 | 0.001713 |
| mpl_tuple.test | RUN | 0.213364 | 0.743714 | 0.636221 | 0.001563 | 0.001431 | 0.001342 |
| version.test | RUN | 0.107018 | 0.265725 | 0.332713 | 0.001435 | 0.001774 | 0.001473 |
| mp11_version.test | RUN | 0.130669 | 0.304759 | 0.388578 | 0.001455 | 0.001377 | 0.001318 |
| list_version.test | RUN | 0.110790 | 0.270435 | 0.331514 | 0.001754 | 0.001522 | 0.001268 |
| algorithm_version.test | RUN | 0.123574 | 0.284829 | 0.363510 | 0.001464 | 0.001488 | 0.001384 |
| integral_version.test | RUN | 0.109987 | 0.264044 | 0.321311 | 0.001404 | 0.001397 | 0.001261 |
| utility_version.test | RUN | 0.106525 | 0.264893 | 0.335798 | 0.001501 | 0.001530 | 0.001264 |
| function_version.test | RUN | 0.111986 | 0.273972 | 0.335777 | 0.001592 | 0.001776 | 0.001541 |
| map_version.test | RUN | 0.121033 | 0.288031 | 0.348752 | 0.001541 | 0.001421 | 0.001414 |
| set_version.test | RUN | 0.113637 | 0.275399 | 0.337953 | 0.001396 | 0.001766 | 0.001240 |
| bind_version.test | RUN | 0.118028 | 0.294147 | 0.363385 | 0.001513 | 0.001681 | 0.001554 |
| integer_sequence_version.test | RUN | 0.103012 | 0.263858 | 0.331325 | 0.001434 | 0.001411 | 0.001170 |
| tuple_version.test | RUN | 0.120437 | 0.286008 | 0.331475 | 0.001171 | 0.001918 | 0.000939 |
| mpl_version.test | RUN | 0.094086 | 0.208878 | 0.272350 | 0.001140 | 0.001164 | 0.001040 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.001×, 1.002× | 0.980× |
| clang | 1.081× | 1.065×, 1.096× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000819s | 0.000816s | 0.000806s | byte equality observed |
| bind_version.test | 10 | 0.000822s | 0.000807s | 0.000806s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000838s | 0.000813s | 0.000851s | byte equality observed |
| function_version.test | 10 | 0.000826s | 0.000802s | 0.000812s | byte equality observed |
| integer_sequence.test | 10 | 0.000828s | 0.000815s | 0.000819s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000832s | 0.000808s | 0.000894s | byte equality observed |
| integral.test | 10 | 0.000832s | 0.000844s | 0.000849s | byte equality observed |
| integral_version.test | 10 | 0.000832s | 0.000831s | 0.000862s | byte equality observed |
| list_version.test | 10 | 0.000825s | 0.000833s | 0.000922s | byte equality observed |
| map_version.test | 10 | 0.000838s | 0.000837s | 0.000896s | byte equality observed |
| mp11_version.test | 10 | 0.000830s | 0.000825s | 0.000872s | byte equality observed |
| mp_all.test | 10 | 0.000822s | 0.000828s | 0.000892s | byte equality observed |
| mp_all_2.test | 10 | 0.000813s | 0.000831s | 0.000871s | byte equality observed |
| mp_all_of.test | 10 | 0.000827s | 0.000852s | 0.000879s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000833s | 0.000836s | 0.000864s | byte equality observed |
| mp_and.test | 10 | 0.000844s | 0.000843s | 0.000852s | byte equality observed |
| mp_any.test | 10 | 0.000843s | 0.000855s | 0.000852s | byte equality observed |
| mp_any_2.test | 10 | 0.000875s | 0.000866s | 0.000867s | byte equality observed |
| mp_any_of.test | 10 | 0.000867s | 0.000887s | 0.000885s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000857s | 0.000877s | 0.000859s | byte equality observed |
| mp_append.test | 10 | 0.000876s | 0.000894s | 0.000894s | byte equality observed |
| mp_append_2.test | 10 | 0.000883s | 0.000904s | 0.000876s | byte equality observed |
| mp_append_3.test | 10 | 0.000399s | 0.000408s | 0.000864s | byte equality observed |
| mp_append_sf.test | 10 | 0.000870s | 0.000859s | 0.000884s | byte equality observed |
| mp_apply_q.test | 10 | 0.000877s | 0.000887s | 0.000894s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000869s | 0.000867s | 0.000871s | byte equality observed |
| mp_assign.test | 10 | 0.000868s | 0.000897s | 0.000887s | byte equality observed |
| mp_assign_2.test | 10 | 0.000405s | 0.000406s | 0.000870s | byte equality observed |
| mp_at.test | 10 | 0.000875s | 0.000881s | 0.000912s | byte equality observed |
| mp_at_2.test | 10 | 0.000401s | 0.000392s | 0.000865s | byte equality observed |
| mp_at_sf.test | 10 | 0.000891s | 0.000879s | 0.000896s | byte equality observed |
| mp_back.test | 10 | 0.000878s | 0.000884s | 0.000874s | byte equality observed |
| mp_back_2.test | 10 | 0.000402s | 0.000385s | 0.000875s | byte equality observed |
| mp_bind.test | 10 | 0.000866s | 0.000901s | 0.000860s | byte equality observed |
| mp_bind_back.test | 10 | 0.000870s | 0.000875s | 0.000877s | byte equality observed |
| mp_bind_front.test | 10 | 0.000876s | 0.000882s | 0.000869s | byte equality observed |
| mp_bind_q.test | 10 | 0.000867s | 0.000890s | 0.000882s | byte equality observed |
| mp_clear.test | 10 | 0.000892s | 0.000898s | 0.000874s | byte equality observed |
| mp_clear_2.test | 10 | 0.000403s | 0.000397s | 0.000853s | byte equality observed |
| mp_compose.test | 10 | 0.000868s | 0.000880s | 0.000862s | byte equality observed |
| mp_cond.test | 10 | 0.000886s | 0.000865s | 0.000892s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000872s | 0.000870s | 0.000853s | byte equality observed |
| mp_contains.test | 10 | 0.000877s | 0.000867s | 0.000871s | byte equality observed |
| mp_copy_if.test | 10 | 0.000890s | 0.000894s | 0.000879s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000879s | 0.000893s | 0.000872s | byte equality observed |
| mp_count.test | 10 | 0.000877s | 0.000875s | 0.000847s | byte equality observed |
| mp_count_if.test | 10 | 0.000892s | 0.000886s | 0.000868s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000881s | 0.000895s | 0.000863s | byte equality observed |
| mp_defer.test | 10 | 0.000877s | 0.000889s | 0.000861s | byte equality observed |
| mp_drop.test | 10 | 0.000900s | 0.000910s | 0.000868s | byte equality observed |
| mp_drop_2.test | 10 | 0.000403s | 0.000397s | 0.000860s | byte equality observed |
| mp_empty.test | 10 | 0.000877s | 0.000874s | 0.000870s | byte equality observed |
| mp_empty_2.test | 10 | 0.000408s | 0.000411s | 0.000846s | byte equality observed |
| mp_erase.test | 10 | 0.000899s | 0.000922s | 0.000880s | byte equality observed |
| mp_erase_2.test | 10 | 0.000417s | 0.000402s | 0.000857s | byte equality observed |
| mp_eval_if.test | 10 | 0.000883s | 0.000857s | 0.000875s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000885s | 0.000871s | 0.000886s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000892s | 0.000868s | 0.000881s | byte equality observed |
| mp_eval_or.test | 10 | 0.000874s | 0.000865s | 0.000870s | byte equality observed |
| mp_fill.test | 10 | 0.000893s | 0.000867s | 0.000857s | byte equality observed |
| mp_fill_2.test | 10 | 0.000412s | 0.000398s | 0.000879s | byte equality observed |
| mp_filter.test | 10 | 0.000875s | 0.000870s | 0.000860s | byte equality observed |
| mp_find.test | 10 | 0.000864s | 0.000875s | 0.000905s | byte equality observed |
| mp_find_if.test | 10 | 0.000878s | 0.000875s | 0.000887s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000879s | 0.000889s | 0.000876s | byte equality observed |
| mp_flatten.test | 10 | 0.000887s | 0.000888s | 0.000852s | byte equality observed |
| mp_fold.test | 10 | 0.000901s | 0.000858s | 0.000859s | byte equality observed |
| mp_fold_q.test | 10 | 0.000874s | 0.000878s | 0.000870s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000868s | 0.000881s | 0.000865s | byte equality observed |
| mp_for_each.test | 10 | 0.000870s | 0.000876s | 0.000854s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000897s | 0.000882s | 0.000874s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000892s | 0.000907s | 0.000856s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000876s | 0.000885s | 0.000872s | byte equality observed |
| mp_front.test | 10 | 0.000889s | 0.000902s | 0.000874s | byte equality observed |
| mp_front_2.test | 10 | 0.000403s | 0.000400s | 0.000871s | byte equality observed |
| mp_identity.test | 10 | 0.000869s | 0.000870s | 0.000866s | byte equality observed |
| mp_if.test | 10 | 0.000867s | 0.000879s | 0.000888s | byte equality observed |
| mp_if_sf.test | 10 | 0.000884s | 0.000878s | 0.000876s | byte equality observed |
| mp_inherit.test | 10 | 0.000879s | 0.000868s | 0.000857s | byte equality observed |
| mp_insert.test | 10 | 0.000901s | 0.000892s | 0.000880s | byte equality observed |
| mp_insert_2.test | 10 | 0.000408s | 0.000393s | 0.000866s | byte equality observed |
| mp_intersperse.test | 10 | 0.000887s | 0.000884s | 0.000854s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000884s | 0.000878s | 0.000857s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000886s | 0.000886s | 0.000863s | byte equality observed |
| mp_iota.test | 10 | 0.000890s | 0.000868s | 0.000881s | byte equality observed |
| mp_iota_2.test | 10 | 0.000870s | 0.000903s | 0.000871s | byte equality observed |
| mp_is_list.test | 10 | 0.000883s | 0.000886s | 0.000874s | byte equality observed |
| mp_is_map.test | 10 | 0.000874s | 0.000872s | 0.000862s | byte equality observed |
| mp_is_set.test | 10 | 0.000879s | 0.000871s | 0.000887s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000875s | 0.000872s | 0.000860s | byte equality observed |
| mp_iterate.test | 10 | 0.000880s | 0.000873s | 0.000877s | byte equality observed |
| mp_join.test | 10 | 0.000872s | 0.000878s | 0.000885s | byte equality observed |
| mp_lambda.test | 10 | 0.000901s | 0.000894s | 0.000864s | byte equality observed |
| mp_less.test | 10 | 0.000875s | 0.000888s | 0.000862s | byte equality observed |
| mp_list_c.test | 10 | 0.000887s | 0.000874s | 0.000858s | byte equality observed |
| mp_list_v.test | 10 | 0.000399s | 0.000387s | 0.000863s | byte equality observed |
| mp_map_contains.test | 10 | 0.000881s | 0.000888s | 0.000872s | byte equality observed |
| mp_map_erase.test | 10 | 0.000869s | 0.000902s | 0.000874s | byte equality observed |
| mp_map_find.test | 10 | 0.000866s | 0.000881s | 0.000863s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000886s | 0.000888s | 0.000862s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000868s | 0.000878s | 0.000885s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000873s | 0.000863s | 0.000883s | byte equality observed |
| mp_map_insert.test | 10 | 0.000882s | 0.000897s | 0.000866s | byte equality observed |
| mp_map_keys.test | 10 | 0.000886s | 0.000877s | 0.000867s | byte equality observed |
| mp_map_replace.test | 10 | 0.000896s | 0.000882s | 0.000861s | byte equality observed |
| mp_map_update.test | 10 | 0.000875s | 0.000874s | 0.000876s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000874s | 0.000881s | 0.000884s | byte equality observed |
| mp_max.test | 10 | 0.000871s | 0.000887s | 0.000874s | byte equality observed |
| mp_max_element.test | 10 | 0.000882s | 0.000883s | 0.000866s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000400s | 0.000404s | 0.000858s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000879s | 0.000901s | 0.000899s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000412s | 0.000398s | 0.000854s | byte equality observed |
| mp_min.test | 10 | 0.000867s | 0.000880s | 0.000892s | byte equality observed |
| mp_min_element.test | 10 | 0.000896s | 0.000866s | 0.000869s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000404s | 0.000395s | 0.000871s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000890s | 0.000899s | 0.000888s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000404s | 0.000391s | 0.000860s | byte equality observed |
| mp_none_of.test | 10 | 0.000862s | 0.000871s | 0.000881s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000881s | 0.000872s | 0.000859s | byte equality observed |
| mp_not_fn.test | 10 | 0.000869s | 0.000867s | 0.000875s | byte equality observed |
| mp_nth_element.test | 10 | 0.000865s | 0.000879s | 0.000866s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000884s | 0.000877s | 0.000868s | byte equality observed |
| mp_or.test | 10 | 0.000878s | 0.000900s | 0.000874s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000872s | 0.000883s | 0.000908s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000889s | 0.000871s | 0.000892s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000898s | 0.000879s | 0.000888s | byte equality observed |
| mp_partition.test | 10 | 0.000877s | 0.000874s | 0.000895s | byte equality observed |
| mp_partition_q.test | 10 | 0.000878s | 0.000877s | 0.000885s | byte equality observed |
| mp_plus.test | 10 | 0.000878s | 0.000884s | 0.000860s | byte equality observed |
| mp_pop_back.test | 10 | 0.000911s | 0.000894s | 0.000883s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000407s | 0.000400s | 0.000851s | byte equality observed |
| mp_pop_front.test | 10 | 0.000877s | 0.000874s | 0.000883s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000398s | 0.000402s | 0.000865s | byte equality observed |
| mp_power_set.test | 10 | 0.000874s | 0.000893s | 0.000878s | byte equality observed |
| mp_product.test | 10 | 0.000878s | 0.000867s | 0.000902s | byte equality observed |
| mp_push_back.test | 10 | 0.000879s | 0.000901s | 0.000917s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000403s | 0.000401s | 0.000856s | byte equality observed |
| mp_push_front.test | 10 | 0.000887s | 0.000895s | 0.000906s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000400s | 0.000398s | 0.000846s | byte equality observed |
| mp_quote.test | 10 | 0.000886s | 0.000877s | 0.000880s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000871s | 0.000873s | 0.000870s | byte equality observed |
| mp_remove.test | 10 | 0.000863s | 0.000882s | 0.000857s | byte equality observed |
| mp_remove_if.test | 10 | 0.000859s | 0.000863s | 0.000865s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000879s | 0.000873s | 0.000843s | byte equality observed |
| mp_rename.test | 10 | 0.000877s | 0.000892s | 0.000863s | byte equality observed |
| mp_rename_2.test | 10 | 0.000409s | 0.000400s | 0.000858s | byte equality observed |
| mp_rename_v.test | 10 | 0.000407s | 0.000398s | 0.000866s | byte equality observed |
| mp_repeat.test | 10 | 0.000885s | 0.000897s | 0.000866s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000397s | 0.000400s | 0.000857s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000864s | 0.000880s | 0.000856s | byte equality observed |
| mp_replace.test | 10 | 0.000878s | 0.000870s | 0.000889s | byte equality observed |
| mp_replace_at.test | 10 | 0.000863s | 0.000868s | 0.000869s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000888s | 0.000884s | 0.000878s | byte equality observed |
| mp_replace_front.test | 10 | 0.000886s | 0.000898s | 0.000876s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000403s | 0.000396s | 0.000852s | byte equality observed |
| mp_replace_if.test | 10 | 0.000888s | 0.000906s | 0.000863s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000881s | 0.000886s | 0.000894s | byte equality observed |
| mp_replace_second.test | 10 | 0.000888s | 0.000898s | 0.000875s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000402s | 0.000388s | 0.000858s | byte equality observed |
| mp_replace_third.test | 10 | 0.000880s | 0.000893s | 0.000894s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000398s | 0.000402s | 0.000858s | byte equality observed |
| mp_reverse.test | 10 | 0.000878s | 0.000904s | 0.000884s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000922s | 0.000901s | 0.000884s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000878s | 0.000861s | 0.000891s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000894s | 0.000882s | 0.000880s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000881s | 0.000866s | 0.000880s | byte equality observed |
| mp_same.test | 10 | 0.000878s | 0.000892s | 0.000870s | byte equality observed |
| mp_second.test | 10 | 0.000878s | 0.000897s | 0.000865s | byte equality observed |
| mp_second_2.test | 10 | 0.000406s | 0.000402s | 0.000845s | byte equality observed |
| mp_set_contains.test | 10 | 0.000884s | 0.000873s | 0.000863s | byte equality observed |
| mp_set_difference.test | 10 | 0.000871s | 0.000892s | 0.000883s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000890s | 0.000881s | 0.000851s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000898s | 0.000891s | 0.000888s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000869s | 0.000862s | 0.000878s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000876s | 0.000938s | 0.000871s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000891s | 0.000877s | 0.000869s | byte equality observed |
| mp_set_union.test | 10 | 0.000864s | 0.000886s | 0.000875s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000873s | 0.000903s | 0.000855s | byte equality observed |
| mp_similar.test | 10 | 0.000879s | 0.000894s | 0.000882s | byte equality observed |
| mp_size.test | 10 | 0.000878s | 0.000888s | 0.000871s | byte equality observed |
| mp_size_2.test | 10 | 0.000407s | 0.000397s | 0.000874s | byte equality observed |
| mp_slice.test | 10 | 0.000905s | 0.000886s | 0.000881s | byte equality observed |
| mp_slice_2.test | 10 | 0.000416s | 0.000409s | 0.000877s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000890s | 0.000918s | 0.000887s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000909s | 0.000899s | 0.000860s | byte equality observed |
| mp_sort.test | 10 | 0.000877s | 0.000895s | 0.000865s | byte equality observed |
| mp_sort_q.test | 10 | 0.000886s | 0.000896s | 0.000874s | byte equality observed |
| mp_split.test | 10 | 0.000908s | 0.000894s | 0.000859s | byte equality observed |
| mp_starts_with.test | 10 | 0.000886s | 0.000878s | 0.000867s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000873s | 0.000894s | 0.000864s | byte equality observed |
| mp_take.test | 10 | 0.000896s | 0.000889s | 0.000891s | byte equality observed |
| mp_take_2.test | 10 | 0.000412s | 0.000393s | 0.000869s | byte equality observed |
| mp_third.test | 10 | 0.000894s | 0.000874s | 0.000881s | byte equality observed |
| mp_third_2.test | 10 | 0.000408s | 0.000400s | 0.000872s | byte equality observed |
| mp_transform.test | 10 | 0.000927s | 0.000898s | 0.000891s | byte equality observed |
| mp_transform_2.test | 10 | 0.000850s | 0.000842s | 0.000848s | byte equality observed |
| mp_transform_front.test | 10 | 0.000888s | 0.000890s | 0.000859s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000403s | 0.000394s | 0.000863s | byte equality observed |
| mp_transform_if.test | 10 | 0.000890s | 0.000886s | 0.000876s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000896s | 0.000897s | 0.000896s | byte equality observed |
| mp_transform_q.test | 10 | 0.000922s | 0.000883s | 0.000876s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000904s | 0.000851s | 0.000888s | byte equality observed |
| mp_transform_second.test | 10 | 0.000883s | 0.000893s | 0.000872s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000407s | 0.000397s | 0.000873s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000881s | 0.000880s | 0.000889s | byte equality observed |
| mp_transform_third.test | 10 | 0.000878s | 0.000885s | 0.000878s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000400s | 0.000406s | 0.000865s | byte equality observed |
| mp_unique.test | 10 | 0.000904s | 0.000879s | 0.000860s | byte equality observed |
| mp_unique_if.test | 10 | 0.000920s | 0.000880s | 0.000874s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000917s | 0.000896s | 0.000874s | byte equality observed |
| mp_valid.test | 10 | 0.000897s | 0.000866s | 0.000856s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000883s | 0.000896s | 0.000863s | byte equality observed |
| mp_value.test | 10 | 0.000395s | 0.000397s | 0.000857s | byte equality observed |
| mp_with_index.test | 10 | 0.001219s | 0.001166s | 0.001114s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000408s | 0.000400s | 0.000874s | byte equality observed |
| mpl.test | 10 | 0.000887s | 0.000869s | 0.000860s | byte equality observed |
| mpl_list.test | 10 | 0.000877s | 0.000865s | 0.000875s | byte equality observed |
| mpl_tuple.test | 10 | 0.000885s | 0.000889s | 0.000861s | byte equality observed |
| mpl_version.test | 10 | 0.000864s | 0.000859s | 0.000879s | byte equality observed |
| set_version.test | 10 | 0.000866s | 0.000856s | 0.000870s | byte equality observed |
| tuple_apply.test | 10 | 0.000894s | 0.000854s | 0.000893s | byte equality observed |
| tuple_for_each.test | 10 | 0.000888s | 0.000855s | 0.000866s | byte equality observed |
| tuple_transform.test | 10 | 0.000865s | 0.000873s | 0.000875s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000879s | 0.000872s | 0.000852s | byte equality observed |
| tuple_version.test | 10 | 0.000884s | 0.000878s | 0.000885s | byte equality observed |
| utility_version.test | 10 | 0.000875s | 0.000862s | 0.000860s | byte equality observed |
| version.test | 10 | 0.000874s | 0.000865s | 0.000871s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
