# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030091 | 0.061120 | 0.091084 | — | — | — |
| complex_h.test | COMPILE | 0.118468 | 0.261630 | 0.342437 | — | — | — |
| mp_size.test | RUN | 0.146131 | 0.865651 | 0.466616 | 0.001328 | 0.001246 | 0.001455 |
| mp_size_2.test | RUN | 0.012531 | 0.029857 | 0.042677 | 0.000480 | 0.000463 | 0.001031 |
| mp_empty.test | RUN | 0.141180 | 0.532318 | 0.453808 | 0.001204 | 0.001434 | 0.001308 |
| mp_empty_2.test | RUN | 0.012614 | 0.030966 | 0.041207 | 0.000438 | 0.000549 | 0.001086 |
| mp_assign.test | RUN | 0.156319 | 1.163786 | 0.622204 | 0.000994 | 0.001425 | 0.001021 |
| mp_assign_2.test | RUN | 0.012022 | 0.031453 | 0.038996 | 0.000535 | 0.000584 | 0.001077 |
| mp_clear.test | RUN | 0.134997 | 0.489871 | 0.445277 | 0.001183 | 0.001293 | 0.001157 |
| mp_clear_2.test | RUN | 0.012168 | 0.030787 | 0.044033 | 0.000585 | 0.000570 | 0.001144 |
| mp_front.test | RUN | 0.147229 | 0.781347 | 0.530064 | 0.001131 | 0.001288 | 0.001252 |
| mp_front_2.test | RUN | 0.012672 | 0.030719 | 0.044992 | 0.000425 | 0.000578 | 0.001069 |
| mp_pop_front.test | RUN | 0.148641 | 0.810811 | 0.522280 | 0.001368 | 0.001253 | 0.001167 |
| mp_pop_front_2.test | RUN | 0.011149 | 0.029438 | 0.041301 | 0.000497 | 0.000607 | 0.001228 |
| mp_second.test | RUN | 0.136287 | 0.517334 | 0.487850 | 0.001211 | 0.001480 | 0.001223 |
| mp_second_2.test | RUN | 0.010940 | 0.031576 | 0.043892 | 0.000463 | 0.000522 | 0.001109 |
| mp_third.test | RUN | 0.135030 | 0.483779 | 0.467330 | 0.001201 | 0.001287 | 0.001102 |
| mp_third_2.test | RUN | 0.011341 | 0.030342 | 0.042731 | 0.000505 | 0.000559 | 0.001103 |
| mp_push_front.test | RUN | 0.175248 | 1.764090 | 0.838402 | 0.001379 | 0.001287 | 0.001130 |
| mp_push_front_2.test | RUN | 0.012555 | 0.030290 | 0.042499 | 0.000503 | 0.000575 | 0.001150 |
| mp_push_back.test | RUN | 0.187694 | 1.771721 | 0.845624 | 0.001180 | 0.001249 | 0.001114 |
| mp_push_back_2.test | RUN | 0.012146 | 0.031046 | 0.044116 | 0.000474 | 0.000514 | 0.001079 |
| mp_rename.test | RUN | 0.167212 | 1.611333 | 0.722326 | 0.000923 | 0.001440 | 0.001233 |
| mp_rename_2.test | RUN | 0.012694 | 0.031168 | 0.042907 | 0.000409 | 0.000557 | 0.001024 |
| mp_append.test | RUN | 0.182020 | 1.836811 | 0.799174 | 0.001320 | 0.001470 | 0.001078 |
| mp_append_2.test | RUN | 0.432319 | 4.146581 | 1.089090 | 0.001163 | 0.001316 | 0.001059 |
| mp_append_3.test | RUN | 0.010855 | 0.030450 | 0.041787 | 0.000487 | 0.000537 | 0.001071 |
| mp_append_sf.test | RUN | 0.122440 | 0.434425 | 0.421146 | 0.001188 | 0.001268 | 0.001010 |
| mp_replace_front.test | RUN | 0.160706 | 1.294023 | 0.639007 | 0.001304 | 0.001416 | 0.001020 |
| mp_replace_front_2.test | RUN | 0.012301 | 0.030283 | 0.041793 | 0.000499 | 0.000487 | 0.001025 |
| mp_replace_second.test | RUN | 0.156257 | 0.835416 | 0.584020 | 0.001216 | 0.001307 | 0.001184 |
| mp_replace_second_2.test | RUN | 0.012216 | 0.030033 | 0.041949 | 0.000416 | 0.000623 | 0.001002 |
| mp_replace_third.test | RUN | 0.146615 | 0.680669 | 0.542917 | 0.001244 | 0.001307 | 0.001169 |
| mp_replace_third_2.test | RUN | 0.012326 | 0.031478 | 0.039647 | 0.000449 | 0.000497 | 0.001020 |
| mp_apply_q.test | RUN | 0.170055 | 1.611191 | 0.711741 | 0.001195 | 0.001324 | 0.001189 |
| mp_apply_q_sf.test | RUN | 0.135709 | 0.450003 | 0.432874 | 0.001201 | 0.001351 | 0.001167 |
| mp_is_list.test | RUN | 0.143853 | 0.539224 | 0.453070 | 0.001343 | 0.001250 | 0.001072 |
| mp_list_c.test | RUN | 0.147209 | 0.652912 | 0.516046 | 0.001227 | 0.001467 | 0.001112 |
| mp_transform_front.test | RUN | 0.155034 | 1.300756 | 0.619605 | 0.001161 | 0.001398 | 0.001134 |
| mp_transform_front_2.test | RUN | 0.012196 | 0.030919 | 0.043410 | 0.000352 | 0.000652 | 0.001163 |
| mp_transform_second.test | RUN | 0.151735 | 1.123225 | 0.573380 | 0.001222 | 0.001390 | 0.001023 |
| mp_transform_second_2.test | RUN | 0.012405 | 0.030847 | 0.044760 | 0.000522 | 0.000513 | 0.001135 |
| mp_transform_third.test | RUN | 0.141759 | 0.850639 | 0.512588 | 0.001250 | 0.001313 | 0.001079 |
| mp_transform_third_2.test | RUN | 0.011986 | 0.031271 | 0.044039 | 0.000491 | 0.000461 | 0.000981 |
| mp_list_v.test | RUN | 0.011924 | 0.030721 | 0.038194 | 0.000467 | 0.000517 | 0.001021 |
| mp_rename_v.test | RUN | 0.012626 | 0.030297 | 0.037178 | 0.000493 | 0.000565 | 0.001007 |
| mp_is_value_list.test | RUN | 0.129818 | 0.329819 | 0.415831 | 0.001389 | 0.001404 | 0.001120 |
| mp_transform.test | RUN | 0.357391 | 2.782529 | 1.355211 | 0.001376 | 0.001343 | 0.001155 |
| mp_transform_2.test | RUN | 0.128759 | 0.294787 | 0.389799 | 0.001235 | 0.001466 | 0.001131 |
| mp_transform_q.test | RUN | 0.343629 | 2.641082 | 1.315037 | 0.001227 | 0.001212 | 0.001193 |
| mp_transform_q_2.test | RUN | 0.320566 | 0.828257 | 1.669680 | 0.001222 | 0.001269 | 0.001290 |
| mp_transform_sf.test | RUN | 0.140612 | 0.455584 | 0.464410 | 0.001144 | 0.001252 | 0.001068 |
| mp_transform_if.test | RUN | 0.175693 | 1.309167 | 0.705483 | 0.001358 | 0.001192 | 0.001219 |
| mp_transform_if_q.test | RUN | 0.171670 | 1.310091 | 0.716874 | 0.001245 | 0.001186 | 0.001107 |
| mp_filter.test | RUN | 0.156015 | 0.771483 | 0.527954 | 0.000906 | 0.001363 | 0.001071 |
| mp_fill.test | RUN | 0.152362 | 0.582271 | 0.504189 | 0.001248 | 0.001348 | 0.001139 |
| mp_fill_2.test | RUN | 0.021084 | 0.047831 | 0.070111 | 0.000486 | 0.000503 | 0.001137 |
| mp_count.test | RUN | 0.295026 | 1.390408 | 0.776347 | 0.001003 | 0.001240 | 0.001099 |
| mp_count_if.test | RUN | 0.303945 | 1.410705 | 0.859339 | 0.001002 | 0.001303 | 0.001092 |
| mp_count_if_q.test | RUN | 0.148465 | 0.922728 | 0.492348 | 0.001201 | 0.001289 | 0.001126 |
| mp_contains.test | RUN | 0.140096 | 0.550354 | 0.456619 | 0.001137 | 0.001376 | 0.001033 |
| mp_starts_with.test | RUN | 0.145452 | 0.547604 | 0.479160 | 0.001264 | 0.001323 | 0.001096 |
| mp_starts_with_sf.test | RUN | 0.142832 | 0.456935 | 0.439921 | 0.001244 | 0.001274 | 0.001113 |
| mp_repeat.test | RUN | 0.196003 | 2.324129 | 0.906226 | 0.001177 | 0.000948 | 0.001114 |
| mp_repeat_2.test | RUN | 0.022343 | 0.047944 | 0.070011 | 0.000434 | 0.000576 | 0.001154 |
| mp_repeat_3.test | RUN | 0.180382 | 0.291980 | 0.439432 | 0.001404 | 0.001276 | 0.001143 |
| mp_product.test | RUN | 0.166587 | 1.398235 | 0.634406 | 0.001215 | 0.001402 | 0.001027 |
| mp_drop.test | RUN | 0.177812 | 1.758572 | 0.759869 | 0.001294 | 0.001365 | 0.001116 |
| mp_drop_2.test | RUN | 0.022184 | 0.048180 | 0.073796 | 0.000483 | 0.000504 | 0.001082 |
| mp_iota.test | RUN | 0.173251 | 1.458926 | 0.670734 | 0.001136 | 0.001175 | 0.001086 |
| mp_iota_2.test | RUN | 0.185855 | 1.780768 | 0.749696 | 0.001193 | 0.001425 | 0.001172 |
| mp_at.test | RUN | 0.154594 | 0.762618 | 0.531990 | 0.001091 | 0.001268 | 0.001046 |
| mp_at_2.test | RUN | 0.021478 | 0.048644 | 0.071562 | 0.000588 | 0.000531 | 0.001055 |
| mp_at_sf.test | RUN | 0.142052 | 0.464841 | 0.457332 | 0.001161 | 0.001421 | 0.001053 |
| mp_take.test | RUN | 0.236718 | 2.284546 | 0.917413 | 0.001332 | 0.001388 | 0.001167 |
| mp_take_2.test | RUN | 0.021853 | 0.046260 | 0.068423 | 0.000504 | 0.000519 | 0.000982 |
| mp_slice.test | RUN | 0.309208 | 2.333929 | 1.170985 | 0.001314 | 0.001353 | 0.001091 |
| mp_slice_2.test | RUN | 0.021418 | 0.047982 | 0.067033 | 0.000504 | 0.000514 | 0.000990 |
| mp_replace.test | RUN | 0.174610 | 1.183398 | 0.731309 | 0.001103 | 0.001290 | 0.001301 |
| mp_replace_if.test | RUN | 0.168169 | 1.037769 | 0.679961 | 0.001164 | 0.001282 | 0.001101 |
| mp_replace_if_q.test | RUN | 0.168472 | 1.040923 | 0.683441 | 0.001233 | 0.001352 | 0.001168 |
| mp_copy_if.test | RUN | 0.172675 | 1.457684 | 0.642688 | 0.001305 | 0.001402 | 0.001189 |
| mp_copy_if_q.test | RUN | 0.172323 | 1.459430 | 0.643971 | 0.001189 | 0.001260 | 0.001101 |
| mp_remove.test | RUN | 0.168442 | 0.988800 | 0.664228 | 0.001430 | 0.001341 | 0.001134 |
| mp_remove_if.test | RUN | 0.175644 | 1.560988 | 0.685099 | 0.001264 | 0.001432 | 0.001124 |
| mp_remove_if_q.test | RUN | 0.177693 | 1.547713 | 0.683275 | 0.001151 | 0.001436 | 0.001133 |
| mp_partition.test | RUN | 0.173330 | 1.455672 | 0.736141 | 0.001236 | 0.001215 | 0.001067 |
| mp_partition_q.test | RUN | 0.176960 | 1.454143 | 0.744737 | 0.001306 | 0.001355 | 0.000961 |
| mp_sort.test | RUN | 0.167980 | 1.032005 | 0.628812 | 0.001246 | 0.001215 | 0.001212 |
| mp_sort_q.test | RUN | 0.165779 | 1.028398 | 0.637552 | 0.001447 | 0.001170 | 0.001182 |
| mp_find.test | RUN | 0.159945 | 1.106301 | 0.553366 | 0.001177 | 0.001194 | 0.001042 |
| mp_find_if.test | RUN | 0.155141 | 1.014977 | 0.517318 | 0.001231 | 0.001371 | 0.001084 |
| mp_find_if_q.test | RUN | 0.169263 | 1.127311 | 0.651478 | 0.001189 | 0.001319 | 0.001207 |
| mp_reverse.test | RUN | 0.350594 | 3.048812 | 1.287740 | 0.001201 | 0.001314 | 0.001200 |
| mp_fold.test | RUN | 0.624238 | 2.346110 | 3.296517 | 0.001260 | 0.001225 | 0.001195 |
| mp_fold_q.test | RUN | 0.162984 | 1.011541 | 0.605152 | 0.001253 | 0.001242 | 0.001196 |
| mp_fold_q_sf.test | RUN | 0.145648 | 0.458726 | 0.461920 | 0.001378 | 0.001178 | 0.001209 |
| mp_reverse_fold.test | RUN | 0.310711 | 2.267270 | 0.911237 | 0.001177 | 0.001350 | 0.001277 |
| mp_reverse_fold_q.test | RUN | 0.164903 | 1.227949 | 0.661547 | 0.001152 | 0.001315 | 0.001166 |
| mp_unique.test | RUN | 0.160816 | 1.117000 | 0.637449 | 0.000999 | 0.001418 | 0.001265 |
| mp_unique_if.test | RUN | 0.324265 | 2.364222 | 1.019953 | 0.001328 | 0.001217 | 0.001277 |
| mp_unique_if_q.test | RUN | 0.268391 | 2.343860 | 0.836370 | 0.001234 | 0.001358 | 0.001293 |
| mp_all_of.test | RUN | 0.423997 | 1.273354 | 1.073884 | 0.001218 | 0.001176 | 0.001127 |
| mp_all_of_q.test | RUN | 0.143987 | 0.548085 | 0.473400 | 0.001188 | 0.001458 | 0.001143 |
| mp_any_of.test | RUN | 0.413778 | 1.340419 | 1.052976 | 0.001246 | 0.001254 | 0.001180 |
| mp_any_of_q.test | RUN | 0.143395 | 0.548307 | 0.449748 | 0.001320 | 0.001312 | 0.001329 |
| mp_none_of.test | RUN | 0.424220 | 1.317142 | 1.062440 | 0.001316 | 0.001410 | 0.001215 |
| mp_none_of_q.test | RUN | 0.139467 | 0.544195 | 0.450509 | 0.001328 | 0.001509 | 0.001128 |
| mp_replace_at.test | RUN | 0.175462 | 1.114939 | 0.730983 | 0.001286 | 0.001391 | 0.001261 |
| mp_replace_at_c.test | RUN | 0.177751 | 1.133990 | 0.742944 | 0.001156 | 0.001243 | 0.000898 |
| mp_for_each.test | RUN | 0.173613 | 0.736929 | 0.736436 | 0.001102 | 0.001073 | 0.001092 |
| mp_insert.test | RUN | 0.295031 | 2.302887 | 1.091798 | 0.001482 | 0.001473 | 0.001157 |
| mp_insert_2.test | RUN | 0.022196 | 0.047865 | 0.071738 | 0.000486 | 0.000377 | 0.001323 |
| mp_erase.test | RUN | 0.322034 | 2.468822 | 1.260605 | 0.001434 | 0.001426 | 0.001086 |
| mp_erase_2.test | RUN | 0.021341 | 0.045358 | 0.071194 | 0.000551 | 0.000538 | 0.001128 |
| mp_with_index.test | RUN | 0.419137 | 4.920373 | 2.676662 | 0.001586 | 0.001782 | 0.001486 |
| mp_with_index_cx.test | RUN | 0.002510 | 0.014827 | 0.022232 | 0.000539 | 0.000563 | 0.001132 |
| mp_from_sequence.test | RUN | 0.174362 | 1.273913 | 0.693466 | 0.001320 | 0.001275 | 0.001236 |
| mp_from_sequence_2.test | RUN | 0.183418 | 1.506689 | 0.762396 | 0.001090 | 0.001242 | 0.001148 |
| mp_from_sequence_3.test | RUN | 0.154222 | 0.650221 | 0.526437 | 0.001260 | 0.001182 | 0.001148 |
| mp_min_element.test | RUN | 0.147883 | 0.594764 | 0.493315 | 0.001199 | 0.001249 | 0.001218 |
| mp_min_element_2.test | RUN | 0.021485 | 0.046234 | 0.072134 | 0.000491 | 0.000538 | 0.001114 |
| mp_min_element_q.test | RUN | 0.149297 | 0.599252 | 0.485700 | 0.001241 | 0.001282 | 0.001117 |
| mp_min_element_q_2.test | RUN | 0.020990 | 0.047612 | 0.071491 | 0.000452 | 0.000519 | 0.001194 |
| mp_max_element.test | RUN | 0.148355 | 0.595532 | 0.484131 | 0.001200 | 0.001284 | 0.001153 |
| mp_max_element_2.test | RUN | 0.021854 | 0.046878 | 0.072630 | 0.000500 | 0.000405 | 0.001119 |
| mp_max_element_q.test | RUN | 0.146648 | 0.600580 | 0.489970 | 0.001242 | 0.001370 | 0.001305 |
| mp_max_element_q_2.test | RUN | 0.021601 | 0.045530 | 0.068858 | 0.000495 | 0.000459 | 0.001050 |
| mp_nth_element.test | RUN | 0.164204 | 0.858061 | 0.616966 | 0.001308 | 0.001322 | 0.001260 |
| mp_nth_element_q.test | RUN | 0.158234 | 0.841919 | 0.613419 | 0.001095 | 0.001213 | 0.001115 |
| mp_back.test | RUN | 0.156959 | 0.704493 | 0.563617 | 0.001149 | 0.001112 | 0.001187 |
| mp_back_2.test | RUN | 0.017480 | 0.048367 | 0.074792 | 0.000481 | 0.000536 | 0.001181 |
| mp_pop_back.test | RUN | 0.483873 | 4.690831 | 1.249220 | 0.001192 | 0.001330 | 0.001244 |
| mp_pop_back_2.test | RUN | 0.022666 | 0.047789 | 0.070451 | 0.000496 | 0.000447 | 0.001085 |
| mp_flatten.test | RUN | 0.186860 | 1.629660 | 0.820644 | 0.001120 | 0.001363 | 0.001287 |
| mp_rotate_left.test | RUN | 0.185702 | 1.781493 | 0.807434 | 0.001144 | 0.001266 | 0.001082 |
| mp_rotate_right.test | RUN | 0.189978 | 1.767434 | 0.819575 | 0.001297 | 0.001290 | 0.001141 |
| mp_power_set.test | RUN | 0.185410 | 1.694599 | 0.820636 | 0.001199 | 0.001343 | 0.001199 |
| mp_partial_sum.test | RUN | 0.269209 | 2.291115 | 0.928359 | 0.001247 | 0.001304 | 0.001184 |
| mp_iterate.test | RUN | 0.160310 | 0.671623 | 0.639696 | 0.001246 | 0.001256 | 0.001165 |
| mp_pairwise_fold.test | RUN | 0.189416 | 1.566380 | 0.842434 | 0.001090 | 0.001210 | 0.001227 |
| mp_pairwise_fold_q.test | RUN | 0.138913 | 0.453982 | 0.460647 | 0.001170 | 0.001271 | 0.001124 |
| mp_sliding_fold.test | RUN | 0.399524 | 3.032207 | 1.565152 | 0.001239 | 0.001198 | 0.001061 |
| mp_sliding_fold_q.test | RUN | 0.391070 | 3.006753 | 1.549708 | 0.001141 | 0.001126 | 0.001231 |
| mp_intersperse.test | RUN | 0.172662 | 1.104885 | 0.723748 | 0.001224 | 0.001351 | 0.001362 |
| mp_split.test | RUN | 0.275060 | 2.167789 | 1.018217 | 0.001255 | 0.001328 | 0.001134 |
| mp_join.test | RUN | 0.195258 | 1.819570 | 0.910967 | 0.001200 | 0.001427 | 0.001165 |
| integral.test | RUN | 0.148603 | 0.787629 | 0.535892 | 0.001128 | 0.001081 | 0.001239 |
| mp_value.test | RUN | 0.009193 | 0.025249 | 0.036753 | 0.000513 | 0.000478 | 0.001186 |
| mp_identity.test | RUN | 0.141001 | 0.722827 | 0.512864 | 0.001155 | 0.001160 | 0.001133 |
| mp_inherit.test | RUN | 0.141683 | 0.511385 | 0.483694 | 0.001170 | 0.001240 | 0.001240 |
| mp_if.test | RUN | 0.138925 | 0.581285 | 0.476630 | 0.001161 | 0.001153 | 0.001139 |
| mp_if_sf.test | RUN | 0.131289 | 0.431690 | 0.432535 | 0.001020 | 0.001147 | 0.001141 |
| mp_eval_if.test | RUN | 0.143586 | 0.625642 | 0.493755 | 0.001182 | 0.001068 | 0.001111 |
| mp_eval_if_sf.test | RUN | 0.129169 | 0.437701 | 0.431400 | 0.001163 | 0.001306 | 0.001160 |
| mp_valid.test | RUN | 0.134381 | 0.450590 | 0.442966 | 0.001266 | 0.001211 | 0.001211 |
| mp_defer.test | RUN | 0.140081 | 0.760527 | 0.539665 | 0.001176 | 0.001221 | 0.001319 |
| mp_quote.test | RUN | 0.150399 | 0.781920 | 0.542485 | 0.001238 | 0.001307 | 0.001183 |
| mp_invoke_q.test | RUN | 0.160197 | 1.009032 | 0.603480 | 0.001176 | 0.001332 | 0.001287 |
| mp_invoke_q_sf.test | RUN | 0.132200 | 0.443718 | 0.433877 | 0.001376 | 0.001337 | 0.001274 |
| mp_quote_trait.test | RUN | 0.149249 | 0.857799 | 0.535238 | 0.001147 | 0.001225 | 0.001222 |
| mp_cond.test | RUN | 0.142209 | 0.516932 | 0.456513 | 0.001137 | 0.001357 | 0.001208 |
| mp_cond_sf.test | RUN | 0.134833 | 0.440835 | 0.442444 | 0.001195 | 0.001457 | 0.001213 |
| mp_not_fn.test | RUN | 0.136974 | 0.436694 | 0.423473 | 0.001334 | 0.001296 | 0.001352 |
| mp_eval_if_not.test | RUN | 0.139435 | 0.636512 | 0.491329 | 0.001179 | 0.001240 | 0.001128 |
| mp_eval_or.test | RUN | 0.135793 | 0.333660 | 0.458010 | 0.001171 | 0.001176 | 0.001246 |
| mp_compose.test | RUN | 0.158939 | 1.038698 | 0.582227 | 0.001174 | 0.001256 | 0.001038 |
| mp_valid_and_true.test | RUN | 0.136842 | 0.530556 | 0.456550 | 0.001226 | 0.001203 | 0.001138 |
| mp_compose_sf.test | COMPILE | 0.032107 | 0.060604 | 0.107044 | — | — | — |
| integer_sequence.test | RUN | 0.167147 | 1.038237 | 0.677244 | 0.001119 | 0.001225 | 0.001099 |
| tuple_for_each.test | RUN | 0.137812 | 0.373093 | 0.461623 | 0.001223 | 0.001314 | 0.001305 |
| tuple_for_each_cx.test | COMPILE | 0.023730 | 0.053573 | 0.079884 | — | — | — |
| tuple_apply.test | RUN | 0.138951 | 0.371064 | 0.481103 | 0.001185 | 0.001284 | 0.001144 |
| tuple_apply_cx.test | COMPILE | 0.038890 | 0.069714 | 0.112977 | — | — | — |
| construct_from_tuple.test | RUN | 0.140528 | 0.395519 | 0.470715 | 0.001284 | 0.001265 | 0.001266 |
| construct_from_tuple_cx.test | COMPILE | 0.037611 | 0.074686 | 0.111794 | — | — | — |
| tuple_transform.test | RUN | 0.220057 | 0.814143 | 0.928660 | 0.001187 | 0.001160 | 0.001145 |
| tuple_transform_2.test | RUN | 0.193125 | 0.591186 | 0.827142 | 0.001169 | 0.001187 | 0.001212 |
| tuple_transform_cx.test | COMPILE | 0.032986 | 0.073676 | 0.106378 | — | — | — |
| mp_set_contains.test | RUN | 0.145057 | 0.541409 | 0.476773 | 0.001215 | 0.001196 | 0.001161 |
| mp_set_push_back.test | RUN | 0.185896 | 1.685996 | 0.837105 | 0.001302 | 0.001350 | 0.001174 |
| mp_set_push_front.test | RUN | 0.261665 | 2.015355 | 0.949462 | 0.001208 | 0.001283 | 0.001272 |
| mp_is_set.test | RUN | 0.143817 | 0.539553 | 0.475103 | 0.001170 | 0.001377 | 0.001319 |
| mp_set_union.test | RUN | 0.179250 | 1.427354 | 0.797657 | 0.001340 | 0.001259 | 0.001095 |
| mp_set_union_sf.test | RUN | 0.138264 | 0.428611 | 0.441673 | 0.001071 | 0.001222 | 0.001375 |
| mp_set_difference.test | RUN | 0.162575 | 1.121578 | 0.672232 | 0.001538 | 0.001191 | 0.001202 |
| mp_set_difference_sf.test | RUN | 0.136346 | 0.431516 | 0.442742 | 0.001239 | 0.001202 | 0.001456 |
| mp_set_intersection.test | RUN | 0.159774 | 1.104896 | 0.652124 | 0.001201 | 0.001266 | 0.001275 |
| mp_set_intersection_sf.test | RUN | 0.134940 | 0.430519 | 0.441709 | 0.001141 | 0.001268 | 0.001204 |
| mp_all.test | RUN | 0.141262 | 0.532243 | 0.477897 | 0.001328 | 0.001327 | 0.001307 |
| mp_all_2.test | RUN | 0.418901 | 1.147308 | 1.070025 | 0.001209 | 0.001315 | 0.001215 |
| mp_and.test | RUN | 0.141736 | 0.531832 | 0.459213 | 0.001199 | 0.001279 | 0.001106 |
| mp_any.test | RUN | 0.141999 | 0.519500 | 0.483823 | 0.001173 | 0.001190 | 0.001186 |
| mp_any_2.test | RUN | 0.423124 | 1.135553 | 1.054030 | 0.001485 | 0.001194 | 0.001085 |
| mp_or.test | RUN | 0.142462 | 0.524834 | 0.461584 | 0.001197 | 0.001166 | 0.001132 |
| mp_same.test | RUN | 0.289219 | 0.890304 | 0.705947 | 0.001225 | 0.001340 | 0.001216 |
| mp_plus.test | RUN | 0.143370 | 0.641013 | 0.548834 | 0.001252 | 0.001287 | 0.001339 |
| mp_less.test | RUN | 0.140276 | 0.544981 | 0.482239 | 0.001192 | 0.001170 | 0.001192 |
| mp_min.test | RUN | 0.137871 | 0.484273 | 0.459964 | 0.001322 | 0.001346 | 0.001173 |
| mp_max.test | RUN | 0.140062 | 0.542743 | 0.469697 | 0.001127 | 0.001179 | 0.001027 |
| mp_similar.test | RUN | 0.137432 | 0.533030 | 0.473098 | 0.001096 | 0.001138 | 0.001273 |
| mp_map_find.test | RUN | 0.156962 | 0.987791 | 0.631870 | 0.001352 | 0.001227 | 0.001258 |
| mp_map_find_2.test | RUN | 0.148348 | 0.376715 | 0.539540 | 0.001244 | 0.001271 | 0.001048 |
| mp_map_find_3.test | RUN | 0.150798 | 0.376169 | 0.532246 | 0.001122 | 0.001222 | 0.001029 |
| mp_map_find_4.test | RUN | 0.145283 | 0.353938 | 0.486309 | 0.001132 | 0.001236 | 0.001364 |
| mp_map_contains.test | RUN | 0.146592 | 0.538525 | 0.492480 | 0.001287 | 0.001356 | 0.001158 |
| mp_map_insert.test | RUN | 0.189249 | 1.881668 | 0.898395 | 0.001159 | 0.001326 | 0.001172 |
| mp_map_replace.test | RUN | 0.278950 | 2.142782 | 1.033261 | 0.001254 | 0.001231 | 0.001124 |
| mp_map_erase.test | RUN | 0.187634 | 1.597953 | 0.863017 | 0.001217 | 0.001390 | 0.001048 |
| mp_map_update.test | RUN | 0.167046 | 1.017883 | 0.661226 | 0.001239 | 0.001215 | 0.001079 |
| mp_map_update_q.test | RUN | 0.167218 | 1.032741 | 0.652688 | 0.001216 | 0.001308 | 0.001160 |
| mp_map_keys.test | RUN | 0.161088 | 0.916280 | 0.636214 | 0.001230 | 0.001189 | 0.001139 |
| mp_is_map.test | RUN | 0.149205 | 0.546310 | 0.503734 | 0.001223 | 0.001253 | 0.001159 |
| mp_bind.test | RUN | 0.180519 | 1.661533 | 0.763622 | 0.001141 | 0.001392 | 0.001180 |
| mp_bind_q.test | RUN | 0.160780 | 1.025207 | 0.615501 | 0.001353 | 0.001374 | 0.001109 |
| mp_bind_front.test | RUN | 0.160344 | 1.122304 | 0.596466 | 0.001330 | 0.001219 | 0.001180 |
| mp_bind_back.test | RUN | 0.158971 | 1.129885 | 0.597566 | 0.001150 | 0.001257 | 0.001177 |
| mp_lambda.test | RUN | 0.394444 | 3.399590 | 1.611743 | 0.001197 | 0.000956 | 0.001171 |
| mpl.test | RUN | 0.333112 | 0.862159 | 1.276173 | 0.001111 | 0.001153 | 0.001210 |
| mpl_list.test | RUN | 0.178785 | 0.669038 | 0.579367 | 0.001374 | 0.001294 | 0.001150 |
| mpl_tuple.test | RUN | 0.179719 | 0.659031 | 0.580547 | 0.001098 | 0.001333 | 0.001116 |
| version.test | RUN | 0.089812 | 0.235411 | 0.291192 | 0.001193 | 0.001294 | 0.001141 |
| mp11_version.test | RUN | 0.109376 | 0.265562 | 0.342391 | 0.001360 | 0.001287 | 0.001371 |
| list_version.test | RUN | 0.092821 | 0.241637 | 0.303934 | 0.001136 | 0.001138 | 0.001212 |
| algorithm_version.test | RUN | 0.101739 | 0.255783 | 0.325020 | 0.001144 | 0.001264 | 0.001130 |
| integral_version.test | RUN | 0.094362 | 0.234346 | 0.293301 | 0.001387 | 0.001261 | 0.001169 |
| utility_version.test | RUN | 0.090929 | 0.237050 | 0.296823 | 0.001280 | 0.001125 | 0.001034 |
| function_version.test | RUN | 0.094631 | 0.241045 | 0.303642 | 0.001188 | 0.001293 | 0.001126 |
| map_version.test | RUN | 0.105232 | 0.253790 | 0.323434 | 0.001186 | 0.001263 | 0.001113 |
| set_version.test | RUN | 0.095139 | 0.238657 | 0.301009 | 0.001321 | 0.001146 | 0.001131 |
| bind_version.test | RUN | 0.103482 | 0.253525 | 0.317696 | 0.001166 | 0.001291 | 0.001101 |
| integer_sequence_version.test | RUN | 0.089272 | 0.235463 | 0.225639 | 0.001211 | 0.001294 | 0.000849 |
| tuple_version.test | RUN | 0.103105 | 0.253862 | 0.315856 | 0.000879 | 0.000846 | 0.000837 |
| mpl_version.test | RUN | 0.076772 | 0.188718 | 0.292088 | 0.000879 | 0.000945 | 0.000774 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.006×, 0.997× | 0.999× |
| clang | 1.095× | 1.096×, 1.095× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000749s | 0.000745s | 0.000728s | byte equality observed |
| bind_version.test | 10 | 0.000739s | 0.000738s | 0.000746s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000756s | 0.000747s | 0.000742s | byte equality observed |
| function_version.test | 10 | 0.000747s | 0.000737s | 0.000737s | byte equality observed |
| integer_sequence.test | 10 | 0.000747s | 0.000748s | 0.000745s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000747s | 0.000738s | 0.000736s | byte equality observed |
| integral.test | 10 | 0.000750s | 0.000761s | 0.000724s | byte equality observed |
| integral_version.test | 10 | 0.000741s | 0.000733s | 0.000738s | byte equality observed |
| list_version.test | 10 | 0.000743s | 0.000738s | 0.000738s | byte equality observed |
| map_version.test | 10 | 0.000740s | 0.000740s | 0.000740s | byte equality observed |
| mp11_version.test | 10 | 0.000748s | 0.000711s | 0.000739s | byte equality observed |
| mp_all.test | 10 | 0.000749s | 0.000755s | 0.000794s | byte equality observed |
| mp_all_2.test | 10 | 0.000748s | 0.000752s | 0.000828s | byte equality observed |
| mp_all_of.test | 10 | 0.000746s | 0.000758s | 0.000804s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000749s | 0.000752s | 0.000795s | byte equality observed |
| mp_and.test | 10 | 0.000730s | 0.000759s | 0.000788s | byte equality observed |
| mp_any.test | 10 | 0.000749s | 0.000750s | 0.000806s | byte equality observed |
| mp_any_2.test | 10 | 0.000735s | 0.000751s | 0.000835s | byte equality observed |
| mp_any_of.test | 10 | 0.000747s | 0.000747s | 0.000848s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000745s | 0.000751s | 0.000826s | byte equality observed |
| mp_append.test | 10 | 0.000732s | 0.000765s | 0.000811s | byte equality observed |
| mp_append_2.test | 10 | 0.000753s | 0.000735s | 0.000809s | byte equality observed |
| mp_append_3.test | 10 | 0.000348s | 0.000343s | 0.000782s | byte equality observed |
| mp_append_sf.test | 10 | 0.000734s | 0.000754s | 0.000789s | byte equality observed |
| mp_apply_q.test | 10 | 0.000754s | 0.000752s | 0.000801s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000737s | 0.000758s | 0.000805s | byte equality observed |
| mp_assign.test | 10 | 0.000743s | 0.000737s | 0.000833s | byte equality observed |
| mp_assign_2.test | 10 | 0.000367s | 0.000355s | 0.000818s | byte equality observed |
| mp_at.test | 10 | 0.000807s | 0.000760s | 0.000791s | byte equality observed |
| mp_at_2.test | 10 | 0.000372s | 0.000361s | 0.000767s | byte equality observed |
| mp_at_sf.test | 10 | 0.000797s | 0.000814s | 0.000807s | byte equality observed |
| mp_back.test | 10 | 0.000804s | 0.000838s | 0.000793s | byte equality observed |
| mp_back_2.test | 10 | 0.000370s | 0.000373s | 0.000790s | byte equality observed |
| mp_bind.test | 10 | 0.000799s | 0.000820s | 0.000785s | byte equality observed |
| mp_bind_back.test | 10 | 0.000813s | 0.000815s | 0.000799s | byte equality observed |
| mp_bind_front.test | 10 | 0.000831s | 0.000827s | 0.000809s | byte equality observed |
| mp_bind_q.test | 10 | 0.000834s | 0.000801s | 0.000840s | byte equality observed |
| mp_clear.test | 10 | 0.000811s | 0.000812s | 0.000806s | byte equality observed |
| mp_clear_2.test | 10 | 0.000372s | 0.000367s | 0.000788s | byte equality observed |
| mp_compose.test | 10 | 0.000819s | 0.000812s | 0.000786s | byte equality observed |
| mp_cond.test | 10 | 0.000818s | 0.000805s | 0.000786s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000817s | 0.000833s | 0.000829s | byte equality observed |
| mp_contains.test | 10 | 0.000819s | 0.000821s | 0.000827s | byte equality observed |
| mp_copy_if.test | 10 | 0.000821s | 0.000826s | 0.000816s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000816s | 0.000849s | 0.000844s | byte equality observed |
| mp_count.test | 10 | 0.000794s | 0.000841s | 0.000804s | byte equality observed |
| mp_count_if.test | 10 | 0.000804s | 0.000814s | 0.000814s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000806s | 0.000807s | 0.000812s | byte equality observed |
| mp_defer.test | 10 | 0.000817s | 0.000830s | 0.000830s | byte equality observed |
| mp_drop.test | 10 | 0.000805s | 0.000826s | 0.000814s | byte equality observed |
| mp_drop_2.test | 10 | 0.000373s | 0.000373s | 0.000773s | byte equality observed |
| mp_empty.test | 10 | 0.000796s | 0.000809s | 0.000776s | byte equality observed |
| mp_empty_2.test | 10 | 0.000374s | 0.000376s | 0.000784s | byte equality observed |
| mp_erase.test | 10 | 0.000806s | 0.000814s | 0.000790s | byte equality observed |
| mp_erase_2.test | 10 | 0.000371s | 0.000379s | 0.000795s | byte equality observed |
| mp_eval_if.test | 10 | 0.000827s | 0.000837s | 0.000807s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000809s | 0.000813s | 0.000825s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000806s | 0.000803s | 0.000780s | byte equality observed |
| mp_eval_or.test | 10 | 0.000803s | 0.000819s | 0.000799s | byte equality observed |
| mp_fill.test | 10 | 0.000811s | 0.000815s | 0.000811s | byte equality observed |
| mp_fill_2.test | 10 | 0.000370s | 0.000374s | 0.000771s | byte equality observed |
| mp_filter.test | 10 | 0.000817s | 0.000827s | 0.000786s | byte equality observed |
| mp_find.test | 10 | 0.000824s | 0.000837s | 0.000791s | byte equality observed |
| mp_find_if.test | 10 | 0.000827s | 0.000826s | 0.000778s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000831s | 0.000846s | 0.000798s | byte equality observed |
| mp_flatten.test | 10 | 0.000827s | 0.000817s | 0.000786s | byte equality observed |
| mp_fold.test | 10 | 0.000870s | 0.000810s | 0.000811s | byte equality observed |
| mp_fold_q.test | 10 | 0.000830s | 0.000832s | 0.000826s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000828s | 0.000841s | 0.000844s | byte equality observed |
| mp_for_each.test | 10 | 0.000800s | 0.000786s | 0.000798s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000831s | 0.000786s | 0.000785s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000833s | 0.000836s | 0.000809s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000802s | 0.000829s | 0.000813s | byte equality observed |
| mp_front.test | 10 | 0.000802s | 0.000830s | 0.000797s | byte equality observed |
| mp_front_2.test | 10 | 0.000366s | 0.000362s | 0.000786s | byte equality observed |
| mp_identity.test | 10 | 0.000822s | 0.000820s | 0.000792s | byte equality observed |
| mp_if.test | 10 | 0.000834s | 0.000803s | 0.000797s | byte equality observed |
| mp_if_sf.test | 10 | 0.000803s | 0.000843s | 0.000833s | byte equality observed |
| mp_inherit.test | 10 | 0.000806s | 0.000863s | 0.000776s | byte equality observed |
| mp_insert.test | 10 | 0.000814s | 0.000813s | 0.000798s | byte equality observed |
| mp_insert_2.test | 10 | 0.000383s | 0.000368s | 0.000806s | byte equality observed |
| mp_intersperse.test | 10 | 0.000807s | 0.000834s | 0.000799s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000798s | 0.000840s | 0.000791s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000812s | 0.000827s | 0.000804s | byte equality observed |
| mp_iota.test | 10 | 0.000834s | 0.000852s | 0.000803s | byte equality observed |
| mp_iota_2.test | 10 | 0.000800s | 0.000809s | 0.000791s | byte equality observed |
| mp_is_list.test | 10 | 0.000809s | 0.000826s | 0.000802s | byte equality observed |
| mp_is_map.test | 10 | 0.000812s | 0.000832s | 0.000824s | byte equality observed |
| mp_is_set.test | 10 | 0.000822s | 0.000818s | 0.000811s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000813s | 0.000800s | 0.000830s | byte equality observed |
| mp_iterate.test | 10 | 0.000812s | 0.000821s | 0.000840s | byte equality observed |
| mp_join.test | 10 | 0.000801s | 0.000832s | 0.000846s | byte equality observed |
| mp_lambda.test | 10 | 0.000809s | 0.000850s | 0.000822s | byte equality observed |
| mp_less.test | 10 | 0.000822s | 0.000839s | 0.000818s | byte equality observed |
| mp_list_c.test | 10 | 0.000830s | 0.000839s | 0.000830s | byte equality observed |
| mp_list_v.test | 10 | 0.000364s | 0.000373s | 0.000809s | byte equality observed |
| mp_map_contains.test | 10 | 0.000809s | 0.000809s | 0.000805s | byte equality observed |
| mp_map_erase.test | 10 | 0.000823s | 0.000821s | 0.000809s | byte equality observed |
| mp_map_find.test | 10 | 0.000804s | 0.000823s | 0.000823s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000802s | 0.000782s | 0.000816s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000824s | 0.000839s | 0.000807s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000812s | 0.000810s | 0.000819s | byte equality observed |
| mp_map_insert.test | 10 | 0.000809s | 0.000845s | 0.000814s | byte equality observed |
| mp_map_keys.test | 10 | 0.000810s | 0.000802s | 0.000815s | byte equality observed |
| mp_map_replace.test | 10 | 0.000822s | 0.000810s | 0.000816s | byte equality observed |
| mp_map_update.test | 10 | 0.000818s | 0.000823s | 0.000824s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000848s | 0.000820s | 0.000828s | byte equality observed |
| mp_max.test | 10 | 0.000830s | 0.000850s | 0.000811s | byte equality observed |
| mp_max_element.test | 10 | 0.000818s | 0.000796s | 0.000821s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000361s | 0.000378s | 0.000781s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000792s | 0.000821s | 0.000800s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000378s | 0.000372s | 0.000796s | byte equality observed |
| mp_min.test | 10 | 0.000825s | 0.000830s | 0.000775s | byte equality observed |
| mp_min_element.test | 10 | 0.000803s | 0.000787s | 0.000803s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000381s | 0.000378s | 0.000790s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000794s | 0.000809s | 0.000830s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000367s | 0.000378s | 0.000811s | byte equality observed |
| mp_none_of.test | 10 | 0.000812s | 0.000801s | 0.000801s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000813s | 0.000845s | 0.000831s | byte equality observed |
| mp_not_fn.test | 10 | 0.000837s | 0.000807s | 0.000839s | byte equality observed |
| mp_nth_element.test | 10 | 0.000848s | 0.000794s | 0.000859s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000815s | 0.000802s | 0.000842s | byte equality observed |
| mp_or.test | 10 | 0.000817s | 0.000817s | 0.000837s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000832s | 0.000818s | 0.000834s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000828s | 0.000840s | 0.000836s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000827s | 0.000830s | 0.000847s | byte equality observed |
| mp_partition.test | 10 | 0.000842s | 0.000820s | 0.000825s | byte equality observed |
| mp_partition_q.test | 10 | 0.000804s | 0.000842s | 0.000804s | byte equality observed |
| mp_plus.test | 10 | 0.000826s | 0.000845s | 0.000778s | byte equality observed |
| mp_pop_back.test | 10 | 0.000815s | 0.000834s | 0.000815s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000369s | 0.000381s | 0.000771s | byte equality observed |
| mp_pop_front.test | 10 | 0.000808s | 0.000798s | 0.000778s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000376s | 0.000385s | 0.000767s | byte equality observed |
| mp_power_set.test | 10 | 0.000791s | 0.000858s | 0.000787s | byte equality observed |
| mp_product.test | 10 | 0.000795s | 0.000850s | 0.000790s | byte equality observed |
| mp_push_back.test | 10 | 0.000799s | 0.000820s | 0.000783s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000368s | 0.000373s | 0.000779s | byte equality observed |
| mp_push_front.test | 10 | 0.000809s | 0.000822s | 0.000796s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000365s | 0.000369s | 0.000774s | byte equality observed |
| mp_quote.test | 10 | 0.000818s | 0.000799s | 0.000794s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000829s | 0.000790s | 0.000798s | byte equality observed |
| mp_remove.test | 10 | 0.000792s | 0.000837s | 0.000800s | byte equality observed |
| mp_remove_if.test | 10 | 0.000783s | 0.000827s | 0.000820s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000794s | 0.000815s | 0.000809s | byte equality observed |
| mp_rename.test | 10 | 0.000797s | 0.000834s | 0.000811s | byte equality observed |
| mp_rename_2.test | 10 | 0.000375s | 0.000380s | 0.000778s | byte equality observed |
| mp_rename_v.test | 10 | 0.000371s | 0.000368s | 0.000763s | byte equality observed |
| mp_repeat.test | 10 | 0.000798s | 0.000816s | 0.000802s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000371s | 0.000372s | 0.000799s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000793s | 0.000783s | 0.000806s | byte equality observed |
| mp_replace.test | 10 | 0.000818s | 0.000811s | 0.000797s | byte equality observed |
| mp_replace_at.test | 10 | 0.000790s | 0.000810s | 0.000800s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000798s | 0.000822s | 0.000819s | byte equality observed |
| mp_replace_front.test | 10 | 0.000807s | 0.000812s | 0.000806s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000373s | 0.000379s | 0.000802s | byte equality observed |
| mp_replace_if.test | 10 | 0.000831s | 0.000799s | 0.000819s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000832s | 0.000811s | 0.000809s | byte equality observed |
| mp_replace_second.test | 10 | 0.000818s | 0.000790s | 0.000802s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000370s | 0.000377s | 0.000785s | byte equality observed |
| mp_replace_third.test | 10 | 0.000800s | 0.000818s | 0.000808s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000371s | 0.000368s | 0.000774s | byte equality observed |
| mp_reverse.test | 10 | 0.000837s | 0.000839s | 0.000794s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000823s | 0.000816s | 0.000806s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000801s | 0.000857s | 0.000848s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000809s | 0.000833s | 0.000810s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000797s | 0.000861s | 0.000852s | byte equality observed |
| mp_same.test | 10 | 0.000813s | 0.000833s | 0.000853s | byte equality observed |
| mp_second.test | 10 | 0.000808s | 0.000807s | 0.000807s | byte equality observed |
| mp_second_2.test | 10 | 0.000369s | 0.000373s | 0.000804s | byte equality observed |
| mp_set_contains.test | 10 | 0.000801s | 0.000838s | 0.000800s | byte equality observed |
| mp_set_difference.test | 10 | 0.000810s | 0.000807s | 0.000809s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000778s | 0.000801s | 0.000820s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000817s | 0.000791s | 0.000822s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000807s | 0.000824s | 0.000819s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000808s | 0.000797s | 0.000813s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000849s | 0.000813s | 0.000824s | byte equality observed |
| mp_set_union.test | 10 | 0.000839s | 0.000854s | 0.000802s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000822s | 0.000819s | 0.000816s | byte equality observed |
| mp_similar.test | 10 | 0.000833s | 0.000842s | 0.000832s | byte equality observed |
| mp_size.test | 10 | 0.000803s | 0.000824s | 0.000800s | byte equality observed |
| mp_size_2.test | 10 | 0.000369s | 0.000373s | 0.000784s | byte equality observed |
| mp_slice.test | 10 | 0.000807s | 0.000818s | 0.000806s | byte equality observed |
| mp_slice_2.test | 10 | 0.000378s | 0.000378s | 0.000776s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000820s | 0.000816s | 0.000817s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000854s | 0.000848s | 0.000791s | byte equality observed |
| mp_sort.test | 10 | 0.000835s | 0.000823s | 0.000806s | byte equality observed |
| mp_sort_q.test | 10 | 0.000837s | 0.000816s | 0.000836s | byte equality observed |
| mp_split.test | 10 | 0.000844s | 0.000814s | 0.000811s | byte equality observed |
| mp_starts_with.test | 10 | 0.000817s | 0.000834s | 0.000804s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000829s | 0.000798s | 0.000819s | byte equality observed |
| mp_take.test | 10 | 0.000824s | 0.000809s | 0.000823s | byte equality observed |
| mp_take_2.test | 10 | 0.000369s | 0.000365s | 0.000816s | byte equality observed |
| mp_third.test | 10 | 0.000804s | 0.000786s | 0.000820s | byte equality observed |
| mp_third_2.test | 10 | 0.000371s | 0.000368s | 0.000796s | byte equality observed |
| mp_transform.test | 10 | 0.000811s | 0.000808s | 0.000785s | byte equality observed |
| mp_transform_2.test | 10 | 0.000774s | 0.000786s | 0.000763s | byte equality observed |
| mp_transform_front.test | 10 | 0.000797s | 0.000805s | 0.000795s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000369s | 0.000372s | 0.000753s | byte equality observed |
| mp_transform_if.test | 10 | 0.000830s | 0.000833s | 0.000775s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000805s | 0.000832s | 0.000783s | byte equality observed |
| mp_transform_q.test | 10 | 0.000820s | 0.000831s | 0.000785s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000836s | 0.000818s | 0.000775s | byte equality observed |
| mp_transform_second.test | 10 | 0.000799s | 0.000826s | 0.000809s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000368s | 0.000382s | 0.000796s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000816s | 0.000796s | 0.000817s | byte equality observed |
| mp_transform_third.test | 10 | 0.000825s | 0.000820s | 0.000811s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000372s | 0.000372s | 0.000798s | byte equality observed |
| mp_unique.test | 10 | 0.000810s | 0.000799s | 0.000797s | byte equality observed |
| mp_unique_if.test | 10 | 0.000847s | 0.000798s | 0.000793s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000846s | 0.000827s | 0.000783s | byte equality observed |
| mp_valid.test | 10 | 0.000804s | 0.000811s | 0.000809s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000804s | 0.000812s | 0.000774s | byte equality observed |
| mp_value.test | 10 | 0.000371s | 0.000372s | 0.000781s | byte equality observed |
| mp_with_index.test | 10 | 0.001158s | 0.001076s | 0.001006s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000370s | 0.000372s | 0.000784s | byte equality observed |
| mpl.test | 10 | 0.000804s | 0.000801s | 0.000817s | byte equality observed |
| mpl_list.test | 10 | 0.000806s | 0.000842s | 0.000834s | byte equality observed |
| mpl_tuple.test | 10 | 0.000786s | 0.000852s | 0.000829s | byte equality observed |
| mpl_version.test | 10 | 0.000801s | 0.000799s | 0.000803s | byte equality observed |
| set_version.test | 10 | 0.000789s | 0.000821s | 0.000792s | byte equality observed |
| tuple_apply.test | 10 | 0.000819s | 0.000847s | 0.000792s | byte equality observed |
| tuple_for_each.test | 10 | 0.000825s | 0.000811s | 0.000808s | byte equality observed |
| tuple_transform.test | 10 | 0.000802s | 0.000824s | 0.000805s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000803s | 0.000838s | 0.000824s | byte equality observed |
| tuple_version.test | 10 | 0.000814s | 0.000856s | 0.000804s | byte equality observed |
| utility_version.test | 10 | 0.000814s | 0.000827s | 0.000813s | byte equality observed |
| version.test | 10 | 0.000830s | 0.000823s | 0.000810s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
