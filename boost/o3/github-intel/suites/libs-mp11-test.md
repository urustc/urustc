# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.028559 | 0.058786 | 0.092297 | — | — | — |
| complex_h.test | COMPILE | 0.120282 | 0.238615 | 0.352545 | — | — | — |
| mp_size.test | RUN | 0.143962 | 0.842633 | 0.469494 | 0.001262 | 0.001273 | 0.001056 |
| mp_size_2.test | RUN | 0.012041 | 0.029014 | 0.039959 | 0.000459 | 0.000495 | 0.001113 |
| mp_empty.test | RUN | 0.134706 | 0.515938 | 0.459905 | 0.001185 | 0.001244 | 0.001154 |
| mp_empty_2.test | RUN | 0.012343 | 0.030127 | 0.044234 | 0.000444 | 0.000502 | 0.000885 |
| mp_assign.test | RUN | 0.164185 | 1.103340 | 0.604973 | 0.001210 | 0.001308 | 0.001058 |
| mp_assign_2.test | RUN | 0.012300 | 0.030051 | 0.046417 | 0.000500 | 0.000527 | 0.001090 |
| mp_clear.test | RUN | 0.132084 | 0.471495 | 0.436767 | 0.001166 | 0.001255 | 0.001198 |
| mp_clear_2.test | RUN | 0.012864 | 0.029549 | 0.043048 | 0.000477 | 0.000462 | 0.001091 |
| mp_front.test | RUN | 0.145223 | 0.746868 | 0.510192 | 0.001377 | 0.001306 | 0.001072 |
| mp_front_2.test | RUN | 0.011842 | 0.029077 | 0.042507 | 0.000481 | 0.000498 | 0.001136 |
| mp_pop_front.test | RUN | 0.142968 | 0.791874 | 0.511373 | 0.001130 | 0.001133 | 0.001153 |
| mp_pop_front_2.test | RUN | 0.010956 | 0.029278 | 0.041287 | 0.000506 | 0.000501 | 0.001059 |
| mp_second.test | RUN | 0.138522 | 0.498538 | 0.472596 | 0.001238 | 0.001291 | 0.001090 |
| mp_second_2.test | RUN | 0.011924 | 0.029820 | 0.042201 | 0.000498 | 0.000522 | 0.001144 |
| mp_third.test | RUN | 0.135651 | 0.457965 | 0.439550 | 0.001346 | 0.001188 | 0.001059 |
| mp_third_2.test | RUN | 0.012400 | 0.028553 | 0.042969 | 0.000477 | 0.000453 | 0.001195 |
| mp_push_front.test | RUN | 0.181550 | 1.712581 | 0.838307 | 0.001212 | 0.001456 | 0.001115 |
| mp_push_front_2.test | RUN | 0.011655 | 0.028026 | 0.041988 | 0.000425 | 0.000524 | 0.001034 |
| mp_push_back.test | RUN | 0.184025 | 1.712301 | 0.829808 | 0.001321 | 0.001320 | 0.001010 |
| mp_push_back_2.test | RUN | 0.010289 | 0.030086 | 0.043284 | 0.000479 | 0.000477 | 0.001180 |
| mp_rename.test | RUN | 0.172205 | 1.573056 | 0.713677 | 0.001191 | 0.001308 | 0.001104 |
| mp_rename_2.test | RUN | 0.012394 | 0.029579 | 0.044243 | 0.000441 | 0.000450 | 0.001092 |
| mp_append.test | RUN | 0.182080 | 1.763877 | 0.783481 | 0.001217 | 0.001213 | 0.001219 |
| mp_append_2.test | RUN | 0.402161 | 4.017615 | 1.064639 | 0.001120 | 0.001297 | 0.001094 |
| mp_append_3.test | RUN | 0.010857 | 0.029796 | 0.042268 | 0.000490 | 0.000460 | 0.001194 |
| mp_append_sf.test | RUN | 0.132222 | 0.427068 | 0.422705 | 0.001180 | 0.001185 | 0.001155 |
| mp_replace_front.test | RUN | 0.163462 | 1.276877 | 0.634038 | 0.001154 | 0.001371 | 0.001280 |
| mp_replace_front_2.test | RUN | 0.012220 | 0.029786 | 0.044308 | 0.000470 | 0.000487 | 0.001076 |
| mp_replace_second.test | RUN | 0.153661 | 0.806044 | 0.595060 | 0.001129 | 0.001283 | 0.001114 |
| mp_replace_second_2.test | RUN | 0.011829 | 0.030110 | 0.043298 | 0.000529 | 0.000541 | 0.001119 |
| mp_replace_third.test | RUN | 0.153262 | 0.666154 | 0.536610 | 0.001274 | 0.001303 | 0.001096 |
| mp_replace_third_2.test | RUN | 0.012060 | 0.030091 | 0.040920 | 0.000524 | 0.000496 | 0.001147 |
| mp_apply_q.test | RUN | 0.167225 | 1.548285 | 0.694671 | 0.001273 | 0.001241 | 0.001129 |
| mp_apply_q_sf.test | RUN | 0.131712 | 0.447461 | 0.429526 | 0.001178 | 0.001131 | 0.001150 |
| mp_is_list.test | RUN | 0.133956 | 0.527015 | 0.444019 | 0.001113 | 0.001217 | 0.001251 |
| mp_list_c.test | RUN | 0.148371 | 0.637525 | 0.503139 | 0.000917 | 0.001283 | 0.001101 |
| mp_transform_front.test | RUN | 0.150816 | 1.255953 | 0.625057 | 0.001142 | 0.001230 | 0.001029 |
| mp_transform_front_2.test | RUN | 0.011955 | 0.029747 | 0.043625 | 0.000503 | 0.000517 | 0.001066 |
| mp_transform_second.test | RUN | 0.145186 | 1.088167 | 0.592441 | 0.001143 | 0.001236 | 0.000965 |
| mp_transform_second_2.test | RUN | 0.010637 | 0.029806 | 0.041342 | 0.000477 | 0.000469 | 0.001134 |
| mp_transform_third.test | RUN | 0.141149 | 0.806155 | 0.500850 | 0.001197 | 0.001234 | 0.001055 |
| mp_transform_third_2.test | RUN | 0.012215 | 0.029688 | 0.041677 | 0.000485 | 0.000448 | 0.001051 |
| mp_list_v.test | RUN | 0.011438 | 0.030430 | 0.040650 | 0.000469 | 0.000509 | 0.000999 |
| mp_rename_v.test | RUN | 0.011652 | 0.029574 | 0.040770 | 0.000519 | 0.000492 | 0.000972 |
| mp_is_value_list.test | RUN | 0.124095 | 0.320065 | 0.419657 | 0.001274 | 0.001350 | 0.001233 |
| mp_transform.test | RUN | 0.327762 | 2.712715 | 1.333188 | 0.001310 | 0.001409 | 0.001274 |
| mp_transform_2.test | RUN | 0.122660 | 0.286246 | 0.375426 | 0.001203 | 0.001280 | 0.001200 |
| mp_transform_q.test | RUN | 0.318875 | 2.552373 | 1.299578 | 0.001173 | 0.001197 | 0.001118 |
| mp_transform_q_2.test | RUN | 0.333596 | 0.807453 | 1.647861 | 0.001208 | 0.001180 | 0.001076 |
| mp_transform_sf.test | RUN | 0.139626 | 0.443140 | 0.458372 | 0.001222 | 0.001310 | 0.001250 |
| mp_transform_if.test | RUN | 0.176517 | 1.270916 | 0.694698 | 0.001155 | 0.001336 | 0.001298 |
| mp_transform_if_q.test | RUN | 0.172225 | 1.282078 | 0.687569 | 0.001113 | 0.001167 | 0.000964 |
| mp_filter.test | RUN | 0.154647 | 0.752108 | 0.510804 | 0.001211 | 0.001270 | 0.001101 |
| mp_fill.test | RUN | 0.150706 | 0.558500 | 0.502034 | 0.001474 | 0.001172 | 0.001193 |
| mp_fill_2.test | RUN | 0.022353 | 0.047291 | 0.068927 | 0.000499 | 0.000516 | 0.001061 |
| mp_count.test | RUN | 0.296407 | 1.358937 | 0.750106 | 0.001276 | 0.001210 | 0.001078 |
| mp_count_if.test | RUN | 0.298415 | 1.378208 | 0.854443 | 0.001153 | 0.001260 | 0.001075 |
| mp_count_if_q.test | RUN | 0.149877 | 0.910626 | 0.478461 | 0.001117 | 0.001191 | 0.001142 |
| mp_contains.test | RUN | 0.140042 | 0.537655 | 0.458610 | 0.001142 | 0.001236 | 0.001162 |
| mp_starts_with.test | RUN | 0.143651 | 0.534462 | 0.479908 | 0.001298 | 0.001212 | 0.000918 |
| mp_starts_with_sf.test | RUN | 0.138453 | 0.457343 | 0.452213 | 0.001125 | 0.001290 | 0.000997 |
| mp_repeat.test | RUN | 0.209794 | 2.284746 | 0.870253 | 0.001199 | 0.001032 | 0.001002 |
| mp_repeat_2.test | RUN | 0.021359 | 0.047423 | 0.071913 | 0.000461 | 0.000504 | 0.001125 |
| mp_repeat_3.test | RUN | 0.179756 | 0.276505 | 0.439387 | 0.001267 | 0.001227 | 0.001065 |
| mp_product.test | RUN | 0.159462 | 1.376298 | 0.665693 | 0.001172 | 0.001270 | 0.001039 |
| mp_drop.test | RUN | 0.182668 | 1.710037 | 0.732486 | 0.001156 | 0.001267 | 0.001075 |
| mp_drop_2.test | RUN | 0.021423 | 0.046935 | 0.070131 | 0.000511 | 0.000531 | 0.001070 |
| mp_iota.test | RUN | 0.169878 | 1.437065 | 0.648145 | 0.001226 | 0.001147 | 0.001160 |
| mp_iota_2.test | RUN | 0.186686 | 1.724754 | 0.738138 | 0.001134 | 0.001238 | 0.001063 |
| mp_at.test | RUN | 0.147175 | 0.740395 | 0.571188 | 0.001173 | 0.001282 | 0.001090 |
| mp_at_2.test | RUN | 0.021303 | 0.046201 | 0.068871 | 0.000496 | 0.000474 | 0.001057 |
| mp_at_sf.test | RUN | 0.140815 | 0.458486 | 0.446725 | 0.001147 | 0.001304 | 0.001122 |
| mp_take.test | RUN | 0.244307 | 2.230510 | 0.902765 | 0.001286 | 0.001388 | 0.001077 |
| mp_take_2.test | RUN | 0.020750 | 0.042203 | 0.070248 | 0.000460 | 0.000488 | 0.001046 |
| mp_slice.test | RUN | 0.283328 | 2.285349 | 1.139896 | 0.001176 | 0.001310 | 0.001066 |
| mp_slice_2.test | RUN | 0.021368 | 0.044520 | 0.070186 | 0.000480 | 0.000528 | 0.001031 |
| mp_replace.test | RUN | 0.174663 | 1.163195 | 0.709982 | 0.001160 | 0.001266 | 0.001167 |
| mp_replace_if.test | RUN | 0.171595 | 1.013182 | 0.663843 | 0.001229 | 0.001397 | 0.001097 |
| mp_replace_if_q.test | RUN | 0.168696 | 1.025548 | 0.666715 | 0.001330 | 0.001346 | 0.001056 |
| mp_copy_if.test | RUN | 0.170768 | 1.411600 | 0.641028 | 0.001339 | 0.001274 | 0.001053 |
| mp_copy_if_q.test | RUN | 0.171654 | 1.439234 | 0.632663 | 0.001225 | 0.001308 | 0.001155 |
| mp_remove.test | RUN | 0.165640 | 0.957759 | 0.653914 | 0.001215 | 0.001206 | 0.001051 |
| mp_remove_if.test | RUN | 0.175122 | 1.524779 | 0.677931 | 0.001117 | 0.001225 | 0.001090 |
| mp_remove_if_q.test | RUN | 0.179449 | 1.525134 | 0.678041 | 0.001178 | 0.001151 | 0.001237 |
| mp_partition.test | RUN | 0.178725 | 1.413832 | 0.712255 | 0.001194 | 0.001330 | 0.001100 |
| mp_partition_q.test | RUN | 0.179722 | 1.424344 | 0.736714 | 0.001201 | 0.001268 | 0.000998 |
| mp_sort.test | RUN | 0.168930 | 1.025288 | 0.620563 | 0.001218 | 0.001375 | 0.001019 |
| mp_sort_q.test | RUN | 0.171160 | 1.011714 | 0.636754 | 0.001288 | 0.001275 | 0.001148 |
| mp_find.test | RUN | 0.164891 | 1.091970 | 0.550736 | 0.001235 | 0.001107 | 0.001116 |
| mp_find_if.test | RUN | 0.159092 | 0.995598 | 0.508493 | 0.001179 | 0.001137 | 0.001087 |
| mp_find_if_q.test | RUN | 0.171326 | 1.124158 | 0.644118 | 0.001300 | 0.001270 | 0.001069 |
| mp_reverse.test | RUN | 0.336060 | 3.041218 | 1.253683 | 0.001190 | 0.001323 | 0.001057 |
| mp_fold.test | RUN | 0.599189 | 2.361260 | 3.193210 | 0.001369 | 0.001283 | 0.001014 |
| mp_fold_q.test | RUN | 0.161169 | 1.009789 | 0.601912 | 0.001306 | 0.001396 | 0.001191 |
| mp_fold_q_sf.test | RUN | 0.143465 | 0.462021 | 0.459576 | 0.001172 | 0.001283 | 0.001153 |
| mp_reverse_fold.test | RUN | 0.288594 | 2.222480 | 0.885566 | 0.001185 | 0.001340 | 0.001116 |
| mp_reverse_fold_q.test | RUN | 0.162721 | 1.232702 | 0.636707 | 0.001165 | 0.001251 | 0.001119 |
| mp_unique.test | RUN | 0.162232 | 1.094359 | 0.611171 | 0.001332 | 0.001216 | 0.001032 |
| mp_unique_if.test | RUN | 0.302093 | 2.352178 | 0.977131 | 0.001054 | 0.001498 | 0.000996 |
| mp_unique_if_q.test | RUN | 0.257610 | 2.336021 | 0.813050 | 0.001125 | 0.001312 | 0.001199 |
| mp_all_of.test | RUN | 0.412854 | 1.236296 | 1.027287 | 0.001374 | 0.001382 | 0.001082 |
| mp_all_of_q.test | RUN | 0.136790 | 0.520967 | 0.450977 | 0.001266 | 0.001275 | 0.001030 |
| mp_any_of.test | RUN | 0.405098 | 1.290487 | 1.020281 | 0.001223 | 0.001231 | 0.001042 |
| mp_any_of_q.test | RUN | 0.145753 | 0.512016 | 0.465039 | 0.001214 | 0.001357 | 0.001210 |
| mp_none_of.test | RUN | 0.403875 | 1.290507 | 1.007928 | 0.001195 | 0.001392 | 0.001017 |
| mp_none_of_q.test | RUN | 0.146649 | 0.533627 | 0.469561 | 0.001347 | 0.001416 | 0.001228 |
| mp_replace_at.test | RUN | 0.171452 | 1.092560 | 0.694257 | 0.001187 | 0.001395 | 0.001002 |
| mp_replace_at_c.test | RUN | 0.173808 | 1.100777 | 0.706646 | 0.001309 | 0.001284 | 0.001055 |
| mp_for_each.test | RUN | 0.162716 | 0.717272 | 0.706603 | 0.001177 | 0.001198 | 0.001012 |
| mp_insert.test | RUN | 0.272256 | 2.293445 | 1.027030 | 0.001236 | 0.001219 | 0.001243 |
| mp_insert_2.test | RUN | 0.021773 | 0.047417 | 0.067945 | 0.000499 | 0.000518 | 0.001057 |
| mp_erase.test | RUN | 0.295143 | 2.418523 | 1.202933 | 0.001287 | 0.001372 | 0.001112 |
| mp_erase_2.test | RUN | 0.021355 | 0.046741 | 0.068589 | 0.000458 | 0.000542 | 0.001191 |
| mp_with_index.test | RUN | 0.381641 | 4.849615 | 2.609877 | 0.001644 | 0.001763 | 0.001358 |
| mp_with_index_cx.test | RUN | 0.002457 | 0.014823 | 0.021597 | 0.000520 | 0.000532 | 0.001096 |
| mp_from_sequence.test | RUN | 0.173931 | 1.282048 | 0.682665 | 0.001198 | 0.001221 | 0.001266 |
| mp_from_sequence_2.test | RUN | 0.184114 | 1.506952 | 0.750565 | 0.001169 | 0.001223 | 0.001112 |
| mp_from_sequence_3.test | RUN | 0.151800 | 0.656859 | 0.530161 | 0.001214 | 0.001319 | 0.001000 |
| mp_min_element.test | RUN | 0.147998 | 0.586000 | 0.486564 | 0.001003 | 0.001374 | 0.001107 |
| mp_min_element_2.test | RUN | 0.021073 | 0.047145 | 0.069336 | 0.000448 | 0.000597 | 0.001237 |
| mp_min_element_q.test | RUN | 0.146710 | 0.598348 | 0.474330 | 0.001263 | 0.001205 | 0.001112 |
| mp_min_element_q_2.test | RUN | 0.022537 | 0.046348 | 0.067570 | 0.000478 | 0.000516 | 0.001115 |
| mp_max_element.test | RUN | 0.149391 | 0.591195 | 0.478556 | 0.001210 | 0.001267 | 0.001091 |
| mp_max_element_2.test | RUN | 0.022235 | 0.044676 | 0.070683 | 0.000468 | 0.000499 | 0.001057 |
| mp_max_element_q.test | RUN | 0.147470 | 0.597982 | 0.483477 | 0.001277 | 0.001232 | 0.001140 |
| mp_max_element_q_2.test | RUN | 0.021417 | 0.045734 | 0.067445 | 0.000457 | 0.000561 | 0.001027 |
| mp_nth_element.test | RUN | 0.161198 | 0.847552 | 0.602195 | 0.001296 | 0.001246 | 0.001114 |
| mp_nth_element_q.test | RUN | 0.159405 | 0.829813 | 0.590531 | 0.001260 | 0.001336 | 0.001080 |
| mp_back.test | RUN | 0.158596 | 0.699623 | 0.552639 | 0.001318 | 0.001274 | 0.001104 |
| mp_back_2.test | RUN | 0.021783 | 0.047551 | 0.072424 | 0.000429 | 0.000525 | 0.001050 |
| mp_pop_back.test | RUN | 0.456382 | 4.672936 | 1.208431 | 0.001200 | 0.001359 | 0.001142 |
| mp_pop_back_2.test | RUN | 0.021692 | 0.048140 | 0.069406 | 0.000488 | 0.000465 | 0.001135 |
| mp_flatten.test | RUN | 0.184824 | 1.643530 | 0.805787 | 0.001232 | 0.001356 | 0.000996 |
| mp_rotate_left.test | RUN | 0.184154 | 1.778094 | 0.793842 | 0.001207 | 0.001310 | 0.001108 |
| mp_rotate_right.test | RUN | 0.185486 | 1.768075 | 0.803167 | 0.001138 | 0.001206 | 0.001219 |
| mp_power_set.test | RUN | 0.186001 | 1.678538 | 0.798470 | 0.001350 | 0.001332 | 0.001182 |
| mp_partial_sum.test | RUN | 0.251974 | 2.278789 | 0.918294 | 0.001366 | 0.001076 | 0.001021 |
| mp_iterate.test | RUN | 0.161939 | 0.660812 | 0.621742 | 0.001332 | 0.001328 | 0.001032 |
| mp_pairwise_fold.test | RUN | 0.185161 | 1.553421 | 0.817113 | 0.001251 | 0.001283 | 0.001224 |
| mp_pairwise_fold_q.test | RUN | 0.142995 | 0.444557 | 0.459335 | 0.001252 | 0.001347 | 0.001112 |
| mp_sliding_fold.test | RUN | 0.371010 | 3.023900 | 1.523658 | 0.001303 | 0.001396 | 0.001187 |
| mp_sliding_fold_q.test | RUN | 0.372240 | 3.020005 | 1.531959 | 0.001376 | 0.001304 | 0.001073 |
| mp_intersperse.test | RUN | 0.175547 | 1.105153 | 0.702343 | 0.001231 | 0.001222 | 0.001145 |
| mp_split.test | RUN | 0.250817 | 2.122463 | 0.977414 | 0.001100 | 0.001301 | 0.001090 |
| mp_join.test | RUN | 0.197488 | 1.795920 | 0.890572 | 0.001134 | 0.001157 | 0.001089 |
| integral.test | RUN | 0.148529 | 0.783236 | 0.521869 | 0.001154 | 0.001293 | 0.001103 |
| mp_value.test | RUN | 0.009258 | 0.025502 | 0.033304 | 0.000449 | 0.000504 | 0.001074 |
| mp_identity.test | RUN | 0.141806 | 0.717753 | 0.492302 | 0.001178 | 0.001132 | 0.001006 |
| mp_inherit.test | RUN | 0.132450 | 0.505441 | 0.462292 | 0.001292 | 0.001281 | 0.001117 |
| mp_if.test | RUN | 0.137627 | 0.586457 | 0.458942 | 0.001092 | 0.001348 | 0.001166 |
| mp_if_sf.test | RUN | 0.132386 | 0.426339 | 0.410791 | 0.001260 | 0.001384 | 0.001040 |
| mp_eval_if.test | RUN | 0.139709 | 0.620891 | 0.476668 | 0.001172 | 0.001184 | 0.001143 |
| mp_eval_if_sf.test | RUN | 0.127188 | 0.440726 | 0.421020 | 0.001144 | 0.001235 | 0.001102 |
| mp_valid.test | RUN | 0.135639 | 0.445787 | 0.430354 | 0.001241 | 0.001132 | 0.001067 |
| mp_defer.test | RUN | 0.146593 | 0.754991 | 0.516005 | 0.001127 | 0.001383 | 0.001131 |
| mp_quote.test | RUN | 0.147949 | 0.759986 | 0.537236 | 0.001258 | 0.001284 | 0.001149 |
| mp_invoke_q.test | RUN | 0.160683 | 1.014046 | 0.598341 | 0.001198 | 0.001245 | 0.001075 |
| mp_invoke_q_sf.test | RUN | 0.134523 | 0.440964 | 0.419963 | 0.001119 | 0.001281 | 0.001062 |
| mp_quote_trait.test | RUN | 0.141311 | 0.851540 | 0.513428 | 0.001344 | 0.001181 | 0.001081 |
| mp_cond.test | RUN | 0.135032 | 0.509283 | 0.430560 | 0.001189 | 0.001309 | 0.001140 |
| mp_cond_sf.test | RUN | 0.132941 | 0.441296 | 0.420896 | 0.001440 | 0.001333 | 0.001057 |
| mp_not_fn.test | RUN | 0.126643 | 0.441032 | 0.419317 | 0.001163 | 0.001245 | 0.001065 |
| mp_eval_if_not.test | RUN | 0.140104 | 0.628375 | 0.471220 | 0.001399 | 0.001308 | 0.001173 |
| mp_eval_or.test | RUN | 0.132433 | 0.327953 | 0.437088 | 0.001245 | 0.001268 | 0.001095 |
| mp_compose.test | RUN | 0.153807 | 1.032484 | 0.571385 | 0.001297 | 0.001125 | 0.001077 |
| mp_valid_and_true.test | RUN | 0.136220 | 0.527266 | 0.449942 | 0.001280 | 0.001364 | 0.001157 |
| mp_compose_sf.test | COMPILE | 0.030868 | 0.059179 | 0.099752 | — | — | — |
| integer_sequence.test | RUN | 0.165423 | 1.031977 | 0.651961 | 0.001200 | 0.001278 | 0.001156 |
| tuple_for_each.test | RUN | 0.138322 | 0.370591 | 0.462729 | 0.001150 | 0.001351 | 0.001223 |
| tuple_for_each_cx.test | COMPILE | 0.024369 | 0.052932 | 0.077423 | — | — | — |
| tuple_apply.test | RUN | 0.142309 | 0.367220 | 0.465223 | 0.001247 | 0.001236 | 0.001103 |
| tuple_apply_cx.test | COMPILE | 0.036685 | 0.070738 | 0.108767 | — | — | — |
| construct_from_tuple.test | RUN | 0.140239 | 0.386784 | 0.473403 | 0.001314 | 0.001261 | 0.001199 |
| construct_from_tuple_cx.test | COMPILE | 0.038170 | 0.073635 | 0.107299 | — | — | — |
| tuple_transform.test | RUN | 0.223894 | 0.802148 | 0.895051 | 0.001340 | 0.001115 | 0.001097 |
| tuple_transform_2.test | RUN | 0.192097 | 0.581896 | 0.814525 | 0.001349 | 0.001378 | 0.001098 |
| tuple_transform_cx.test | COMPILE | 0.031686 | 0.072443 | 0.103646 | — | — | — |
| mp_set_contains.test | RUN | 0.139108 | 0.536905 | 0.462174 | 0.001157 | 0.001146 | 0.001081 |
| mp_set_push_back.test | RUN | 0.185393 | 1.665497 | 0.810804 | 0.001271 | 0.001258 | 0.001214 |
| mp_set_push_front.test | RUN | 0.241452 | 1.997735 | 0.926511 | 0.001382 | 0.001417 | 0.001130 |
| mp_is_set.test | RUN | 0.138246 | 0.535262 | 0.476875 | 0.001319 | 0.001417 | 0.001183 |
| mp_set_union.test | RUN | 0.174678 | 1.420366 | 0.768575 | 0.001059 | 0.001298 | 0.001061 |
| mp_set_union_sf.test | RUN | 0.133761 | 0.428511 | 0.439065 | 0.001153 | 0.001227 | 0.001169 |
| mp_set_difference.test | RUN | 0.164120 | 1.110460 | 0.649121 | 0.001277 | 0.001219 | 0.001174 |
| mp_set_difference_sf.test | RUN | 0.131940 | 0.424092 | 0.428341 | 0.001139 | 0.001293 | 0.001096 |
| mp_set_intersection.test | RUN | 0.161733 | 1.106152 | 0.613008 | 0.001226 | 0.001317 | 0.001111 |
| mp_set_intersection_sf.test | RUN | 0.138169 | 0.418641 | 0.430131 | 0.001227 | 0.001157 | 0.001053 |
| mp_all.test | RUN | 0.138623 | 0.526537 | 0.462549 | 0.001296 | 0.001304 | 0.001211 |
| mp_all_2.test | RUN | 0.432296 | 1.145889 | 1.045626 | 0.001214 | 0.001204 | 0.001114 |
| mp_and.test | RUN | 0.139155 | 0.526820 | 0.447601 | 0.001226 | 0.001252 | 0.001108 |
| mp_any.test | RUN | 0.138965 | 0.532042 | 0.454536 | 0.001146 | 0.001274 | 0.001177 |
| mp_any_2.test | RUN | 0.427623 | 1.123078 | 1.039227 | 0.001201 | 0.001348 | 0.001132 |
| mp_or.test | RUN | 0.138761 | 0.522133 | 0.447531 | 0.001293 | 0.001135 | 0.001117 |
| mp_same.test | RUN | 0.287401 | 0.873138 | 0.717245 | 0.001323 | 0.001305 | 0.001426 |
| mp_plus.test | RUN | 0.143647 | 0.631239 | 0.500855 | 0.001149 | 0.001214 | 0.001017 |
| mp_less.test | RUN | 0.142657 | 0.532943 | 0.441097 | 0.001166 | 0.001273 | 0.001047 |
| mp_min.test | RUN | 0.136043 | 0.475187 | 0.450900 | 0.001290 | 0.001273 | 0.001239 |
| mp_max.test | RUN | 0.140981 | 0.543289 | 0.462583 | 0.001204 | 0.001204 | 0.001154 |
| mp_similar.test | RUN | 0.135550 | 0.527843 | 0.449968 | 0.000879 | 0.001094 | 0.001086 |
| mp_map_find.test | RUN | 0.143513 | 0.970619 | 0.609584 | 0.001210 | 0.001164 | 0.001258 |
| mp_map_find_2.test | RUN | 0.147908 | 0.376999 | 0.525793 | 0.001181 | 0.001157 | 0.001294 |
| mp_map_find_3.test | RUN | 0.148618 | 0.373433 | 0.519407 | 0.001307 | 0.001273 | 0.001114 |
| mp_map_find_4.test | RUN | 0.141023 | 0.344703 | 0.468893 | 0.001141 | 0.001232 | 0.001064 |
| mp_map_contains.test | RUN | 0.146595 | 0.542318 | 0.478960 | 0.001129 | 0.001215 | 0.001116 |
| mp_map_insert.test | RUN | 0.191803 | 1.893471 | 0.863460 | 0.001090 | 0.001276 | 0.001172 |
| mp_map_replace.test | RUN | 0.255541 | 2.111161 | 1.019093 | 0.001171 | 0.001336 | 0.001033 |
| mp_map_erase.test | RUN | 0.188294 | 1.544330 | 0.832138 | 0.001242 | 0.001282 | 0.001128 |
| mp_map_update.test | RUN | 0.160478 | 1.015384 | 0.637871 | 0.001097 | 0.001304 | 0.001009 |
| mp_map_update_q.test | RUN | 0.163112 | 1.029255 | 0.640763 | 0.001359 | 0.001290 | 0.001125 |
| mp_map_keys.test | RUN | 0.158253 | 0.904810 | 0.622691 | 0.001185 | 0.001097 | 0.001075 |
| mp_is_map.test | RUN | 0.145927 | 0.551170 | 0.490504 | 0.001099 | 0.001086 | 0.001195 |
| mp_bind.test | RUN | 0.177398 | 1.648764 | 0.755070 | 0.001006 | 0.001195 | 0.001167 |
| mp_bind_q.test | RUN | 0.159294 | 1.018591 | 0.608459 | 0.001203 | 0.001320 | 0.001107 |
| mp_bind_front.test | RUN | 0.153770 | 1.116658 | 0.583221 | 0.001132 | 0.001294 | 0.001176 |
| mp_bind_back.test | RUN | 0.157978 | 1.102564 | 0.576516 | 0.001106 | 0.001357 | 0.000938 |
| mp_lambda.test | RUN | 0.367644 | 3.322550 | 1.584076 | 0.001326 | 0.000917 | 0.001061 |
| mpl.test | RUN | 0.317547 | 0.862338 | 1.250110 | 0.001295 | 0.001260 | 0.001108 |
| mpl_list.test | RUN | 0.176093 | 0.643591 | 0.563728 | 0.001191 | 0.001227 | 0.000896 |
| mpl_tuple.test | RUN | 0.181958 | 0.647848 | 0.562366 | 0.001143 | 0.001234 | 0.000992 |
| version.test | RUN | 0.091505 | 0.229731 | 0.288837 | 0.001306 | 0.001232 | 0.001169 |
| mp11_version.test | RUN | 0.111119 | 0.264507 | 0.333802 | 0.001286 | 0.001144 | 0.001006 |
| list_version.test | RUN | 0.094421 | 0.238021 | 0.299233 | 0.001153 | 0.001367 | 0.001190 |
| algorithm_version.test | RUN | 0.103606 | 0.248592 | 0.310431 | 0.001150 | 0.001309 | 0.001045 |
| integral_version.test | RUN | 0.090738 | 0.228545 | 0.289069 | 0.001259 | 0.001135 | 0.001103 |
| utility_version.test | RUN | 0.089588 | 0.232165 | 0.287482 | 0.001126 | 0.001308 | 0.001008 |
| function_version.test | RUN | 0.091993 | 0.236590 | 0.291670 | 0.001145 | 0.001236 | 0.001193 |
| map_version.test | RUN | 0.102698 | 0.252559 | 0.315041 | 0.001222 | 0.001234 | 0.001065 |
| set_version.test | RUN | 0.093257 | 0.241724 | 0.298822 | 0.001141 | 0.001220 | 0.001124 |
| bind_version.test | RUN | 0.106253 | 0.250733 | 0.310453 | 0.001226 | 0.001285 | 0.001084 |
| integer_sequence_version.test | RUN | 0.091385 | 0.230914 | 0.283619 | 0.001107 | 0.001229 | 0.000782 |
| tuple_version.test | RUN | 0.103648 | 0.254092 | 0.190807 | 0.000858 | 0.001296 | 0.001211 |
| mpl_version.test | RUN | 0.090760 | 0.207195 | 0.295077 | 0.000837 | 0.000943 | 0.000804 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.005×, 1.004× | 1.010× |
| clang | 1.091× | 1.085×, 1.096× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000725s | 0.000731s | 0.000723s | byte equality observed |
| bind_version.test | 10 | 0.000720s | 0.000725s | 0.000709s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000731s | 0.000726s | 0.000723s | byte equality observed |
| function_version.test | 10 | 0.000723s | 0.000710s | 0.000714s | byte equality observed |
| integer_sequence.test | 10 | 0.000729s | 0.000716s | 0.000730s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000735s | 0.000717s | 0.000732s | byte equality observed |
| integral.test | 10 | 0.000732s | 0.000735s | 0.000720s | byte equality observed |
| integral_version.test | 10 | 0.000711s | 0.000727s | 0.000721s | byte equality observed |
| list_version.test | 10 | 0.000713s | 0.000736s | 0.000725s | byte equality observed |
| map_version.test | 10 | 0.000726s | 0.000724s | 0.000727s | byte equality observed |
| mp11_version.test | 10 | 0.000730s | 0.000737s | 0.000754s | byte equality observed |
| mp_all.test | 10 | 0.000717s | 0.000742s | 0.000823s | byte equality observed |
| mp_all_2.test | 10 | 0.000716s | 0.000735s | 0.000824s | byte equality observed |
| mp_all_of.test | 10 | 0.000726s | 0.000746s | 0.000822s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000731s | 0.000749s | 0.000819s | byte equality observed |
| mp_and.test | 10 | 0.000728s | 0.000737s | 0.000808s | byte equality observed |
| mp_any.test | 10 | 0.000733s | 0.000734s | 0.000803s | byte equality observed |
| mp_any_2.test | 10 | 0.000724s | 0.000731s | 0.000766s | byte equality observed |
| mp_any_of.test | 10 | 0.000730s | 0.000719s | 0.000783s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000719s | 0.000727s | 0.000817s | byte equality observed |
| mp_append.test | 10 | 0.000736s | 0.000730s | 0.000785s | byte equality observed |
| mp_append_2.test | 10 | 0.000791s | 0.000740s | 0.000791s | byte equality observed |
| mp_append_3.test | 10 | 0.000357s | 0.000348s | 0.000783s | byte equality observed |
| mp_append_sf.test | 10 | 0.000777s | 0.000741s | 0.000780s | byte equality observed |
| mp_apply_q.test | 10 | 0.000796s | 0.000740s | 0.000788s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000817s | 0.000730s | 0.000784s | byte equality observed |
| mp_assign.test | 10 | 0.000817s | 0.000722s | 0.000786s | byte equality observed |
| mp_assign_2.test | 10 | 0.000362s | 0.000348s | 0.000766s | byte equality observed |
| mp_at.test | 10 | 0.000778s | 0.000735s | 0.000799s | byte equality observed |
| mp_at_2.test | 10 | 0.000367s | 0.000348s | 0.000764s | byte equality observed |
| mp_at_sf.test | 10 | 0.000823s | 0.000748s | 0.000791s | byte equality observed |
| mp_back.test | 10 | 0.000817s | 0.000793s | 0.000793s | byte equality observed |
| mp_back_2.test | 10 | 0.000365s | 0.000359s | 0.000789s | byte equality observed |
| mp_bind.test | 10 | 0.000795s | 0.000794s | 0.000804s | byte equality observed |
| mp_bind_back.test | 10 | 0.000783s | 0.000798s | 0.000809s | byte equality observed |
| mp_bind_front.test | 10 | 0.000792s | 0.000809s | 0.000807s | byte equality observed |
| mp_bind_q.test | 10 | 0.000785s | 0.000801s | 0.000807s | byte equality observed |
| mp_clear.test | 10 | 0.000799s | 0.000799s | 0.000816s | byte equality observed |
| mp_clear_2.test | 10 | 0.000367s | 0.000359s | 0.000767s | byte equality observed |
| mp_compose.test | 10 | 0.000785s | 0.000795s | 0.000779s | byte equality observed |
| mp_cond.test | 10 | 0.000783s | 0.000815s | 0.000780s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000806s | 0.000788s | 0.000810s | byte equality observed |
| mp_contains.test | 10 | 0.000790s | 0.000803s | 0.000816s | byte equality observed |
| mp_copy_if.test | 10 | 0.000791s | 0.000826s | 0.000814s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000807s | 0.000830s | 0.000802s | byte equality observed |
| mp_count.test | 10 | 0.000821s | 0.000831s | 0.000781s | byte equality observed |
| mp_count_if.test | 10 | 0.000807s | 0.000829s | 0.000814s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000788s | 0.000770s | 0.000798s | byte equality observed |
| mp_defer.test | 10 | 0.000770s | 0.000790s | 0.000792s | byte equality observed |
| mp_drop.test | 10 | 0.000791s | 0.000777s | 0.000781s | byte equality observed |
| mp_drop_2.test | 10 | 0.000362s | 0.000361s | 0.000759s | byte equality observed |
| mp_empty.test | 10 | 0.000779s | 0.000787s | 0.000803s | byte equality observed |
| mp_empty_2.test | 10 | 0.000355s | 0.000355s | 0.000769s | byte equality observed |
| mp_erase.test | 10 | 0.000804s | 0.000790s | 0.000777s | byte equality observed |
| mp_erase_2.test | 10 | 0.000366s | 0.000363s | 0.000763s | byte equality observed |
| mp_eval_if.test | 10 | 0.000799s | 0.000777s | 0.000808s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000782s | 0.000810s | 0.000804s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000795s | 0.000792s | 0.000809s | byte equality observed |
| mp_eval_or.test | 10 | 0.000801s | 0.000814s | 0.000800s | byte equality observed |
| mp_fill.test | 10 | 0.000787s | 0.000795s | 0.000805s | byte equality observed |
| mp_fill_2.test | 10 | 0.000362s | 0.000354s | 0.000755s | byte equality observed |
| mp_filter.test | 10 | 0.000809s | 0.000777s | 0.000772s | byte equality observed |
| mp_find.test | 10 | 0.000784s | 0.000822s | 0.000804s | byte equality observed |
| mp_find_if.test | 10 | 0.000779s | 0.000774s | 0.000813s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000774s | 0.000778s | 0.000812s | byte equality observed |
| mp_flatten.test | 10 | 0.000788s | 0.000801s | 0.000813s | byte equality observed |
| mp_fold.test | 10 | 0.000814s | 0.000813s | 0.000792s | byte equality observed |
| mp_fold_q.test | 10 | 0.000786s | 0.000794s | 0.000795s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000811s | 0.000764s | 0.000805s | byte equality observed |
| mp_for_each.test | 10 | 0.000797s | 0.000818s | 0.000798s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000795s | 0.000773s | 0.000798s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000779s | 0.000800s | 0.000775s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000790s | 0.000792s | 0.000769s | byte equality observed |
| mp_front.test | 10 | 0.000786s | 0.000786s | 0.000783s | byte equality observed |
| mp_front_2.test | 10 | 0.000358s | 0.000368s | 0.000741s | byte equality observed |
| mp_identity.test | 10 | 0.000779s | 0.000815s | 0.000791s | byte equality observed |
| mp_if.test | 10 | 0.000793s | 0.000806s | 0.000798s | byte equality observed |
| mp_if_sf.test | 10 | 0.000797s | 0.000797s | 0.000799s | byte equality observed |
| mp_inherit.test | 10 | 0.000784s | 0.000803s | 0.000803s | byte equality observed |
| mp_insert.test | 10 | 0.000795s | 0.000792s | 0.000794s | byte equality observed |
| mp_insert_2.test | 10 | 0.000359s | 0.000356s | 0.000796s | byte equality observed |
| mp_intersperse.test | 10 | 0.000786s | 0.000790s | 0.000782s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000783s | 0.000804s | 0.000797s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000780s | 0.000785s | 0.000816s | byte equality observed |
| mp_iota.test | 10 | 0.000791s | 0.000808s | 0.000799s | byte equality observed |
| mp_iota_2.test | 10 | 0.000809s | 0.000824s | 0.000806s | byte equality observed |
| mp_is_list.test | 10 | 0.000789s | 0.000801s | 0.000801s | byte equality observed |
| mp_is_map.test | 10 | 0.000806s | 0.000781s | 0.000801s | byte equality observed |
| mp_is_set.test | 10 | 0.000806s | 0.000818s | 0.000830s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000786s | 0.000771s | 0.000821s | byte equality observed |
| mp_iterate.test | 10 | 0.000781s | 0.000810s | 0.000832s | byte equality observed |
| mp_join.test | 10 | 0.000793s | 0.000818s | 0.000825s | byte equality observed |
| mp_lambda.test | 10 | 0.000816s | 0.000827s | 0.000787s | byte equality observed |
| mp_less.test | 10 | 0.000795s | 0.000804s | 0.000797s | byte equality observed |
| mp_list_c.test | 10 | 0.000807s | 0.000798s | 0.000779s | byte equality observed |
| mp_list_v.test | 10 | 0.000362s | 0.000354s | 0.000767s | byte equality observed |
| mp_map_contains.test | 10 | 0.000785s | 0.000791s | 0.000769s | byte equality observed |
| mp_map_erase.test | 10 | 0.000776s | 0.000784s | 0.000792s | byte equality observed |
| mp_map_find.test | 10 | 0.000794s | 0.000792s | 0.000772s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000778s | 0.000790s | 0.000829s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000819s | 0.000806s | 0.000796s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000798s | 0.000787s | 0.000771s | byte equality observed |
| mp_map_insert.test | 10 | 0.000798s | 0.000823s | 0.000818s | byte equality observed |
| mp_map_keys.test | 10 | 0.000800s | 0.000828s | 0.000769s | byte equality observed |
| mp_map_replace.test | 10 | 0.000815s | 0.000783s | 0.000799s | byte equality observed |
| mp_map_update.test | 10 | 0.000797s | 0.000775s | 0.000834s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000807s | 0.000789s | 0.000805s | byte equality observed |
| mp_max.test | 10 | 0.000799s | 0.000783s | 0.000787s | byte equality observed |
| mp_max_element.test | 10 | 0.000790s | 0.000785s | 0.000831s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000366s | 0.000363s | 0.000771s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000785s | 0.000803s | 0.000773s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000360s | 0.000355s | 0.000759s | byte equality observed |
| mp_min.test | 10 | 0.000810s | 0.000796s | 0.000782s | byte equality observed |
| mp_min_element.test | 10 | 0.000786s | 0.000802s | 0.000791s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000361s | 0.000362s | 0.000805s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000780s | 0.000786s | 0.000806s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000363s | 0.000366s | 0.000794s | byte equality observed |
| mp_none_of.test | 10 | 0.000789s | 0.000800s | 0.000791s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000774s | 0.000787s | 0.000788s | byte equality observed |
| mp_not_fn.test | 10 | 0.000796s | 0.000797s | 0.000823s | byte equality observed |
| mp_nth_element.test | 10 | 0.000801s | 0.000818s | 0.000814s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000798s | 0.000801s | 0.000796s | byte equality observed |
| mp_or.test | 10 | 0.000797s | 0.000797s | 0.000806s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000786s | 0.000794s | 0.000792s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000785s | 0.000793s | 0.000822s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000830s | 0.000788s | 0.000785s | byte equality observed |
| mp_partition.test | 10 | 0.000807s | 0.000790s | 0.000812s | byte equality observed |
| mp_partition_q.test | 10 | 0.000790s | 0.000786s | 0.000803s | byte equality observed |
| mp_plus.test | 10 | 0.000804s | 0.000775s | 0.000787s | byte equality observed |
| mp_pop_back.test | 10 | 0.000816s | 0.000795s | 0.000811s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000364s | 0.000358s | 0.000776s | byte equality observed |
| mp_pop_front.test | 10 | 0.000781s | 0.000796s | 0.000769s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000364s | 0.000353s | 0.000764s | byte equality observed |
| mp_power_set.test | 10 | 0.000803s | 0.000821s | 0.000774s | byte equality observed |
| mp_product.test | 10 | 0.000812s | 0.000779s | 0.000792s | byte equality observed |
| mp_push_back.test | 10 | 0.000788s | 0.000776s | 0.000795s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000364s | 0.000368s | 0.000748s | byte equality observed |
| mp_push_front.test | 10 | 0.000787s | 0.000795s | 0.000791s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000360s | 0.000357s | 0.000776s | byte equality observed |
| mp_quote.test | 10 | 0.000799s | 0.000800s | 0.000777s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000774s | 0.000812s | 0.000783s | byte equality observed |
| mp_remove.test | 10 | 0.000795s | 0.000788s | 0.000796s | byte equality observed |
| mp_remove_if.test | 10 | 0.000793s | 0.000783s | 0.000798s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000784s | 0.000769s | 0.000802s | byte equality observed |
| mp_rename.test | 10 | 0.000810s | 0.000787s | 0.000785s | byte equality observed |
| mp_rename_2.test | 10 | 0.000365s | 0.000366s | 0.000760s | byte equality observed |
| mp_rename_v.test | 10 | 0.000366s | 0.000351s | 0.000791s | byte equality observed |
| mp_repeat.test | 10 | 0.000803s | 0.000781s | 0.000787s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000361s | 0.000360s | 0.000777s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000785s | 0.000805s | 0.000770s | byte equality observed |
| mp_replace.test | 10 | 0.000771s | 0.000819s | 0.000793s | byte equality observed |
| mp_replace_at.test | 10 | 0.000806s | 0.000776s | 0.000819s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000769s | 0.000789s | 0.000802s | byte equality observed |
| mp_replace_front.test | 10 | 0.000783s | 0.000804s | 0.000773s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000357s | 0.000357s | 0.000778s | byte equality observed |
| mp_replace_if.test | 10 | 0.000768s | 0.000792s | 0.000778s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000781s | 0.000786s | 0.000775s | byte equality observed |
| mp_replace_second.test | 10 | 0.000791s | 0.000789s | 0.000765s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000362s | 0.000358s | 0.000767s | byte equality observed |
| mp_replace_third.test | 10 | 0.000784s | 0.000780s | 0.000776s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000363s | 0.000354s | 0.000826s | byte equality observed |
| mp_reverse.test | 10 | 0.000807s | 0.000812s | 0.000784s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000797s | 0.000842s | 0.000777s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000789s | 0.000811s | 0.000817s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000780s | 0.000805s | 0.000812s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000805s | 0.000794s | 0.000797s | byte equality observed |
| mp_same.test | 10 | 0.000794s | 0.000826s | 0.000815s | byte equality observed |
| mp_second.test | 10 | 0.000790s | 0.000806s | 0.000778s | byte equality observed |
| mp_second_2.test | 10 | 0.000366s | 0.000359s | 0.000764s | byte equality observed |
| mp_set_contains.test | 10 | 0.000786s | 0.000800s | 0.000764s | byte equality observed |
| mp_set_difference.test | 10 | 0.000778s | 0.000781s | 0.000813s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000772s | 0.000819s | 0.000781s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000791s | 0.000796s | 0.000819s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000792s | 0.000788s | 0.000801s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000784s | 0.000801s | 0.000815s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000809s | 0.000797s | 0.000821s | byte equality observed |
| mp_set_union.test | 10 | 0.000816s | 0.000800s | 0.000824s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000827s | 0.000783s | 0.000781s | byte equality observed |
| mp_similar.test | 10 | 0.000814s | 0.000801s | 0.000794s | byte equality observed |
| mp_size.test | 10 | 0.000773s | 0.000767s | 0.000787s | byte equality observed |
| mp_size_2.test | 10 | 0.000365s | 0.000365s | 0.000780s | byte equality observed |
| mp_slice.test | 10 | 0.000800s | 0.000815s | 0.000771s | byte equality observed |
| mp_slice_2.test | 10 | 0.000361s | 0.000350s | 0.000748s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000827s | 0.000801s | 0.000779s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000806s | 0.000797s | 0.000788s | byte equality observed |
| mp_sort.test | 10 | 0.000771s | 0.000780s | 0.000816s | byte equality observed |
| mp_sort_q.test | 10 | 0.000805s | 0.000790s | 0.000822s | byte equality observed |
| mp_split.test | 10 | 0.000794s | 0.000799s | 0.000821s | byte equality observed |
| mp_starts_with.test | 10 | 0.000807s | 0.000779s | 0.000805s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000795s | 0.000811s | 0.000804s | byte equality observed |
| mp_take.test | 10 | 0.000811s | 0.000809s | 0.000798s | byte equality observed |
| mp_take_2.test | 10 | 0.000361s | 0.000364s | 0.000779s | byte equality observed |
| mp_third.test | 10 | 0.000788s | 0.000779s | 0.000811s | byte equality observed |
| mp_third_2.test | 10 | 0.000367s | 0.000368s | 0.000810s | byte equality observed |
| mp_transform.test | 10 | 0.000785s | 0.000783s | 0.000767s | byte equality observed |
| mp_transform_2.test | 10 | 0.000781s | 0.000758s | 0.000754s | byte equality observed |
| mp_transform_front.test | 10 | 0.000776s | 0.000779s | 0.000760s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000364s | 0.000365s | 0.000755s | byte equality observed |
| mp_transform_if.test | 10 | 0.000773s | 0.000813s | 0.000819s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000780s | 0.000800s | 0.000819s | byte equality observed |
| mp_transform_q.test | 10 | 0.000814s | 0.000827s | 0.000791s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000799s | 0.000792s | 0.000780s | byte equality observed |
| mp_transform_second.test | 10 | 0.000793s | 0.000789s | 0.000799s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000373s | 0.000363s | 0.000754s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000765s | 0.000783s | 0.000766s | byte equality observed |
| mp_transform_third.test | 10 | 0.000800s | 0.000786s | 0.000789s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000367s | 0.000363s | 0.000763s | byte equality observed |
| mp_unique.test | 10 | 0.000778s | 0.000807s | 0.000770s | byte equality observed |
| mp_unique_if.test | 10 | 0.000803s | 0.000793s | 0.000803s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000783s | 0.000778s | 0.000803s | byte equality observed |
| mp_valid.test | 10 | 0.000781s | 0.000778s | 0.000816s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000798s | 0.000796s | 0.000807s | byte equality observed |
| mp_value.test | 10 | 0.000366s | 0.000364s | 0.000775s | byte equality observed |
| mp_with_index.test | 10 | 0.001094s | 0.001051s | 0.000995s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000361s | 0.000359s | 0.000784s | byte equality observed |
| mpl.test | 10 | 0.000800s | 0.000771s | 0.000781s | byte equality observed |
| mpl_list.test | 10 | 0.000772s | 0.000817s | 0.000782s | byte equality observed |
| mpl_tuple.test | 10 | 0.000787s | 0.000772s | 0.000760s | byte equality observed |
| mpl_version.test | 10 | 0.000786s | 0.000796s | 0.000773s | byte equality observed |
| set_version.test | 10 | 0.000794s | 0.000790s | 0.000764s | byte equality observed |
| tuple_apply.test | 10 | 0.000808s | 0.000780s | 0.000797s | byte equality observed |
| tuple_for_each.test | 10 | 0.000784s | 0.000821s | 0.000821s | byte equality observed |
| tuple_transform.test | 10 | 0.000793s | 0.000798s | 0.000786s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000776s | 0.000795s | 0.000816s | byte equality observed |
| tuple_version.test | 10 | 0.000799s | 0.000788s | 0.000824s | byte equality observed |
| utility_version.test | 10 | 0.000801s | 0.000807s | 0.000784s | byte equality observed |
| version.test | 10 | 0.000810s | 0.000811s | 0.000815s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
