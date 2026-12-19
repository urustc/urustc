# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.027363 | 0.051665 | 0.077986 | — | — | — |
| complex_h.test | COMPILE | 0.111536 | 0.220889 | 0.328821 | — | — | — |
| mp_size.test | RUN | 0.128950 | 0.620422 | 0.432046 | 0.001394 | 0.001208 | 0.001454 |
| mp_size_2.test | RUN | 0.011709 | 0.026996 | 0.040900 | 0.000643 | 0.000572 | 0.001441 |
| mp_empty.test | RUN | 0.119066 | 0.450527 | 0.388960 | 0.001355 | 0.001282 | 0.001244 |
| mp_empty_2.test | RUN | 0.012341 | 0.030698 | 0.044741 | 0.000505 | 0.000623 | 0.001455 |
| mp_assign.test | RUN | 0.136740 | 0.893794 | 0.542992 | 0.001405 | 0.001481 | 0.001243 |
| mp_assign_2.test | RUN | 0.012294 | 0.028687 | 0.039311 | 0.000439 | 0.000624 | 0.001429 |
| mp_clear.test | RUN | 0.119919 | 0.410265 | 0.385845 | 0.001408 | 0.001592 | 0.001234 |
| mp_clear_2.test | RUN | 0.012022 | 0.028567 | 0.043054 | 0.000577 | 0.000703 | 0.001429 |
| mp_front.test | RUN | 0.132221 | 0.652512 | 0.450324 | 0.001370 | 0.001474 | 0.001403 |
| mp_front_2.test | RUN | 0.011552 | 0.029192 | 0.042454 | 0.000561 | 0.000602 | 0.001114 |
| mp_pop_front.test | RUN | 0.129645 | 0.682925 | 0.444114 | 0.001430 | 0.001438 | 0.001341 |
| mp_pop_front_2.test | RUN | 0.012010 | 0.028410 | 0.039613 | 0.000559 | 0.000631 | 0.001301 |
| mp_second.test | RUN | 0.130567 | 0.423995 | 0.431093 | 0.001284 | 0.001429 | 0.001344 |
| mp_second_2.test | RUN | 0.012002 | 0.028181 | 0.043645 | 0.000552 | 0.000546 | 0.001448 |
| mp_third.test | RUN | 0.124806 | 0.403694 | 0.415390 | 0.001582 | 0.001586 | 0.001451 |
| mp_third_2.test | RUN | 0.011648 | 0.027841 | 0.036651 | 0.000588 | 0.000689 | 0.001326 |
| mp_push_front.test | RUN | 0.169543 | 1.505139 | 0.712957 | 0.001288 | 0.001548 | 0.001530 |
| mp_push_front_2.test | RUN | 0.011957 | 0.028719 | 0.043599 | 0.000598 | 0.000595 | 0.001304 |
| mp_push_back.test | RUN | 0.165488 | 1.497118 | 0.748654 | 0.001356 | 0.001525 | 0.001528 |
| mp_push_back_2.test | RUN | 0.011144 | 0.028643 | 0.043646 | 0.000578 | 0.000638 | 0.001439 |
| mp_rename.test | RUN | 0.162612 | 1.362792 | 0.650690 | 0.001300 | 0.001307 | 0.001526 |
| mp_rename_2.test | RUN | 0.012043 | 0.028748 | 0.042337 | 0.000531 | 0.000799 | 0.001216 |
| mp_append.test | RUN | 0.159768 | 1.515386 | 0.675210 | 0.001377 | 0.001568 | 0.001529 |
| mp_append_2.test | RUN | 0.321638 | 3.336060 | 0.953022 | 0.001434 | 0.001507 | 0.001162 |
| mp_append_3.test | RUN | 0.012219 | 0.028451 | 0.042604 | 0.000584 | 0.000691 | 0.001550 |
| mp_append_sf.test | RUN | 0.118734 | 0.373004 | 0.404690 | 0.001450 | 0.001314 | 0.001392 |
| mp_replace_front.test | RUN | 0.144793 | 1.069733 | 0.555329 | 0.001450 | 0.001498 | 0.001343 |
| mp_replace_front_2.test | RUN | 0.012952 | 0.027319 | 0.044788 | 0.000537 | 0.000677 | 0.001455 |
| mp_replace_second.test | RUN | 0.143321 | 0.675144 | 0.534169 | 0.001234 | 0.001337 | 0.001497 |
| mp_replace_second_2.test | RUN | 0.011194 | 0.028524 | 0.042513 | 0.000522 | 0.000619 | 0.001477 |
| mp_replace_third.test | RUN | 0.136444 | 0.563593 | 0.470054 | 0.001466 | 0.001406 | 0.001564 |
| mp_replace_third_2.test | RUN | 0.011974 | 0.030010 | 0.044985 | 0.000536 | 0.000712 | 0.001507 |
| mp_apply_q.test | RUN | 0.155313 | 1.299870 | 0.665193 | 0.001383 | 0.001448 | 0.001434 |
| mp_apply_q_sf.test | RUN | 0.121962 | 0.386143 | 0.413652 | 0.001311 | 0.001440 | 0.001422 |
| mp_is_list.test | RUN | 0.124910 | 0.451154 | 0.390760 | 0.001270 | 0.001540 | 0.001634 |
| mp_list_c.test | RUN | 0.131701 | 0.543824 | 0.496082 | 0.001446 | 0.001566 | 0.001408 |
| mp_transform_front.test | RUN | 0.138614 | 1.083439 | 0.614878 | 0.001430 | 0.001559 | 0.001378 |
| mp_transform_front_2.test | RUN | 0.011199 | 0.027794 | 0.043886 | 0.000570 | 0.000613 | 0.001414 |
| mp_transform_second.test | RUN | 0.140308 | 0.929169 | 0.545632 | 0.001463 | 0.001356 | 0.001263 |
| mp_transform_second_2.test | RUN | 0.011539 | 0.028230 | 0.042696 | 0.001178 | 0.000490 | 0.001455 |
| mp_transform_third.test | RUN | 0.137062 | 0.699906 | 0.461429 | 0.001307 | 0.001374 | 0.001290 |
| mp_transform_third_2.test | RUN | 0.011988 | 0.027635 | 0.043326 | 0.000505 | 0.000629 | 0.001331 |
| mp_list_v.test | RUN | 0.012136 | 0.030180 | 0.046533 | 0.000551 | 0.000599 | 0.001398 |
| mp_rename_v.test | RUN | 0.012723 | 0.028765 | 0.040125 | 0.000542 | 0.000587 | 0.001383 |
| mp_is_value_list.test | RUN | 0.118530 | 0.276101 | 0.369073 | 0.001374 | 0.001345 | 0.001267 |
| mp_transform.test | RUN | 0.270633 | 2.234347 | 1.200223 | 0.001465 | 0.001426 | 0.001459 |
| mp_transform_2.test | RUN | 0.120267 | 0.241498 | 0.344647 | 0.001385 | 0.001524 | 0.001326 |
| mp_transform_q.test | RUN | 0.269621 | 2.131808 | 1.165108 | 0.001415 | 0.001608 | 0.001155 |
| mp_transform_q_2.test | RUN | 0.289265 | 0.662634 | 1.472414 | 0.001431 | 0.001506 | 0.001351 |
| mp_transform_sf.test | RUN | 0.130847 | 0.387548 | 0.409890 | 0.001544 | 0.001396 | 0.001514 |
| mp_transform_if.test | RUN | 0.159550 | 1.062502 | 0.640267 | 0.002496 | 0.001628 | 0.001380 |
| mp_transform_if_q.test | RUN | 0.158359 | 1.059953 | 0.607002 | 0.001455 | 0.001354 | 0.001325 |
| mp_filter.test | RUN | 0.145940 | 0.638079 | 0.449472 | 0.001396 | 0.001436 | 0.001316 |
| mp_fill.test | RUN | 0.137515 | 0.486477 | 0.455804 | 0.003306 | 0.001455 | 0.001479 |
| mp_fill_2.test | RUN | 0.020281 | 0.042858 | 0.060017 | 0.000528 | 0.000602 | 0.001461 |
| mp_count.test | RUN | 0.308973 | 1.178905 | 0.722183 | 0.001112 | 0.001444 | 0.001189 |
| mp_count_if.test | RUN | 0.295051 | 1.174391 | 0.771911 | 0.001420 | 0.001412 | 0.001510 |
| mp_count_if_q.test | RUN | 0.141307 | 0.795291 | 0.451519 | 0.001598 | 0.001505 | 0.001357 |
| mp_contains.test | RUN | 0.135027 | 0.469864 | 0.434283 | 0.001402 | 0.001643 | 0.001472 |
| mp_starts_with.test | RUN | 0.129858 | 0.490110 | 0.439651 | 0.001301 | 0.001565 | 0.001334 |
| mp_starts_with_sf.test | RUN | 0.130875 | 0.423674 | 0.388543 | 0.001479 | 0.001548 | 0.001259 |
| mp_repeat.test | RUN | 0.177494 | 1.979227 | 0.789047 | 0.001329 | 0.001517 | 0.001379 |
| mp_repeat_2.test | RUN | 0.020947 | 0.043369 | 0.066609 | 0.000558 | 0.000733 | 0.001466 |
| mp_repeat_3.test | RUN | 0.161891 | 0.259455 | 0.396872 | 0.001362 | 0.001668 | 0.001136 |
| mp_product.test | RUN | 0.145373 | 1.152162 | 0.590632 | 0.001113 | 0.001622 | 0.001334 |
| mp_drop.test | RUN | 0.161343 | 1.488365 | 0.670449 | 0.001407 | 0.001666 | 0.001297 |
| mp_drop_2.test | RUN | 0.021080 | 0.046951 | 0.065287 | 0.000724 | 0.000760 | 0.001315 |
| mp_iota.test | RUN | 0.152195 | 1.208393 | 0.595031 | 0.001311 | 0.001436 | 0.001476 |
| mp_iota_2.test | RUN | 0.160432 | 1.461579 | 0.704327 | 0.001341 | 0.001576 | 0.001392 |
| mp_at.test | RUN | 0.131948 | 0.638300 | 0.452161 | 0.001285 | 0.001435 | 0.001536 |
| mp_at_2.test | RUN | 0.021741 | 0.043157 | 0.067122 | 0.000634 | 0.000719 | 0.001468 |
| mp_at_sf.test | RUN | 0.128068 | 0.393620 | 0.429768 | 0.001486 | 0.001285 | 0.001387 |
| mp_take.test | RUN | 0.206206 | 1.901827 | 0.834675 | 0.001344 | 0.001499 | 0.001517 |
| mp_take_2.test | RUN | 0.020620 | 0.040958 | 0.087962 | 0.000680 | 0.000605 | 0.001278 |
| mp_slice.test | RUN | 0.241945 | 1.928780 | 1.016090 | 0.002197 | 0.001620 | 0.001372 |
| mp_slice_2.test | RUN | 0.021706 | 0.042493 | 0.068218 | 0.000520 | 0.000658 | 0.001490 |
| mp_replace.test | RUN | 0.156561 | 0.969345 | 0.667852 | 0.001360 | 0.001427 | 0.001413 |
| mp_replace_if.test | RUN | 0.153956 | 0.857284 | 0.603880 | 0.001340 | 0.001533 | 0.001400 |
| mp_replace_if_q.test | RUN | 0.152461 | 0.872591 | 0.595050 | 0.001331 | 0.001558 | 0.001469 |
| mp_copy_if.test | RUN | 0.157623 | 1.184035 | 0.557054 | 0.001511 | 0.001474 | 0.001527 |
| mp_copy_if_q.test | RUN | 0.156675 | 1.187972 | 0.585251 | 0.001393 | 0.001570 | 0.001572 |
| mp_remove.test | RUN | 0.152391 | 0.813565 | 0.559845 | 0.001389 | 0.001586 | 0.001390 |
| mp_remove_if.test | RUN | 0.151924 | 1.266510 | 0.607231 | 0.001302 | 0.001549 | 0.001487 |
| mp_remove_if_q.test | RUN | 0.160734 | 1.241170 | 0.608295 | 0.001553 | 0.001387 | 0.001463 |
| mp_partition.test | RUN | 0.161602 | 1.157754 | 0.619863 | 0.001521 | 0.001414 | 0.001376 |
| mp_partition_q.test | RUN | 0.165258 | 1.169600 | 0.655500 | 0.001150 | 0.001512 | 0.001532 |
| mp_sort.test | RUN | 0.155733 | 0.844329 | 0.587974 | 0.001353 | 0.001492 | 0.001531 |
| mp_sort_q.test | RUN | 0.157590 | 0.832035 | 0.559290 | 0.001618 | 0.001383 | 0.001509 |
| mp_find.test | RUN | 0.149230 | 0.902751 | 0.497246 | 0.001496 | 0.001564 | 0.001400 |
| mp_find_if.test | RUN | 0.141349 | 0.831561 | 0.479908 | 0.001495 | 0.001475 | 0.001380 |
| mp_find_if_q.test | RUN | 0.153393 | 0.941736 | 0.556525 | 0.001217 | 0.001497 | 0.001579 |
| mp_reverse.test | RUN | 0.274034 | 2.519172 | 1.123274 | 0.001639 | 0.001518 | 0.001625 |
| mp_fold.test | RUN | 0.506432 | 1.988643 | 2.931265 | 0.001290 | 0.001538 | 0.001413 |
| mp_fold_q.test | RUN | 0.145554 | 0.844989 | 0.545119 | 0.001186 | 0.001594 | 0.001570 |
| mp_fold_q_sf.test | RUN | 0.131347 | 0.406173 | 0.407929 | 0.001526 | 0.001613 | 0.001524 |
| mp_reverse_fold.test | RUN | 0.248095 | 1.844459 | 0.797390 | 0.001370 | 0.001614 | 0.001274 |
| mp_reverse_fold_q.test | RUN | 0.144179 | 1.028401 | 0.594720 | 0.001082 | 0.001419 | 0.001412 |
| mp_unique.test | RUN | 0.144364 | 0.920690 | 0.578340 | 0.001540 | 0.001646 | 0.001489 |
| mp_unique_if.test | RUN | 0.257392 | 1.937845 | 0.882976 | 0.001348 | 0.001586 | 0.001591 |
| mp_unique_if_q.test | RUN | 0.213034 | 1.908660 | 0.756444 | 0.001393 | 0.001453 | 0.001448 |
| mp_all_of.test | RUN | 0.372748 | 1.030123 | 0.946363 | 0.001570 | 0.001564 | 0.001478 |
| mp_all_of_q.test | RUN | 0.134507 | 0.442319 | 0.408841 | 0.001424 | 0.001597 | 0.001563 |
| mp_any_of.test | RUN | 0.385958 | 1.093414 | 0.945080 | 0.001326 | 0.001593 | 0.001411 |
| mp_any_of_q.test | RUN | 0.131263 | 0.448084 | 0.407600 | 0.001666 | 0.001652 | 0.001497 |
| mp_none_of.test | RUN | 0.386977 | 0.952658 | 0.938070 | 0.001445 | 0.001427 | 0.001532 |
| mp_none_of_q.test | RUN | 0.133709 | 0.457377 | 0.396225 | 0.001521 | 0.001430 | 0.001550 |
| mp_replace_at.test | RUN | 0.157008 | 0.937904 | 0.635268 | 0.001381 | 0.001463 | 0.001595 |
| mp_replace_at_c.test | RUN | 0.159538 | 0.944836 | 0.650681 | 0.001448 | 0.001237 | 0.001550 |
| mp_for_each.test | RUN | 0.155055 | 0.625175 | 0.641139 | 0.001393 | 0.001547 | 0.001246 |
| mp_insert.test | RUN | 0.232117 | 1.875272 | 0.906312 | 0.001398 | 0.001479 | 0.001097 |
| mp_insert_2.test | RUN | 0.022034 | 0.040387 | 0.066994 | 0.000505 | 0.000485 | 0.001354 |
| mp_erase.test | RUN | 0.250843 | 2.019772 | 1.077954 | 0.001523 | 0.001318 | 0.001494 |
| mp_erase_2.test | RUN | 0.020275 | 0.040560 | 0.061800 | 0.000707 | 0.000657 | 0.001512 |
| mp_with_index.test | RUN | 0.333805 | 4.081376 | 2.225446 | 0.001964 | 0.002048 | 0.001725 |
| mp_with_index_cx.test | RUN | 0.002628 | 0.014875 | 0.023188 | 0.000631 | 0.000670 | 0.001365 |
| mp_from_sequence.test | RUN | 0.168252 | 1.053883 | 0.602179 | 0.001481 | 0.001522 | 0.001360 |
| mp_from_sequence_2.test | RUN | 0.174130 | 1.272475 | 0.664273 | 0.001480 | 0.001450 | 0.001444 |
| mp_from_sequence_3.test | RUN | 0.140494 | 0.585949 | 0.476594 | 0.002410 | 0.001539 | 0.001446 |
| mp_min_element.test | RUN | 0.140287 | 0.494477 | 0.417368 | 0.001439 | 0.001728 | 0.001254 |
| mp_min_element_2.test | RUN | 0.020991 | 0.042639 | 0.066874 | 0.000564 | 0.000695 | 0.001464 |
| mp_min_element_q.test | RUN | 0.144440 | 0.493322 | 0.423561 | 0.001410 | 0.001727 | 0.001551 |
| mp_min_element_q_2.test | RUN | 0.022858 | 0.043174 | 0.065018 | 0.000637 | 0.000558 | 0.001203 |
| mp_max_element.test | RUN | 0.141911 | 0.498141 | 0.427148 | 0.001373 | 0.002178 | 0.001367 |
| mp_max_element_2.test | RUN | 0.022130 | 0.043720 | 0.062400 | 0.000559 | 0.000646 | 0.001430 |
| mp_max_element_q.test | RUN | 0.142172 | 0.524688 | 0.429452 | 0.001470 | 0.001538 | 0.001511 |
| mp_max_element_q_2.test | RUN | 0.021527 | 0.042701 | 0.066958 | 0.000479 | 0.000529 | 0.001498 |
| mp_nth_element.test | RUN | 0.151593 | 0.736516 | 0.525703 | 0.001359 | 0.001422 | 0.001318 |
| mp_nth_element_q.test | RUN | 0.150143 | 0.718448 | 0.522531 | 0.001370 | 0.001383 | 0.001502 |
| mp_back.test | RUN | 0.150037 | 0.579859 | 0.520988 | 0.001441 | 0.001452 | 0.001575 |
| mp_back_2.test | RUN | 0.021943 | 0.042538 | 0.065555 | 0.000529 | 0.000603 | 0.001383 |
| mp_pop_back.test | RUN | 0.370112 | 3.808336 | 1.104217 | 0.001321 | 0.001399 | 0.001489 |
| mp_pop_back_2.test | RUN | 0.021051 | 0.042161 | 0.066905 | 0.000710 | 0.000654 | 0.001386 |
| mp_flatten.test | RUN | 0.170879 | 1.348867 | 0.721943 | 0.001479 | 0.001542 | 0.001492 |
| mp_rotate_left.test | RUN | 0.174048 | 1.465531 | 0.724285 | 0.001526 | 0.001554 | 0.001316 |
| mp_rotate_right.test | RUN | 0.177917 | 1.461282 | 0.701227 | 0.001475 | 0.001238 | 0.001214 |
| mp_power_set.test | RUN | 0.169743 | 1.370243 | 0.716945 | 0.001597 | 0.001462 | 0.001420 |
| mp_partial_sum.test | RUN | 0.214552 | 1.858902 | 0.814394 | 0.001503 | 0.001590 | 0.001504 |
| mp_iterate.test | RUN | 0.156716 | 0.555779 | 0.558556 | 0.001165 | 0.001499 | 0.001139 |
| mp_pairwise_fold.test | RUN | 0.168035 | 1.283439 | 0.723512 | 0.001253 | 0.001582 | 0.001340 |
| mp_pairwise_fold_q.test | RUN | 0.134337 | 0.375622 | 0.407866 | 0.001674 | 0.001503 | 0.001528 |
| mp_sliding_fold.test | RUN | 0.306641 | 2.486448 | 1.356679 | 0.001334 | 0.001540 | 0.001403 |
| mp_sliding_fold_q.test | RUN | 0.304275 | 2.477193 | 1.371109 | 0.001419 | 0.001442 | 0.001414 |
| mp_intersperse.test | RUN | 0.161851 | 0.932316 | 0.611817 | 0.001480 | 0.001493 | 0.001508 |
| mp_split.test | RUN | 0.220593 | 1.765845 | 0.861954 | 0.001472 | 0.001552 | 0.001625 |
| mp_join.test | RUN | 0.175108 | 1.478878 | 0.771857 | 0.001414 | 0.001554 | 0.001449 |
| integral.test | RUN | 0.134091 | 0.663984 | 0.454773 | 0.001377 | 0.001594 | 0.001454 |
| mp_value.test | RUN | 0.008988 | 0.024153 | 0.037534 | 0.000636 | 0.000552 | 0.001503 |
| mp_identity.test | RUN | 0.128230 | 0.600905 | 0.431216 | 0.001542 | 0.001444 | 0.001282 |
| mp_inherit.test | RUN | 0.125350 | 0.434991 | 0.415446 | 0.001544 | 0.001509 | 0.001526 |
| mp_if.test | RUN | 0.131437 | 0.489573 | 0.419304 | 0.001371 | 0.001368 | 0.001382 |
| mp_if_sf.test | RUN | 0.129774 | 0.369606 | 0.372424 | 0.001477 | 0.001330 | 0.001495 |
| mp_eval_if.test | RUN | 0.130884 | 0.526625 | 0.425414 | 0.001562 | 0.001312 | 0.001508 |
| mp_eval_if_sf.test | RUN | 0.127569 | 0.377151 | 0.370735 | 0.001598 | 0.001515 | 0.001375 |
| mp_valid.test | RUN | 0.127674 | 0.372330 | 0.381762 | 0.001424 | 0.001388 | 0.001495 |
| mp_defer.test | RUN | 0.133592 | 0.636581 | 0.472680 | 0.001444 | 0.001584 | 0.001458 |
| mp_quote.test | RUN | 0.134056 | 0.637801 | 0.501348 | 0.001558 | 0.001668 | 0.001424 |
| mp_invoke_q.test | RUN | 0.142296 | 0.837962 | 0.512304 | 0.001440 | 0.001620 | 0.001483 |
| mp_invoke_q_sf.test | RUN | 0.124806 | 0.380142 | 0.394214 | 0.001413 | 0.001533 | 0.001239 |
| mp_quote_trait.test | RUN | 0.138424 | 0.710936 | 0.463417 | 0.001513 | 0.001430 | 0.001544 |
| mp_cond.test | RUN | 0.132206 | 0.428528 | 0.410405 | 0.001382 | 0.001556 | 0.001450 |
| mp_cond_sf.test | RUN | 0.121490 | 0.385734 | 0.374818 | 0.001541 | 0.001545 | 0.001533 |
| mp_not_fn.test | RUN | 0.121133 | 0.375430 | 0.382662 | 0.001299 | 0.001482 | 0.001387 |
| mp_eval_if_not.test | RUN | 0.131288 | 0.533717 | 0.455149 | 0.001632 | 0.001433 | 0.001520 |
| mp_eval_or.test | RUN | 0.125792 | 0.280042 | 0.404330 | 0.001318 | 0.001614 | 0.001253 |
| mp_compose.test | RUN | 0.138322 | 0.876515 | 0.501319 | 0.001386 | 0.001258 | 0.001356 |
| mp_valid_and_true.test | RUN | 0.123084 | 0.454847 | 0.411057 | 0.001364 | 0.001641 | 0.001371 |
| mp_compose_sf.test | COMPILE | 0.032085 | 0.055195 | 0.096459 | — | — | — |
| integer_sequence.test | RUN | 0.148944 | 0.865198 | 0.584939 | 0.001468 | 0.001276 | 0.001205 |
| tuple_for_each.test | RUN | 0.125932 | 0.326367 | 0.431210 | 0.001145 | 0.001413 | 0.001246 |
| tuple_for_each_cx.test | COMPILE | 0.023912 | 0.048728 | 0.070223 | — | — | — |
| tuple_apply.test | RUN | 0.131066 | 0.315875 | 0.408292 | 0.001484 | 0.001421 | 0.001402 |
| tuple_apply_cx.test | COMPILE | 0.031808 | 0.065543 | 0.101209 | — | — | — |
| construct_from_tuple.test | RUN | 0.123596 | 0.341692 | 0.407948 | 0.001394 | 0.001645 | 0.001391 |
| construct_from_tuple_cx.test | COMPILE | 0.034496 | 0.065846 | 0.094004 | — | — | — |
| tuple_transform.test | RUN | 0.200217 | 0.675760 | 0.799125 | 0.001630 | 0.001282 | 0.001488 |
| tuple_transform_2.test | RUN | 0.170561 | 0.491858 | 0.712024 | 0.001386 | 0.001522 | 0.001137 |
| tuple_transform_cx.test | COMPILE | 0.031858 | 0.061172 | 0.098514 | — | — | — |
| mp_set_contains.test | RUN | 0.134651 | 0.447451 | 0.413043 | 0.001471 | 0.001396 | 0.001328 |
| mp_set_push_back.test | RUN | 0.172327 | 1.407563 | 0.713765 | 0.001498 | 0.001484 | 0.001480 |
| mp_set_push_front.test | RUN | 0.209796 | 1.688670 | 0.824944 | 0.001359 | 0.001536 | 0.001433 |
| mp_is_set.test | RUN | 0.133714 | 0.459169 | 0.428091 | 0.001450 | 0.001541 | 0.001493 |
| mp_set_union.test | RUN | 0.164101 | 1.190874 | 0.676388 | 0.001454 | 0.001615 | 0.001385 |
| mp_set_union_sf.test | RUN | 0.130607 | 0.368339 | 0.389126 | 0.001371 | 0.001504 | 0.001419 |
| mp_set_difference.test | RUN | 0.148580 | 0.955795 | 0.580049 | 0.001110 | 0.001502 | 0.001490 |
| mp_set_difference_sf.test | RUN | 0.122354 | 0.372656 | 0.377382 | 0.001447 | 0.001544 | 0.001320 |
| mp_set_intersection.test | RUN | 0.146913 | 0.934566 | 0.554442 | 0.001437 | 0.001532 | 0.001547 |
| mp_set_intersection_sf.test | RUN | 0.123733 | 0.374128 | 0.371630 | 0.001349 | 0.001375 | 0.001479 |
| mp_all.test | RUN | 0.132132 | 0.441562 | 0.414404 | 0.001565 | 0.001547 | 0.001354 |
| mp_all_2.test | RUN | 0.403854 | 0.898526 | 0.951643 | 0.001511 | 0.001434 | 0.001584 |
| mp_and.test | RUN | 0.135059 | 0.461492 | 0.395714 | 0.001325 | 0.001464 | 0.001546 |
| mp_any.test | RUN | 0.134449 | 0.445856 | 0.399286 | 0.001289 | 0.001060 | 0.001642 |
| mp_any_2.test | RUN | 0.384231 | 0.850071 | 0.928652 | 0.001114 | 0.001577 | 0.001172 |
| mp_or.test | RUN | 0.130925 | 0.468554 | 0.407191 | 0.001824 | 0.001647 | 0.001582 |
| mp_same.test | RUN | 0.265292 | 0.760842 | 0.639701 | 0.001257 | 0.001565 | 0.001396 |
| mp_plus.test | RUN | 0.133769 | 0.547955 | 0.475465 | 0.001271 | 0.001542 | 0.001354 |
| mp_less.test | RUN | 0.132992 | 0.445776 | 0.421296 | 0.001638 | 0.001281 | 0.001500 |
| mp_min.test | RUN | 0.125537 | 0.438260 | 0.406262 | 0.001338 | 0.001548 | 0.001316 |
| mp_max.test | RUN | 0.129275 | 0.477232 | 0.422167 | 0.001380 | 0.001598 | 0.001115 |
| mp_similar.test | RUN | 0.126346 | 0.451603 | 0.406624 | 0.001242 | 0.001627 | 0.001460 |
| mp_map_find.test | RUN | 0.145076 | 0.838647 | 0.543602 | 0.001676 | 0.001407 | 0.001423 |
| mp_map_find_2.test | RUN | 0.142851 | 0.326631 | 0.455125 | 0.001101 | 0.001675 | 0.002493 |
| mp_map_find_3.test | RUN | 0.143463 | 0.339664 | 0.461111 | 0.001222 | 0.001240 | 0.001398 |
| mp_map_find_4.test | RUN | 0.135332 | 0.300259 | 0.427507 | 0.001448 | 0.001584 | 0.001235 |
| mp_map_contains.test | RUN | 0.134751 | 0.466950 | 0.467282 | 0.001678 | 0.001304 | 0.001478 |
| mp_map_insert.test | RUN | 0.173190 | 1.547920 | 0.779415 | 0.001539 | 0.001602 | 0.001522 |
| mp_map_replace.test | RUN | 0.220041 | 1.765529 | 0.903542 | 0.001413 | 0.001620 | 0.001139 |
| mp_map_erase.test | RUN | 0.172176 | 1.303923 | 0.756289 | 0.001265 | 0.001256 | 0.001334 |
| mp_map_update.test | RUN | 0.151027 | 0.844985 | 0.580801 | 0.001604 | 0.001398 | 0.001135 |
| mp_map_update_q.test | RUN | 0.150496 | 0.846442 | 0.590847 | 0.001183 | 0.001240 | 0.001252 |
| mp_map_keys.test | RUN | 0.150098 | 0.769916 | 0.569652 | 0.001776 | 0.001470 | 0.001210 |
| mp_is_map.test | RUN | 0.139657 | 0.459751 | 0.435819 | 0.001413 | 0.001632 | 0.001576 |
| mp_bind.test | RUN | 0.167526 | 1.383341 | 0.656866 | 0.001547 | 0.001534 | 0.001493 |
| mp_bind_q.test | RUN | 0.146526 | 0.860484 | 0.535798 | 0.001140 | 0.001475 | 0.001994 |
| mp_bind_front.test | RUN | 0.142334 | 0.874178 | 0.518113 | 0.001420 | 0.001512 | 0.001998 |
| mp_bind_back.test | RUN | 0.145845 | 0.875761 | 0.514858 | 0.001504 | 0.001242 | 0.001465 |
| mp_lambda.test | RUN | 0.306359 | 2.894318 | 1.406134 | 0.001330 | 0.001121 | 0.001512 |
| mpl.test | RUN | 0.269292 | 0.766078 | 1.093206 | 0.001421 | 0.001544 | 0.001190 |
| mpl_list.test | RUN | 0.165548 | 0.553538 | 0.504048 | 0.001399 | 0.001277 | 0.001488 |
| mpl_tuple.test | RUN | 0.161539 | 0.550960 | 0.512832 | 0.001344 | 0.001390 | 0.001424 |
| version.test | RUN | 0.090710 | 0.201182 | 0.273729 | 0.001548 | 0.001426 | 0.001240 |
| mp11_version.test | RUN | 0.113809 | 0.231884 | 0.286335 | 0.001391 | 0.001270 | 0.001272 |
| list_version.test | RUN | 0.095517 | 0.215575 | 0.258674 | 0.001314 | 0.001603 | 0.001432 |
| algorithm_version.test | RUN | 0.100684 | 0.220571 | 0.286897 | 0.001494 | 0.001442 | 0.001665 |
| integral_version.test | RUN | 0.084264 | 0.205435 | 0.264912 | 0.001498 | 0.001288 | 0.000924 |
| utility_version.test | RUN | 0.085392 | 0.222364 | 0.255183 | 0.001362 | 0.001573 | 0.001287 |
| function_version.test | RUN | 0.088704 | 0.205474 | 0.272767 | 0.001334 | 0.001517 | 0.001458 |
| map_version.test | RUN | 0.097414 | 0.219021 | 0.292180 | 0.001434 | 0.001298 | 0.001442 |
| set_version.test | RUN | 0.088005 | 0.216874 | 0.269636 | 0.001606 | 0.001586 | 0.001183 |
| bind_version.test | RUN | 0.097540 | 0.218261 | 0.260921 | 0.001330 | 0.001543 | 0.001162 |
| integer_sequence_version.test | RUN | 0.085067 | 0.204425 | 0.231792 | 0.001236 | 0.001269 | 0.001534 |
| tuple_version.test | RUN | 0.102808 | 0.225266 | 0.211956 | 0.001176 | 0.001359 | 0.001104 |
| mpl_version.test | RUN | 0.071093 | 0.171964 | 0.222523 | 0.001061 | 0.001135 | 0.000938 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.010×, 1.005× | 1.012× |
| clang | 1.104× | 1.112×, 1.095× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000847s | 0.000827s | 0.000888s | byte equality observed |
| bind_version.test | 10 | 0.000827s | 0.000829s | 0.000911s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000860s | 0.000836s | 0.000901s | byte equality observed |
| function_version.test | 10 | 0.000837s | 0.000826s | 0.000903s | byte equality observed |
| integer_sequence.test | 10 | 0.000829s | 0.000850s | 0.000875s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000847s | 0.000823s | 0.000868s | byte equality observed |
| integral.test | 10 | 0.000836s | 0.000837s | 0.000900s | byte equality observed |
| integral_version.test | 10 | 0.000858s | 0.000820s | 0.000897s | byte equality observed |
| list_version.test | 10 | 0.000846s | 0.000846s | 0.000895s | byte equality observed |
| map_version.test | 10 | 0.000848s | 0.000835s | 0.000884s | byte equality observed |
| mp11_version.test | 10 | 0.000851s | 0.000866s | 0.000883s | byte equality observed |
| mp_all.test | 10 | 0.000859s | 0.000882s | 0.000875s | byte equality observed |
| mp_all_2.test | 10 | 0.000860s | 0.000851s | 0.000867s | byte equality observed |
| mp_all_of.test | 10 | 0.000857s | 0.000867s | 0.000860s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000877s | 0.000867s | 0.000876s | byte equality observed |
| mp_and.test | 10 | 0.000859s | 0.000872s | 0.000876s | byte equality observed |
| mp_any.test | 10 | 0.000888s | 0.000878s | 0.000887s | byte equality observed |
| mp_any_2.test | 10 | 0.000882s | 0.000880s | 0.000880s | byte equality observed |
| mp_any_of.test | 10 | 0.000882s | 0.000878s | 0.000880s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000866s | 0.000890s | 0.000867s | byte equality observed |
| mp_append.test | 10 | 0.000880s | 0.000883s | 0.000866s | byte equality observed |
| mp_append_2.test | 10 | 0.000897s | 0.000902s | 0.000858s | byte equality observed |
| mp_append_3.test | 10 | 0.000418s | 0.000416s | 0.000849s | byte equality observed |
| mp_append_sf.test | 10 | 0.000862s | 0.000863s | 0.000863s | byte equality observed |
| mp_apply_q.test | 10 | 0.000867s | 0.000885s | 0.000868s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000849s | 0.000875s | 0.000856s | byte equality observed |
| mp_assign.test | 10 | 0.000848s | 0.000862s | 0.000873s | byte equality observed |
| mp_assign_2.test | 10 | 0.000410s | 0.000405s | 0.000851s | byte equality observed |
| mp_at.test | 10 | 0.000878s | 0.000876s | 0.000866s | byte equality observed |
| mp_at_2.test | 10 | 0.000419s | 0.000408s | 0.000868s | byte equality observed |
| mp_at_sf.test | 10 | 0.000849s | 0.000842s | 0.000902s | byte equality observed |
| mp_back.test | 10 | 0.000863s | 0.000873s | 0.000909s | byte equality observed |
| mp_back_2.test | 10 | 0.000406s | 0.000413s | 0.000871s | byte equality observed |
| mp_bind.test | 10 | 0.000857s | 0.000869s | 0.000870s | byte equality observed |
| mp_bind_back.test | 10 | 0.000856s | 0.000849s | 0.000887s | byte equality observed |
| mp_bind_front.test | 10 | 0.000867s | 0.000863s | 0.000891s | byte equality observed |
| mp_bind_q.test | 10 | 0.000894s | 0.000858s | 0.000895s | byte equality observed |
| mp_clear.test | 10 | 0.000887s | 0.000891s | 0.000888s | byte equality observed |
| mp_clear_2.test | 10 | 0.000416s | 0.000410s | 0.000853s | byte equality observed |
| mp_compose.test | 10 | 0.000869s | 0.000874s | 0.000851s | byte equality observed |
| mp_cond.test | 10 | 0.000889s | 0.000884s | 0.000887s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000877s | 0.000872s | 0.000881s | byte equality observed |
| mp_contains.test | 10 | 0.000865s | 0.000882s | 0.000892s | byte equality observed |
| mp_copy_if.test | 10 | 0.000871s | 0.000880s | 0.000861s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000858s | 0.000886s | 0.000895s | byte equality observed |
| mp_count.test | 10 | 0.000871s | 0.000891s | 0.000857s | byte equality observed |
| mp_count_if.test | 10 | 0.000860s | 0.000862s | 0.000864s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000847s | 0.000842s | 0.000867s | byte equality observed |
| mp_defer.test | 10 | 0.000852s | 0.000858s | 0.000882s | byte equality observed |
| mp_drop.test | 10 | 0.000855s | 0.000883s | 0.000893s | byte equality observed |
| mp_drop_2.test | 10 | 0.000416s | 0.000411s | 0.000840s | byte equality observed |
| mp_empty.test | 10 | 0.000856s | 0.000886s | 0.000884s | byte equality observed |
| mp_empty_2.test | 10 | 0.000414s | 0.000414s | 0.000853s | byte equality observed |
| mp_erase.test | 10 | 0.000893s | 0.000891s | 0.000892s | byte equality observed |
| mp_erase_2.test | 10 | 0.000397s | 0.000403s | 0.000878s | byte equality observed |
| mp_eval_if.test | 10 | 0.000844s | 0.000875s | 0.000885s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000880s | 0.000890s | 0.000905s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000866s | 0.000861s | 0.000908s | byte equality observed |
| mp_eval_or.test | 10 | 0.000875s | 0.000852s | 0.000870s | byte equality observed |
| mp_fill.test | 10 | 0.000869s | 0.000883s | 0.000861s | byte equality observed |
| mp_fill_2.test | 10 | 0.000404s | 0.000411s | 0.000874s | byte equality observed |
| mp_filter.test | 10 | 0.000860s | 0.000880s | 0.000864s | byte equality observed |
| mp_find.test | 10 | 0.000868s | 0.000867s | 0.000882s | byte equality observed |
| mp_find_if.test | 10 | 0.000850s | 0.000872s | 0.000892s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000867s | 0.000868s | 0.000855s | byte equality observed |
| mp_flatten.test | 10 | 0.000854s | 0.000875s | 0.000858s | byte equality observed |
| mp_fold.test | 10 | 0.000886s | 0.000903s | 0.000879s | byte equality observed |
| mp_fold_q.test | 10 | 0.000846s | 0.000889s | 0.000881s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000865s | 0.000894s | 0.000889s | byte equality observed |
| mp_for_each.test | 10 | 0.000862s | 0.000900s | 0.000894s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000857s | 0.000880s | 0.000873s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000843s | 0.000874s | 0.000885s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000848s | 0.000851s | 0.000872s | byte equality observed |
| mp_front.test | 10 | 0.000879s | 0.000880s | 0.000869s | byte equality observed |
| mp_front_2.test | 10 | 0.000411s | 0.000414s | 0.000852s | byte equality observed |
| mp_identity.test | 10 | 0.000848s | 0.000874s | 0.000869s | byte equality observed |
| mp_if.test | 10 | 0.000851s | 0.000915s | 0.000867s | byte equality observed |
| mp_if_sf.test | 10 | 0.000838s | 0.000867s | 0.000856s | byte equality observed |
| mp_inherit.test | 10 | 0.000844s | 0.000888s | 0.000859s | byte equality observed |
| mp_insert.test | 10 | 0.000857s | 0.000889s | 0.000869s | byte equality observed |
| mp_insert_2.test | 10 | 0.000401s | 0.000412s | 0.000856s | byte equality observed |
| mp_intersperse.test | 10 | 0.000839s | 0.000872s | 0.000866s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000843s | 0.000904s | 0.000866s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000846s | 0.000857s | 0.000877s | byte equality observed |
| mp_iota.test | 10 | 0.000853s | 0.000881s | 0.000872s | byte equality observed |
| mp_iota_2.test | 10 | 0.000853s | 0.000887s | 0.000853s | byte equality observed |
| mp_is_list.test | 10 | 0.000872s | 0.000859s | 0.000863s | byte equality observed |
| mp_is_map.test | 10 | 0.000859s | 0.000868s | 0.000876s | byte equality observed |
| mp_is_set.test | 10 | 0.000851s | 0.000878s | 0.000881s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000843s | 0.000857s | 0.000868s | byte equality observed |
| mp_iterate.test | 10 | 0.000876s | 0.000860s | 0.000863s | byte equality observed |
| mp_join.test | 10 | 0.000845s | 0.000881s | 0.000870s | byte equality observed |
| mp_lambda.test | 10 | 0.000874s | 0.000867s | 0.000874s | byte equality observed |
| mp_less.test | 10 | 0.000851s | 0.000869s | 0.000886s | byte equality observed |
| mp_list_c.test | 10 | 0.000877s | 0.000855s | 0.000891s | byte equality observed |
| mp_list_v.test | 10 | 0.000410s | 0.000399s | 0.000844s | byte equality observed |
| mp_map_contains.test | 10 | 0.000874s | 0.000865s | 0.000876s | byte equality observed |
| mp_map_erase.test | 10 | 0.000857s | 0.000846s | 0.000904s | byte equality observed |
| mp_map_find.test | 10 | 0.000855s | 0.000859s | 0.000870s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000875s | 0.000883s | 0.000865s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000865s | 0.000856s | 0.000898s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000871s | 0.000842s | 0.000884s | byte equality observed |
| mp_map_insert.test | 10 | 0.000871s | 0.000856s | 0.000857s | byte equality observed |
| mp_map_keys.test | 10 | 0.000865s | 0.000850s | 0.000871s | byte equality observed |
| mp_map_replace.test | 10 | 0.000880s | 0.000842s | 0.000871s | byte equality observed |
| mp_map_update.test | 10 | 0.000865s | 0.000876s | 0.000897s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000858s | 0.000852s | 0.000889s | byte equality observed |
| mp_max.test | 10 | 0.000880s | 0.000858s | 0.000904s | byte equality observed |
| mp_max_element.test | 10 | 0.000870s | 0.000858s | 0.000870s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000414s | 0.000405s | 0.000868s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000875s | 0.000860s | 0.000858s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000417s | 0.000408s | 0.000864s | byte equality observed |
| mp_min.test | 10 | 0.000847s | 0.000852s | 0.000880s | byte equality observed |
| mp_min_element.test | 10 | 0.000869s | 0.000873s | 0.000886s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000410s | 0.000400s | 0.000875s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000865s | 0.000865s | 0.000887s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000406s | 0.000415s | 0.000864s | byte equality observed |
| mp_none_of.test | 10 | 0.000868s | 0.000837s | 0.000875s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000866s | 0.000852s | 0.000876s | byte equality observed |
| mp_not_fn.test | 10 | 0.000860s | 0.000864s | 0.000890s | byte equality observed |
| mp_nth_element.test | 10 | 0.000852s | 0.000879s | 0.000870s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000870s | 0.000849s | 0.000870s | byte equality observed |
| mp_or.test | 10 | 0.000857s | 0.000850s | 0.000882s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000856s | 0.000857s | 0.000873s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000853s | 0.000817s | 0.000874s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000873s | 0.000858s | 0.000868s | byte equality observed |
| mp_partition.test | 10 | 0.000864s | 0.000858s | 0.000875s | byte equality observed |
| mp_partition_q.test | 10 | 0.000867s | 0.000868s | 0.000871s | byte equality observed |
| mp_plus.test | 10 | 0.000862s | 0.000852s | 0.000884s | byte equality observed |
| mp_pop_back.test | 10 | 0.000901s | 0.000879s | 0.000862s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000407s | 0.000408s | 0.000858s | byte equality observed |
| mp_pop_front.test | 10 | 0.000877s | 0.000874s | 0.000882s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000408s | 0.000416s | 0.000863s | byte equality observed |
| mp_power_set.test | 10 | 0.000847s | 0.000869s | 0.000880s | byte equality observed |
| mp_product.test | 10 | 0.000857s | 0.000875s | 0.000879s | byte equality observed |
| mp_push_back.test | 10 | 0.000856s | 0.000876s | 0.000881s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000409s | 0.000415s | 0.000855s | byte equality observed |
| mp_push_front.test | 10 | 0.000856s | 0.000873s | 0.000871s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000410s | 0.000410s | 0.000879s | byte equality observed |
| mp_quote.test | 10 | 0.000847s | 0.000864s | 0.000874s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000855s | 0.000864s | 0.000860s | byte equality observed |
| mp_remove.test | 10 | 0.000865s | 0.000866s | 0.000873s | byte equality observed |
| mp_remove_if.test | 10 | 0.000840s | 0.000860s | 0.000861s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000849s | 0.000873s | 0.000870s | byte equality observed |
| mp_rename.test | 10 | 0.000885s | 0.000869s | 0.000870s | byte equality observed |
| mp_rename_2.test | 10 | 0.000411s | 0.000397s | 0.000848s | byte equality observed |
| mp_rename_v.test | 10 | 0.000410s | 0.000411s | 0.000878s | byte equality observed |
| mp_repeat.test | 10 | 0.000887s | 0.000892s | 0.000877s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000406s | 0.000405s | 0.000873s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000844s | 0.000848s | 0.000875s | byte equality observed |
| mp_replace.test | 10 | 0.000873s | 0.000868s | 0.000869s | byte equality observed |
| mp_replace_at.test | 10 | 0.000849s | 0.000861s | 0.000893s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000855s | 0.000861s | 0.000905s | byte equality observed |
| mp_replace_front.test | 10 | 0.000875s | 0.000873s | 0.000867s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000417s | 0.000410s | 0.000861s | byte equality observed |
| mp_replace_if.test | 10 | 0.000875s | 0.000859s | 0.000862s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000865s | 0.000847s | 0.000898s | byte equality observed |
| mp_replace_second.test | 10 | 0.000870s | 0.000866s | 0.000881s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000411s | 0.000413s | 0.000834s | byte equality observed |
| mp_replace_third.test | 10 | 0.000866s | 0.000860s | 0.000860s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000404s | 0.000419s | 0.000864s | byte equality observed |
| mp_reverse.test | 10 | 0.000870s | 0.000873s | 0.000863s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000898s | 0.000874s | 0.000857s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000872s | 0.000875s | 0.000869s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000858s | 0.000877s | 0.000862s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000862s | 0.000863s | 0.000878s | byte equality observed |
| mp_same.test | 10 | 0.000849s | 0.000874s | 0.000899s | byte equality observed |
| mp_second.test | 10 | 0.000868s | 0.000865s | 0.000863s | byte equality observed |
| mp_second_2.test | 10 | 0.000407s | 0.000416s | 0.000852s | byte equality observed |
| mp_set_contains.test | 10 | 0.000872s | 0.000866s | 0.000859s | byte equality observed |
| mp_set_difference.test | 10 | 0.000857s | 0.000862s | 0.000881s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000868s | 0.000881s | 0.000865s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000853s | 0.000860s | 0.000870s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000844s | 0.000888s | 0.000857s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000861s | 0.000884s | 0.000860s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000880s | 0.000876s | 0.000861s | byte equality observed |
| mp_set_union.test | 10 | 0.000867s | 0.000871s | 0.000869s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000856s | 0.000873s | 0.000851s | byte equality observed |
| mp_similar.test | 10 | 0.000860s | 0.000876s | 0.000869s | byte equality observed |
| mp_size.test | 10 | 0.000853s | 0.000888s | 0.000872s | byte equality observed |
| mp_size_2.test | 10 | 0.000407s | 0.000416s | 0.000851s | byte equality observed |
| mp_slice.test | 10 | 0.000875s | 0.000892s | 0.000868s | byte equality observed |
| mp_slice_2.test | 10 | 0.000407s | 0.000420s | 0.000852s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000886s | 0.000876s | 0.000878s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000895s | 0.000879s | 0.000869s | byte equality observed |
| mp_sort.test | 10 | 0.000868s | 0.000882s | 0.000866s | byte equality observed |
| mp_sort_q.test | 10 | 0.000855s | 0.000868s | 0.000861s | byte equality observed |
| mp_split.test | 10 | 0.000870s | 0.000875s | 0.000870s | byte equality observed |
| mp_starts_with.test | 10 | 0.000862s | 0.000866s | 0.000867s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000860s | 0.000851s | 0.000886s | byte equality observed |
| mp_take.test | 10 | 0.000874s | 0.000869s | 0.000873s | byte equality observed |
| mp_take_2.test | 10 | 0.000407s | 0.000407s | 0.000847s | byte equality observed |
| mp_third.test | 10 | 0.000874s | 0.000873s | 0.000880s | byte equality observed |
| mp_third_2.test | 10 | 0.000407s | 0.000418s | 0.000859s | byte equality observed |
| mp_transform.test | 10 | 0.000874s | 0.000876s | 0.000885s | byte equality observed |
| mp_transform_2.test | 10 | 0.000832s | 0.000857s | 0.000858s | byte equality observed |
| mp_transform_front.test | 10 | 0.000883s | 0.000898s | 0.000894s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000405s | 0.000409s | 0.000870s | byte equality observed |
| mp_transform_if.test | 10 | 0.000876s | 0.000865s | 0.000900s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000856s | 0.000868s | 0.000906s | byte equality observed |
| mp_transform_q.test | 10 | 0.000862s | 0.000894s | 0.000902s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000857s | 0.000906s | 0.000916s | byte equality observed |
| mp_transform_second.test | 10 | 0.000856s | 0.000891s | 0.000892s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000408s | 0.000420s | 0.000880s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000871s | 0.000884s | 0.000892s | byte equality observed |
| mp_transform_third.test | 10 | 0.000867s | 0.000874s | 0.000882s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000407s | 0.000418s | 0.000887s | byte equality observed |
| mp_unique.test | 10 | 0.000847s | 0.000880s | 0.000899s | byte equality observed |
| mp_unique_if.test | 10 | 0.000866s | 0.000902s | 0.000899s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000859s | 0.000917s | 0.000894s | byte equality observed |
| mp_valid.test | 10 | 0.000847s | 0.000888s | 0.000896s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000854s | 0.000885s | 0.000909s | byte equality observed |
| mp_value.test | 10 | 0.000416s | 0.000412s | 0.000890s | byte equality observed |
| mp_with_index.test | 10 | 0.001236s | 0.001238s | 0.001255s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000400s | 0.000409s | 0.000892s | byte equality observed |
| mpl.test | 10 | 0.000864s | 0.000867s | 0.000902s | byte equality observed |
| mpl_list.test | 10 | 0.000851s | 0.000879s | 0.000903s | byte equality observed |
| mpl_tuple.test | 10 | 0.000863s | 0.000880s | 0.000866s | byte equality observed |
| mpl_version.test | 10 | 0.000866s | 0.000869s | 0.000864s | byte equality observed |
| set_version.test | 10 | 0.000837s | 0.000878s | 0.000866s | byte equality observed |
| tuple_apply.test | 10 | 0.000858s | 0.000876s | 0.000870s | byte equality observed |
| tuple_for_each.test | 10 | 0.000858s | 0.000871s | 0.000899s | byte equality observed |
| tuple_transform.test | 10 | 0.000838s | 0.000870s | 0.000868s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000850s | 0.000862s | 0.000868s | byte equality observed |
| tuple_version.test | 10 | 0.000869s | 0.000854s | 0.000875s | byte equality observed |
| utility_version.test | 10 | 0.000854s | 0.000861s | 0.000855s | byte equality observed |
| version.test | 10 | 0.000846s | 0.000874s | 0.000868s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
