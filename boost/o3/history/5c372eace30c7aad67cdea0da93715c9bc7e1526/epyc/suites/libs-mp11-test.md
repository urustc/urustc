# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029986 | 0.047859 | 0.085297 | — | — | — |
| complex_h.test | COMPILE | 0.120731 | 0.238729 | 0.305162 | — | — | — |
| mp_size.test | RUN | 0.136676 | 0.755993 | 0.444919 | 0.001511 | 0.001450 | 0.001558 |
| mp_size_2.test | RUN | 0.012689 | 0.028985 | 0.039941 | 0.000642 | 0.000652 | 0.001445 |
| mp_empty.test | RUN | 0.136063 | 0.460108 | 0.420870 | 0.001442 | 0.001583 | 0.001317 |
| mp_empty_2.test | RUN | 0.012748 | 0.029800 | 0.042017 | 0.000564 | 0.000745 | 0.001577 |
| mp_assign.test | RUN | 0.151129 | 0.999345 | 0.558050 | 0.001381 | 0.001553 | 0.001530 |
| mp_assign_2.test | RUN | 0.013807 | 0.030184 | 0.043233 | 0.000613 | 0.000691 | 0.001263 |
| mp_clear.test | RUN | 0.129322 | 0.437266 | 0.399655 | 0.001606 | 0.001588 | 0.001535 |
| mp_clear_2.test | RUN | 0.012968 | 0.029694 | 0.041211 | 0.000635 | 0.000629 | 0.001412 |
| mp_front.test | RUN | 0.143491 | 0.676422 | 0.432725 | 0.001520 | 0.001611 | 0.001392 |
| mp_front_2.test | RUN | 0.013227 | 0.030110 | 0.041986 | 0.000622 | 0.000643 | 0.001358 |
| mp_pop_front.test | RUN | 0.144606 | 0.721013 | 0.448910 | 0.001525 | 0.001588 | 0.001479 |
| mp_pop_front_2.test | RUN | 0.013974 | 0.031192 | 0.039879 | 0.000597 | 0.000783 | 0.001371 |
| mp_second.test | RUN | 0.139087 | 0.457503 | 0.426299 | 0.001348 | 0.001506 | 0.001447 |
| mp_second_2.test | RUN | 0.012923 | 0.030325 | 0.043954 | 0.000693 | 0.000618 | 0.001387 |
| mp_third.test | RUN | 0.138944 | 0.422693 | 0.425948 | 0.001673 | 0.001358 | 0.001229 |
| mp_third_2.test | RUN | 0.012964 | 0.030531 | 0.042004 | 0.000658 | 0.000614 | 0.000942 |
| mp_push_front.test | RUN | 0.179478 | 1.519822 | 0.764147 | 0.001497 | 0.001468 | 0.001381 |
| mp_push_front_2.test | RUN | 0.013195 | 0.029742 | 0.041834 | 0.000598 | 0.000657 | 0.001483 |
| mp_push_back.test | RUN | 0.179297 | 1.518339 | 0.712248 | 0.001453 | 0.001650 | 0.001675 |
| mp_push_back_2.test | RUN | 0.013197 | 0.029812 | 0.043813 | 0.000685 | 0.000737 | 0.001667 |
| mp_rename.test | RUN | 0.165932 | 1.372946 | 0.649711 | 0.001552 | 0.001546 | 0.001501 |
| mp_rename_2.test | RUN | 0.013126 | 0.030174 | 0.043871 | 0.000611 | 0.000688 | 0.001481 |
| mp_append.test | RUN | 0.175833 | 1.602429 | 0.730847 | 0.001503 | 0.001447 | 0.001222 |
| mp_append_2.test | RUN | 0.382909 | 3.545802 | 0.978061 | 0.001482 | 0.001591 | 0.001455 |
| mp_append_3.test | RUN | 0.012920 | 0.030202 | 0.040405 | 0.000759 | 0.001984 | 0.001380 |
| mp_append_sf.test | RUN | 0.133431 | 0.419529 | 0.408700 | 0.001642 | 0.001309 | 0.001426 |
| mp_replace_front.test | RUN | 0.167325 | 1.135339 | 0.597049 | 0.001644 | 0.001567 | 0.001437 |
| mp_replace_front_2.test | RUN | 0.013262 | 0.028991 | 0.043618 | 0.000556 | 0.000728 | 0.001121 |
| mp_replace_second.test | RUN | 0.158839 | 0.720277 | 0.508561 | 0.001591 | 0.001459 | 0.001585 |
| mp_replace_second_2.test | RUN | 0.013928 | 0.030341 | 0.041869 | 0.000490 | 0.000709 | 0.001370 |
| mp_replace_third.test | RUN | 0.150413 | 0.595536 | 0.448954 | 0.001801 | 0.001409 | 0.001621 |
| mp_replace_third_2.test | RUN | 0.012882 | 0.030242 | 0.041401 | 0.000530 | 0.000734 | 0.001326 |
| mp_apply_q.test | RUN | 0.166045 | 1.395335 | 0.645114 | 0.001543 | 0.001543 | 0.001328 |
| mp_apply_q_sf.test | RUN | 0.139524 | 0.395203 | 0.394054 | 0.001697 | 0.001403 | 0.001631 |
| mp_is_list.test | RUN | 0.139604 | 0.470786 | 0.391930 | 0.001507 | 0.001533 | 0.001320 |
| mp_list_c.test | RUN | 0.141542 | 0.569486 | 0.443369 | 0.001424 | 0.001597 | 0.001267 |
| mp_transform_front.test | RUN | 0.156357 | 1.164147 | 0.554685 | 0.001642 | 0.001692 | 0.001418 |
| mp_transform_front_2.test | RUN | 0.013344 | 0.030044 | 0.040790 | 0.000745 | 0.000688 | 0.001232 |
| mp_transform_second.test | RUN | 0.150359 | 1.016770 | 0.511505 | 0.001454 | 0.001447 | 0.001143 |
| mp_transform_second_2.test | RUN | 0.013234 | 0.029602 | 0.040143 | 0.000779 | 0.000614 | 0.001619 |
| mp_transform_third.test | RUN | 0.143136 | 0.746179 | 0.437390 | 0.001439 | 0.001608 | 0.001502 |
| mp_transform_third_2.test | RUN | 0.013008 | 0.033678 | 0.045890 | 0.000625 | 0.000681 | 0.001325 |
| mp_list_v.test | RUN | 0.013167 | 0.031426 | 0.041643 | 0.000576 | 0.000696 | 0.001309 |
| mp_rename_v.test | RUN | 0.012946 | 0.030112 | 0.041846 | 0.000568 | 0.000711 | 0.001583 |
| mp_is_value_list.test | RUN | 0.132240 | 0.289151 | 0.371002 | 0.001642 | 0.001428 | 0.001417 |
| mp_transform.test | RUN | 0.318524 | 2.372721 | 1.207006 | 0.001858 | 0.001588 | 0.001560 |
| mp_transform_2.test | RUN | 0.126576 | 0.260032 | 0.332640 | 0.001677 | 0.001640 | 0.001520 |
| mp_transform_q.test | RUN | 0.301694 | 2.276219 | 1.157198 | 0.001459 | 0.001588 | 0.001420 |
| mp_transform_q_2.test | RUN | 0.324561 | 0.705852 | 1.497956 | 0.001518 | 0.001614 | 0.001342 |
| mp_transform_sf.test | RUN | 0.146991 | 0.415673 | 0.407533 | 0.001836 | 0.001586 | 0.001572 |
| mp_transform_if.test | RUN | 0.174488 | 1.116235 | 0.640560 | 0.001735 | 0.001587 | 0.001466 |
| mp_transform_if_q.test | RUN | 0.176864 | 1.127632 | 0.616444 | 0.001348 | 0.001619 | 0.001417 |
| mp_filter.test | RUN | 0.159364 | 0.669360 | 0.476124 | 0.001787 | 0.001633 | 0.001263 |
| mp_fill.test | RUN | 0.143918 | 0.511245 | 0.438840 | 0.001512 | 0.001541 | 0.001636 |
| mp_fill_2.test | RUN | 0.022920 | 0.045444 | 0.063932 | 0.000596 | 0.000590 | 0.001536 |
| mp_count.test | RUN | 0.290817 | 1.195885 | 0.708289 | 0.001828 | 0.001520 | 0.001423 |
| mp_count_if.test | RUN | 0.296197 | 1.233680 | 0.773199 | 0.001714 | 0.001405 | 0.001381 |
| mp_count_if_q.test | RUN | 0.148311 | 0.800237 | 0.468111 | 0.001555 | 0.001518 | 0.001280 |
| mp_contains.test | RUN | 0.141537 | 0.494597 | 0.404375 | 0.001427 | 0.001620 | 0.001451 |
| mp_starts_with.test | RUN | 0.143658 | 0.492977 | 0.435288 | 0.001567 | 0.001722 | 0.001272 |
| mp_starts_with_sf.test | RUN | 0.142424 | 0.408308 | 0.414329 | 0.001462 | 0.001414 | 0.001504 |
| mp_repeat.test | RUN | 0.189137 | 1.991432 | 0.796869 | 0.001480 | 0.001662 | 0.002820 |
| mp_repeat_2.test | RUN | 0.024092 | 0.045757 | 0.071114 | 0.000529 | 0.000759 | 0.001461 |
| mp_repeat_3.test | RUN | 0.184158 | 0.267333 | 0.432127 | 0.001322 | 0.001615 | 0.002370 |
| mp_product.test | RUN | 0.164538 | 1.178026 | 0.628903 | 0.001398 | 0.001667 | 0.001766 |
| mp_drop.test | RUN | 0.178738 | 1.509236 | 0.700642 | 0.001451 | 0.001546 | 0.001559 |
| mp_drop_2.test | RUN | 0.023139 | 0.045838 | 0.068405 | 0.000586 | 0.000682 | 0.001418 |
| mp_iota.test | RUN | 0.195076 | 1.260972 | 0.630430 | 0.001541 | 0.001630 | 0.001670 |
| mp_iota_2.test | RUN | 0.207519 | 1.519942 | 0.700172 | 0.001472 | 0.001568 | 0.001402 |
| mp_at.test | RUN | 0.179399 | 0.665002 | 0.464378 | 0.001518 | 0.001414 | 0.001726 |
| mp_at_2.test | RUN | 0.030291 | 0.045744 | 0.070557 | 0.000614 | 0.000717 | 0.001436 |
| mp_at_sf.test | RUN | 0.141127 | 0.418154 | 0.408194 | 0.001445 | 0.001647 | 0.001430 |
| mp_take.test | RUN | 0.226614 | 1.979898 | 0.804908 | 0.001724 | 0.001286 | 0.001710 |
| mp_take_2.test | RUN | 0.022900 | 0.044550 | 0.061646 | 0.000645 | 0.000693 | 0.001412 |
| mp_slice.test | RUN | 0.283196 | 2.033650 | 1.062838 | 0.001778 | 0.001631 | 0.001643 |
| mp_slice_2.test | RUN | 0.023212 | 0.045319 | 0.070425 | 0.000603 | 0.000623 | 0.001634 |
| mp_replace.test | RUN | 0.176400 | 1.012065 | 0.676139 | 0.001515 | 0.001394 | 0.001617 |
| mp_replace_if.test | RUN | 0.165398 | 0.905443 | 0.604272 | 0.001717 | 0.001323 | 0.001721 |
| mp_replace_if_q.test | RUN | 0.169331 | 0.884660 | 0.625460 | 0.001609 | 0.001602 | 0.001670 |
| mp_copy_if.test | RUN | 0.172470 | 1.216733 | 0.602679 | 0.001738 | 0.001744 | 0.001582 |
| mp_copy_if_q.test | RUN | 0.168613 | 1.244899 | 0.588463 | 0.001563 | 0.001517 | 0.001554 |
| mp_remove.test | RUN | 0.189413 | 0.841733 | 0.595969 | 0.001666 | 0.001680 | 0.001579 |
| mp_remove_if.test | RUN | 0.194346 | 1.332280 | 0.619814 | 0.001428 | 0.001659 | 0.001654 |
| mp_remove_if_q.test | RUN | 0.177238 | 1.318030 | 0.621219 | 0.001754 | 0.001478 | 0.001682 |
| mp_partition.test | RUN | 0.178513 | 1.241834 | 0.690133 | 0.001559 | 0.001590 | 0.001577 |
| mp_partition_q.test | RUN | 0.173144 | 1.261634 | 0.662618 | 0.001594 | 0.001612 | 0.001861 |
| mp_sort.test | RUN | 0.159414 | 0.875515 | 0.591840 | 0.001396 | 0.001599 | 0.001806 |
| mp_sort_q.test | RUN | 0.161842 | 0.860449 | 0.573664 | 0.001602 | 0.001542 | 0.001712 |
| mp_find.test | RUN | 0.159462 | 0.930791 | 0.526661 | 0.001488 | 0.001599 | 0.001756 |
| mp_find_if.test | RUN | 0.153883 | 0.856035 | 0.500678 | 0.001619 | 0.001678 | 0.003069 |
| mp_find_if_q.test | RUN | 0.168099 | 0.977066 | 0.633225 | 0.001449 | 0.001596 | 0.001742 |
| mp_reverse.test | RUN | 0.310833 | 2.614498 | 1.224496 | 0.001684 | 0.001774 | 0.001787 |
| mp_fold.test | RUN | 0.549858 | 2.068231 | 3.212562 | 0.001742 | 0.001636 | 0.001709 |
| mp_fold_q.test | RUN | 0.161931 | 0.883403 | 0.564699 | 0.001344 | 0.001592 | 0.001766 |
| mp_fold_q_sf.test | RUN | 0.142189 | 0.403561 | 0.442501 | 0.001445 | 0.001622 | 0.001794 |
| mp_reverse_fold.test | RUN | 0.281329 | 1.935290 | 0.838002 | 0.001624 | 0.001656 | 0.001405 |
| mp_reverse_fold_q.test | RUN | 0.160826 | 1.070233 | 0.611583 | 0.001377 | 0.001564 | 0.001766 |
| mp_unique.test | RUN | 0.165155 | 0.968997 | 0.592917 | 0.001428 | 0.001538 | 0.001721 |
| mp_unique_if.test | RUN | 0.290519 | 2.036584 | 1.024218 | 0.001322 | 0.001421 | 0.001576 |
| mp_unique_if_q.test | RUN | 0.246593 | 1.960756 | 0.777696 | 0.001275 | 0.001380 | 0.001846 |
| mp_all_of.test | RUN | 0.398770 | 1.081189 | 1.053796 | 0.001722 | 0.001691 | 0.001569 |
| mp_all_of_q.test | RUN | 0.145842 | 0.486450 | 0.440748 | 0.001578 | 0.001678 | 0.001764 |
| mp_any_of.test | RUN | 0.420517 | 1.147562 | 0.982843 | 0.001199 | 0.001605 | 0.001410 |
| mp_any_of_q.test | RUN | 0.138730 | 0.487929 | 0.441564 | 0.001764 | 0.001564 | 0.001732 |
| mp_none_of.test | RUN | 0.398870 | 1.163893 | 0.946596 | 0.001509 | 0.001592 | 0.001825 |
| mp_none_of_q.test | RUN | 0.145998 | 0.487316 | 0.449777 | 0.001391 | 0.001652 | 0.001603 |
| mp_replace_at.test | RUN | 0.168231 | 0.968794 | 0.687407 | 0.001608 | 0.002400 | 0.001755 |
| mp_replace_at_c.test | RUN | 0.166516 | 0.972557 | 0.689090 | 0.001545 | 0.001486 | 0.001458 |
| mp_for_each.test | RUN | 0.169715 | 0.680496 | 0.734376 | 0.001418 | 0.001660 | 0.001436 |
| mp_insert.test | RUN | 0.269777 | 2.041278 | 0.966817 | 0.001570 | 0.001595 | 0.001521 |
| mp_insert_2.test | RUN | 0.023790 | 0.067616 | 0.063199 | 0.000557 | 0.000755 | 0.001316 |
| mp_erase.test | RUN | 0.285206 | 2.074521 | 1.084278 | 0.001597 | 0.001614 | 0.001377 |
| mp_erase_2.test | RUN | 0.022462 | 0.044459 | 0.067556 | 0.000669 | 0.000723 | 0.002506 |
| mp_with_index.test | RUN | 0.370754 | 4.209673 | 2.398825 | 0.002216 | 0.002206 | 0.002008 |
| mp_with_index_cx.test | RUN | 0.003426 | 0.015569 | 0.024025 | 0.000584 | 0.000723 | 0.001477 |
| mp_from_sequence.test | RUN | 0.169493 | 1.112538 | 0.630305 | 0.001504 | 0.001632 | 0.001482 |
| mp_from_sequence_2.test | RUN | 0.179228 | 1.305297 | 0.709011 | 0.001587 | 0.001562 | 0.001528 |
| mp_from_sequence_3.test | RUN | 0.154811 | 0.564263 | 0.517376 | 0.001488 | 0.001601 | 0.001796 |
| mp_min_element.test | RUN | 0.148451 | 0.508378 | 0.482936 | 0.001377 | 0.001534 | 0.001354 |
| mp_min_element_2.test | RUN | 0.023023 | 0.045228 | 0.072116 | 0.000562 | 0.000608 | 0.001600 |
| mp_min_element_q.test | RUN | 0.147924 | 0.513584 | 0.474890 | 0.001365 | 0.001441 | 0.001286 |
| mp_min_element_q_2.test | RUN | 0.023645 | 0.043610 | 0.068012 | 0.000646 | 0.000723 | 0.001701 |
| mp_max_element.test | RUN | 0.147263 | 0.523601 | 0.444232 | 0.001506 | 0.001622 | 0.001263 |
| mp_max_element_2.test | RUN | 0.022733 | 0.044482 | 0.067967 | 0.000582 | 0.000583 | 0.001482 |
| mp_max_element_q.test | RUN | 0.144131 | 0.529509 | 0.451705 | 0.001510 | 0.001628 | 0.001672 |
| mp_max_element_q_2.test | RUN | 0.022955 | 0.045997 | 0.069809 | 0.000612 | 0.000587 | 0.001592 |
| mp_nth_element.test | RUN | 0.158854 | 0.736858 | 0.545967 | 0.001556 | 0.001405 | 0.001448 |
| mp_nth_element_q.test | RUN | 0.158987 | 0.735146 | 0.532335 | 0.001643 | 0.001577 | 0.001263 |
| mp_back.test | RUN | 0.156911 | 0.614372 | 0.513477 | 0.001651 | 0.001695 | 0.001682 |
| mp_back_2.test | RUN | 0.022835 | 0.044327 | 0.069258 | 0.000606 | 0.000521 | 0.001289 |
| mp_pop_back.test | RUN | 0.425830 | 4.060903 | 1.168513 | 0.001516 | 0.001494 | 0.001456 |
| mp_pop_back_2.test | RUN | 0.022895 | 0.043196 | 0.065537 | 0.000786 | 0.000614 | 0.001606 |
| mp_flatten.test | RUN | 0.181018 | 1.464034 | 0.751594 | 0.001576 | 0.001632 | 0.002134 |
| mp_rotate_left.test | RUN | 0.184292 | 1.599951 | 0.716913 | 0.001438 | 0.001653 | 0.001648 |
| mp_rotate_right.test | RUN | 0.179484 | 1.583083 | 0.774363 | 0.001505 | 0.001576 | 0.001449 |
| mp_power_set.test | RUN | 0.173443 | 1.429876 | 0.721411 | 0.001704 | 0.001572 | 0.001420 |
| mp_partial_sum.test | RUN | 0.245237 | 1.973930 | 0.829458 | 0.001484 | 0.001588 | 0.001704 |
| mp_iterate.test | RUN | 0.160522 | 0.578757 | 0.567243 | 0.001676 | 0.001566 | 0.001587 |
| mp_pairwise_fold.test | RUN | 0.182284 | 1.351924 | 0.740990 | 0.001454 | 0.001700 | 0.001620 |
| mp_pairwise_fold_q.test | RUN | 0.143828 | 0.403201 | 0.391845 | 0.001795 | 0.001674 | 0.001610 |
| mp_sliding_fold.test | RUN | 0.381760 | 2.588906 | 1.423152 | 0.001607 | 0.001504 | 0.001369 |
| mp_sliding_fold_q.test | RUN | 0.377244 | 2.566674 | 1.404158 | 0.001748 | 0.001462 | 0.001599 |
| mp_intersperse.test | RUN | 0.166423 | 0.962213 | 0.612304 | 0.001677 | 0.001618 | 0.001498 |
| mp_split.test | RUN | 0.254628 | 1.855178 | 0.890848 | 0.001481 | 0.001592 | 0.001723 |
| mp_join.test | RUN | 0.196012 | 1.556371 | 0.832965 | 0.001402 | 0.001664 | 0.002952 |
| integral.test | RUN | 0.148174 | 0.700988 | 0.492222 | 0.001723 | 0.001656 | 0.001616 |
| mp_value.test | RUN | 0.010460 | 0.024540 | 0.038400 | 0.000694 | 0.000527 | 0.001590 |
| mp_identity.test | RUN | 0.144349 | 0.627157 | 0.459751 | 0.001610 | 0.001540 | 0.001338 |
| mp_inherit.test | RUN | 0.141645 | 0.447416 | 0.421724 | 0.001722 | 0.001644 | 0.001560 |
| mp_if.test | RUN | 0.143046 | 0.518821 | 0.439784 | 0.001298 | 0.001651 | 0.001506 |
| mp_if_sf.test | RUN | 0.133845 | 0.389228 | 0.396703 | 0.001626 | 0.001587 | 0.001619 |
| mp_eval_if.test | RUN | 0.146344 | 0.546986 | 0.430704 | 0.001712 | 0.001276 | 0.001688 |
| mp_eval_if_sf.test | RUN | 0.133955 | 0.383807 | 0.363299 | 0.001535 | 0.001417 | 0.001242 |
| mp_valid.test | RUN | 0.133863 | 0.393240 | 0.402774 | 0.001540 | 0.001658 | 0.001638 |
| mp_defer.test | RUN | 0.146119 | 0.663226 | 0.481378 | 0.001558 | 0.001608 | 0.001718 |
| mp_quote.test | RUN | 0.148152 | 0.662114 | 0.505878 | 0.001551 | 0.001702 | 0.001557 |
| mp_invoke_q.test | RUN | 0.150992 | 0.868600 | 0.564180 | 0.001487 | 0.001692 | 0.001581 |
| mp_invoke_q_sf.test | RUN | 0.130852 | 0.387863 | 0.388612 | 0.001584 | 0.001593 | 0.001556 |
| mp_quote_trait.test | RUN | 0.144427 | 0.753992 | 0.509396 | 0.001627 | 0.001409 | 0.001706 |
| mp_cond.test | RUN | 0.141844 | 0.462886 | 0.411665 | 0.001544 | 0.001402 | 0.001385 |
| mp_cond_sf.test | RUN | 0.136253 | 0.395983 | 0.403663 | 0.001549 | 0.001404 | 0.001745 |
| mp_not_fn.test | RUN | 0.134861 | 0.399927 | 0.399927 | 0.001521 | 0.001690 | 0.001656 |
| mp_eval_if_not.test | RUN | 0.143463 | 0.561587 | 0.446947 | 0.001363 | 0.001533 | 0.001504 |
| mp_eval_or.test | RUN | 0.138806 | 0.298708 | 0.399142 | 0.001508 | 0.001605 | 0.001477 |
| mp_compose.test | RUN | 0.157991 | 0.912069 | 0.521458 | 0.001627 | 0.001439 | 0.001524 |
| mp_valid_and_true.test | RUN | 0.142331 | 0.472119 | 0.401668 | 0.001494 | 0.001715 | 0.001415 |
| mp_compose_sf.test | COMPILE | 0.032901 | 0.054032 | 0.090290 | — | — | — |
| integer_sequence.test | RUN | 0.159228 | 0.902913 | 0.613134 | 0.001373 | 0.001651 | 0.001499 |
| tuple_for_each.test | RUN | 0.137407 | 0.340535 | 0.423389 | 0.001556 | 0.001528 | 0.001540 |
| tuple_for_each_cx.test | COMPILE | 0.025801 | 0.053262 | 0.081701 | — | — | — |
| tuple_apply.test | RUN | 0.182258 | 0.328671 | 0.460113 | 0.001659 | 0.001570 | 0.001766 |
| tuple_apply_cx.test | COMPILE | 0.055594 | 0.069594 | 0.107414 | — | — | — |
| construct_from_tuple.test | RUN | 0.142302 | 0.366385 | 0.445427 | 0.001646 | 0.001471 | 0.001397 |
| construct_from_tuple_cx.test | COMPILE | 0.038360 | 0.070075 | 0.107791 | — | — | — |
| tuple_transform.test | RUN | 0.217011 | 0.706938 | 0.863952 | 0.001635 | 0.001335 | 0.001583 |
| tuple_transform_2.test | RUN | 0.194674 | 0.535088 | 0.782438 | 0.001784 | 0.001590 | 0.001685 |
| tuple_transform_cx.test | COMPILE | 0.032710 | 0.064498 | 0.096420 | — | — | — |
| mp_set_contains.test | RUN | 0.144323 | 0.471063 | 0.429698 | 0.001622 | 0.001602 | 0.001753 |
| mp_set_push_back.test | RUN | 0.181439 | 1.486447 | 0.737789 | 0.001619 | 0.001430 | 0.001776 |
| mp_set_push_front.test | RUN | 0.242448 | 1.763619 | 0.843544 | 0.001529 | 0.001489 | 0.001704 |
| mp_is_set.test | RUN | 0.139340 | 0.473937 | 0.442661 | 0.001674 | 0.001718 | 0.001638 |
| mp_set_union.test | RUN | 0.174561 | 1.253315 | 0.708015 | 0.001658 | 0.001714 | 0.001536 |
| mp_set_union_sf.test | RUN | 0.144028 | 0.378649 | 0.420547 | 0.001723 | 0.001466 | 0.001704 |
| mp_set_difference.test | RUN | 0.168636 | 0.978639 | 0.605989 | 0.001473 | 0.001550 | 0.001674 |
| mp_set_difference_sf.test | RUN | 0.135852 | 0.397370 | 0.402607 | 0.001513 | 0.001690 | 0.001590 |
| mp_set_intersection.test | RUN | 0.170546 | 0.968464 | 0.601253 | 0.001752 | 0.001649 | 0.001698 |
| mp_set_intersection_sf.test | RUN | 0.142728 | 0.388401 | 0.410050 | 0.001722 | 0.001414 | 0.001730 |
| mp_all.test | RUN | 0.142050 | 0.476149 | 0.437706 | 0.001658 | 0.001578 | 0.001325 |
| mp_all_2.test | RUN | 0.444073 | 1.013097 | 1.024165 | 0.001798 | 0.001584 | 0.001787 |
| mp_and.test | RUN | 0.142642 | 0.479079 | 0.422597 | 0.001598 | 0.001582 | 0.001762 |
| mp_any.test | RUN | 0.150999 | 0.485274 | 0.420037 | 0.001542 | 0.001587 | 0.001778 |
| mp_any_2.test | RUN | 0.425089 | 1.014257 | 1.047210 | 0.001572 | 0.001694 | 0.001368 |
| mp_or.test | RUN | 0.145934 | 0.485765 | 0.465486 | 0.001814 | 0.001646 | 0.001672 |
| mp_same.test | RUN | 0.276729 | 0.807156 | 0.726150 | 0.001391 | 0.001529 | 0.001604 |
| mp_plus.test | RUN | 0.150406 | 0.558536 | 0.477602 | 0.001449 | 0.001500 | 0.001790 |
| mp_less.test | RUN | 0.140707 | 0.469239 | 0.409804 | 0.001719 | 0.001473 | 0.001618 |
| mp_min.test | RUN | 0.138231 | 0.436415 | 0.409085 | 0.001623 | 0.001715 | 0.001587 |
| mp_max.test | RUN | 0.139839 | 0.471324 | 0.417913 | 0.001454 | 0.001559 | 0.001201 |
| mp_similar.test | RUN | 0.145043 | 0.468294 | 0.416228 | 0.001562 | 0.001461 | 0.001645 |
| mp_map_find.test | RUN | 0.160938 | 0.870677 | 0.558114 | 0.001668 | 0.001468 | 0.001634 |
| mp_map_find_2.test | RUN | 0.157847 | 0.333082 | 0.473542 | 0.001570 | 0.001582 | 0.001437 |
| mp_map_find_3.test | RUN | 0.149501 | 0.329930 | 0.466875 | 0.001462 | 0.001613 | 0.001372 |
| mp_map_find_4.test | RUN | 0.144424 | 0.321362 | 0.445732 | 0.001605 | 0.001475 | 0.001744 |
| mp_map_contains.test | RUN | 0.146294 | 0.482989 | 0.444934 | 0.001758 | 0.001699 | 0.001716 |
| mp_map_insert.test | RUN | 0.186018 | 1.632887 | 0.830661 | 0.001676 | 0.001705 | 0.001515 |
| mp_map_replace.test | RUN | 0.263564 | 1.878802 | 0.968908 | 0.001532 | 0.001407 | 0.001535 |
| mp_map_erase.test | RUN | 0.182728 | 1.364051 | 0.812649 | 0.001455 | 0.001694 | 0.001405 |
| mp_map_update.test | RUN | 0.172087 | 0.894364 | 0.613507 | 0.001708 | 0.001606 | 0.001608 |
| mp_map_update_q.test | RUN | 0.164226 | 0.902056 | 0.617696 | 0.001580 | 0.001600 | 0.001882 |
| mp_map_keys.test | RUN | 0.163281 | 0.809740 | 0.592188 | 0.001310 | 0.001639 | 0.001616 |
| mp_is_map.test | RUN | 0.146445 | 0.487384 | 0.473672 | 0.001622 | 0.001353 | 0.001650 |
| mp_bind.test | RUN | 0.180837 | 1.455882 | 0.723997 | 0.001801 | 0.001636 | 0.001733 |
| mp_bind_q.test | RUN | 0.158991 | 0.886329 | 0.589627 | 0.001449 | 0.001694 | 0.001373 |
| mp_bind_front.test | RUN | 0.158670 | 0.945267 | 0.554925 | 0.001562 | 0.001569 | 0.001319 |
| mp_bind_back.test | RUN | 0.156413 | 0.977517 | 0.579680 | 0.001515 | 0.001577 | 0.001639 |
| mp_lambda.test | RUN | 0.365204 | 2.989340 | 1.479360 | 0.001729 | 0.001160 | 0.001549 |
| mpl.test | RUN | 0.312042 | 0.755158 | 1.180692 | 0.001568 | 0.001514 | 0.001732 |
| mpl_list.test | RUN | 0.180109 | 0.580688 | 0.550076 | 0.001483 | 0.001543 | 0.001676 |
| mpl_tuple.test | RUN | 0.177118 | 0.594677 | 0.532153 | 0.001343 | 0.001444 | 0.001370 |
| version.test | RUN | 0.093769 | 0.210150 | 0.262662 | 0.001460 | 0.001378 | 0.001394 |
| mp11_version.test | RUN | 0.112553 | 0.242584 | 0.339658 | 0.001408 | 0.001426 | 0.001446 |
| list_version.test | RUN | 0.096177 | 0.222283 | 0.275412 | 0.001457 | 0.001416 | 0.001462 |
| algorithm_version.test | RUN | 0.106403 | 0.227696 | 0.305112 | 0.001404 | 0.001479 | 0.001702 |
| integral_version.test | RUN | 0.090727 | 0.218887 | 0.272027 | 0.001708 | 0.001497 | 0.001199 |
| utility_version.test | RUN | 0.092078 | 0.214312 | 0.261542 | 0.001301 | 0.001324 | 0.001262 |
| function_version.test | RUN | 0.094974 | 0.215646 | 0.288983 | 0.001490 | 0.001484 | 0.001512 |
| map_version.test | RUN | 0.110961 | 0.232227 | 0.301439 | 0.001557 | 0.001546 | 0.001691 |
| set_version.test | RUN | 0.096297 | 0.223782 | 0.288301 | 0.001794 | 0.001347 | 0.001544 |
| bind_version.test | RUN | 0.105530 | 0.228973 | 0.306580 | 0.001448 | 0.001492 | 0.001247 |
| integer_sequence_version.test | RUN | 0.091065 | 0.219363 | 0.242923 | 0.001693 | 0.001383 | 0.001374 |
| tuple_version.test | RUN | 0.106115 | 0.227332 | 0.258058 | 0.001285 | 0.001399 | 0.001301 |
| mpl_version.test | RUN | 0.077609 | 0.168194 | 0.269934 | 0.001212 | 0.001184 | 0.001262 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.032× | 1.007×, 1.057× | 1.008× |
| clang | 1.077× | 1.097×, 1.056× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000885s | 0.000988s | 0.000865s | byte equality observed |
| bind_version.test | 10 | 0.000869s | 0.000961s | 0.000884s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000866s | 0.000948s | 0.000879s | byte equality observed |
| function_version.test | 10 | 0.000856s | 0.000951s | 0.000898s | byte equality observed |
| integer_sequence.test | 10 | 0.000867s | 0.000944s | 0.000900s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000870s | 0.000944s | 0.000874s | byte equality observed |
| integral.test | 10 | 0.000862s | 0.000928s | 0.000855s | byte equality observed |
| integral_version.test | 10 | 0.000853s | 0.000953s | 0.000863s | byte equality observed |
| list_version.test | 10 | 0.000876s | 0.000949s | 0.000865s | byte equality observed |
| map_version.test | 10 | 0.000881s | 0.000932s | 0.000860s | byte equality observed |
| mp11_version.test | 10 | 0.000901s | 0.000941s | 0.000874s | byte equality observed |
| mp_all.test | 10 | 0.000878s | 0.000957s | 0.000887s | byte equality observed |
| mp_all_2.test | 10 | 0.000910s | 0.000942s | 0.000872s | byte equality observed |
| mp_all_of.test | 10 | 0.000904s | 0.000966s | 0.000869s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000904s | 0.000962s | 0.000858s | byte equality observed |
| mp_and.test | 10 | 0.000916s | 0.000984s | 0.000865s | byte equality observed |
| mp_any.test | 10 | 0.000911s | 0.000955s | 0.000870s | byte equality observed |
| mp_any_2.test | 10 | 0.000889s | 0.000949s | 0.000861s | byte equality observed |
| mp_any_of.test | 10 | 0.000885s | 0.000976s | 0.000851s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000903s | 0.000946s | 0.000881s | byte equality observed |
| mp_append.test | 10 | 0.000913s | 0.000955s | 0.000871s | byte equality observed |
| mp_append_2.test | 10 | 0.000931s | 0.000982s | 0.000870s | byte equality observed |
| mp_append_3.test | 10 | 0.000428s | 0.000460s | 0.000851s | byte equality observed |
| mp_append_sf.test | 10 | 0.000885s | 0.000961s | 0.000866s | byte equality observed |
| mp_apply_q.test | 10 | 0.000888s | 0.000965s | 0.000892s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000901s | 0.000974s | 0.000879s | byte equality observed |
| mp_assign.test | 10 | 0.000920s | 0.000983s | 0.000871s | byte equality observed |
| mp_assign_2.test | 10 | 0.000430s | 0.000451s | 0.000858s | byte equality observed |
| mp_at.test | 10 | 0.000912s | 0.000982s | 0.000875s | byte equality observed |
| mp_at_2.test | 10 | 0.000424s | 0.000448s | 0.000851s | byte equality observed |
| mp_at_sf.test | 10 | 0.000904s | 0.000952s | 0.000865s | byte equality observed |
| mp_back.test | 10 | 0.000895s | 0.000975s | 0.000862s | byte equality observed |
| mp_back_2.test | 10 | 0.000434s | 0.000461s | 0.000848s | byte equality observed |
| mp_bind.test | 10 | 0.000897s | 0.000971s | 0.000884s | byte equality observed |
| mp_bind_back.test | 10 | 0.000907s | 0.000958s | 0.000875s | byte equality observed |
| mp_bind_front.test | 10 | 0.000897s | 0.000967s | 0.000857s | byte equality observed |
| mp_bind_q.test | 10 | 0.000908s | 0.000969s | 0.000874s | byte equality observed |
| mp_clear.test | 10 | 0.000897s | 0.000990s | 0.000851s | byte equality observed |
| mp_clear_2.test | 10 | 0.000432s | 0.000462s | 0.000850s | byte equality observed |
| mp_compose.test | 10 | 0.000900s | 0.000974s | 0.000857s | byte equality observed |
| mp_cond.test | 10 | 0.000888s | 0.000967s | 0.000844s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000898s | 0.000970s | 0.000861s | byte equality observed |
| mp_contains.test | 9 | 0.000907s | 0.000964s | 0.000881s | byte equality observed |
| mp_copy_if.test | 10 | 0.000905s | 0.000952s | 0.000884s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000908s | 0.000997s | 0.000894s | byte equality observed |
| mp_count.test | 10 | 0.000913s | 0.000954s | 0.000865s | byte equality observed |
| mp_count_if.test | 10 | 0.000917s | 0.000960s | 0.000869s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000897s | 0.000966s | 0.000888s | byte equality observed |
| mp_defer.test | 10 | 0.000904s | 0.000955s | 0.000886s | byte equality observed |
| mp_drop.test | 10 | 0.000903s | 0.000968s | 0.000865s | byte equality observed |
| mp_drop_2.test | 10 | 0.000428s | 0.000442s | 0.000839s | byte equality observed |
| mp_empty.test | 10 | 0.000909s | 0.000972s | 0.000862s | byte equality observed |
| mp_empty_2.test | 10 | 0.000427s | 0.000444s | 0.000862s | byte equality observed |
| mp_erase.test | 10 | 0.000928s | 0.000967s | 0.000861s | byte equality observed |
| mp_erase_2.test | 8 | 0.000424s | 0.000457s | 0.000863s | byte equality observed |
| mp_eval_if.test | 10 | 0.000882s | 0.000973s | 0.000882s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000891s | 0.000986s | 0.000853s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000891s | 0.000972s | 0.000870s | byte equality observed |
| mp_eval_or.test | 10 | 0.000896s | 0.000958s | 0.000851s | byte equality observed |
| mp_fill.test | 10 | 0.000888s | 0.000971s | 0.000866s | byte equality observed |
| mp_fill_2.test | 10 | 0.000422s | 0.000452s | 0.000822s | byte equality observed |
| mp_filter.test | 10 | 0.000905s | 0.000962s | 0.000878s | byte equality observed |
| mp_find.test | 10 | 0.000887s | 0.000959s | 0.000852s | byte equality observed |
| mp_find_if.test | 10 | 0.000888s | 0.000957s | 0.000857s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000903s | 0.000968s | 0.000867s | byte equality observed |
| mp_flatten.test | 9 | 0.000895s | 0.000959s | 0.000852s | byte equality observed |
| mp_fold.test | 9 | 0.000928s | 0.000965s | 0.000857s | byte equality observed |
| mp_fold_q.test | 10 | 0.000881s | 0.000979s | 0.000877s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000908s | 0.000944s | 0.000868s | byte equality observed |
| mp_for_each.test | 9 | 0.000911s | 0.000960s | 0.000862s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000911s | 0.000960s | 0.000852s | byte equality observed |
| mp_from_sequence_2.test | 8 | 0.000928s | 0.000967s | 0.000856s | byte equality observed |
| mp_from_sequence_3.test | 9 | 0.000904s | 0.000956s | 0.000849s | byte equality observed |
| mp_front.test | 8 | 0.000894s | 0.000946s | 0.000866s | byte equality observed |
| mp_front_2.test | 8 | 0.000431s | 0.000454s | 0.000855s | byte equality observed |
| mp_identity.test | 9 | 0.000917s | 0.000978s | 0.000862s | byte equality observed |
| mp_if.test | 10 | 0.000897s | 0.000962s | 0.000888s | byte equality observed |
| mp_if_sf.test | 10 | 0.000901s | 0.000939s | 0.000853s | byte equality observed |
| mp_inherit.test | 10 | 0.000914s | 0.000968s | 0.000867s | byte equality observed |
| mp_insert.test | 10 | 0.000927s | 0.001003s | 0.000873s | byte equality observed |
| mp_insert_2.test | 10 | 0.000418s | 0.000455s | 0.000846s | byte equality observed |
| mp_intersperse.test | 10 | 0.000898s | 0.000963s | 0.000865s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000899s | 0.000974s | 0.000877s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000902s | 0.000942s | 0.000854s | byte equality observed |
| mp_iota.test | 10 | 0.000913s | 0.000942s | 0.000879s | byte equality observed |
| mp_iota_2.test | 10 | 0.000907s | 0.000933s | 0.000878s | byte equality observed |
| mp_is_list.test | 10 | 0.000898s | 0.000938s | 0.000860s | byte equality observed |
| mp_is_map.test | 10 | 0.000913s | 0.000957s | 0.000878s | byte equality observed |
| mp_is_set.test | 10 | 0.000901s | 0.000944s | 0.000856s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000924s | 0.000926s | 0.000886s | byte equality observed |
| mp_iterate.test | 10 | 0.000891s | 0.000940s | 0.000864s | byte equality observed |
| mp_join.test | 10 | 0.000909s | 0.000970s | 0.000875s | byte equality observed |
| mp_lambda.test | 10 | 0.000901s | 0.000968s | 0.000880s | byte equality observed |
| mp_less.test | 10 | 0.000890s | 0.000958s | 0.000886s | byte equality observed |
| mp_list_c.test | 10 | 0.000884s | 0.000968s | 0.000885s | byte equality observed |
| mp_list_v.test | 10 | 0.000432s | 0.000455s | 0.000857s | byte equality observed |
| mp_map_contains.test | 10 | 0.000911s | 0.000974s | 0.000885s | byte equality observed |
| mp_map_erase.test | 10 | 0.000902s | 0.000968s | 0.000898s | byte equality observed |
| mp_map_find.test | 10 | 0.000910s | 0.000967s | 0.000892s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000920s | 0.000939s | 0.000877s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000887s | 0.000940s | 0.000881s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000909s | 0.000957s | 0.000880s | byte equality observed |
| mp_map_insert.test | 10 | 0.000898s | 0.000953s | 0.000874s | byte equality observed |
| mp_map_keys.test | 10 | 0.000911s | 0.000946s | 0.000889s | byte equality observed |
| mp_map_replace.test | 10 | 0.000909s | 0.000971s | 0.000889s | byte equality observed |
| mp_map_update.test | 10 | 0.000924s | 0.000953s | 0.000889s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000903s | 0.000965s | 0.000864s | byte equality observed |
| mp_max.test | 10 | 0.000882s | 0.000931s | 0.000855s | byte equality observed |
| mp_max_element.test | 10 | 0.000892s | 0.000970s | 0.000873s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000429s | 0.000445s | 0.000845s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000907s | 0.000958s | 0.000868s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000433s | 0.000451s | 0.000846s | byte equality observed |
| mp_min.test | 10 | 0.000904s | 0.000943s | 0.000864s | byte equality observed |
| mp_min_element.test | 10 | 0.000889s | 0.000946s | 0.000854s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000431s | 0.000451s | 0.000835s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000911s | 0.000982s | 0.000868s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000423s | 0.000454s | 0.000848s | byte equality observed |
| mp_none_of.test | 10 | 0.000905s | 0.000967s | 0.000862s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000912s | 0.000964s | 0.000872s | byte equality observed |
| mp_not_fn.test | 10 | 0.000898s | 0.000975s | 0.000873s | byte equality observed |
| mp_nth_element.test | 10 | 0.000901s | 0.000958s | 0.000857s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000903s | 0.000981s | 0.000871s | byte equality observed |
| mp_or.test | 10 | 0.000913s | 0.000958s | 0.000867s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000893s | 0.000949s | 0.000862s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000905s | 0.000964s | 0.000850s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000909s | 0.000968s | 0.000865s | byte equality observed |
| mp_partition.test | 10 | 0.000906s | 0.000955s | 0.000862s | byte equality observed |
| mp_partition_q.test | 10 | 0.000905s | 0.000957s | 0.000877s | byte equality observed |
| mp_plus.test | 10 | 0.000892s | 0.000964s | 0.000883s | byte equality observed |
| mp_pop_back.test | 10 | 0.000942s | 0.000979s | 0.000868s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000432s | 0.000465s | 0.000843s | byte equality observed |
| mp_pop_front.test | 10 | 0.000905s | 0.000990s | 0.000844s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000430s | 0.000456s | 0.000847s | byte equality observed |
| mp_power_set.test | 10 | 0.000891s | 0.000952s | 0.000848s | byte equality observed |
| mp_product.test | 10 | 0.000896s | 0.000990s | 0.000855s | byte equality observed |
| mp_push_back.test | 10 | 0.000915s | 0.000959s | 0.000864s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000434s | 0.000447s | 0.000873s | byte equality observed |
| mp_push_front.test | 10 | 0.000920s | 0.000975s | 0.000866s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000431s | 0.000441s | 0.000859s | byte equality observed |
| mp_quote.test | 10 | 0.000927s | 0.000966s | 0.000867s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000894s | 0.000955s | 0.000862s | byte equality observed |
| mp_remove.test | 10 | 0.000902s | 0.000965s | 0.000870s | byte equality observed |
| mp_remove_if.test | 10 | 0.000905s | 0.000988s | 0.000860s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000906s | 0.000954s | 0.000880s | byte equality observed |
| mp_rename.test | 10 | 0.000915s | 0.000970s | 0.000848s | byte equality observed |
| mp_rename_2.test | 10 | 0.000436s | 0.000453s | 0.000874s | byte equality observed |
| mp_rename_v.test | 10 | 0.000428s | 0.000449s | 0.000843s | byte equality observed |
| mp_repeat.test | 10 | 0.000937s | 0.001096s | 0.000865s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000423s | 0.000449s | 0.000864s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000913s | 0.000964s | 0.000863s | byte equality observed |
| mp_replace.test | 10 | 0.000906s | 0.000942s | 0.000855s | byte equality observed |
| mp_replace_at.test | 10 | 0.000901s | 0.000938s | 0.000876s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000893s | 0.000954s | 0.000879s | byte equality observed |
| mp_replace_front.test | 10 | 0.000913s | 0.000990s | 0.000840s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000434s | 0.000451s | 0.000848s | byte equality observed |
| mp_replace_if.test | 10 | 0.000896s | 0.000991s | 0.000850s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000897s | 0.000939s | 0.000865s | byte equality observed |
| mp_replace_second.test | 10 | 0.000911s | 0.000968s | 0.000849s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000437s | 0.000447s | 0.000846s | byte equality observed |
| mp_replace_third.test | 10 | 0.000910s | 0.000961s | 0.000865s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000431s | 0.000455s | 0.000869s | byte equality observed |
| mp_reverse.test | 10 | 0.000923s | 0.000982s | 0.000889s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000931s | 0.000982s | 0.000872s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000899s | 0.000972s | 0.000858s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000894s | 0.001009s | 0.000859s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000887s | 0.000970s | 0.000858s | byte equality observed |
| mp_same.test | 10 | 0.000895s | 0.000967s | 0.000865s | byte equality observed |
| mp_second.test | 10 | 0.000901s | 0.000975s | 0.000873s | byte equality observed |
| mp_second_2.test | 10 | 0.000432s | 0.000452s | 0.000846s | byte equality observed |
| mp_set_contains.test | 10 | 0.000886s | 0.001012s | 0.000872s | byte equality observed |
| mp_set_difference.test | 10 | 0.000889s | 0.000988s | 0.000877s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000895s | 0.000949s | 0.000883s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000886s | 0.000964s | 0.000873s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000886s | 0.000938s | 0.000885s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000898s | 0.000971s | 0.000889s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000912s | 0.000987s | 0.000892s | byte equality observed |
| mp_set_union.test | 10 | 0.000899s | 0.000976s | 0.000899s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000895s | 0.000950s | 0.000893s | byte equality observed |
| mp_similar.test | 10 | 0.000893s | 0.000960s | 0.000877s | byte equality observed |
| mp_size.test | 10 | 0.000899s | 0.000966s | 0.000873s | byte equality observed |
| mp_size_2.test | 10 | 0.000421s | 0.000466s | 0.000853s | byte equality observed |
| mp_slice.test | 10 | 0.000925s | 0.000990s | 0.000870s | byte equality observed |
| mp_slice_2.test | 10 | 0.000420s | 0.000453s | 0.000859s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000918s | 0.000985s | 0.000899s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000916s | 0.000986s | 0.000865s | byte equality observed |
| mp_sort.test | 10 | 0.000918s | 0.000982s | 0.000882s | byte equality observed |
| mp_sort_q.test | 10 | 0.000896s | 0.000943s | 0.000875s | byte equality observed |
| mp_split.test | 10 | 0.000899s | 0.000980s | 0.000862s | byte equality observed |
| mp_starts_with.test | 10 | 0.000888s | 0.000980s | 0.000879s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000889s | 0.000953s | 0.000857s | byte equality observed |
| mp_take.test | 10 | 0.000906s | 0.000965s | 0.000861s | byte equality observed |
| mp_take_2.test | 10 | 0.000425s | 0.000449s | 0.000842s | byte equality observed |
| mp_third.test | 10 | 0.000916s | 0.000973s | 0.000862s | byte equality observed |
| mp_third_2.test | 10 | 0.000425s | 0.000438s | 0.000852s | byte equality observed |
| mp_transform.test | 10 | 0.000911s | 0.000971s | 0.000857s | byte equality observed |
| mp_transform_2.test | 10 | 0.000871s | 0.000930s | 0.000831s | byte equality observed |
| mp_transform_front.test | 10 | 0.000911s | 0.000982s | 0.000842s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000426s | 0.000447s | 0.000835s | byte equality observed |
| mp_transform_if.test | 10 | 0.000894s | 0.000978s | 0.000860s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000908s | 0.000950s | 0.000882s | byte equality observed |
| mp_transform_q.test | 10 | 0.000912s | 0.000957s | 0.000846s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000904s | 0.000955s | 0.000865s | byte equality observed |
| mp_transform_second.test | 10 | 0.000903s | 0.000975s | 0.000862s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000429s | 0.000469s | 0.000839s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000900s | 0.000965s | 0.000854s | byte equality observed |
| mp_transform_third.test | 10 | 0.000888s | 0.000961s | 0.000868s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000429s | 0.000450s | 0.000849s | byte equality observed |
| mp_unique.test | 10 | 0.000905s | 0.000949s | 0.000873s | byte equality observed |
| mp_unique_if.test | 10 | 0.000922s | 0.000950s | 0.000848s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000920s | 0.000956s | 0.000861s | byte equality observed |
| mp_valid.test | 10 | 0.000918s | 0.000947s | 0.000855s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000927s | 0.000960s | 0.000879s | byte equality observed |
| mp_value.test | 10 | 0.000426s | 0.000449s | 0.000849s | byte equality observed |
| mp_with_index.test | 10 | 0.001322s | 0.001417s | 0.001181s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000437s | 0.000452s | 0.000855s | byte equality observed |
| mpl.test | 10 | 0.000945s | 0.000971s | 0.000848s | byte equality observed |
| mpl_list.test | 10 | 0.000916s | 0.000954s | 0.000873s | byte equality observed |
| mpl_tuple.test | 10 | 0.000915s | 0.000947s | 0.000868s | byte equality observed |
| mpl_version.test | 10 | 0.000924s | 0.000962s | 0.000858s | byte equality observed |
| set_version.test | 10 | 0.000927s | 0.000975s | 0.000868s | byte equality observed |
| tuple_apply.test | 10 | 0.000921s | 0.000947s | 0.000871s | byte equality observed |
| tuple_for_each.test | 10 | 0.000942s | 0.000987s | 0.000872s | byte equality observed |
| tuple_transform.test | 10 | 0.000925s | 0.000934s | 0.000886s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000908s | 0.000935s | 0.000882s | byte equality observed |
| tuple_version.test | 10 | 0.000927s | 0.000925s | 0.000890s | byte equality observed |
| utility_version.test | 10 | 0.000896s | 0.000928s | 0.000865s | byte equality observed |
| version.test | 10 | 0.000916s | 0.000930s | 0.000876s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
