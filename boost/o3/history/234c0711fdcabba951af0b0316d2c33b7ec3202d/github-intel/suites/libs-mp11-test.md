# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029340 | 0.059698 | 0.089497 | — | — | — |
| complex_h.test | COMPILE | 0.120697 | 0.251656 | 0.355791 | — | — | — |
| mp_size.test | RUN | 0.143351 | 0.852338 | 0.460232 | 0.001327 | 0.001257 | 0.000985 |
| mp_size_2.test | RUN | 0.012381 | 0.030357 | 0.040784 | 0.000515 | 0.000533 | 0.001282 |
| mp_empty.test | RUN | 0.138645 | 0.525485 | 0.452140 | 0.001262 | 0.001284 | 0.001218 |
| mp_empty_2.test | RUN | 0.012066 | 0.030256 | 0.045024 | 0.000448 | 0.000410 | 0.001157 |
| mp_assign.test | RUN | 0.153374 | 1.116142 | 0.614873 | 0.001184 | 0.001302 | 0.001102 |
| mp_assign_2.test | RUN | 0.011033 | 0.029451 | 0.040923 | 0.000483 | 0.000547 | 0.001021 |
| mp_clear.test | RUN | 0.125515 | 0.478829 | 0.437808 | 0.001190 | 0.001142 | 0.001195 |
| mp_clear_2.test | RUN | 0.011929 | 0.029044 | 0.045199 | 0.000489 | 0.000486 | 0.001157 |
| mp_front.test | RUN | 0.139390 | 0.759529 | 0.512707 | 0.000947 | 0.001383 | 0.001298 |
| mp_front_2.test | RUN | 0.012240 | 0.029179 | 0.043776 | 0.000397 | 0.000498 | 0.001298 |
| mp_pop_front.test | RUN | 0.145994 | 0.800965 | 0.520990 | 0.001220 | 0.001257 | 0.001099 |
| mp_pop_front_2.test | RUN | 0.011045 | 0.029912 | 0.041236 | 0.000489 | 0.000510 | 0.001343 |
| mp_second.test | RUN | 0.138287 | 0.507817 | 0.472920 | 0.001176 | 0.001357 | 0.001190 |
| mp_second_2.test | RUN | 0.011220 | 0.030241 | 0.045555 | 0.000433 | 0.000542 | 0.001156 |
| mp_third.test | RUN | 0.128507 | 0.463242 | 0.456725 | 0.001310 | 0.001368 | 0.001387 |
| mp_third_2.test | RUN | 0.011177 | 0.029333 | 0.041376 | 0.000515 | 0.000409 | 0.000993 |
| mp_push_front.test | RUN | 0.181086 | 1.709717 | 0.828190 | 0.001141 | 0.001409 | 0.001220 |
| mp_push_front_2.test | RUN | 0.011416 | 0.029145 | 0.042696 | 0.000483 | 0.000602 | 0.001163 |
| mp_push_back.test | RUN | 0.185668 | 1.727328 | 0.840845 | 0.001363 | 0.001291 | 0.001212 |
| mp_push_back_2.test | RUN | 0.012177 | 0.030374 | 0.044337 | 0.000512 | 0.000535 | 0.001127 |
| mp_rename.test | RUN | 0.171618 | 1.561982 | 0.727703 | 0.001226 | 0.001154 | 0.001185 |
| mp_rename_2.test | RUN | 0.011944 | 0.030509 | 0.044801 | 0.000499 | 0.000513 | 0.001134 |
| mp_append.test | RUN | 0.179801 | 1.784159 | 0.778088 | 0.001251 | 0.001337 | 0.001309 |
| mp_append_2.test | RUN | 0.416989 | 4.036653 | 1.069443 | 0.001253 | 0.001449 | 0.001109 |
| mp_append_3.test | RUN | 0.010947 | 0.029957 | 0.043538 | 0.000495 | 0.000492 | 0.001122 |
| mp_append_sf.test | RUN | 0.127569 | 0.425002 | 0.431065 | 0.001124 | 0.001311 | 0.001224 |
| mp_replace_front.test | RUN | 0.161136 | 1.260428 | 0.626286 | 0.001270 | 0.001340 | 0.001185 |
| mp_replace_front_2.test | RUN | 0.013110 | 0.030049 | 0.044604 | 0.000431 | 0.000463 | 0.001286 |
| mp_replace_second.test | RUN | 0.159347 | 0.807804 | 0.605332 | 0.001201 | 0.001239 | 0.001203 |
| mp_replace_second_2.test | RUN | 0.012426 | 0.029697 | 0.041215 | 0.000476 | 0.000500 | 0.001032 |
| mp_replace_third.test | RUN | 0.150176 | 0.667016 | 0.535620 | 0.001174 | 0.001247 | 0.001187 |
| mp_replace_third_2.test | RUN | 0.010877 | 0.028488 | 0.041878 | 0.000428 | 0.000491 | 0.001180 |
| mp_apply_q.test | RUN | 0.171225 | 1.560952 | 0.715821 | 0.001163 | 0.001275 | 0.001158 |
| mp_apply_q_sf.test | RUN | 0.132248 | 0.440042 | 0.438383 | 0.001162 | 0.001408 | 0.001207 |
| mp_is_list.test | RUN | 0.137142 | 0.519149 | 0.448037 | 0.001067 | 0.001214 | 0.001198 |
| mp_list_c.test | RUN | 0.144183 | 0.642747 | 0.508755 | 0.001196 | 0.001389 | 0.001275 |
| mp_transform_front.test | RUN | 0.159912 | 1.265108 | 0.613465 | 0.001348 | 0.001353 | 0.001346 |
| mp_transform_front_2.test | RUN | 0.012297 | 0.029887 | 0.043416 | 0.000501 | 0.000490 | 0.001198 |
| mp_transform_second.test | RUN | 0.155124 | 1.097404 | 0.574125 | 0.001162 | 0.001407 | 0.001115 |
| mp_transform_second_2.test | RUN | 0.012518 | 0.029967 | 0.043516 | 0.000446 | 0.000520 | 0.001206 |
| mp_transform_third.test | RUN | 0.146260 | 0.828354 | 0.521091 | 0.001336 | 0.001397 | 0.001141 |
| mp_transform_third_2.test | RUN | 0.011576 | 0.030759 | 0.043951 | 0.000480 | 0.000550 | 0.001099 |
| mp_list_v.test | RUN | 0.011598 | 0.030224 | 0.043495 | 0.000440 | 0.000551 | 0.001430 |
| mp_rename_v.test | RUN | 0.012364 | 0.029923 | 0.045484 | 0.000432 | 0.000513 | 0.001127 |
| mp_is_value_list.test | RUN | 0.132189 | 0.325435 | 0.415166 | 0.001233 | 0.001322 | 0.001287 |
| mp_transform.test | RUN | 0.328250 | 2.710222 | 1.344761 | 0.001211 | 0.001321 | 0.001275 |
| mp_transform_2.test | RUN | 0.127032 | 0.301107 | 0.383173 | 0.001113 | 0.001314 | 0.001115 |
| mp_transform_q.test | RUN | 0.320527 | 2.586122 | 1.293870 | 0.001324 | 0.001390 | 0.001300 |
| mp_transform_q_2.test | RUN | 0.340704 | 0.809148 | 1.671255 | 0.001397 | 0.001170 | 0.001099 |
| mp_transform_sf.test | RUN | 0.147054 | 0.447267 | 0.456502 | 0.001326 | 0.001243 | 0.001255 |
| mp_transform_if.test | RUN | 0.181193 | 1.280929 | 0.711032 | 0.001279 | 0.001340 | 0.001458 |
| mp_transform_if_q.test | RUN | 0.180772 | 1.276921 | 0.716168 | 0.001197 | 0.001082 | 0.001276 |
| mp_filter.test | RUN | 0.154388 | 0.754479 | 0.531008 | 0.001254 | 0.001350 | 0.001256 |
| mp_fill.test | RUN | 0.147363 | 0.563759 | 0.502707 | 0.001280 | 0.001398 | 0.001460 |
| mp_fill_2.test | RUN | 0.022452 | 0.044304 | 0.073255 | 0.000532 | 0.000562 | 0.001177 |
| mp_count.test | RUN | 0.298176 | 1.388067 | 0.773214 | 0.001184 | 0.001559 | 0.001243 |
| mp_count_if.test | RUN | 0.303860 | 1.398977 | 0.869212 | 0.001089 | 0.001283 | 0.001358 |
| mp_count_if_q.test | RUN | 0.149871 | 0.899356 | 0.493338 | 0.001278 | 0.001312 | 0.001280 |
| mp_contains.test | RUN | 0.142749 | 0.543864 | 0.463817 | 0.001278 | 0.001070 | 0.001272 |
| mp_starts_with.test | RUN | 0.143140 | 0.543696 | 0.486377 | 0.001168 | 0.001428 | 0.001213 |
| mp_starts_with_sf.test | RUN | 0.137507 | 0.450013 | 0.448360 | 0.001264 | 0.001163 | 0.001405 |
| mp_repeat.test | RUN | 0.214822 | 2.286331 | 0.910530 | 0.001276 | 0.001334 | 0.001281 |
| mp_repeat_2.test | RUN | 0.021780 | 0.046282 | 0.073440 | 0.000549 | 0.000537 | 0.001236 |
| mp_repeat_3.test | RUN | 0.179658 | 0.290201 | 0.457502 | 0.001533 | 0.001331 | 0.001256 |
| mp_product.test | RUN | 0.168142 | 1.383883 | 0.672158 | 0.001214 | 0.001326 | 0.001246 |
| mp_drop.test | RUN | 0.174290 | 1.706770 | 0.763368 | 0.001048 | 0.001189 | 0.001349 |
| mp_drop_2.test | RUN | 0.021859 | 0.047914 | 0.072708 | 0.000466 | 0.000547 | 0.001339 |
| mp_iota.test | RUN | 0.171308 | 1.452649 | 0.676420 | 0.001325 | 0.001158 | 0.001371 |
| mp_iota_2.test | RUN | 0.184684 | 1.738310 | 0.775757 | 0.001203 | 0.001355 | 0.001414 |
| mp_at.test | RUN | 0.150284 | 0.742045 | 0.520340 | 0.001160 | 0.001227 | 0.001254 |
| mp_at_2.test | RUN | 0.021706 | 0.044584 | 0.072671 | 0.000485 | 0.000520 | 0.001288 |
| mp_at_sf.test | RUN | 0.141916 | 0.451898 | 0.469598 | 0.001261 | 0.001267 | 0.001192 |
| mp_take.test | RUN | 0.239803 | 2.251297 | 0.924972 | 0.001129 | 0.001406 | 0.001376 |
| mp_take_2.test | RUN | 0.021332 | 0.046152 | 0.067994 | 0.000492 | 0.000514 | 0.001136 |
| mp_slice.test | RUN | 0.286746 | 2.300053 | 1.165018 | 0.001312 | 0.001335 | 0.001283 |
| mp_slice_2.test | RUN | 0.021208 | 0.046185 | 0.073408 | 0.000469 | 0.000537 | 0.001320 |
| mp_replace.test | RUN | 0.177964 | 1.148255 | 0.737523 | 0.001104 | 0.001207 | 0.001192 |
| mp_replace_if.test | RUN | 0.166622 | 1.016047 | 0.683670 | 0.001238 | 0.001242 | 0.001293 |
| mp_replace_if_q.test | RUN | 0.169725 | 1.013523 | 0.686957 | 0.001147 | 0.001344 | 0.001251 |
| mp_copy_if.test | RUN | 0.170607 | 1.429248 | 0.654217 | 0.001315 | 0.001150 | 0.001281 |
| mp_copy_if_q.test | RUN | 0.173342 | 1.423105 | 0.659232 | 0.001128 | 0.001211 | 0.001341 |
| mp_remove.test | RUN | 0.170145 | 0.954451 | 0.670508 | 0.001247 | 0.001415 | 0.001362 |
| mp_remove_if.test | RUN | 0.176559 | 1.521332 | 0.696211 | 0.001135 | 0.001400 | 0.001275 |
| mp_remove_if_q.test | RUN | 0.174893 | 1.523256 | 0.698966 | 0.001141 | 0.001333 | 0.001380 |
| mp_partition.test | RUN | 0.175114 | 1.429691 | 0.739280 | 0.001176 | 0.001352 | 0.001403 |
| mp_partition_q.test | RUN | 0.179638 | 1.429977 | 0.752624 | 0.001238 | 0.001386 | 0.001532 |
| mp_sort.test | RUN | 0.162096 | 1.034853 | 0.656731 | 0.001296 | 0.001202 | 0.001340 |
| mp_sort_q.test | RUN | 0.165033 | 1.016726 | 0.656252 | 0.001268 | 0.001261 | 0.001287 |
| mp_find.test | RUN | 0.159236 | 1.095633 | 0.557608 | 0.001205 | 0.001251 | 0.001305 |
| mp_find_if.test | RUN | 0.155163 | 1.005808 | 0.531015 | 0.001155 | 0.001198 | 0.001324 |
| mp_find_if_q.test | RUN | 0.169470 | 1.119481 | 0.652204 | 0.001185 | 0.001300 | 0.001304 |
| mp_reverse.test | RUN | 0.330773 | 3.024243 | 1.288718 | 0.001240 | 0.001376 | 0.001417 |
| mp_fold.test | RUN | 0.615993 | 2.375897 | 3.329745 | 0.001229 | 0.001149 | 0.001322 |
| mp_fold_q.test | RUN | 0.160707 | 1.011702 | 0.614284 | 0.001122 | 0.001120 | 0.001439 |
| mp_fold_q_sf.test | RUN | 0.142732 | 0.453980 | 0.469481 | 0.001189 | 0.001302 | 0.001348 |
| mp_reverse_fold.test | RUN | 0.294403 | 2.243018 | 0.915443 | 0.001229 | 0.001368 | 0.001423 |
| mp_reverse_fold_q.test | RUN | 0.165578 | 1.212843 | 0.666723 | 0.001080 | 0.001161 | 0.001142 |
| mp_unique.test | RUN | 0.163720 | 1.099660 | 0.644357 | 0.001250 | 0.001369 | 0.001350 |
| mp_unique_if.test | RUN | 0.307388 | 2.341162 | 1.045701 | 0.001035 | 0.001275 | 0.001349 |
| mp_unique_if_q.test | RUN | 0.264702 | 2.297051 | 0.822386 | 0.001112 | 0.001321 | 0.001370 |
| mp_all_of.test | RUN | 0.415300 | 1.260522 | 1.076941 | 0.001217 | 0.001454 | 0.001274 |
| mp_all_of_q.test | RUN | 0.140229 | 0.540048 | 0.477341 | 0.001115 | 0.001308 | 0.001271 |
| mp_any_of.test | RUN | 0.421500 | 1.307314 | 1.072691 | 0.001145 | 0.001325 | 0.001235 |
| mp_any_of_q.test | RUN | 0.143569 | 0.543834 | 0.460570 | 0.001297 | 0.001364 | 0.001266 |
| mp_none_of.test | RUN | 0.407847 | 1.283118 | 1.056696 | 0.001157 | 0.001255 | 0.001341 |
| mp_none_of_q.test | RUN | 0.139118 | 0.542625 | 0.455941 | 0.001121 | 0.001195 | 0.001198 |
| mp_replace_at.test | RUN | 0.171131 | 1.107350 | 0.729944 | 0.001098 | 0.001478 | 0.001324 |
| mp_replace_at_c.test | RUN | 0.170777 | 1.115137 | 0.727669 | 0.001168 | 0.001164 | 0.001160 |
| mp_for_each.test | RUN | 0.163881 | 0.715333 | 0.748825 | 0.001159 | 0.001255 | 0.001212 |
| mp_insert.test | RUN | 0.271279 | 2.304160 | 1.071422 | 0.001324 | 0.001348 | 0.001206 |
| mp_insert_2.test | RUN | 0.021501 | 0.044697 | 0.073450 | 0.000483 | 0.000449 | 0.001118 |
| mp_erase.test | RUN | 0.296418 | 2.433899 | 1.217296 | 0.001216 | 0.001251 | 0.001235 |
| mp_erase_2.test | RUN | 0.021315 | 0.046074 | 0.072002 | 0.000437 | 0.000634 | 0.001325 |
| mp_with_index.test | RUN | 0.388676 | 4.877453 | 2.699053 | 0.001586 | 0.001758 | 0.001730 |
| mp_with_index_cx.test | RUN | 0.002298 | 0.014910 | 0.022358 | 0.000456 | 0.000534 | 0.001232 |
| mp_from_sequence.test | RUN | 0.170355 | 1.262385 | 0.681432 | 0.001247 | 0.001265 | 0.001298 |
| mp_from_sequence_2.test | RUN | 0.184611 | 1.499931 | 0.756573 | 0.001220 | 0.001246 | 0.001324 |
| mp_from_sequence_3.test | RUN | 0.151178 | 0.640533 | 0.540914 | 0.001162 | 0.001281 | 0.001224 |
| mp_min_element.test | RUN | 0.142263 | 0.596296 | 0.481226 | 0.000911 | 0.001339 | 0.001292 |
| mp_min_element_2.test | RUN | 0.021652 | 0.046424 | 0.072648 | 0.000468 | 0.000526 | 0.001281 |
| mp_min_element_q.test | RUN | 0.147119 | 0.580075 | 0.485603 | 0.001194 | 0.001233 | 0.001474 |
| mp_min_element_q_2.test | RUN | 0.021561 | 0.045789 | 0.072239 | 0.000512 | 0.000437 | 0.001242 |
| mp_max_element.test | RUN | 0.149408 | 0.585813 | 0.488403 | 0.001259 | 0.001447 | 0.001337 |
| mp_max_element_2.test | RUN | 0.022037 | 0.045329 | 0.069846 | 0.000455 | 0.000519 | 0.001284 |
| mp_max_element_q.test | RUN | 0.151805 | 0.583962 | 0.483136 | 0.001331 | 0.001330 | 0.001392 |
| mp_max_element_q_2.test | RUN | 0.022357 | 0.047828 | 0.073467 | 0.000505 | 0.000585 | 0.001156 |
| mp_nth_element.test | RUN | 0.164457 | 0.840057 | 0.614909 | 0.001330 | 0.001267 | 0.001160 |
| mp_nth_element_q.test | RUN | 0.159120 | 0.832189 | 0.610930 | 0.001253 | 0.001322 | 0.001180 |
| mp_back.test | RUN | 0.158258 | 0.679002 | 0.557030 | 0.001172 | 0.001123 | 0.001194 |
| mp_back_2.test | RUN | 0.021025 | 0.046867 | 0.072709 | 0.000493 | 0.000504 | 0.001288 |
| mp_pop_back.test | RUN | 0.460135 | 4.668536 | 1.220222 | 0.001118 | 0.001389 | 0.001173 |
| mp_pop_back_2.test | RUN | 0.021572 | 0.048159 | 0.072717 | 0.000460 | 0.000545 | 0.001255 |
| mp_flatten.test | RUN | 0.184542 | 1.628588 | 0.816552 | 0.001363 | 0.001357 | 0.001238 |
| mp_rotate_left.test | RUN | 0.186430 | 1.752216 | 0.808707 | 0.001079 | 0.001478 | 0.001249 |
| mp_rotate_right.test | RUN | 0.184300 | 1.766487 | 0.812318 | 0.001306 | 0.001295 | 0.001296 |
| mp_power_set.test | RUN | 0.179423 | 1.681104 | 0.819290 | 0.001194 | 0.001302 | 0.001146 |
| mp_partial_sum.test | RUN | 0.251636 | 2.264716 | 0.931982 | 0.001147 | 0.001413 | 0.001318 |
| mp_iterate.test | RUN | 0.159655 | 0.667666 | 0.630047 | 0.001278 | 0.001385 | 0.001192 |
| mp_pairwise_fold.test | RUN | 0.184177 | 1.550900 | 0.826107 | 0.001274 | 0.001262 | 0.001104 |
| mp_pairwise_fold_q.test | RUN | 0.145917 | 0.440500 | 0.461673 | 0.001304 | 0.001374 | 0.001409 |
| mp_sliding_fold.test | RUN | 0.363041 | 3.005513 | 1.555826 | 0.001197 | 0.001471 | 0.001159 |
| mp_sliding_fold_q.test | RUN | 0.368449 | 2.999596 | 1.573110 | 0.001127 | 0.001235 | 0.001192 |
| mp_intersperse.test | RUN | 0.173197 | 1.093666 | 0.707744 | 0.001194 | 0.001326 | 0.001387 |
| mp_split.test | RUN | 0.254856 | 2.126982 | 0.981514 | 0.001216 | 0.001421 | 0.001360 |
| mp_join.test | RUN | 0.198932 | 1.789825 | 0.894717 | 0.001302 | 0.001371 | 0.001308 |
| integral.test | RUN | 0.148437 | 0.789414 | 0.529454 | 0.001201 | 0.001172 | 0.001381 |
| mp_value.test | RUN | 0.009319 | 0.024808 | 0.036114 | 0.000420 | 0.000494 | 0.001189 |
| mp_identity.test | RUN | 0.143880 | 0.722935 | 0.505451 | 0.001260 | 0.001276 | 0.001358 |
| mp_inherit.test | RUN | 0.137484 | 0.512995 | 0.467436 | 0.001323 | 0.001274 | 0.001215 |
| mp_if.test | RUN | 0.137760 | 0.587171 | 0.475863 | 0.001304 | 0.001385 | 0.001246 |
| mp_if_sf.test | RUN | 0.128600 | 0.432516 | 0.422862 | 0.001290 | 0.001441 | 0.001456 |
| mp_eval_if.test | RUN | 0.143201 | 0.632726 | 0.484377 | 0.001255 | 0.001151 | 0.001224 |
| mp_eval_if_sf.test | RUN | 0.130753 | 0.446225 | 0.428167 | 0.001192 | 0.001324 | 0.001205 |
| mp_valid.test | RUN | 0.132142 | 0.454347 | 0.444580 | 0.001174 | 0.001138 | 0.001191 |
| mp_defer.test | RUN | 0.146564 | 0.758687 | 0.494283 | 0.001195 | 0.001382 | 0.001346 |
| mp_quote.test | RUN | 0.148439 | 0.779285 | 0.544333 | 0.001350 | 0.001255 | 0.001023 |
| mp_invoke_q.test | RUN | 0.155844 | 1.026942 | 0.601425 | 0.001430 | 0.001379 | 0.001195 |
| mp_invoke_q_sf.test | RUN | 0.134744 | 0.437985 | 0.423669 | 0.001213 | 0.001369 | 0.001114 |
| mp_quote_trait.test | RUN | 0.149090 | 0.845897 | 0.524605 | 0.001222 | 0.001411 | 0.001284 |
| mp_cond.test | RUN | 0.143460 | 0.512860 | 0.452255 | 0.001232 | 0.001246 | 0.001214 |
| mp_cond_sf.test | RUN | 0.138537 | 0.442685 | 0.441757 | 0.001411 | 0.001345 | 0.001442 |
| mp_not_fn.test | RUN | 0.134787 | 0.440127 | 0.440067 | 0.001173 | 0.001497 | 0.001283 |
| mp_eval_if_not.test | RUN | 0.143189 | 0.632631 | 0.490801 | 0.001180 | 0.001337 | 0.001232 |
| mp_eval_or.test | RUN | 0.136891 | 0.330948 | 0.443818 | 0.001341 | 0.001302 | 0.001259 |
| mp_compose.test | RUN | 0.151644 | 1.052853 | 0.580422 | 0.001290 | 0.001087 | 0.001178 |
| mp_valid_and_true.test | RUN | 0.136490 | 0.533557 | 0.460710 | 0.001068 | 0.001374 | 0.000957 |
| mp_compose_sf.test | COMPILE | 0.032769 | 0.059821 | 0.099330 | — | — | — |
| integer_sequence.test | RUN | 0.163206 | 1.048709 | 0.660858 | 0.001170 | 0.001294 | 0.001343 |
| tuple_for_each.test | RUN | 0.134076 | 0.373121 | 0.466355 | 0.001250 | 0.001193 | 0.001193 |
| tuple_for_each_cx.test | COMPILE | 0.024859 | 0.053801 | 0.081379 | — | — | — |
| tuple_apply.test | RUN | 0.137403 | 0.371514 | 0.480174 | 0.001394 | 0.001388 | 0.001180 |
| tuple_apply_cx.test | COMPILE | 0.035922 | 0.072882 | 0.112160 | — | — | — |
| construct_from_tuple.test | RUN | 0.141120 | 0.395941 | 0.466167 | 0.001207 | 0.001422 | 0.001198 |
| construct_from_tuple_cx.test | COMPILE | 0.038748 | 0.076029 | 0.107861 | — | — | — |
| tuple_transform.test | RUN | 0.219599 | 0.830271 | 0.902757 | 0.001258 | 0.001286 | 0.001208 |
| tuple_transform_2.test | RUN | 0.190600 | 0.595075 | 0.823215 | 0.001186 | 0.001272 | 0.001124 |
| tuple_transform_cx.test | COMPILE | 0.033024 | 0.073168 | 0.103333 | — | — | — |
| mp_set_contains.test | RUN | 0.146118 | 0.545642 | 0.470179 | 0.001269 | 0.001320 | 0.001287 |
| mp_set_push_back.test | RUN | 0.192031 | 1.684582 | 0.810740 | 0.001325 | 0.001386 | 0.001259 |
| mp_set_push_front.test | RUN | 0.246017 | 2.052991 | 0.934736 | 0.001293 | 0.001414 | 0.001308 |
| mp_is_set.test | RUN | 0.141534 | 0.535811 | 0.469860 | 0.001307 | 0.001350 | 0.001404 |
| mp_set_union.test | RUN | 0.177284 | 1.444070 | 0.762772 | 0.001400 | 0.001363 | 0.001123 |
| mp_set_union_sf.test | RUN | 0.136300 | 0.430124 | 0.436882 | 0.001346 | 0.001280 | 0.001139 |
| mp_set_difference.test | RUN | 0.165088 | 1.118076 | 0.655040 | 0.001203 | 0.001218 | 0.001186 |
| mp_set_difference_sf.test | RUN | 0.136757 | 0.422936 | 0.433323 | 0.001156 | 0.001487 | 0.001141 |
| mp_set_intersection.test | RUN | 0.163393 | 1.118212 | 0.639833 | 0.001228 | 0.001198 | 0.001296 |
| mp_set_intersection_sf.test | RUN | 0.132399 | 0.432270 | 0.433539 | 0.001214 | 0.001326 | 0.001202 |
| mp_all.test | RUN | 0.141869 | 0.532983 | 0.470709 | 0.001214 | 0.001359 | 0.001304 |
| mp_all_2.test | RUN | 0.432072 | 1.178236 | 1.050703 | 0.001248 | 0.001328 | 0.001231 |
| mp_and.test | RUN | 0.136207 | 0.535708 | 0.464828 | 0.001292 | 0.001361 | 0.001205 |
| mp_any.test | RUN | 0.138483 | 0.520956 | 0.441628 | 0.001117 | 0.001285 | 0.001374 |
| mp_any_2.test | RUN | 0.426561 | 1.172612 | 1.057885 | 0.001303 | 0.001480 | 0.001082 |
| mp_or.test | RUN | 0.138237 | 0.519442 | 0.465432 | 0.001207 | 0.001340 | 0.001276 |
| mp_same.test | RUN | 0.287911 | 0.892112 | 0.737907 | 0.001282 | 0.001106 | 0.001246 |
| mp_plus.test | RUN | 0.147612 | 0.619037 | 0.507323 | 0.001223 | 0.001127 | 0.001138 |
| mp_less.test | RUN | 0.141572 | 0.531371 | 0.447821 | 0.001159 | 0.001204 | 0.001136 |
| mp_min.test | RUN | 0.136547 | 0.489861 | 0.452499 | 0.001254 | 0.001337 | 0.001158 |
| mp_max.test | RUN | 0.139640 | 0.540705 | 0.466519 | 0.001215 | 0.001214 | 0.001072 |
| mp_similar.test | RUN | 0.139036 | 0.534434 | 0.467386 | 0.001138 | 0.001464 | 0.001175 |
| mp_map_find.test | RUN | 0.167230 | 0.979317 | 0.608975 | 0.001263 | 0.001361 | 0.001304 |
| mp_map_find_2.test | RUN | 0.153286 | 0.376687 | 0.523139 | 0.001298 | 0.001348 | 0.001167 |
| mp_map_find_3.test | RUN | 0.154140 | 0.373797 | 0.516827 | 0.001172 | 0.001286 | 0.001200 |
| mp_map_find_4.test | RUN | 0.143463 | 0.354721 | 0.467897 | 0.001198 | 0.001260 | 0.001223 |
| mp_map_contains.test | RUN | 0.150193 | 0.545991 | 0.471690 | 0.001310 | 0.001455 | 0.001204 |
| mp_map_insert.test | RUN | 0.195417 | 1.890880 | 0.874628 | 0.001281 | 0.001447 | 0.001209 |
| mp_map_replace.test | RUN | 0.265770 | 2.177764 | 1.014064 | 0.001309 | 0.001459 | 0.001092 |
| mp_map_erase.test | RUN | 0.187471 | 1.588992 | 0.838073 | 0.001253 | 0.001433 | 0.001135 |
| mp_map_update.test | RUN | 0.161108 | 1.021779 | 0.646201 | 0.001248 | 0.001294 | 0.001035 |
| mp_map_update_q.test | RUN | 0.163270 | 1.022790 | 0.647437 | 0.001357 | 0.001095 | 0.001266 |
| mp_map_keys.test | RUN | 0.161948 | 0.908501 | 0.620443 | 0.001228 | 0.001398 | 0.001205 |
| mp_is_map.test | RUN | 0.146462 | 0.550917 | 0.489606 | 0.001191 | 0.001215 | 0.001087 |
| mp_bind.test | RUN | 0.183587 | 1.672098 | 0.756165 | 0.001168 | 0.001265 | 0.001226 |
| mp_bind_q.test | RUN | 0.161701 | 1.025328 | 0.610806 | 0.001426 | 0.001401 | 0.001111 |
| mp_bind_front.test | RUN | 0.159390 | 1.109713 | 0.585859 | 0.001164 | 0.001304 | 0.001118 |
| mp_bind_back.test | RUN | 0.158605 | 1.122036 | 0.588781 | 0.001080 | 0.001289 | 0.001193 |
| mp_lambda.test | RUN | 0.377088 | 3.380149 | 1.588495 | 0.001249 | 0.001020 | 0.001196 |
| mpl.test | RUN | 0.315105 | 0.860010 | 1.261479 | 0.001249 | 0.001092 | 0.001189 |
| mpl_list.test | RUN | 0.176354 | 0.655330 | 0.584947 | 0.001150 | 0.001593 | 0.001147 |
| mpl_tuple.test | RUN | 0.177317 | 0.656849 | 0.574570 | 0.001121 | 0.001185 | 0.001248 |
| version.test | RUN | 0.089705 | 0.231408 | 0.288470 | 0.001354 | 0.001426 | 0.000999 |
| mp11_version.test | RUN | 0.109032 | 0.265266 | 0.349247 | 0.001134 | 0.001119 | 0.001234 |
| list_version.test | RUN | 0.090548 | 0.237397 | 0.301444 | 0.001189 | 0.001195 | 0.001167 |
| algorithm_version.test | RUN | 0.101916 | 0.251468 | 0.313757 | 0.001159 | 0.001163 | 0.000984 |
| integral_version.test | RUN | 0.088244 | 0.233857 | 0.287489 | 0.001313 | 0.001173 | 0.001070 |
| utility_version.test | RUN | 0.088716 | 0.234612 | 0.295759 | 0.001135 | 0.001107 | 0.001130 |
| function_version.test | RUN | 0.089026 | 0.240694 | 0.301605 | 0.001105 | 0.000909 | 0.001292 |
| map_version.test | RUN | 0.101775 | 0.251631 | 0.326761 | 0.001175 | 0.001251 | 0.001143 |
| set_version.test | RUN | 0.093077 | 0.238407 | 0.302377 | 0.001332 | 0.001133 | 0.001188 |
| bind_version.test | RUN | 0.103116 | 0.254019 | 0.317209 | 0.001048 | 0.001250 | 0.001224 |
| integer_sequence_version.test | RUN | 0.090500 | 0.230475 | 0.290883 | 0.001212 | 0.001058 | 0.000829 |
| tuple_version.test | RUN | 0.102846 | 0.250548 | 0.295914 | 0.000836 | 0.001162 | 0.000843 |
| mpl_version.test | RUN | 0.071659 | 0.174624 | 0.217929 | 0.000852 | 0.000949 | 0.000914 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.009×, 1.003× | 1.011× |
| clang | 1.098× | 1.100×, 1.095× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000734s | 0.000728s | 0.000748s | byte equality observed |
| bind_version.test | 10 | 0.000737s | 0.000724s | 0.000731s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000728s | 0.000716s | 0.000744s | byte equality observed |
| function_version.test | 10 | 0.000723s | 0.000714s | 0.000734s | byte equality observed |
| integer_sequence.test | 10 | 0.000728s | 0.000731s | 0.000725s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000719s | 0.000732s | 0.000751s | byte equality observed |
| integral.test | 10 | 0.000709s | 0.000731s | 0.000743s | byte equality observed |
| integral_version.test | 10 | 0.000717s | 0.000713s | 0.000745s | byte equality observed |
| list_version.test | 10 | 0.000730s | 0.000727s | 0.000739s | byte equality observed |
| map_version.test | 10 | 0.000716s | 0.000728s | 0.000747s | byte equality observed |
| mp11_version.test | 10 | 0.000728s | 0.000731s | 0.000800s | byte equality observed |
| mp_all.test | 10 | 0.000720s | 0.000743s | 0.000833s | byte equality observed |
| mp_all_2.test | 10 | 0.000727s | 0.000724s | 0.000814s | byte equality observed |
| mp_all_of.test | 10 | 0.000712s | 0.000722s | 0.000780s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000705s | 0.000715s | 0.000797s | byte equality observed |
| mp_and.test | 10 | 0.000718s | 0.000732s | 0.000816s | byte equality observed |
| mp_any.test | 10 | 0.000720s | 0.000724s | 0.000782s | byte equality observed |
| mp_any_2.test | 10 | 0.000734s | 0.000735s | 0.000803s | byte equality observed |
| mp_any_of.test | 10 | 0.000730s | 0.000741s | 0.000808s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000745s | 0.000729s | 0.000817s | byte equality observed |
| mp_append.test | 10 | 0.000719s | 0.000730s | 0.000810s | byte equality observed |
| mp_append_2.test | 10 | 0.000737s | 0.000731s | 0.000818s | byte equality observed |
| mp_append_3.test | 10 | 0.000351s | 0.000347s | 0.000783s | byte equality observed |
| mp_append_sf.test | 10 | 0.000762s | 0.000718s | 0.000803s | byte equality observed |
| mp_apply_q.test | 10 | 0.000793s | 0.000724s | 0.000798s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000765s | 0.000727s | 0.000825s | byte equality observed |
| mp_assign.test | 10 | 0.000788s | 0.000731s | 0.000800s | byte equality observed |
| mp_assign_2.test | 10 | 0.000362s | 0.000336s | 0.000792s | byte equality observed |
| mp_at.test | 10 | 0.000780s | 0.000737s | 0.000785s | byte equality observed |
| mp_at_2.test | 10 | 0.000361s | 0.000343s | 0.000772s | byte equality observed |
| mp_at_sf.test | 10 | 0.000822s | 0.000737s | 0.000807s | byte equality observed |
| mp_back.test | 10 | 0.000803s | 0.000739s | 0.000804s | byte equality observed |
| mp_back_2.test | 10 | 0.000361s | 0.000354s | 0.000793s | byte equality observed |
| mp_bind.test | 10 | 0.000785s | 0.000796s | 0.000772s | byte equality observed |
| mp_bind_back.test | 10 | 0.000792s | 0.000755s | 0.000809s | byte equality observed |
| mp_bind_front.test | 10 | 0.000784s | 0.000815s | 0.000798s | byte equality observed |
| mp_bind_q.test | 10 | 0.000790s | 0.000815s | 0.000834s | byte equality observed |
| mp_clear.test | 10 | 0.000785s | 0.000803s | 0.000788s | byte equality observed |
| mp_clear_2.test | 10 | 0.000367s | 0.000359s | 0.000788s | byte equality observed |
| mp_compose.test | 10 | 0.000793s | 0.000772s | 0.000800s | byte equality observed |
| mp_cond.test | 10 | 0.000810s | 0.000788s | 0.000796s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000770s | 0.000805s | 0.000805s | byte equality observed |
| mp_contains.test | 10 | 0.000779s | 0.000816s | 0.000793s | byte equality observed |
| mp_copy_if.test | 10 | 0.000781s | 0.000823s | 0.000776s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000795s | 0.000851s | 0.000770s | byte equality observed |
| mp_count.test | 10 | 0.000799s | 0.000817s | 0.000813s | byte equality observed |
| mp_count_if.test | 10 | 0.000798s | 0.000784s | 0.000762s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000792s | 0.000779s | 0.000795s | byte equality observed |
| mp_defer.test | 10 | 0.000801s | 0.000771s | 0.000763s | byte equality observed |
| mp_drop.test | 10 | 0.000784s | 0.000784s | 0.000784s | byte equality observed |
| mp_drop_2.test | 10 | 0.000366s | 0.000368s | 0.000751s | byte equality observed |
| mp_empty.test | 10 | 0.000791s | 0.000786s | 0.000778s | byte equality observed |
| mp_empty_2.test | 10 | 0.000366s | 0.000357s | 0.000775s | byte equality observed |
| mp_erase.test | 10 | 0.000795s | 0.000802s | 0.000792s | byte equality observed |
| mp_erase_2.test | 10 | 0.000359s | 0.000355s | 0.000786s | byte equality observed |
| mp_eval_if.test | 10 | 0.000780s | 0.000796s | 0.000794s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000794s | 0.000804s | 0.000812s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000787s | 0.000798s | 0.000802s | byte equality observed |
| mp_eval_or.test | 10 | 0.000808s | 0.000781s | 0.000772s | byte equality observed |
| mp_fill.test | 10 | 0.000790s | 0.000794s | 0.000781s | byte equality observed |
| mp_fill_2.test | 10 | 0.000358s | 0.000367s | 0.000784s | byte equality observed |
| mp_filter.test | 10 | 0.000779s | 0.000787s | 0.000785s | byte equality observed |
| mp_find.test | 10 | 0.000798s | 0.000812s | 0.000825s | byte equality observed |
| mp_find_if.test | 10 | 0.000789s | 0.000803s | 0.000787s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000796s | 0.000790s | 0.000807s | byte equality observed |
| mp_flatten.test | 10 | 0.000771s | 0.000811s | 0.000773s | byte equality observed |
| mp_fold.test | 10 | 0.000808s | 0.000805s | 0.000784s | byte equality observed |
| mp_fold_q.test | 10 | 0.000775s | 0.000806s | 0.000803s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000776s | 0.000810s | 0.000796s | byte equality observed |
| mp_for_each.test | 10 | 0.000801s | 0.000751s | 0.000823s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000785s | 0.000791s | 0.000793s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000788s | 0.000818s | 0.000806s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000794s | 0.000797s | 0.000805s | byte equality observed |
| mp_front.test | 10 | 0.000801s | 0.000805s | 0.000797s | byte equality observed |
| mp_front_2.test | 10 | 0.000362s | 0.000357s | 0.000785s | byte equality observed |
| mp_identity.test | 10 | 0.000818s | 0.000804s | 0.000805s | byte equality observed |
| mp_if.test | 10 | 0.000798s | 0.000812s | 0.000799s | byte equality observed |
| mp_if_sf.test | 10 | 0.000793s | 0.000771s | 0.000783s | byte equality observed |
| mp_inherit.test | 10 | 0.000792s | 0.000770s | 0.000780s | byte equality observed |
| mp_insert.test | 10 | 0.000792s | 0.000798s | 0.000792s | byte equality observed |
| mp_insert_2.test | 10 | 0.000365s | 0.000358s | 0.000775s | byte equality observed |
| mp_intersperse.test | 10 | 0.000779s | 0.000781s | 0.000778s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000793s | 0.000830s | 0.000787s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000779s | 0.000821s | 0.000780s | byte equality observed |
| mp_iota.test | 10 | 0.000792s | 0.000836s | 0.000791s | byte equality observed |
| mp_iota_2.test | 10 | 0.000782s | 0.000826s | 0.000778s | byte equality observed |
| mp_is_list.test | 10 | 0.000785s | 0.000822s | 0.000782s | byte equality observed |
| mp_is_map.test | 10 | 0.000777s | 0.000799s | 0.000772s | byte equality observed |
| mp_is_set.test | 10 | 0.000795s | 0.000796s | 0.000809s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000799s | 0.000803s | 0.000796s | byte equality observed |
| mp_iterate.test | 10 | 0.000793s | 0.000800s | 0.000814s | byte equality observed |
| mp_join.test | 10 | 0.000810s | 0.000814s | 0.000794s | byte equality observed |
| mp_lambda.test | 10 | 0.000814s | 0.000827s | 0.000810s | byte equality observed |
| mp_less.test | 10 | 0.000794s | 0.000824s | 0.000805s | byte equality observed |
| mp_list_c.test | 10 | 0.000787s | 0.000802s | 0.000811s | byte equality observed |
| mp_list_v.test | 10 | 0.000362s | 0.000358s | 0.000808s | byte equality observed |
| mp_map_contains.test | 10 | 0.000774s | 0.000792s | 0.000790s | byte equality observed |
| mp_map_erase.test | 10 | 0.000784s | 0.000790s | 0.000786s | byte equality observed |
| mp_map_find.test | 10 | 0.000796s | 0.000793s | 0.000800s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000798s | 0.000775s | 0.000832s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000773s | 0.000801s | 0.000822s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000780s | 0.000786s | 0.000788s | byte equality observed |
| mp_map_insert.test | 10 | 0.000781s | 0.000782s | 0.000823s | byte equality observed |
| mp_map_keys.test | 10 | 0.000812s | 0.000755s | 0.000786s | byte equality observed |
| mp_map_replace.test | 10 | 0.000814s | 0.000810s | 0.000777s | byte equality observed |
| mp_map_update.test | 10 | 0.000795s | 0.000774s | 0.000823s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000797s | 0.000775s | 0.000815s | byte equality observed |
| mp_max.test | 10 | 0.000811s | 0.000797s | 0.000821s | byte equality observed |
| mp_max_element.test | 10 | 0.000789s | 0.000771s | 0.000799s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000366s | 0.000357s | 0.000761s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000775s | 0.000782s | 0.000801s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000360s | 0.000355s | 0.000802s | byte equality observed |
| mp_min.test | 10 | 0.000783s | 0.000817s | 0.000811s | byte equality observed |
| mp_min_element.test | 10 | 0.000782s | 0.000827s | 0.000807s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000365s | 0.000357s | 0.000814s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000767s | 0.000785s | 0.000785s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000367s | 0.000366s | 0.000808s | byte equality observed |
| mp_none_of.test | 10 | 0.000791s | 0.000811s | 0.000793s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000783s | 0.000797s | 0.000778s | byte equality observed |
| mp_not_fn.test | 10 | 0.000785s | 0.000775s | 0.000759s | byte equality observed |
| mp_nth_element.test | 10 | 0.000773s | 0.000801s | 0.000796s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000783s | 0.000789s | 0.000804s | byte equality observed |
| mp_or.test | 10 | 0.000796s | 0.000787s | 0.000780s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000799s | 0.000781s | 0.000793s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000786s | 0.000768s | 0.000789s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000813s | 0.000804s | 0.000799s | byte equality observed |
| mp_partition.test | 10 | 0.000797s | 0.000809s | 0.000814s | byte equality observed |
| mp_partition_q.test | 10 | 0.000796s | 0.000793s | 0.000796s | byte equality observed |
| mp_plus.test | 10 | 0.000773s | 0.000802s | 0.000819s | byte equality observed |
| mp_pop_back.test | 10 | 0.000808s | 0.000798s | 0.000795s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000365s | 0.000372s | 0.000832s | byte equality observed |
| mp_pop_front.test | 10 | 0.000792s | 0.000776s | 0.000795s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000363s | 0.000366s | 0.000768s | byte equality observed |
| mp_power_set.test | 10 | 0.000769s | 0.000782s | 0.000773s | byte equality observed |
| mp_product.test | 10 | 0.000780s | 0.000808s | 0.000797s | byte equality observed |
| mp_push_back.test | 10 | 0.000780s | 0.000785s | 0.000832s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000364s | 0.000363s | 0.000817s | byte equality observed |
| mp_push_front.test | 10 | 0.000799s | 0.000790s | 0.000797s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000361s | 0.000365s | 0.000772s | byte equality observed |
| mp_quote.test | 10 | 0.000803s | 0.000793s | 0.000806s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000786s | 0.000795s | 0.000781s | byte equality observed |
| mp_remove.test | 10 | 0.000784s | 0.000799s | 0.000807s | byte equality observed |
| mp_remove_if.test | 10 | 0.000810s | 0.000798s | 0.000799s | byte equality observed |
| mp_remove_if_q.test | 6 | 0.000813s | 0.000796s | 0.000796s | byte equality observed |
| mp_rename.test | 10 | 0.000798s | 0.000815s | 0.000786s | byte equality observed |
| mp_rename_2.test | 10 | 0.000363s | 0.000363s | 0.000781s | byte equality observed |
| mp_rename_v.test | 10 | 0.000359s | 0.000356s | 0.000817s | byte equality observed |
| mp_repeat.test | 10 | 0.000788s | 0.000786s | 0.000800s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000363s | 0.000366s | 0.000794s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000795s | 0.000767s | 0.000797s | byte equality observed |
| mp_replace.test | 10 | 0.000813s | 0.000784s | 0.000808s | byte equality observed |
| mp_replace_at.test | 10 | 0.000798s | 0.000785s | 0.000800s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000780s | 0.000771s | 0.000802s | byte equality observed |
| mp_replace_front.test | 10 | 0.000785s | 0.000779s | 0.000792s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000358s | 0.000362s | 0.000775s | byte equality observed |
| mp_replace_if.test | 10 | 0.000772s | 0.000802s | 0.000795s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000771s | 0.000792s | 0.000790s | byte equality observed |
| mp_replace_second.test | 10 | 0.000774s | 0.000784s | 0.000773s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000361s | 0.000364s | 0.000787s | byte equality observed |
| mp_replace_third.test | 10 | 0.000786s | 0.000774s | 0.000774s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000362s | 0.000354s | 0.000802s | byte equality observed |
| mp_reverse.test | 10 | 0.000797s | 0.000789s | 0.000776s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000798s | 0.000758s | 0.000792s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000793s | 0.000772s | 0.000793s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000785s | 0.000803s | 0.000788s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000796s | 0.000812s | 0.000797s | byte equality observed |
| mp_same.test | 10 | 0.000804s | 0.000785s | 0.000812s | byte equality observed |
| mp_second.test | 10 | 0.000792s | 0.000781s | 0.000771s | byte equality observed |
| mp_second_2.test | 10 | 0.000362s | 0.000363s | 0.000776s | byte equality observed |
| mp_set_contains.test | 10 | 0.000772s | 0.000818s | 0.000779s | byte equality observed |
| mp_set_difference.test | 10 | 0.000784s | 0.000803s | 0.000814s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000800s | 0.000804s | 0.000800s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000779s | 0.000763s | 0.000796s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000801s | 0.000814s | 0.000820s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000787s | 0.000825s | 0.000800s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000813s | 0.000824s | 0.000792s | byte equality observed |
| mp_set_union.test | 10 | 0.000803s | 0.000828s | 0.000814s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000799s | 0.000787s | 0.000843s | byte equality observed |
| mp_similar.test | 10 | 0.000800s | 0.000796s | 0.000811s | byte equality observed |
| mp_size.test | 10 | 0.000792s | 0.000792s | 0.000802s | byte equality observed |
| mp_size_2.test | 10 | 0.000358s | 0.000362s | 0.000786s | byte equality observed |
| mp_slice.test | 10 | 0.000801s | 0.000818s | 0.000793s | byte equality observed |
| mp_slice_2.test | 10 | 0.000370s | 0.000363s | 0.000763s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000815s | 0.000801s | 0.000826s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000820s | 0.000793s | 0.000824s | byte equality observed |
| mp_sort.test | 10 | 0.000827s | 0.000777s | 0.000810s | byte equality observed |
| mp_sort_q.test | 10 | 0.000811s | 0.000796s | 0.000782s | byte equality observed |
| mp_split.test | 10 | 0.000820s | 0.000795s | 0.000792s | byte equality observed |
| mp_starts_with.test | 10 | 0.000793s | 0.000775s | 0.000794s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000780s | 0.000781s | 0.000789s | byte equality observed |
| mp_take.test | 10 | 0.000786s | 0.000804s | 0.000800s | byte equality observed |
| mp_take_2.test | 10 | 0.000364s | 0.000363s | 0.000797s | byte equality observed |
| mp_third.test | 10 | 0.000786s | 0.000782s | 0.000779s | byte equality observed |
| mp_third_2.test | 10 | 0.000360s | 0.000357s | 0.000788s | byte equality observed |
| mp_transform.test | 10 | 0.000796s | 0.000794s | 0.000767s | byte equality observed |
| mp_transform_2.test | 10 | 0.000757s | 0.000759s | 0.000795s | byte equality observed |
| mp_transform_front.test | 10 | 0.000781s | 0.000798s | 0.000802s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000366s | 0.000354s | 0.000786s | byte equality observed |
| mp_transform_if.test | 10 | 0.000781s | 0.000790s | 0.000783s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000767s | 0.000825s | 0.000790s | byte equality observed |
| mp_transform_q.test | 10 | 0.000790s | 0.000805s | 0.000784s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000790s | 0.000793s | 0.000802s | byte equality observed |
| mp_transform_second.test | 10 | 0.000788s | 0.000778s | 0.000789s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000363s | 0.000354s | 0.000782s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000798s | 0.000778s | 0.000792s | byte equality observed |
| mp_transform_third.test | 10 | 0.000789s | 0.000797s | 0.000812s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000367s | 0.000363s | 0.000791s | byte equality observed |
| mp_unique.test | 10 | 0.000777s | 0.000780s | 0.000790s | byte equality observed |
| mp_unique_if.test | 10 | 0.000822s | 0.000798s | 0.000812s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000830s | 0.000786s | 0.000815s | byte equality observed |
| mp_valid.test | 10 | 0.000781s | 0.000784s | 0.000800s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000781s | 0.000785s | 0.000802s | byte equality observed |
| mp_value.test | 10 | 0.000358s | 0.000358s | 0.000764s | byte equality observed |
| mp_with_index.test | 10 | 0.001092s | 0.001049s | 0.001013s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000359s | 0.000355s | 0.000774s | byte equality observed |
| mpl.test | 10 | 0.000805s | 0.000780s | 0.000765s | byte equality observed |
| mpl_list.test | 10 | 0.000784s | 0.000792s | 0.000784s | byte equality observed |
| mpl_tuple.test | 10 | 0.000790s | 0.000779s | 0.000813s | byte equality observed |
| mpl_version.test | 10 | 0.000802s | 0.000792s | 0.000817s | byte equality observed |
| set_version.test | 10 | 0.000777s | 0.000803s | 0.000793s | byte equality observed |
| tuple_apply.test | 10 | 0.000808s | 0.000782s | 0.000792s | byte equality observed |
| tuple_for_each.test | 10 | 0.000827s | 0.000782s | 0.000798s | byte equality observed |
| tuple_transform.test | 10 | 0.000805s | 0.000803s | 0.000776s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000804s | 0.000799s | 0.000817s | byte equality observed |
| tuple_version.test | 10 | 0.000792s | 0.000768s | 0.000799s | byte equality observed |
| utility_version.test | 10 | 0.000796s | 0.000800s | 0.000820s | byte equality observed |
| version.test | 10 | 0.000821s | 0.000818s | 0.000785s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
